//! Décisions de traitement des anomalies de contrôle.
//!
//! Une décision est persistée dans le snapshot (`Dataset::quality_decisions`)
//! et suit donc l'export/import. Elle ne supprime jamais l'anomalie : elle
//! documente son statut, son propriétaire et sa note.

use crate::{RepoResult, Repository};
use archifier_core::{
    ObjectId, QualityDecision, QualityDecisionEvent, QualityPolicy, QualityStatus,
};
use time::format_description::well_known::Rfc3339;

impl Repository {
    pub fn quality_policy(&self) -> QualityPolicy {
        self.inner.borrow().data.quality_policy.clone()
    }

    /// Met à jour l'intervalle de revue par défaut, borné à 1..3650 jours.
    pub fn set_quality_policy(&self, waiver_review_days: u32) -> RepoResult<QualityPolicy> {
        let days = waiver_review_days.clamp(1, 3650);
        self.mutate(|inner| {
            inner.data.quality_policy.waiver_review_days = days;
            Ok(inner.data.quality_policy.clone())
        })
    }

    /// Toutes les décisions, triées par code puis objet, de façon déterministe.
    pub fn quality_decisions(&self) -> Vec<QualityDecision> {
        let inner = self.inner.borrow();
        let mut out = inner.data.quality_decisions.clone();
        out.sort_by(|left, right| {
            left.code
                .cmp(&right.code)
                .then_with(|| left.object_id.cmp(&right.object_id))
        });
        out
    }

    /// Décision d'une anomalie, ou `None` si elle est encore ouverte par défaut.
    pub fn quality_decision(
        &self,
        code: &str,
        object_id: Option<ObjectId>,
    ) -> Option<QualityDecision> {
        self.inner
            .borrow()
            .data
            .quality_decisions
            .iter()
            .find(|decision| decision.code == code && decision.object_id == object_id)
            .cloned()
    }

    /// Crée ou met à jour une décision. Un champ `None` ou vide conserve la
    /// valeur existante ; une nouvelle décision prend l'utilisateur courant
    /// comme propriétaire par défaut.
    pub fn set_quality_decision(
        &self,
        code: &str,
        object_id: Option<ObjectId>,
        status: QualityStatus,
        owner: Option<String>,
        note: String,
        review_due_at: Option<String>,
    ) -> RepoResult<QualityDecision> {
        let now = self.now().format(&Rfc3339).unwrap_or_default();
        let current_user = self.current_user();
        self.mutate(|inner| {
            if let Some(existing) = inner
                .data
                .quality_decisions
                .iter_mut()
                .find(|decision| decision.code == code && decision.object_id == object_id)
            {
                let previous_status = existing.status;
                existing.status = status;
                if owner.is_some() {
                    existing.owner = owner.clone();
                }
                if !note.trim().is_empty() {
                    existing.note = note.clone();
                }
                if status == QualityStatus::Waived {
                    if review_due_at.is_some() {
                        existing.review_due_at = review_due_at.clone();
                    }
                } else {
                    existing.review_due_at = None;
                }
                existing.updated_at = now.clone();
                existing.history.push(QualityDecisionEvent {
                    at: now.clone(),
                    from: Some(previous_status),
                    to: status,
                    owner: existing.owner.clone(),
                    note: existing.note.clone(),
                    review_due_at: existing.review_due_at.clone(),
                });
                return Ok(existing.clone());
            }
            let owner = owner.or(Some(current_user));
            let review_due_at = (status == QualityStatus::Waived)
                .then_some(review_due_at)
                .flatten();
            let decision = QualityDecision {
                code: code.to_string(),
                object_id,
                status,
                owner: owner.clone(),
                note: note.clone(),
                updated_at: now.clone(),
                review_due_at: review_due_at.clone(),
                history: vec![QualityDecisionEvent {
                    at: now,
                    from: None,
                    to: status,
                    owner,
                    note,
                    review_due_at,
                }],
            };
            inner.data.quality_decisions.push(decision.clone());
            Ok(decision)
        })
    }

    /// Reporte toutes les dérogations échues à une nouvelle date de revue.
    ///
    /// Retourne le nombre de décisions effectivement reportées. Chaque report
    /// est historisé, sans changer le statut `WAIVED`.
    pub fn reschedule_overdue_waivers(&self, today: &str, due_date: &str) -> RepoResult<usize> {
        let now = self.now().format(&Rfc3339).unwrap_or_default();
        self.mutate(|inner| {
            let mut count = 0;
            for decision in &mut inner.data.quality_decisions {
                if decision.status != QualityStatus::Waived {
                    continue;
                }
                let overdue = decision
                    .review_due_at
                    .as_deref()
                    .is_some_and(|due| due < today);
                if !overdue {
                    continue;
                }
                decision.review_due_at = Some(due_date.to_string());
                decision.updated_at = now.clone();
                decision.history.push(QualityDecisionEvent {
                    at: now.clone(),
                    from: Some(QualityStatus::Waived),
                    to: QualityStatus::Waived,
                    owner: decision.owner.clone(),
                    note: format!("Report de revue au {due_date}"),
                    review_due_at: Some(due_date.to_string()),
                });
                count += 1;
            }
            Ok(count)
        })
    }

    /// Supprime la décision : l'anomalie redevient une anomalie ouverte.
    pub fn clear_quality_decision(
        &self,
        code: &str,
        object_id: Option<ObjectId>,
    ) -> RepoResult<()> {
        self.mutate(|inner| {
            inner
                .data
                .quality_decisions
                .retain(|decision| !(decision.code == code && decision.object_id == object_id));
            Ok(())
        })
    }
}
