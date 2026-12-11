//! Onglet Décisions : journal, filtres, statistiques et exports.

use super::editor::QualityDecisionEditor;
use super::exports::{csv_field, quality_csv, quality_markdown, quality_tsv};
use super::ownership::decision_ownership;
use super::scope::ContextSets;
use crate::prefs;
use crate::state::{
    download_text, fmt_date, input_value, is_checked, iso_date_in_days, repo, today_iso, App,
};
use archifier_core::map::MapDataset;
use archifier_core::{AuditEvent, ObjectId, QualityDecision, QualityStatus};
use leptos::prelude::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum DecisionSort {
    #[default]
    Code,
    Due,
    Status,
    Object,
}

impl DecisionSort {
    const ALL: &'static [Self] = &[Self::Code, Self::Due, Self::Status, Self::Object];

    fn as_str(self) -> &'static str {
        match self {
            Self::Code => "CODE",
            Self::Due => "DUE",
            Self::Status => "STATUS",
            Self::Object => "OBJECT",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_uppercase().as_str() {
            "CODE" => Some(Self::Code),
            "DUE" | "ECHEANCE" | "ÉCHÉANCE" => Some(Self::Due),
            "STATUS" | "STATUT" => Some(Self::Status),
            "OBJECT" | "OBJET" => Some(Self::Object),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Code => "Code",
            Self::Due => "Échéance",
            Self::Status => "Statut",
            Self::Object => "Objet",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum DueFilter {
    #[default]
    All,
    Overdue,
    Week,
    Month,
    None,
}

impl DueFilter {
    const ALL: &'static [Self] = &[
        Self::All,
        Self::Overdue,
        Self::Week,
        Self::Month,
        Self::None,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::All => "ALL",
            Self::Overdue => "OVERDUE",
            Self::Week => "WEEK",
            Self::Month => "MONTH",
            Self::None => "NONE",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_uppercase().as_str() {
            "ALL" => Some(Self::All),
            "OVERDUE" => Some(Self::Overdue),
            "WEEK" => Some(Self::Week),
            "MONTH" => Some(Self::Month),
            "NONE" => Some(Self::None),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::All => "Toutes les échéances",
            Self::Overdue => "À revoir",
            Self::Week => "Sous 7 jours",
            Self::Month => "Sous 30 jours",
            Self::None => "Sans échéance",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum UpdateFilter {
    #[default]
    All,
    Week,
    Month,
    Older,
}

impl UpdateFilter {
    const ALL: &'static [Self] = &[Self::All, Self::Week, Self::Month, Self::Older];

    fn as_str(self) -> &'static str {
        match self {
            Self::All => "ALL",
            Self::Week => "WEEK",
            Self::Month => "MONTH",
            Self::Older => "OLDER",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_uppercase().as_str() {
            "ALL" => Some(Self::All),
            "WEEK" => Some(Self::Week),
            "MONTH" => Some(Self::Month),
            "OLDER" => Some(Self::Older),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::All => "Toutes les mises à jour",
            Self::Week => "7 derniers jours",
            Self::Month => "30 derniers jours",
            Self::Older => "Plus anciennes",
        }
    }
}

#[derive(Clone, PartialEq)]
struct DecisionStats {
    total: usize,
    open: usize,
    acknowledged: usize,
    waived: usize,
    overdue: usize,
    owners: BTreeMap<String, (usize, usize)>,
    units: BTreeMap<String, (usize, usize)>,
    teams: BTreeMap<String, (usize, usize)>,
}

fn decision_stats(rows: &[QualityDecision], data: &MapDataset, today: &str) -> DecisionStats {
    let mut stats = DecisionStats {
        total: rows.len(),
        open: 0,
        acknowledged: 0,
        waived: 0,
        overdue: 0,
        owners: BTreeMap::new(),
        units: BTreeMap::new(),
        teams: BTreeMap::new(),
    };
    for decision in rows {
        match decision.status {
            QualityStatus::Open => stats.open += 1,
            QualityStatus::Acknowledged => stats.acknowledged += 1,
            QualityStatus::Waived => stats.waived += 1,
        }
        let overdue = decision.status == QualityStatus::Waived
            && decision
                .review_due_at
                .as_deref()
                .is_some_and(|due| due < today);
        if overdue {
            stats.overdue += 1;
        }
        let owner = decision
            .owner
            .clone()
            .unwrap_or_else(|| "Sans propriétaire".into());
        let owner_entry = stats.owners.entry(owner).or_default();
        owner_entry.0 += 1;
        if overdue {
            owner_entry.1 += 1;
        }
        if let Some(object_id) = decision.object_id {
            let (unit, team) = decision_ownership(data, object_id);
            let unit_entry = stats.units.entry(unit).or_default();
            unit_entry.0 += 1;
            if overdue {
                unit_entry.1 += 1;
            }
            if team != "—" {
                let team_entry = stats.teams.entry(team).or_default();
                team_entry.0 += 1;
                if overdue {
                    team_entry.1 += 1;
                }
            }
        }
    }
    stats
}

fn quality_audit_csv(events: &[AuditEvent]) -> String {
    let mut out = String::from("horodatage;auteur;operation;objet;code\n");
    for event in events {
        let code = event
            .metadata
            .get("code")
            .and_then(|value| value.as_str())
            .unwrap_or("");
        out.push_str(&format!(
            "{};{};{};{};{}\n",
            csv_field(&event.created_at.to_string()),
            csv_field(&event.actor_id),
            csv_field(&event.operation),
            event.object_id.map(|id| id.to_string()).unwrap_or_default(),
            csv_field(code)
        ));
    }
    out
}

fn quality_review_csv(rows: &[(QualityDecision, String)], today: &str) -> String {
    let mut out = String::from(
        "code;objet;proprietaire;echeance;statut;valideur;revue_en_retard;historique\n",
    );
    for (decision, object) in rows {
        let overdue = decision
            .review_due_at
            .as_deref()
            .is_some_and(|due| due < today);
        out.push_str(&format!(
            "{};{};{};{};{};{};{};{}\n",
            csv_field(&decision.code),
            csv_field(object),
            csv_field(decision.owner.as_deref().unwrap_or("")),
            csv_field(decision.review_due_at.as_deref().unwrap_or("")),
            csv_field(decision.status.label()),
            csv_field(decision.decided_by.as_deref().unwrap_or("")),
            if overdue { "oui" } else { "non" },
            decision.history.len()
        ));
    }
    out
}

#[component]
pub(crate) fn Decisions(
    app: App,
    object: Option<ObjectId>,
    scope: Option<ContextSets>,
    overdue: bool,
) -> impl IntoView {
    let data = repo().map_data();
    let inventory = repo().map_inventory();
    let today = today_iso();
    let role = repo().current_quality_role();
    let can_acknowledge = role.can_acknowledge();
    let can_waive = role.can_waive();
    let can_admin = role.can_admin();
    let upcoming = repo().quality_upcoming_reviews(&today);
    let audit_events = repo().quality_audit();
    let audit_operations: BTreeSet<String> = audit_events
        .iter()
        .map(|event| event.operation.clone())
        .collect();
    let audit_actors: BTreeSet<String> = audit_events
        .iter()
        .map(|event| event.actor_id.clone())
        .collect();
    let audit_operation = RwSignal::new(String::new());
    let audit_actor = RwSignal::new(String::new());
    let audit_from = RwSignal::new(String::new());
    let audit_to = RwSignal::new(String::new());
    let audit_for_filter = audit_events.clone();
    let visible_audit = Memo::new(move |_| {
        let operation = audit_operation.get();
        let actor = audit_actor.get();
        let from = audit_from.get();
        let to = audit_to.get();
        audit_for_filter
            .iter()
            .filter(|event| {
                let date = event.created_at.date().to_string();
                let operation_ok = operation.is_empty() || event.operation == operation;
                let actor_ok = actor.is_empty() || event.actor_id == actor;
                let range_ok = (from.is_empty() || date >= from) && (to.is_empty() || date <= to);
                operation_ok && actor_ok && range_ok
            })
            .cloned()
            .collect::<Vec<_>>()
    });
    let selected = RwSignal::new(BTreeSet::<(String, Option<ObjectId>)>::new());
    let only_overdue = RwSignal::new(overdue);
    let status_filter = RwSignal::new(None::<QualityStatus>);
    let code_filter = RwSignal::new(String::new());
    let owner_filter = RwSignal::new(String::new());
    let due_filter = RwSignal::new(DueFilter::All);
    let review_from = RwSignal::new(String::new());
    let review_to = RwSignal::new(String::new());
    let created_from = RwSignal::new(String::new());
    let created_to = RwSignal::new(String::new());
    let updated_from = RwSignal::new(String::new());
    let updated_to = RwSignal::new(String::new());
    let update_filter = RwSignal::new(UpdateFilter::All);
    let unit_filter = RwSignal::new(String::new());
    let team_filter = RwSignal::new(String::new());
    let week_cutoff = iso_date_in_days(7);
    let month_cutoff = iso_date_in_days(30);
    let week_ago = iso_date_in_days(-7);
    let month_ago = iso_date_in_days(-30);
    let matches = |id: Option<ObjectId>| {
        let object_ok = object.is_none() || id == object;
        let scope_ok = scope
            .as_ref()
            .is_none_or(|scope| id.is_some_and(|id| scope.contains(id)));
        object_ok && scope_ok
    };
    let decisions: Vec<_> = repo()
        .quality_decisions()
        .into_iter()
        .filter(|decision| matches(decision.object_id))
        .collect();
    let owners: BTreeSet<String> = decisions
        .iter()
        .map(|decision| {
            decision
                .owner
                .clone()
                .unwrap_or_else(|| "Sans propriétaire".into())
        })
        .collect();
    let codes: BTreeSet<String> = decisions
        .iter()
        .map(|decision| decision.code.clone())
        .collect();
    let initial_stats = decision_stats(&decisions, &data, &today);
    let units: BTreeSet<String> = initial_stats.units.keys().cloned().collect();
    let teams: BTreeSet<String> = initial_stats.teams.keys().cloned().collect();
    let waiver_days = repo().quality_policy().waiver_review_days;
    let reminder_days = repo().quality_policy().reminder_days;
    let reschedule_today = today.clone();
    let bulk_action = Callback::new(move |status: QualityStatus| {
        let rows: Vec<(String, Option<ObjectId>)> = selected.get().into_iter().collect();
        if rows.is_empty() {
            return;
        }
        if let Some(outcome) =
            app.run(repo().set_quality_decisions_bulk(&rows, status, None, String::new(), None))
        {
            selected.set(BTreeSet::new());
            if outcome.errors.is_empty() {
                app.notify(format!(
                    "{} décision(s) passée(s) en « {} ».",
                    outcome.applied,
                    status.label()
                ));
            } else {
                app.notify(format!(
                    "{} appliquée(s), {} refusée(s) : {}",
                    outcome.applied,
                    outcome.errors.len(),
                    outcome.errors.join(" · ")
                ));
            }
        }
    });
    let object_label = |id: Option<ObjectId>| -> (String, Option<String>) {
        let Some(id) = id else {
            return ("—".into(), None);
        };
        if let Some(hit) = inventory.iter().find(|hit| hit.object_id == id) {
            return (hit.label.clone(), Some(hit.route.clone()));
        }
        if let Some(unit) = data.business_unit(id) {
            return (unit.name.clone(), Some(format!("#/business-units/{id}")));
        }
        (id.to_string(), None)
    };
    let mut relances: Vec<(String, String, String, String, String)> = Vec::new();
    for decision in &decisions {
        let object = object_label(decision.object_id).0;
        for event in &decision.history {
            if event.from == Some(QualityStatus::Waived) && event.to == QualityStatus::Waived {
                if let Some(due) = event.review_due_at.clone() {
                    relances.push((
                        decision.code.clone(),
                        object.clone(),
                        event.at.clone(),
                        due,
                        event.owner.clone().unwrap_or_default(),
                    ));
                }
            }
        }
    }
    relances.sort_by(|left, right| right.2.cmp(&left.2));
    let sort = RwSignal::new(DecisionSort::Code);
    let labels: BTreeMap<Option<ObjectId>, String> = decisions
        .iter()
        .map(|decision| (decision.object_id, object_label(decision.object_id).0))
        .collect();
    let mut review_queue: Vec<(QualityDecision, String)> = decisions
        .iter()
        .filter(|decision| {
            decision.status == QualityStatus::Waived && decision.review_due_at.is_some()
        })
        .map(|decision| {
            let label = labels.get(&decision.object_id).cloned().unwrap_or_default();
            (decision.clone(), label)
        })
        .collect();
    review_queue.sort_by(|left, right| left.0.review_due_at.cmp(&right.0.review_due_at));
    let review_overdue = review_queue
        .iter()
        .filter(|(decision, _)| {
            decision
                .review_due_at
                .as_deref()
                .is_some_and(|due| due < today.as_str())
        })
        .count();
    let review_upcoming = review_queue.len().saturating_sub(review_overdue);
    let today_for_reviews = today.clone();
    let routes: BTreeMap<Option<ObjectId>, Option<String>> = decisions
        .iter()
        .map(|decision| (decision.object_id, object_label(decision.object_id).1))
        .collect();
    let decisions_for_sort = decisions.clone();
    let labels_for_sort = labels.clone();
    let sorted = Memo::new(move |_| {
        let mut rows = decisions_for_sort.clone();
        match sort.get() {
            DecisionSort::Code => rows.sort_by(|left, right| {
                left.code
                    .cmp(&right.code)
                    .then_with(|| left.object_id.cmp(&right.object_id))
            }),
            DecisionSort::Due => rows.sort_by(|left, right| {
                match (
                    left.review_due_at.as_deref(),
                    right.review_due_at.as_deref(),
                ) {
                    (Some(left), Some(right)) => left.cmp(right),
                    (Some(_), None) => std::cmp::Ordering::Less,
                    (None, Some(_)) => std::cmp::Ordering::Greater,
                    (None, None) => left.code.cmp(&right.code),
                }
            }),
            DecisionSort::Status => rows.sort_by(|left, right| {
                let rank = |status: QualityStatus| match status {
                    QualityStatus::Waived => 0,
                    QualityStatus::Acknowledged => 1,
                    QualityStatus::Open => 2,
                };
                rank(left.status)
                    .cmp(&rank(right.status))
                    .then_with(|| left.code.cmp(&right.code))
            }),
            DecisionSort::Object => rows.sort_by(|left, right| {
                labels_for_sort
                    .get(&left.object_id)
                    .cmp(&labels_for_sort.get(&right.object_id))
                    .then_with(|| left.code.cmp(&right.code))
            }),
        }
        rows
    });
    let today_for_filter = today.clone();
    let data_for_filter = data.clone();
    let visible = Memo::new(move |_| {
        let code = code_filter.get();
        let owner = owner_filter.get();
        let due_filter = due_filter.get();
        let review_from = review_from.get();
        let review_to = review_to.get();
        let created_from = created_from.get();
        let created_to = created_to.get();
        let updated_from = updated_from.get();
        let updated_to = updated_to.get();
        let update_filter = update_filter.get();
        let unit_filter = unit_filter.get();
        let team_filter = team_filter.get();
        sorted
            .get()
            .into_iter()
            .filter(|decision| {
                let code_ok = code.is_empty() || decision.code == code;
                let owner_ok = owner.is_empty()
                    || decision.owner.as_deref().unwrap_or("Sans propriétaire") == owner;
                let due = decision.review_due_at.as_deref();
                let due_ok = match due_filter {
                    DueFilter::All => true,
                    DueFilter::Overdue => {
                        decision.status == QualityStatus::Waived
                            && due.is_some_and(|due| due < today_for_filter.as_str())
                    }
                    DueFilter::Week => due.is_some_and(|due| due <= week_cutoff.as_str()),
                    DueFilter::Month => due.is_some_and(|due| due <= month_cutoff.as_str()),
                    DueFilter::None => due.is_none_or(str::is_empty),
                };
                let range_ok = if review_from.is_empty() && review_to.is_empty() {
                    true
                } else {
                    due.is_some_and(|due| {
                        (review_from.is_empty() || due >= review_from.as_str())
                            && (review_to.is_empty() || due <= review_to.as_str())
                    })
                };
                let created = decision
                    .history
                    .first()
                    .map(|event| event.at.as_str())
                    .unwrap_or(decision.updated_at.as_str())
                    .get(0..10)
                    .unwrap_or("");
                let created_ok = (created_from.is_empty() || created >= created_from.as_str())
                    && (created_to.is_empty() || created <= created_to.as_str());
                let updated = decision.updated_at.get(0..10).unwrap_or("");
                let update_range_ok = (updated_from.is_empty() || updated >= updated_from.as_str())
                    && (updated_to.is_empty() || updated <= updated_to.as_str());
                let update_ok = update_range_ok
                    && match update_filter {
                        UpdateFilter::All => true,
                        UpdateFilter::Week => updated >= week_ago.as_str(),
                        UpdateFilter::Month => updated >= month_ago.as_str(),
                        UpdateFilter::Older => updated.is_empty() || updated < month_ago.as_str(),
                    };
                let (unit, team) = decision
                    .object_id
                    .map(|id| decision_ownership(&data_for_filter, id))
                    .unwrap_or_else(|| ("Sans objet".into(), "—".into()));
                let unit_ok = unit_filter.is_empty() || unit == unit_filter;
                let team_ok = team_filter.is_empty() || team == team_filter;
                code_ok
                    && owner_ok
                    && due_ok
                    && range_ok
                    && created_ok
                    && update_ok
                    && unit_ok
                    && team_ok
            })
            .collect::<Vec<_>>()
    });
    let data_for_stats = data.clone();
    let today_for_stats = today.clone();
    let stats =
        Memo::new(move |_| decision_stats(&visible.get(), &data_for_stats, &today_for_stats));
    let labels_for_export = labels.clone();
    let today_for_csv = today.clone();
    let csv_download = move || {
        let rows: Vec<(QualityDecision, String)> = visible
            .get()
            .into_iter()
            .filter(|decision| {
                status_filter
                    .get()
                    .is_none_or(|status| decision.status == status)
            })
            .map(|decision| {
                let label = labels_for_export
                    .get(&decision.object_id)
                    .cloned()
                    .unwrap_or_default();
                (decision, label)
            })
            .collect();
        quality_csv(&rows, &today_for_csv)
    };
    let labels_for_export = labels.clone();
    let today_for_markdown = today.clone();
    let markdown_download = move || {
        let rows: Vec<(QualityDecision, String)> = visible
            .get()
            .into_iter()
            .filter(|decision| {
                status_filter
                    .get()
                    .is_none_or(|status| decision.status == status)
            })
            .map(|decision| {
                let label = labels_for_export
                    .get(&decision.object_id)
                    .cloned()
                    .unwrap_or_default();
                (decision, label)
            })
            .collect();
        quality_markdown(&rows, &today_for_markdown)
    };
    let labels_for_tsv = labels.clone();
    let today_for_tsv = today.clone();
    let tsv_download = move || {
        let rows: Vec<(QualityDecision, String)> = visible
            .get()
            .into_iter()
            .filter(|decision| {
                status_filter
                    .get()
                    .is_none_or(|status| decision.status == status)
            })
            .map(|decision| {
                let label = labels_for_tsv
                    .get(&decision.object_id)
                    .cloned()
                    .unwrap_or_default();
                (decision, label)
            })
            .collect();
        quality_tsv(&rows, &today_for_tsv)
    };
    let labels_for_table = labels.clone();
    let routes_for_table = routes.clone();
    let has_decisions = !decisions.is_empty();
    let decisions_csv_filename = format!("archifier-decisions-{today}.csv");
    let decisions_markdown_filename = format!("archifier-decisions-{today}.md");
    let decisions_tsv_filename = format!("archifier-decisions-{today}.tsv");
    let audit_filename = format!("archifier-audit-qualite-{today}.csv");
    let review_filename = format!("archifier-revue-qualite-{today}.csv");
    let has_reviews = !review_queue.is_empty();
    let review_export_rows = review_queue.clone();
    let review_today = today.clone();
    let _ = decisions;
    view! {
        <section class="table-wrap">
            <p class="muted small">
                "Journal des décisions de traitement. Une décision ne supprime jamais l’anomalie ; elle documente son statut, son propriétaire et son historique."
            </p>
            {move || {
                let stats = stats.get();
                view! {
                    <p class="muted small">
                        {format!(
                            "{} décision(s) · {} ouverte(s) · {} acquittée(s) · {} dérogée(s) · {} à revoir",
                            stats.total, stats.open, stats.acknowledged, stats.waived, stats.overdue
                        )}
                    </p>
                    <div class="quality-policy">
                        <label class="field inline">
                            <span>"Intervalle de revue par défaut (jours)"</span>
                            <select
                                aria-label="Intervalle de revue par défaut"
                                disabled=!can_admin
                                prop:value=waiver_days.to_string()
                                on:change=move |ev| {
                                    if let Ok(days) = input_value(&ev).parse::<u32>() {
                                        app.run(repo().set_quality_policy(days, reminder_days));
                                    }
                                }
                            >
                                {[30_u32, 60, 90, 180].into_iter().map(|days| view! {
                                    <option value=days.to_string()>{format!("{days} jours")}</option>
                                }).collect_view()}
                            </select>
                        </label>
                        <label class="field inline">
                            <span>"Rappel avant revue (jours)"</span>
                            <select
                                aria-label="Rappel avant revue"
                                disabled=!can_admin
                                prop:value=reminder_days.to_string()
                                on:change=move |ev| {
                                    if let Ok(days) = input_value(&ev).parse::<u32>() {
                                        app.run(repo().set_quality_policy(waiver_days, days));
                                    }
                                }
                            >
                                {[3_u32, 7, 14, 30].into_iter().map(|days| view! {
                                    <option value=days.to_string()>{format!("{days} jours")}</option>
                                }).collect_view()}
                            </select>
                        </label>
                        <span class="muted small">
                            {format!("Rôle courant : {} · ", role.label())}
                            {if can_admin {
                                "politique modifiable"
                            } else {
                                "politique réservée aux administrateurs"
                            }}
                        </span>
                    </div>
                    <details class="quality-owners">
                        <summary>"Charge par propriétaire"</summary>
                        <ul>
                            {stats.owners.into_iter().map(|(owner, (total, overdue))| view! {
                                <li>
                                    <span>{owner}</span>
                                    <span class="muted small">
                                        {format!("{total} décision(s) · {overdue} à revoir")}
                                    </span>
                                </li>
                            }).collect_view()}
                        </ul>
                    </details>
                    <details class="quality-owners quality-stats">
                        <summary>"Répartition par business unit et équipe"</summary>
                        <div class="quality-stats-grid">
                            <div>
                                <h3>"Business unit"</h3>
                                <ul>
                                    {stats.units.into_iter().map(|(unit, (total, overdue))| view! {
                                        <li>
                                            <span>{unit}</span>
                                            <span class="muted small">
                                                {format!("{total} décision(s) · {overdue} à revoir")}
                                            </span>
                                        </li>
                                    }).collect_view()}
                                </ul>
                            </div>
                            <div>
                                <h3>"Équipe"</h3>
                                <ul>
                                    {stats.teams.into_iter().map(|(team, (total, overdue))| view! {
                                        <li>
                                            <span>{team}</span>
                                            <span class="muted small">
                                                {format!("{total} décision(s) · {overdue} à revoir")}
                                            </span>
                                        </li>
                                    }).collect_view()}
                                </ul>
                            </div>
                        </div>
                    </details>
                }
            }}
            {(!upcoming.is_empty()).then(|| view! {
                <details class="quality-owners quality-upcoming" open=true>
                    <summary>
                        {format!(
                            "{} revue(s) à venir sous {} jours",
                            upcoming.len(),
                            reminder_days
                        )}
                    </summary>
                    <ul>
                        {upcoming.into_iter().map(|decision| view! {
                            <li>
                                <span>{format!(
                                    "{} · {}",
                                    decision.code,
                                    decision.owner.clone().unwrap_or_else(|| "sans propriétaire".into())
                                )}</span>
                                <span class="muted small">
                                    {format!(
                                        "revue {} · validée par {}",
                                        decision.review_due_at.clone().unwrap_or_default(),
                                        decision.decided_by.clone().unwrap_or_else(|| "—".into())
                                    )}
                                </span>
                            </li>
                        }).collect_view()}
                    </ul>
                </details>
            })}
            {(!review_queue.is_empty()).then(|| view! {
                <details class="quality-owners quality-review-queue">
                    <summary>
                        {format!(
                            "Revues programmées · {review_overdue} échue(s) · {review_upcoming} à venir"
                        )}
                    </summary>
                    <ul>
                        {review_queue.into_iter().map(|(decision, label)| {
                            let code = decision.code.clone();
                            let object_id = decision.object_id;
                            let due = decision.review_due_at.clone().unwrap_or_default();
                            let overdue = due.as_str() < today_for_reviews.as_str();
                            let owner = decision.owner.clone().unwrap_or_else(|| "sans propriétaire".into());
                            view! {
                                <li>
                                    <span>{format!("{code} · {label}")}</span>
                                    <span class="muted small">
                                        {format!("revue {due} · {owner}")}
                                    </span>
                                    <span class=if overdue { "badge expired" } else { "badge ghost" }>
                                        {if overdue { "échue" } else { "à venir" }}
                                    </span>
                                    <button
                                        class="btn small ghost"
                                        type="button"
                                        disabled=!can_waive
                                        on:click=move |_| {
                                            if app.run(repo().complete_quality_review(
                                                &code,
                                                object_id,
                                                String::new(),
                                            )).is_some() {
                                                app.notify("Revue clôturée ; prochaine revue planifiée.");
                                            }
                                        }
                                    >
                                        "Revue faite"
                                    </button>
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                </details>
            })}
            {(!relances.is_empty()).then(|| view! {
                <details class="quality-owners quality-relances">
                    <summary>"Historique des relances"</summary>
                    <ul>
                        {relances.into_iter().take(20).map(|(code, object, at, due, owner)| view! {
                            <li>
                                <span>{format!("{code} · {object}")}</span>
                                <span class="muted small">
                                    {format!("{at} · revue {due} · {owner}")}
                                </span>
                            </li>
                        }).collect_view()}
                    </ul>
                </details>
            })}
            <div class="actions">
                <button
                    class="btn small"
                    type="button"
                    disabled=move || stats.get().overdue == 0 || !can_waive
                    on:click=move |_| {
                        app.run(
                            repo().reschedule_overdue_waivers_by_policy(&reschedule_today),
                        );
                    }
                >
                    "Reporter les dérogations à revoir selon la politique"
                </button>
                <button
                    class="btn small"
                    type="button"
                    disabled=!has_decisions
                    on:click=move |_| {
                        prefs::record_quality_export(
                            "Décisions CSV",
                            &decisions_csv_filename,
                        );
                        app.touch_prefs();
                        download_text(&decisions_csv_filename, &csv_download());
                    }
                >
                    "Exporter CSV"
                </button>
                <button
                    class="btn small"
                    type="button"
                    disabled=!has_decisions
                    on:click=move |_| {
                        prefs::record_quality_export(
                            "Décisions Markdown",
                            &decisions_markdown_filename,
                        );
                        app.touch_prefs();
                        download_text(&decisions_markdown_filename, &markdown_download());
                    }
                >
                    "Exporter Markdown"
                </button>
                <button
                    class="btn small"
                    type="button"
                    disabled=!has_decisions
                    on:click=move |_| {
                        prefs::record_quality_export(
                            "Décisions TSV",
                            &decisions_tsv_filename,
                        );
                        app.touch_prefs();
                        download_text(&decisions_tsv_filename, &tsv_download());
                    }
                >
                    "Exporter tableur"
                </button>
                <button
                    class="btn small"
                    type="button"
                    disabled=!has_reviews
                    on:click=move |_| {
                        prefs::record_quality_export(
                            "Plan de revue qualité CSV",
                            &review_filename,
                        );
                        app.touch_prefs();
                        download_text(
                            &review_filename,
                            &quality_review_csv(&review_export_rows, &review_today),
                        );
                    }
                >
                    "Exporter le plan de revue"
                </button>
            </div>
            {if !has_decisions {
                view! { <p class="callout">"Aucune décision enregistrée dans ce périmètre."</p> }.into_any()
            } else {
                view! {
                    <div class="quality-filters">
                        <label class="field inline">
                            <span>"Code"</span>
                            <select
                                aria-label="Filtrer les décisions par code"
                                prop:value=move || code_filter.get()
                                on:change=move |ev| code_filter.set(input_value(&ev))
                            >
                                <option value="">"Tous les codes"</option>
                                {codes.iter().map(|code| view! {
                                    <option value=code.clone()>{code.clone()}</option>
                                }).collect_view()}
                            </select>
                        </label>
                        <label class="field inline">
                            <span>"Statut"</span>
                            <select
                                aria-label="Filtrer les décisions par statut"
                                prop:value=move || {
                                    status_filter
                                        .get()
                                        .map(|status| status.as_str())
                                        .unwrap_or("")
                                }
                                on:change=move |ev| {
                                    let value = input_value(&ev);
                                    status_filter.set(if value.is_empty() {
                                        None
                                    } else {
                                        QualityStatus::parse(&value)
                                    });
                                }
                            >
                                <option value="">"Tous les statuts"</option>
                                {QualityStatus::ALL.iter().map(|value| view! {
                                    <option value=value.as_str()>{value.label()}</option>
                                }).collect_view()}
                            </select>
                        </label>
                        <label class="field inline">
                            <span>"Propriétaire"</span>
                            <select
                                aria-label="Filtrer les décisions par propriétaire"
                                prop:value=move || owner_filter.get()
                                on:change=move |ev| owner_filter.set(input_value(&ev))
                            >
                                <option value="">"Tous les propriétaires"</option>
                                {owners.iter().map(|owner| view! {
                                    <option value=owner.clone()>{owner.clone()}</option>
                                }).collect_view()}
                            </select>
                        </label>
                        <label class="field inline">
                            <span>"Échéance"</span>
                            <select
                                aria-label="Filtrer les décisions par échéance"
                                prop:value=move || due_filter.get().as_str()
                                on:change=move |ev| {
                                    if let Some(next) = DueFilter::parse(&input_value(&ev)) {
                                        due_filter.set(next);
                                    }
                                }
                            >
                                {DueFilter::ALL.iter().map(|value| view! {
                                    <option value=value.as_str()>{value.label()}</option>
                                }).collect_view()}
                            </select>
                        </label>
                        <details class="quality-advanced-filters">
                            <summary>
                                {move || {
                                    let active = usize::from(!review_from.get().is_empty())
                                        + usize::from(!review_to.get().is_empty())
                                        + usize::from(!created_from.get().is_empty())
                                        + usize::from(!created_to.get().is_empty())
                                        + usize::from(!updated_from.get().is_empty())
                                        + usize::from(!updated_to.get().is_empty())
                                        + usize::from(update_filter.get() != UpdateFilter::All)
                                        + usize::from(!unit_filter.get().is_empty())
                                        + usize::from(!team_filter.get().is_empty());
                                    if active == 0 {
                                        "Filtres avancés".to_string()
                                    } else {
                                        format!("Filtres avancés ({active} actif(s))")
                                    }
                                }}
                            </summary>
                        <label class="field inline">
                            <span>"Revue à partir du"</span>
                            <input
                                type="date"
                                prop:value=move || review_from.get()
                                on:input=move |ev| review_from.set(input_value(&ev))
                            />
                        </label>
                        <label class="field inline">
                            <span>"Revue jusqu'au"</span>
                            <input
                                type="date"
                                prop:value=move || review_to.get()
                                on:input=move |ev| review_to.set(input_value(&ev))
                            />
                        </label>
                        <label class="field inline">
                            <span>"Créée à partir du"</span>
                            <input
                                type="date"
                                prop:value=move || created_from.get()
                                on:input=move |ev| created_from.set(input_value(&ev))
                            />
                        </label>
                        <label class="field inline">
                            <span>"Créée jusqu'au"</span>
                            <input
                                type="date"
                                prop:value=move || created_to.get()
                                on:input=move |ev| created_to.set(input_value(&ev))
                            />
                        </label>
                        <label class="field inline">
                            <span>"Mise à jour"</span>
                            <select
                                aria-label="Filtrer les décisions par mise à jour"
                                prop:value=move || update_filter.get().as_str()
                                on:change=move |ev| {
                                    if let Some(next) = UpdateFilter::parse(&input_value(&ev)) {
                                        update_filter.set(next);
                                    }
                                }
                            >
                                {UpdateFilter::ALL.iter().map(|value| view! {
                                    <option value=value.as_str()>{value.label()}</option>
                                }).collect_view()}
                            </select>
                        </label>
                        <label class="field inline">
                            <span>"Mise à jour à partir du"</span>
                            <input
                                type="date"
                                prop:value=move || updated_from.get()
                                on:input=move |ev| updated_from.set(input_value(&ev))
                            />
                        </label>
                        <label class="field inline">
                            <span>"Mise à jour jusqu'au"</span>
                            <input
                                type="date"
                                prop:value=move || updated_to.get()
                                on:input=move |ev| updated_to.set(input_value(&ev))
                            />
                        </label>
                        <label class="field inline">
                            <span>"Business unit"</span>
                            <select
                                aria-label="Filtrer les décisions par business unit"
                                prop:value=move || unit_filter.get()
                                on:change=move |ev| unit_filter.set(input_value(&ev))
                            >
                                <option value="">"Toutes"</option>
                                {units.iter().map(|unit| view! {
                                    <option value=unit.clone()>{unit.clone()}</option>
                                }).collect_view()}
                            </select>
                        </label>
                        <label class="field inline">
                            <span>"Équipe"</span>
                            <select
                                aria-label="Filtrer les décisions par équipe"
                                prop:value=move || team_filter.get()
                                on:change=move |ev| team_filter.set(input_value(&ev))
                            >
                                <option value="">"Toutes"</option>
                                {teams.iter().map(|team| view! {
                                    <option value=team.clone()>{team.clone()}</option>
                                }).collect_view()}
                            </select>
                        </label>
                        </details>
                        <label class="field inline">
                            <span>"Trier par"</span>
                            <select
                                aria-label="Trier les décisions"
                                prop:value=move || sort.get().as_str()
                                on:change=move |ev| {
                                    if let Some(next) = DecisionSort::parse(&input_value(&ev)) {
                                        sort.set(next);
                                    }
                                }
                            >
                                {DecisionSort::ALL.iter().map(|value| view! {
                                    <option value=value.as_str()>{value.label()}</option>
                                }).collect_view()}
                            </select>
                        </label>
                        <label class="field check">
                            <input
                                type="checkbox"
                                prop:checked=move || only_overdue.get()
                                on:change=move |ev| only_overdue.set(is_checked(&ev))
                            />
                            <span>"Seulement les dérogations à revoir"</span>
                        </label>
                        <button
                            class="btn small ghost"
                            type="button"
                            on:click=move |_| {
                                code_filter.set(String::new());
                                status_filter.set(None);
                                owner_filter.set(String::new());
                                due_filter.set(DueFilter::All);
                                review_from.set(String::new());
                                review_to.set(String::new());
                                created_from.set(String::new());
                                created_to.set(String::new());
                                updated_from.set(String::new());
                                updated_to.set(String::new());
                                update_filter.set(UpdateFilter::All);
                                unit_filter.set(String::new());
                                team_filter.set(String::new());
                                only_overdue.set(false);
                            }
                        >
                            "Réinitialiser les filtres"
                        </button>
                    </div>
                    <div class="actions quality-bulk-actions">
                        <button
                            class="btn small"
                            type="button"
                            disabled=move || selected.get().is_empty() || !can_acknowledge
                            on:click=move |_| bulk_action.run(QualityStatus::Acknowledged)
                        >
                            "Acquitter la sélection"
                        </button>
                        <button
                            class="btn small"
                            type="button"
                            disabled=move || selected.get().is_empty() || !can_waive
                            on:click=move |_| bulk_action.run(QualityStatus::Waived)
                        >
                            "Déroger la sélection"
                        </button>
                        <button
                            class="btn small ghost"
                            type="button"
                            disabled=move || selected.get().is_empty() || !can_acknowledge
                            on:click=move |_| bulk_action.run(QualityStatus::Open)
                        >
                            "Rouvrir la sélection"
                        </button>
                        <span class="muted small">
                            {move || {
                                let count = selected.get().len();
                                if count == 0 {
                                    "Aucune ligne sélectionnée.".to_string()
                                } else {
                                    format!("{count} ligne(s) sélectionnée(s).")
                                }
                            }}
                        </span>
                    </div>
                    {move || {
                        view! {
                            <p class="muted small">
                                {format!("{} décision(s) affichée(s)", visible.get().len())}
                            </p>
                        }
                    }}
                    <table
                        class="table decisions-table"
                        class:only-overdue=move || only_overdue.get()
                        class:filter-open=move || {
                            status_filter.get() == Some(QualityStatus::Open)
                        }
                        class:filter-acknowledged=move || {
                            status_filter.get() == Some(QualityStatus::Acknowledged)
                        }
                        class:filter-waived=move || {
                            status_filter.get() == Some(QualityStatus::Waived)
                        }
                    >
                        <thead>
                            <tr>
                                <th class="selection-col">
                                    <input
                                        type="checkbox"
                                        aria-label="Sélectionner toutes les lignes affichées"
                                        prop:checked=move || {
                                            let rows = visible.get();
                                            !rows.is_empty()
                                                && rows.iter().all(|decision| {
                                                    selected.get().contains(&(
                                                        decision.code.clone(),
                                                        decision.object_id,
                                                    ))
                                                })
                                        }
                                        on:change=move |ev| {
                                            let checked = is_checked(&ev);
                                            selected.update(|selection| {
                                                for decision in visible.get() {
                                                    let key =
                                                        (decision.code.clone(), decision.object_id);
                                                    if checked {
                                                        selection.insert(key);
                                                    } else {
                                                        selection.remove(&key);
                                                    }
                                                }
                                            });
                                        }
                                    />
                                </th>
                                <th>"Anomalie"</th>
                                <th>"Objet"</th>
                                <th>"Dernière mise à jour / échéance"</th>
                                <th>"Décision"</th>
                            </tr>
                        </thead>
                        <tbody>
                            {move || {
                                let today = today.clone();
                                visible
                                    .get()
                                    .into_iter()
                                    .map(|decision| {
                                        let label = labels_for_table
                                            .get(&decision.object_id)
                                            .cloned()
                                            .unwrap_or_default();
                                        let href = routes_for_table
                                            .get(&decision.object_id)
                                            .cloned()
                                            .flatten();
                                        let target = match href {
                                            Some(href) => {
                                                view! { <a href=href>{label}</a> }.into_any()
                                            }
                                            None => {
                                                view! { <span class="muted">{label}</span> }.into_any()
                                            }
                                        };
                                        let code = decision.code.clone();
                                        let object_id = decision.object_id;
                                        let key = (code.clone(), object_id);
                                        let key_for_check = key.clone();
                                        let updated_at = decision.updated_at.clone();
                                        let due =
                                            decision.review_due_at.clone().unwrap_or_default();
                                        let overdue = !due.is_empty() && due < today;
                                        let status_key =
                                            decision.status.as_str().to_ascii_lowercase();
                                        let class = format!(
                                            "quality-{status_key}{}",
                                            if overdue { " quality-overdue" } else { "" }
                                        );
                                        let due_view = (!due.is_empty()).then(|| {
                                            view! {
                                                <div class=if overdue {
                                                    "badge expired"
                                                } else {
                                                    "muted small"
                                                }>{format!("revue {due}")}</div>
                                            }
                                        });
                                        view! {
                                            <tr class=class>
                                                <td class="selection-col">
                                                    <input
                                                        type="checkbox"
                                                        aria-label=format!("Sélectionner {code}")
                                                        prop:checked=move || selected.get().contains(&key_for_check)
                                                        on:change=move |ev| {
                                                            let checked = is_checked(&ev);
                                                            let key = key.clone();
                                                            selected.update(|selection| {
                                                                if checked {
                                                                    selection.insert(key.clone());
                                                                } else {
                                                                    selection.remove(&key);
                                                                }
                                                            });
                                                        }
                                                    />
                                                </td>
                                                <td><code>{code.clone()}</code></td>
                                                <td>{target}</td>
                                                <td class="muted small">
                                                    <div>{updated_at}</div>
                                                    {due_view}
                                                </td>
                                                <td>
                                                    <QualityDecisionEditor
                                                        app=app
                                                        code=code
                                                        object_id=object_id
                                                        decision=Some(decision)
                                                    />
                                                </td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()
                            }}
                        </tbody>
                    </table>
                    {(!audit_events.is_empty()).then(|| view! {
                        <details class="quality-owners quality-audit">
                            <summary>
                                "Journal d'audit qualité du dépôt ("
                                {move || visible_audit.get().len().to_string()}
                                " événement(s))"
                            </summary>
                            <div class="quality-filters quality-audit-filters">
                                <label class="field inline">
                                    <span>"Opération"</span>
                                    <select
                                        aria-label="Filtrer l'audit par opération"
                                        prop:value=move || audit_operation.get()
                                        on:change=move |ev| audit_operation.set(input_value(&ev))
                                    >
                                        <option value="">"Toutes les opérations"</option>
                                        {audit_operations.iter().map(|operation| view! {
                                            <option value=operation.clone()>{operation.clone()}</option>
                                        }).collect_view()}
                                    </select>
                                </label>
                                <label class="field inline">
                                    <span>"Acteur"</span>
                                    <select
                                        aria-label="Filtrer l'audit par acteur"
                                        prop:value=move || audit_actor.get()
                                        on:change=move |ev| audit_actor.set(input_value(&ev))
                                    >
                                        <option value="">"Tous les acteurs"</option>
                                        {audit_actors.iter().map(|actor| view! {
                                            <option value=actor.clone()>{actor.clone()}</option>
                                        }).collect_view()}
                                    </select>
                                </label>
                                <label class="field inline">
                                    <span>"Du"</span>
                                    <input
                                        type="date"
                                        prop:value=move || audit_from.get()
                                        on:input=move |ev| audit_from.set(input_value(&ev))
                                    />
                                </label>
                                <label class="field inline">
                                    <span>"Au"</span>
                                    <input
                                        type="date"
                                        prop:value=move || audit_to.get()
                                        on:input=move |ev| audit_to.set(input_value(&ev))
                                    />
                                </label>
                                <button
                                    class="btn small ghost"
                                    type="button"
                                    on:click=move |_| {
                                        audit_operation.set(String::new());
                                        audit_actor.set(String::new());
                                        audit_from.set(String::new());
                                        audit_to.set(String::new());
                                    }
                                >
                                    "Réinitialiser l'audit"
                                </button>
                                <button
                                    class="btn small"
                                    type="button"
                                    on:click=move |_| {
                                        let filename = audit_filename.clone();
                                        prefs::record_quality_export("Audit qualité CSV", &filename);
                                        app.touch_prefs();
                                        download_text(
                                            &filename,
                                            &quality_audit_csv(&visible_audit.get()),
                                        );
                                    }
                                >
                                    "Exporter l'audit CSV"
                                </button>
                                <span class="muted small">
                                    {move || format!("{} événement(s) affiché(s)", visible_audit.get().len())}
                                </span>
                            </div>
                            <ul>
                                {move || visible_audit.get().into_iter().take(100).map(|event| {
                                    let code = event
                                        .metadata
                                        .get("code")
                                        .and_then(|value| value.as_str())
                                        .unwrap_or("")
                                        .to_string();
                                    view! {
                                        <li>
                                            <span>{format!("{} · {}", fmt_date(event.created_at), event.actor_id)}</span>
                                            <span class="muted small">
                                                {format!("{} · {}", event.operation, code)}
                                            </span>
                                        </li>
                                    }
                                }).collect_view()}
                            </ul>
                        </details>
                    })}
                }.into_any()
            }}
        </section>
    }
}
