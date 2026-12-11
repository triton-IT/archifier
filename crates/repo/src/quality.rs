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
use archifier_core::map::MapDataset;
use archifier_core::{
    AuditEvent, Dataset, ObjectId, QualityDecision, QualityDecisionEvent, QualityExport,
    QualityPolicy, QualityRole, QualityScope, QualityScopePolicy, QualityStatus,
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

fn iso_date(date: Date) -> String {
    date.format(format_description!("[year]-[month]-[day]"))
        .unwrap_or_default()
}

/// Identifie la business unit et l'équipe propriétaires d'un objet.
fn scope_ids(data: &MapDataset, id: ObjectId) -> (Option<ObjectId>, Option<ObjectId>) {
    if let Some(product) = data.product(id) {
        return (product.business_unit_id, product.accountable_team_id);
    }
    if let Some(application) = data.application(id) {
        return (None, application.operating_team_id);
    }
    if let Some(interface) = data.interface(id) {
        if let Some(provider) = interface.provider_product_id {
            return scope_ids(data, provider);
        }
        return scope_ids(data, interface.provider_object_id);
    }
    if let Some(stage) = data.stage(id) {
        return (
            None,
            data.value_stream(stage.value_stream_id)
                .and_then(|stream| stream.owner_team_id),
        );
    }
    if let Some(team) = data.team(id) {
        return (None, Some(team.id));
    }
    if let Some(node) = data.node(id) {
        return (None, node.provider_team_id);
    }
    if data.business_unit(id).is_some() {
        return (Some(id), None);
    }
    if let Some(component) = data.components.iter().find(|component| component.id == id) {
        return (
            None,
            data.application(component.application_id)
                .and_then(|application| application.operating_team_id),
        );
    }
    (None, None)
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

    /// Surcharges de politique, triées par portée puis identifiant.
    pub fn quality_scope_policies(&self) -> Vec<QualityScopePolicy> {
        let inner = self.inner.borrow();
        let mut out = inner.data.quality_scope_policies.clone();
        out.sort_by(|left, right| {
            left.scope
                .cmp(&right.scope)
                .then_with(|| left.scope_id.cmp(&right.scope_id))
        });
        out
    }

    /// Crée ou met à jour une politique qualité locale. Réservé aux administrateurs.
    pub fn set_quality_scope_policy(
        &self,
        scope: QualityScope,
        scope_id: ObjectId,
        waiver_review_days: Option<u32>,
        reminder_days: Option<u32>,
    ) -> RepoResult<QualityScopePolicy> {
        self.require_quality_admin()?;
        let days = waiver_review_days.map(|value| value.clamp(1, 3650));
        let reminder = reminder_days.map(|value| value.clamp(1, 90));
        if days.is_none() && reminder.is_none() {
            return Err(RepoError::new(
                "QUAL-008",
                "Renseignez au moins un intervalle de revue ou de rappel pour la surcharge.",
            ));
        }
        let data = self.map_data();
        let exists = match scope {
            QualityScope::BusinessUnit => data.business_unit(scope_id).is_some(),
            QualityScope::Team => data.team(scope_id).is_some(),
        };
        if !exists {
            return Err(RepoError::new(
                "QUAL-007",
                format!("{} qualité inconnue : {scope_id}.", scope.label()),
            ));
        }
        let now = self.now();
        let actor = self.current_user();
        self.mutate(|inner| {
            let updated = if let Some(existing) = inner
                .data
                .quality_scope_policies
                .iter_mut()
                .find(|policy| policy.scope == scope && policy.scope_id == scope_id)
            {
                existing.waiver_review_days = days;
                existing.reminder_days = reminder;
                existing.clone()
            } else {
                let policy = QualityScopePolicy {
                    scope,
                    scope_id,
                    waiver_review_days: days,
                    reminder_days: reminder,
                };
                inner.data.quality_scope_policies.push(policy.clone());
                policy
            };
            push_quality_audit(
                &mut inner.data,
                now,
                &actor,
                "QUALITY_SCOPE_POLICY",
                Some(scope_id),
                json!({
                    "scope": scope.as_str(),
                    "waiver_review_days": days,
                    "reminder_days": reminder,
                }),
            );
            Ok(updated)
        })
    }

    /// Supprime une surcharge locale. Réservé aux administrateurs.
    pub fn clear_quality_scope_policy(
        &self,
        scope: QualityScope,
        scope_id: ObjectId,
    ) -> RepoResult<bool> {
        self.require_quality_admin()?;
        let now = self.now();
        let actor = self.current_user();
        self.mutate(|inner| {
            let before = inner.data.quality_scope_policies.len();
            inner
                .data
                .quality_scope_policies
                .retain(|policy| !(policy.scope == scope && policy.scope_id == scope_id));
            let removed = inner.data.quality_scope_policies.len() != before;
            if removed {
                push_quality_audit(
                    &mut inner.data,
                    now,
                    &actor,
                    "QUALITY_SCOPE_CLEAR",
                    Some(scope_id),
                    json!({ "scope": scope.as_str() }),
                );
            }
            Ok(removed)
        })
    }

    /// Politique effective d'un objet : équipe, puis business unit, puis globale.
    pub fn quality_policy_for_object(&self, object_id: Option<ObjectId>) -> QualityPolicy {
        let global = self.quality_policy();
        let Some(id) = object_id else {
            return global;
        };
        let data = self.map_data();
        let (business_unit, team) = scope_ids(&data, id);
        let inner = self.inner.borrow();
        let find = |scope: QualityScope, scope_id: Option<ObjectId>| {
            scope_id.and_then(|scope_id| {
                inner
                    .data
                    .quality_scope_policies
                    .iter()
                    .find(|policy| policy.scope == scope && policy.scope_id == scope_id)
            })
        };
        let team_policy = find(QualityScope::Team, team);
        let unit_policy = find(QualityScope::BusinessUnit, business_unit);
        QualityPolicy {
            waiver_review_days: team_policy
                .and_then(|policy| policy.waiver_review_days)
                .or_else(|| unit_policy.and_then(|policy| policy.waiver_review_days))
                .unwrap_or(global.waiver_review_days),
            reminder_days: team_policy
                .and_then(|policy| policy.reminder_days)
                .or_else(|| unit_policy.and_then(|policy| policy.reminder_days))
                .unwrap_or(global.reminder_days),
        }
    }

    /// Échéance de revue proposée pour un objet, selon sa politique effective.
    pub fn default_waiver_due(&self, object_id: Option<ObjectId>) -> String {
        let policy = self.quality_policy_for_object(object_id);
        let today = self.now().date();
        iso_date(today + Duration::days(policy.waiver_review_days as i64))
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
            let due = if status == QualityStatus::Waived && review_due_at.is_none() {
                Some(self.default_waiver_due(*object_id))
            } else {
                review_due_at.clone()
            };
            match self.set_quality_decision(
                code,
                *object_id,
                status,
                owner.clone(),
                note.clone(),
                due,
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

    /// Reporte les dérogations échues en appliquant la politique effective de
    /// chaque objet (équipe, business unit, puis globale).
    pub fn reschedule_overdue_waivers_by_policy(&self, today: &str) -> RepoResult<usize> {
        if !self.current_quality_role().can_waive() {
            return Err(RepoError::new(
                "QUAL-001",
                "Rôle insuffisant : reporter une dérogation exige le rôle Approbateur ou Administrateur.",
            ));
        }
        validate_due(today)?;
        let today_date = parse_date(today).ok_or_else(|| {
            RepoError::new("QUAL-002", "Date de référence invalide pour la relance.")
        })?;
        let plans: Vec<(String, Option<ObjectId>, String)> = self
            .quality_decisions()
            .into_iter()
            .filter(|decision| {
                decision.status == QualityStatus::Waived
                    && decision
                        .review_due_at
                        .as_deref()
                        .is_some_and(|due| due < today)
            })
            .map(|decision| {
                let policy = self.quality_policy_for_object(decision.object_id);
                let due = iso_date(today_date + Duration::days(policy.waiver_review_days as i64));
                (decision.code, decision.object_id, due)
            })
            .collect();
        let actor = self.current_user();
        let now = self.now();
        let at = now.format(&Rfc3339).unwrap_or_default();
        self.mutate(|inner| {
            let mut count = 0;
            let mut audits: Vec<(Option<ObjectId>, String, String)> = Vec::new();
            for (code, object_id, due) in &plans {
                let Some(decision) =
                    inner.data.quality_decisions.iter_mut().find(|decision| {
                        decision.code == *code && decision.object_id == *object_id
                    })
                else {
                    continue;
                };
                decision.review_due_at = Some(due.clone());
                decision.decided_by = Some(actor.clone());
                decision.updated_at = at.clone();
                decision.history.push(QualityDecisionEvent {
                    at: at.clone(),
                    from: Some(QualityStatus::Waived),
                    to: QualityStatus::Waived,
                    owner: decision.owner.clone(),
                    actor: Some(actor.clone()),
                    note: format!("Report de revue au {due}"),
                    review_due_at: Some(due.clone()),
                });
                audits.push((decision.object_id, decision.code.clone(), due.clone()));
                count += 1;
            }
            for (object_id, code, due) in audits {
                push_quality_audit(
                    &mut inner.data,
                    now,
                    &actor,
                    "QUALITY_RESCHEDULE",
                    object_id,
                    json!({
                        "code": code,
                        "review_due_at": due,
                    }),
                );
            }
            Ok(count)
        })
    }

    /// Clôture une revue de dérogation et planifie immédiatement la suivante
    /// selon la politique effective de l'objet.
    pub fn complete_quality_review(
        &self,
        code: &str,
        object_id: Option<ObjectId>,
        note: String,
    ) -> RepoResult<QualityDecision> {
        if !self.current_quality_role().can_waive() {
            return Err(RepoError::new(
                "QUAL-001",
                "Rôle insuffisant : clôturer une revue exige le rôle Approbateur ou Administrateur.",
            ));
        }
        let policy = self.quality_policy_for_object(object_id);
        let now = self.now();
        let at = now.format(&Rfc3339).unwrap_or_default();
        let due = iso_date(now.date() + Duration::days(policy.waiver_review_days as i64));
        let actor = self.current_user();
        self.mutate(|inner| {
            let position = inner
                .data
                .quality_decisions
                .iter()
                .position(|decision| decision.code == code && decision.object_id == object_id)
                .ok_or_else(|| {
                    RepoError::new("QUAL-009", "Décision qualité introuvable pour cette revue.")
                })?;
            let (updated, code_value, owner) = {
                let decision = &mut inner.data.quality_decisions[position];
                if decision.status != QualityStatus::Waived {
                    return Err(RepoError::new(
                        "QUAL-010",
                        "Seule une dérogation peut faire l'objet d'une revue.",
                    ));
                }
                decision.review_due_at = Some(due.clone());
                decision.decided_by = Some(actor.clone());
                decision.updated_at = at.clone();
                let history_note = if note.trim().is_empty() {
                    format!("Revue effectuée ; prochaine revue au {due}")
                } else {
                    note.clone()
                };
                decision.history.push(QualityDecisionEvent {
                    at: at.clone(),
                    from: Some(QualityStatus::Waived),
                    to: QualityStatus::Waived,
                    owner: decision.owner.clone(),
                    actor: Some(actor.clone()),
                    note: history_note,
                    review_due_at: Some(due.clone()),
                });
                (
                    decision.clone(),
                    decision.code.clone(),
                    decision.owner.clone(),
                )
            };
            push_quality_audit(
                &mut inner.data,
                now,
                &actor,
                "QUALITY_REVIEW",
                object_id,
                json!({
                    "code": code_value,
                    "owner": owner,
                    "review_due_at": due,
                    "note": note,
                }),
            );
            Ok(updated)
        })
    }

    /// Dérogations dont la revue approche, dans la fenêtre de rappel de la
    /// politique qualité. Les échéances dépassées sont exclues.
    pub fn quality_upcoming_reviews(&self, today: &str) -> Vec<QualityDecision> {
        let Some(start) = parse_date(today) else {
            return Vec::new();
        };
        let mut out: Vec<QualityDecision> = self
            .quality_decisions()
            .into_iter()
            .filter(|decision| {
                if decision.status != QualityStatus::Waived {
                    return false;
                }
                let policy = self.quality_policy_for_object(decision.object_id);
                let end = iso_date(start + Duration::days(policy.reminder_days as i64));
                decision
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

    /// Journal d'audit du dépôt, limité aux opérations qualité, du plus récent
    /// au plus ancien.
    pub fn quality_audit(&self) -> Vec<AuditEvent> {
        let inner = self.inner.borrow();
        let mut events: Vec<AuditEvent> = inner
            .data
            .audit
            .iter()
            .filter(|event| event.operation.starts_with("QUALITY_"))
            .cloned()
            .collect();
        events.sort_by_key(|event| event.created_at);
        events.reverse();
        events
    }

    /// Historique partagé des exports qualité, du plus récent au plus ancien.
    pub fn quality_exports(&self) -> Vec<QualityExport> {
        let mut out = self.inner.borrow().data.quality_exports.clone();
        out.reverse();
        out
    }

    /// Enregistre un export dans le snapshot partagé.
    pub fn record_quality_export(&self, kind: &str, file: &str) -> RepoResult<QualityExport> {
        let now = self.now();
        let at = now.format(&Rfc3339).unwrap_or_default();
        let actor = self.current_user();
        let export = QualityExport {
            at,
            kind: kind.to_string(),
            file: file.to_string(),
            actor: Some(actor.clone()),
        };
        self.mutate(|inner| {
            inner.data.quality_exports.push(export.clone());
            if inner.data.quality_exports.len() > 100 {
                let excess = inner.data.quality_exports.len() - 100;
                inner.data.quality_exports.drain(0..excess);
            }
            push_quality_audit(
                &mut inner.data,
                now,
                &actor,
                "QUALITY_EXPORT",
                None,
                json!({ "kind": kind, "file": file }),
            );
            Ok(export.clone())
        })
    }

    /// Purge l'historique partagé des exports. Réservé aux administrateurs.
    pub fn clear_quality_exports(&self) -> RepoResult<usize> {
        self.require_quality_admin()?;
        let now = self.now();
        let actor = self.current_user();
        self.mutate(|inner| {
            let count = inner.data.quality_exports.len();
            inner.data.quality_exports.clear();
            push_quality_audit(
                &mut inner.data,
                now,
                &actor,
                "QUALITY_EXPORT_CLEAR",
                None,
                json!({ "count": count }),
            );
            Ok(count)
        })
    }

    /// Une notification est acquittée par utilisateur, pas globalement.
    pub fn is_quality_notification_read(&self, key: &str) -> bool {
        let full = format!("{}|{}", self.current_user(), key);
        self.inner
            .borrow()
            .data
            .quality_notification_reads
            .iter()
            .any(|candidate| candidate == &full)
    }

    pub fn mark_quality_notification_read(&self, key: &str) -> RepoResult<()> {
        self.mark_quality_notifications_read(&[key.to_string()])
            .map(|_| ())
    }

    /// Marque une liste de notifications comme lues. Retourne le nombre de
    /// nouvelles clés effectivement ajoutées.
    pub fn mark_quality_notifications_read(&self, keys: &[String]) -> RepoResult<usize> {
        let actor = self.current_user();
        self.mutate(|inner| {
            let mut added = 0;
            for key in keys {
                let full = format!("{actor}|{key}");
                if !inner
                    .data
                    .quality_notification_reads
                    .iter()
                    .any(|candidate| candidate == &full)
                {
                    inner.data.quality_notification_reads.push(full);
                    added += 1;
                }
            }
            if inner.data.quality_notification_reads.len() > 500 {
                let excess = inner.data.quality_notification_reads.len() - 500;
                inner.data.quality_notification_reads.drain(0..excess);
            }
            Ok(added)
        })
    }
}
