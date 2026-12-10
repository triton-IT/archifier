//! Onglet Anomalies : worklist filtrée et exports associés.

use super::editor::QualityDecisionEditor;
use super::exports::{
    anomalies_csv, anomalies_markdown, anomalies_tsv, quality_report, quality_report_csv,
    quality_report_tsv, AnomalyExportRow,
};
use super::ownership::decision_team_id;
use super::scope::ContextSets;
use crate::design_system::{options_from_pairs, SearchSelect, SelectOption};
use crate::i18n::t;
use crate::prefs;
use crate::router::{ControlQuery, ControlTab, Route};
use crate::state::{download_text, is_checked, parse_object_id, repo, today_iso, App};
use archifier_core::{ObjectId, QualityDecision, QualityStatus};
use leptos::prelude::*;
use std::collections::{BTreeMap, BTreeSet};

#[component]
pub(crate) fn Anomalies(
    object: Option<ObjectId>,
    scope: Option<ContextSets>,
    app: App,
    overdue: bool,
    query: ControlQuery,
) -> impl IntoView {
    let inventory = repo().map_inventory();
    let data = repo().map_data();
    let team = query.team;
    let team_options = {
        let mut teams: Vec<(String, String)> = data
            .teams
            .iter()
            .map(|team| (team.id.to_string(), team.name.clone()))
            .collect();
        teams.sort_by(|left, right| left.1.cmp(&right.1));
        teams
    };
    let selected_team =
        Signal::derive(move || team.map(|team_id| team_id.to_string()).unwrap_or_default());
    let query_for_team = query.clone();
    let mut related = BTreeSet::new();
    if let Some(object) = object {
        related.insert(object);
        // Un produit est concerné par les signaux de ses applications : le
        // lien profond depuis la fiche doit conserver ce périmètre.
        if let Some(product) = data.product(object) {
            related.extend(product.application_ids.iter().copied());
        }
    }
    let matches = |id: Option<ObjectId>| {
        let object_ok = object.is_none() || id.is_some_and(|id| related.contains(&id));
        let scope_ok = scope
            .as_ref()
            .is_none_or(|scope| id.is_some_and(|id| scope.contains(id)));
        let team_ok = team
            .is_none_or(|team_id| id.and_then(|id| decision_team_id(&data, id)) == Some(team_id));
        object_ok && scope_ok && team_ok
    };
    let map_anomalies: Vec<_> = repo()
        .map_anomalies()
        .into_iter()
        .filter(|issue| matches(issue.object_id))
        .collect();
    let mut anomalies = Vec::new();
    for domain in repo().domains() {
        if let Ok(overview) = repo().domain_overview(domain.id) {
            let domain_in_scope = object == Some(domain.id)
                || (object.is_none()
                    && scope
                        .as_ref()
                        .is_none_or(|scope| scope.business_units.contains(&domain.id)));
            for anomaly in overview.anomalies {
                if domain_in_scope || matches(Some(anomaly.object_id)) {
                    anomalies.push(anomaly);
                }
            }
        }
    }
    let broken: Vec<_> = repo()
        .broken_links()
        .into_iter()
        .filter(|link| matches(Some(link.link.source_object_id)))
        .collect();
    let total = map_anomalies.len() + anomalies.len() + broken.len();
    let decisions: BTreeMap<(String, Option<ObjectId>), QualityDecision> = repo()
        .quality_decisions()
        .into_iter()
        .map(|decision| ((decision.code.clone(), decision.object_id), decision))
        .collect();
    let status_of = |code: &str, object_id: Option<ObjectId>| {
        decisions
            .get(&(code.to_string(), object_id))
            .map(|decision| decision.status)
            .unwrap_or_default()
    };
    let mut open = 0;
    let mut acknowledged = 0;
    let mut waived = 0;
    for issue in &map_anomalies {
        match status_of(&issue.code, issue.object_id) {
            QualityStatus::Open => open += 1,
            QualityStatus::Acknowledged => acknowledged += 1,
            QualityStatus::Waived => waived += 1,
        }
    }
    for anomaly in &anomalies {
        match status_of(anomaly.code.as_str(), Some(anomaly.object_id)) {
            QualityStatus::Open => open += 1,
            QualityStatus::Acknowledged => acknowledged += 1,
            QualityStatus::Waived => waived += 1,
        }
    }
    for link in &broken {
        match status_of(&link.code, Some(link.link.source_object_id)) {
            QualityStatus::Open => open += 1,
            QualityStatus::Acknowledged => acknowledged += 1,
            QualityStatus::Waived => waived += 1,
        }
    }
    let today = today_iso();
    let object_label = |id: Option<ObjectId>| -> String {
        let Some(id) = id else {
            return "—".into();
        };
        if let Some(hit) = inventory.iter().find(|hit| hit.object_id == id) {
            return hit.label.clone();
        }
        if let Some(unit) = data.business_unit(id) {
            return unit.name.clone();
        }
        id.to_string()
    };
    let decision_fields = |decision: Option<&QualityDecision>| {
        (
            decision.map(|d| d.status).unwrap_or_default(),
            decision.and_then(|d| d.owner.clone()).unwrap_or_default(),
            decision.map(|d| d.note.clone()).unwrap_or_default(),
            decision
                .and_then(|d| d.review_due_at.clone())
                .unwrap_or_default(),
            decision.map(|d| d.history.len()).unwrap_or(0),
        )
    };
    let mut export_rows = Vec::new();
    for issue in &map_anomalies {
        let decision = decisions.get(&(issue.code.clone(), issue.object_id));
        let (status, owner, note, due, history) = decision_fields(decision);
        export_rows.push(AnomalyExportRow {
            code: issue.code.clone(),
            message: issue.message.clone(),
            blocking: issue.blocking,
            completeness: issue.is_completeness(),
            object: object_label(issue.object_id),
            status,
            owner,
            note,
            due,
            history,
        });
    }
    for anomaly in &anomalies {
        let code = anomaly.code.as_str().to_string();
        let object_id = Some(anomaly.object_id);
        let decision = decisions.get(&(code.clone(), object_id));
        let (status, owner, note, due, history) = decision_fields(decision);
        export_rows.push(AnomalyExportRow {
            code,
            message: anomaly.message.clone(),
            blocking: false,
            completeness: false,
            object: object_label(object_id),
            status,
            owner,
            note,
            due,
            history,
        });
    }
    for link in &broken {
        let code = link.code.clone();
        let object_id = Some(link.link.source_object_id);
        let decision = decisions.get(&(code.clone(), object_id));
        let (status, owner, note, due, history) = decision_fields(decision);
        export_rows.push(AnomalyExportRow {
            code,
            message: link.context.clone(),
            blocking: false,
            completeness: false,
            object: object_label(object_id),
            status,
            owner,
            note,
            due,
            history,
        });
    }
    let anomalies_csv_text = anomalies_csv(&export_rows, &today);
    let anomalies_markdown_text = anomalies_markdown(&export_rows, &today);
    let anomalies_csv_download = anomalies_csv_text.clone();
    let anomalies_markdown_download = anomalies_markdown_text.clone();
    let anomalies_tsv_text = anomalies_tsv(&export_rows, &today);
    let anomalies_tsv_download = anomalies_tsv_text.clone();
    let anomalies_csv_filename = format!("archifier-anomalies-{today}.csv");
    let anomalies_markdown_filename = format!("archifier-anomalies-{today}.md");
    let anomalies_tsv_filename = format!("archifier-anomalies-{today}.tsv");
    let report_decisions: Vec<(QualityDecision, String)> = decisions
        .values()
        .cloned()
        .map(|decision| {
            let label = object_label(decision.object_id);
            (decision, label)
        })
        .collect();
    let scope_label = match object {
        Some(id) => format!("Objet : {}", object_label(Some(id))),
        None if scope.is_some() => "Périmètre : contexte du Contrôle".into(),
        None => "Périmètre : entreprise".into(),
    };
    let quality_report_text =
        quality_report(&export_rows, &report_decisions, &today, &scope_label, &data);
    let quality_report_filename = format!("archifier-rapport-qualite-{today}.md");
    let quality_report_download = quality_report_text.clone();
    let quality_report_csv_text = quality_report_csv(&export_rows, &report_decisions, &today);
    let quality_report_csv_filename = format!("archifier-rapport-qualite-{today}.csv");
    let quality_report_csv_download = quality_report_csv_text.clone();
    let quality_report_tsv_text = quality_report_tsv(&export_rows, &report_decisions, &today);
    let quality_report_tsv_filename = format!("archifier-rapport-qualite-{today}.tsv");
    let quality_report_tsv_download = quality_report_tsv_text.clone();
    let hide_acknowledged = RwSignal::new(false);
    let hide_waived = RwSignal::new(false);
    let only_overdue = RwSignal::new(overdue);
    view! {
        <section
            class="anomaly-worklist"
            class:hide-acknowledged=move || hide_acknowledged.get()
            class:hide-waived=move || hide_waived.get()
            class:only-overdue=move || only_overdue.get()
        >
            {if total == 0 {
                view! { <p class="callout ok">{t("control.no_anomaly")}</p> }.into_any()
            } else {
                view! {
                    <div class="actions">
                        <button
                            class="btn small"
                            type="button"
                            on:click=move |_| {
                                prefs::record_quality_export(
                                    "Anomalies CSV",
                                    &anomalies_csv_filename,
                                );
                                app.touch_prefs();
                                download_text(&anomalies_csv_filename, &anomalies_csv_download);
                            }
                        >
                            "Exporter CSV"
                        </button>
                        <button
                            class="btn small"
                            type="button"
                            on:click=move |_| {
                                prefs::record_quality_export(
                                    "Anomalies Markdown",
                                    &anomalies_markdown_filename,
                                );
                                app.touch_prefs();
                                download_text(
                                    &anomalies_markdown_filename,
                                    &anomalies_markdown_download,
                                );
                            }
                        >
                            "Exporter Markdown"
                        </button>
                        <button
                            class="btn small"
                            type="button"
                            on:click=move |_| {
                                prefs::record_quality_export(
                                    "Anomalies TSV",
                                    &anomalies_tsv_filename,
                                );
                                app.touch_prefs();
                                download_text(&anomalies_tsv_filename, &anomalies_tsv_download);
                            }
                        >
                            "Exporter tableur"
                        </button>
                        <button
                            class="btn small"
                            type="button"
                            on:click=move |_| {
                                prefs::record_quality_export(
                                    "Rapport qualité Markdown",
                                    &quality_report_filename,
                                );
                                app.touch_prefs();
                                download_text(&quality_report_filename, &quality_report_download);
                            }
                        >
                            "Rapport qualité consolidé"
                        </button>
                        <button
                            class="btn small"
                            type="button"
                            on:click=move |_| {
                                prefs::record_quality_export(
                                    "Rapport qualité CSV",
                                    &quality_report_csv_filename,
                                );
                                app.touch_prefs();
                                download_text(
                                    &quality_report_csv_filename,
                                    &quality_report_csv_download,
                                );
                            }
                        >
                            "Rapport qualité CSV"
                        </button>
                        <button
                            class="btn small"
                            type="button"
                            on:click=move |_| {
                                prefs::record_quality_export(
                                    "Rapport qualité TSV",
                                    &quality_report_tsv_filename,
                                );
                                app.touch_prefs();
                                download_text(
                                    &quality_report_tsv_filename,
                                    &quality_report_tsv_download,
                                );
                            }
                        >
                            "Rapport qualité TSV"
                        </button>
                    </div>
                    <div class="quality-filters">
                        <p class="muted small">
                            {format!(
                                "{open} ouverte(s) · {acknowledged} acquittée(s) · {waived} dérogée(s)"
                            )}
                        </p>
                        <label class="field inline">
                            <span>"Équipe propriétaire"</span>
                            <SearchSelect
                                aria_label="Filtrer les anomalies par équipe"
                                options={
                                    let mut options = vec![SelectOption::new("", "Toutes")];
                                    options.extend(options_from_pairs(team_options.clone()));
                                    options
                                }
                                selected=selected_team
                                on_change=Callback::new(move |value: String| {
                                    let next = parse_object_id(&value);
                                    let mut next_query = query_for_team.clone();
                                    next_query.team = next;
                                    if let Some(window) = web_sys::window() {
                                        let route = Route::Control {
                                            tab: ControlTab::Anomalies,
                                            query: next_query,
                                        }
                                        .to_hash();
                                        let _ = window.location().set_hash(&route);
                                    }
                                })
                            />
                        </label>
                        <label class="field check">
                            <input
                                type="checkbox"
                                prop:checked=move || hide_acknowledged.get()
                                on:change=move |ev| hide_acknowledged.set(is_checked(&ev))
                            />
                            <span>"Masquer les acquittées"</span>
                        </label>
                        <label class="field check">
                            <input
                                type="checkbox"
                                prop:checked=move || hide_waived.get()
                                on:change=move |ev| hide_waived.set(is_checked(&ev))
                            />
                            <span>"Masquer les dérogées"</span>
                        </label>
                        <label class="field check">
                            <input
                                type="checkbox"
                                prop:checked=move || only_overdue.get()
                                on:change=move |ev| only_overdue.set(is_checked(&ev))
                            />
                            <span>"Seulement les dérogations à revoir"</span>
                        </label>
                    </div>
                    {(!map_anomalies.is_empty()).then(|| view! {
                        <h2 class="small caps">"Carte de l'entreprise"</h2>
                    })}
                    <ul class="anomaly-list">
                        {map_anomalies.into_iter().map(|issue| {
                            let href = if issue.code.starts_with("MAP-") {
                                None
                            } else {
                                issue
                                    .object_id
                                    .and_then(|id| inventory.iter().find(|hit| hit.object_id == id))
                                    .map(|hit| hit.route.clone())
                            };
                            let code = issue.code.clone();
                            let object_id = issue.object_id;
                            let decision = decisions.get(&(code.clone(), object_id)).cloned();
                            let quality_status = decision
                                .as_ref()
                                .map(|d| d.status)
                                .unwrap_or_default();
                            let overdue = decision.as_ref().is_some_and(|d| {
                                d.status == QualityStatus::Waived
                                    && d.review_due_at
                                        .as_deref()
                                        .is_some_and(|due| due < today.as_str())
                            });
                            let class = format!(
                                "anomaly quality-{} {}{}",
                                quality_status.as_str().to_ascii_lowercase(),
                                if issue.blocking { "blocking " } else { "" },
                                if overdue { "quality-overdue" } else { "" }
                            );
                            view! {
                                <li class=class>
                                    <span class=if issue.is_completeness() { "badge" } else { "badge warn" }>{issue.code.clone()}</span>
                                    <span>{issue.message.clone()}</span>
                                    {href.map(|href| view! {
                                        <a class="small" href=href>"Voir l'objet"</a>
                                    })}
                                    <QualityDecisionEditor
                                        app=app
                                        code=code
                                        object_id=object_id
                                        decision=decision
                                    />
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                    {(!anomalies.is_empty() || !broken.is_empty()).then(|| view! {
                        <h2 class="small caps">"Référentiel historique MVP3"</h2>
                    })}
                    <ul class="anomaly-list">
                        {anomalies.into_iter().map(|anomaly| {
                            let code = anomaly.code.as_str().to_string();
                            let object_id = Some(anomaly.object_id);
                            let decision = decisions.get(&(code.clone(), object_id)).cloned();
                            let quality_status = decision
                                .as_ref()
                                .map(|d| d.status)
                                .unwrap_or_default();
                            let overdue = decision.as_ref().is_some_and(|d| {
                                d.status == QualityStatus::Waived
                                    && d.review_due_at
                                        .as_deref()
                                        .is_some_and(|due| due < today.as_str())
                            });
                            let class = format!(
                                "anomaly quality-{}{}",
                                quality_status.as_str().to_ascii_lowercase(),
                                if overdue { " quality-overdue" } else { "" }
                            );
                            view! {
                                <li class=class>
                                    <span class="badge warn">{anomaly.code.as_str()}</span>
                                    <span>{anomaly.message.clone()}</span>
                                    <a class="small" href=anomaly.href.clone()>{t("control.anomaly.target")}</a>
                                    <QualityDecisionEditor
                                        app=app
                                        code=code
                                        object_id=object_id
                                        decision=decision
                                    />
                                </li>
                            }
                        }).collect_view()}
                        {broken.into_iter().map(|link| {
                            let code = link.code.clone();
                            let object_id = Some(link.link.source_object_id);
                            let decision = decisions.get(&(code.clone(), object_id)).cloned();
                            let quality_status = decision
                                .as_ref()
                                .map(|d| d.status)
                                .unwrap_or_default();
                            let overdue = decision.as_ref().is_some_and(|d| {
                                d.status == QualityStatus::Waived
                                    && d.review_due_at
                                        .as_deref()
                                        .is_some_and(|due| due < today.as_str())
                            });
                            let class = format!(
                                "anomaly quality-{}{}",
                                quality_status.as_str().to_ascii_lowercase(),
                                if overdue { " quality-overdue" } else { "" }
                            );
                            view! {
                                <li class=class>
                                    <span class="badge warn">{link.code.clone()}</span>
                                    <span>{link.context.clone()}</span>
                                    <a class="small" href=link.source.href.clone()>{t("control.anomaly.target")}</a>
                                    <QualityDecisionEditor
                                        app=app
                                        code=code
                                        object_id=object_id
                                        decision=decision
                                    />
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                }.into_any()
            }}
        </section>
    }
}
