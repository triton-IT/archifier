//! Décisions de traitement des anomalies de contrôle.
//!
//! Une décision est persistée dans le snapshot (`Dataset::quality_decisions`)
//! et suit donc l'export/import. Elle ne supprime jamais l'anomalie : elle
//! documente son statut, son propriétaire, son valideur et son historique.
//!
//! La gouvernance applique trois règles au niveau du dépôt :
//! - un lecteur ne décide pas, un contributeur acquitte, un approbateur déroge ;
//! - une dérogation exige une échéance de revue valide ;
//! - une dérogation ne peut pas être validée par son propre propriétaire.
//!
//! Chaque changement alimente aussi le journal d'audit du dépôt.

use crate::{RepoError, RepoResult, Repository};
use archifier_core::{
    AuditEvent, Dataset, ObjectId, QualityDecision, QualityDecisionEvent, QualityPolicy,
    QualityRole, QualityStatus,
};
use serde_json::json;
use time::format_description::well_known::Rfc3339;
use time::macros::format_description;
use time::{Date, Duration, OffsetDateTime};

/// Résultat d'une action groupée : décisions appliquées et refus motivés.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BulkQualityOutcome {
    pub applied: usize,
    pub errors: Vec<String>,
}

fn parse_date(value: &str) -> Option<Date> {
    Date::parse(value, format_description!("[year]-[month]-[day]")).ok()
}

fn clean(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn validate_due(value: &str) -> RepoResult<()> {
    if parse_date(value).is_some() {
        Ok(())
    } else {
        Err(RepoError::new(
            "QUAL-002",
            format!("Échéance de revue invalide : « {value} ». Format attendu AAAA-MM-JJ."),
        ))
    }
}

fn push_quality_audit(
    data: &mut Dataset,
    at: OffsetDateTime,
    actor: &str,
    operation: &str,
    object_id: Option<ObjectId>,
    metadata: serde_json::Value,
) {
    let id = ObjectId::from_parts(
        at.unix_timestamp_nanos() as u64 / 1_000_000,
        data.audit.len() as u128 + 1,
    );
    data.audit.push(AuditEvent {
        id,
        actor_id: actor.to_string(),
        operation: operation.to_string(),
        object_id,
        before_revision: None,
        after_revision: None,
        created_at: at,
        metadata,
    });
}

impl Repository {
    pub fn quality_policy(&self) -> QualityPolicy {
        self.inner.borrow().data.quality_policy.clone()
    }

    /// Met à jour la politique qualité. Réservé aux administrateurs.
    ///
    /// L'intervalle de revue est borné à 1..3650 jours et le rappel à 1..90.
    pub fn set_quality_policy(
        &self,
        waiver_review_days: u32,
        reminder_days: u32,
    ) -> RepoResult<QualityPolicy> {
        self.require_quality_admin()?;
        let days = waiver_review_days.clamp(1, 3650);
        let reminder = reminder_days.clamp(1, 90);
        let now = self.now();
        let actor = self.current_user();
        self.mutate(|inner| {
            let before = inner.data.quality_policy.clone();
            inner.data.quality_policy.waiver_review_days = days;
            inner.data.quality_policy.reminder_days = reminder;
            push_quality_audit(
                &mut inner.data,
                now,
                &actor,
                "QUALITY_POLICY",
                None,
                json!({
                    "waiver_review_days": days,
                    "reminder_days": reminder,
                    "before": before,
                }),
            );
            Ok(inner.data.quality_policy.clone())
        })
    }

    /// Rôle qualité d'un utilisateur. Un utilisateur inconnu est lecteur.
    pub fn quality_role(&self, user_id: &str) -> QualityRole {
        self.inner
            .borrow()
            .data
            .users
            .iter()
            .find(|user| user.id == user_id)
            .map(|user| user.quality_role)
            .unwrap_or(QualityRole::Reader)
    }

    pub fn current_quality_role(&self) -> QualityRole {
        let inner = self.inner.borrow();
        // Amorçage : tant qu'aucun administrateur n'existe (référentiel vierge
        // ou import antérieur aux rôles), l'utilisateur courant assure l'administration.
        if !inner
            .data
            .users
            .iter()
            .any(|user| user.quality_role.can_admin())
        {
            return QualityRole::Admin;
        }
        inner
            .data
            .users
            .iter()
            .find(|user| user.id == self.current_user())
            .map(|user| user.quality_role)
            .unwrap_or(QualityRole::Reader)
    }

    /// Attribue un rôle qualité. Réservé aux administrateurs.
    pub fn set_quality_role(&self, user_id: &str, role: QualityRole) -> RepoResult<()> {
        self.require_quality_admin()?;
        let now = self.now();
        let actor = self.current_user();
        self.mutate(|inner| {
            let Some(user) = inner.data.users.iter_mut().find(|user| user.id == user_id) else {
                return Err(RepoError::new(
                    "QUAL-005",
                    format!("Utilisateur inconnu : « {user_id} »."),
                ));
            };
            let before = user.quality_role;
            user.quality_role = role;
            push_quality_audit(
                &mut inner.data,
                now,
                &actor,
                "QUALITY_ROLE",
                None,
                json!({
                    "user": user_id,
                    "before": before.as_str(),
                    "after": role.as_str(),
                }),
            );
            Ok(())
        })
    }

    fn require_quality_admin(&self) -> RepoResult<()> {
        let has_admin = self
            .inner
            .borrow()
            .data
            .users
            .iter()
            .any(|user| user.quality_role.can_admin());
        // Amorçage : un référentiel sans administrateur (initialisation ou
        // import antérieur aux rôles) peut désigner son premier administrateur.
        if !has_admin || self.current_quality_role().can_admin() {
            Ok(())
        } else {
            Err(RepoError::new(
                "QUAL-006",
                "Rôle insuffisant : la politique et les rôles qualité sont réservés aux administrateurs.",
            ))
        }
    }

    /// Toutes les formes sous lesquelles un acteur peut être désigné comme
    /// propriétaire : identifiant, nom affiché et courriel.
    fn actor_aliases(&self, actor: &str) -> Vec<String> {
        let inner = self.inner.borrow();
        let mut aliases = vec![actor.trim().to_lowercase()];
        if let Some(user) = inner.data.users.iter().find(|user| user.id == actor) {
            aliases.push(user.display_name.trim().to_lowercase());
            aliases.push(user.email.trim().to_lowercase());
        }
        aliases
    }

    fn require_status_permission(&self, status: QualityStatus) -> RepoResult<()> {
        let role = self.current_quality_role();
        let allowed = match status {
            QualityStatus::Waived => role.can_waive(),
            QualityStatus::Open | QualityStatus::Acknowledged => role.can_acknowledge(),
        };
        if allowed {
            Ok(())
        } else if status == QualityStatus::Waived {
            Err(RepoError::new(
                "QUAL-001",
                "Rôle insuffisant : une dérogation exige le rôle Approbateur ou Administrateur.",
            ))
        } else {
            Err(RepoError::new(
                "QUAL-001",
                "Rôle insuffisant : acquitter ou rouvrir une anomalie exige le rôle Contributeur.",
            ))
        }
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

    /// Crée ou met à jour une décision.
    ///
    /// Un champ `None` ou vide conserve la valeur existante. Une nouvelle
    /// décision prend l'utilisateur courant comme propriétaire par défaut,
    /// sauf pour une dérogation, qui exige un propriétaire distinct du valideur.
    pub fn set_quality_decision(
        &self,
        code: &str,
        object_id: Option<ObjectId>,
        status: QualityStatus,
        owner: Option<String>,
        note: String,
        review_due_at: Option<String>,
    ) -> RepoResult<QualityDecision> {
        self.require_status_permission(status)?;
        let actor = self.current_user();
        let actor_aliases = self.actor_aliases(&actor);
        let now = self.now();
        let at = now.format(&Rfc3339).unwrap_or_default();
        let owner = clean(owner);
        let due = clean(review_due_at);
        if status == QualityStatus::Waived {
            let due = due.as_deref().ok_or_else(|| {
                RepoError::new(
                    "QUAL-002",
                    "Une dérogation exige une échéance de revue (AAAA-MM-JJ).",
                )
            })?;
            validate_due(due)?;
        }

        self.mutate(|inner| {
            if let Some(position) = inner
                .data
                .quality_decisions
                .iter()
                .position(|decision| decision.code == code && decision.object_id == object_id)
            {
                let (updated, previous_status, resolved_owner, due_value) = {
                    let existing = &mut inner.data.quality_decisions[position];
                    let previous_status = existing.status;
                    let resolved_owner = owner
                        .clone()
                        .or_else(|| existing.owner.clone())
                        .filter(|value| !value.trim().is_empty());
                    if status == QualityStatus::Waived {
                        Self::check_waiver_owner(resolved_owner.as_deref(), &actor_aliases)?;
                    }
                    existing.status = status;
                    if owner.is_some() {
                        existing.owner = owner.clone();
                    }
                    if !note.trim().is_empty() {
                        existing.note = note.clone();
                    }
                    if status == QualityStatus::Waived {
                        existing.review_due_at = due.clone();
                    } else {
                        existing.review_due_at = None;
                    }
                    existing.decided_by = Some(actor.clone());
                    existing.updated_at = at.clone();
                    existing.history.push(QualityDecisionEvent {
                        at: at.clone(),
                        from: Some(previous_status),
                        to: status,
                        owner: resolved_owner.clone(),
                        actor: Some(actor.clone()),
                        note: note.clone(),
                        review_due_at: existing.review_due_at.clone(),
                    });
                    (
                        existing.clone(),
                        previous_status,
                        resolved_owner,
                        existing.review_due_at.clone(),
                    )
                };
                push_quality_audit(
                    &mut inner.data,
                    now,
                    &actor,
                    "QUALITY_DECISION",
                    object_id,
                    json!({
                        "code": code,
                        "from": previous_status.as_str(),
                        "to": status.as_str(),
                        "owner": resolved_owner,
                        "review_due_at": due_value,
                    }),
                );
                return Ok(updated);
            }

            let resolved_owner = if status == QualityStatus::Waived {
                Self::check_waiver_owner(owner.as_deref(), &actor_aliases)?;
                owner.clone()
            } else {
                owner.or_else(|| Some(actor.clone()))
            };
            let decision = QualityDecision {
                code: code.to_string(),
                object_id,
                status,
                owner: resolved_owner.clone(),
                note: note.clone(),
                decided_by: Some(actor.clone()),
                updated_at: at.clone(),
                review_due_at: due.clone(),
                history: vec![QualityDecisionEvent {
                    at: at.clone(),
                    from: None,
                    to: status,
                    owner: resolved_owner.clone(),
                    actor: Some(actor.clone()),
                    note: note.clone(),
                    review_due_at: due.clone(),
                }],
            };
            inner.data.quality_decisions.push(decision.clone());
            push_quality_audit(
                &mut inner.data,
                now,
                &actor,
                "QUALITY_DECISION",
                object_id,
                json!({
                    "code": code,
                    "from": serde_json::Value::Null,
                    "to": status.as_str(),
                    "owner": resolved_owner,
                    "review_due_at": due,
                }),
            );
            Ok(decision)
        })
    }

    fn check_waiver_owner(owner: Option<&str>, actor_aliases: &[String]) -> RepoResult<()> {
        let owner = owner.map(str::trim).filter(|value| !value.is_empty());
        let Some(owner) = owner else {
            return Err(RepoError::new(
                "QUAL-004",
                "Une dérogation exige un propriétaire distinct du valideur.",
            ));
        };
        let owner_key = owner.to_lowercase();
        if actor_aliases.iter().any(|alias| alias == &owner_key) {
            return Err(RepoError::new(
                "QUAL-003",
                "Auto-validation interdite : une dérogation ne peut pas être validée par son propre propriétaire.",
            ));
        }
        Ok(())
    }

    /// Applique une même décision à une sélection d'anomalies.
    ///
    /// Les lignes refusées sont retournées avec leur motif, sans interrompre
    /// les autres : la sélection reste partiellement applicable.
    pub fn set_quality_decisions_bulk(
        &self,
        rows: &[(String, Option<ObjectId>)],
        status: QualityStatus,
        owner: Option<String>,
        note: String,
        review_due_at: Option<String>,
    ) -> RepoResult<BulkQualityOutcome> {
        self.require_status_permission(status)?;
        let mut applied = 0;
        let mut errors = Vec::new();
        for (code, object_id) in rows {
            match self.set_quality_decision(
                code,
                *object_id,
                status,
                owner.clone(),
                note.clone(),
                review_due_at.clone(),
            ) {
                Ok(_) => applied += 1,
                Err(error) => errors.push(format!("{code} : {}", error.message)),
            }
        }
        Ok(BulkQualityOutcome { applied, errors })
    }

    /// Reporte toutes les dérogations échues à une nouvelle date de revue.
    ///
    /// Retourne le nombre de décisions effectivement reportées. Chaque report
    /// est historisé et audité, sans changer le statut `WAIVED`.
    pub fn reschedule_overdue_waivers(&self, today: &str, due_date: &str) -> RepoResult<usize> {
        if !self.current_quality_role().can_waive() {
            return Err(RepoError::new(
                "QUAL-001",
                "Rôle insuffisant : reporter une dérogation exige le rôle Approbateur ou Administrateur.",
            ));
        }
        validate_due(today)?;
        validate_due(due_date)?;
        let actor = self.current_user();
        let now = self.now();
        let at = now.format(&Rfc3339).unwrap_or_default();
        self.mutate(|inner| {
            let mut count = 0;
            let mut audits: Vec<(Option<ObjectId>, String)> = Vec::new();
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
                decision.decided_by = Some(actor.clone());
                decision.updated_at = at.clone();
                decision.history.push(QualityDecisionEvent {
                    at: at.clone(),
                    from: Some(QualityStatus::Waived),
                    to: QualityStatus::Waived,
                    owner: decision.owner.clone(),
                    actor: Some(actor.clone()),
                    note: format!("Report de revue au {due_date}"),
                    review_due_at: Some(due_date.to_string()),
                });
                audits.push((decision.object_id, decision.code.clone()));
                count += 1;
            }
            for (object_id, code) in audits {
                push_quality_audit(
                    &mut inner.data,
                    now,
                    &actor,
                    "QUALITY_RESCHEDULE",
                    object_id,
                    json!({
                        "code": code,
                        "review_due_at": due_date,
                    }),
                );
            }
            Ok(count)
        })
    }

    /// Dérogations dont la revue approche, dans la fenêtre de rappel de la
    /// politique qualité. Les échéances dépassées sont exclues.
    pub fn quality_upcoming_reviews(&self, today: &str) -> Vec<QualityDecision> {
        let policy = self.quality_policy();
        let Some(start) = parse_date(today) else {
            return Vec::new();
        };
        let end = start + Duration::days(policy.reminder_days as i64);
        let end = end
            .format(format_description!("[year]-[month]-[day]"))
            .unwrap_or_default();
        let mut out: Vec<QualityDecision> = self
            .quality_decisions()
            .into_iter()
            .filter(|decision| {
                decision.status == QualityStatus::Waived
                    && decision
                        .review_due_at
                        .as_deref()
                        .is_some_and(|due| due >= today && due <= end.as_str())
            })
            .collect();
        out.sort_by(|left, right| left.review_due_at.cmp(&right.review_due_at));
        out
    }

    /// Supprime la décision : l'anomalie redevient une anomalie ouverte.
    pub fn clear_quality_decision(
        &self,
        code: &str,
        object_id: Option<ObjectId>,
    ) -> RepoResult<()> {
        if !self.current_quality_role().can_acknowledge() {
            return Err(RepoError::new(
                "QUAL-001",
                "Rôle insuffisant : supprimer une décision exige le rôle Contributeur.",
            ));
        }
        let actor = self.current_user();
        let now = self.now();
        self.mutate(|inner| {
            inner
                .data
                .quality_decisions
                .retain(|decision| !(decision.code == code && decision.object_id == object_id));
            push_quality_audit(
                &mut inner.data,
                now,
                &actor,
                "QUALITY_CLEAR",
                object_id,
                json!({ "code": code }),
            );
            Ok(())
        })
    }
}
