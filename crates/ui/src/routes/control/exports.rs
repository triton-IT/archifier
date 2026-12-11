//! Onglet Exports, historique des exports et sérialisations qualité.

use super::ownership::decision_ownership;
use crate::i18n::t;
use crate::prefs;
use crate::state::{download_text, read_text_file, repo, selected_file, today_iso, App};
use archifier_core::map::MapDataset;
use archifier_core::{QualityDecision, QualityStatus};
use leptos::prelude::*;
use std::collections::BTreeMap;

pub(crate) struct AnomalyExportRow {
    pub(crate) code: String,
    pub(crate) message: String,
    pub(crate) blocking: bool,
    pub(crate) completeness: bool,
    pub(crate) object: String,
    pub(crate) status: QualityStatus,
    pub(crate) owner: String,
    pub(crate) note: String,
    pub(crate) due: String,
    pub(crate) history: usize,
}

#[component]
pub(crate) fn Exports(app: App) -> impl IntoView {
    let message = RwSignal::new(String::new());
    let import = move |ev: web_sys::Event| {
        let Some(file) = selected_file(&ev) else {
            return;
        };
        let setter = message;
        read_text_file(&file, move |text| match repo().load_json(&text) {
            Ok(()) => setter.set(t("control.exports.snapshot")),
            Err(error) => setter.set(format!("{} — {}", error.message, error.code)),
        });
    };
    let can_admin = repo().current_quality_role().can_admin();
    view! {
        <section class="card">
            <h2>{t("control.exports")}</h2>
            <div class="actions">
                <button class="btn" on:click=move |_| {
                    download_text("archifier-snapshot.json", &repo().export_json());
                }>{t("control.exports.snapshot")}</button>
                <label class="btn ghost">
                    {t("control.exports.import")}
                    <input type="file" accept=".json" style="display:none" on:change=import />
                </label>
            </div>
            <p class="muted small">{move || message.get()}</p>
        </section>
        <section class="card">
            <h2>"Historique des exports qualité"</h2>
            {move || {
                let _ = app.prefs_version.get();
                let exports = prefs::quality_exports();
                if exports.is_empty() {
                    view! { <p class="muted small">"Aucun export qualité enregistré."</p> }.into_any()
                } else {
                    view! {
                        <div class="actions">
                            <button
                                class="btn small"
                                type="button"
                                on:click={
                                    let exports = exports.clone();
                                    let filename = format!("archifier-exports-{}.csv", today_iso());
                                    move |_| {
                                        download_text(&filename, &quality_exports_csv(&exports));
                                    }
                                }
                            >
                                "Exporter l'historique"
                            </button>
                            <button
                                class="btn small ghost"
                                type="button"
                                disabled=!can_admin
                                title=if can_admin {
                                    "Purger l'historique partagé"
                                } else {
                                    "Purge réservée aux administrateurs"
                                }
                                on:click=move |_| {
                                    if app.run(prefs::clear_quality_exports()).is_some() {
                                        app.touch_prefs();
                                    }
                                }
                            >
                                "Effacer l'historique"
                            </button>
                        </div>
                        <ul class="link-list">
                            {exports.into_iter().map(|export| view! {
                                <li>
                                    <span>{export.kind}</span>
                                    <span class="muted small mono">{export.file}</span>
                                    <span class="muted small">
                                        {format!(
                                            "{} · {}",
                                            export.at,
                                            export.actor.clone().unwrap_or_else(|| "—".into())
                                        )}
                                    </span>
                                </li>
                            }).collect_view()}
                        </ul>
                    }.into_any()
                }
            }}
        </section>
    }
}

pub(crate) fn csv_field(value: &str) -> String {
    if value
        .chars()
        .any(|character| matches!(character, ';' | '"' | '\n' | '\r'))
    {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

pub(crate) fn anomalies_csv(rows: &[AnomalyExportRow], today: &str) -> String {
    let mut out = String::from(
        "code;message;bloquant;completude;objet;statut;proprietaire;note;echeance;derogation_a_revoir;historique\n",
    );
    for row in rows {
        let overdue =
            !row.due.is_empty() && row.due.as_str() < today && row.status == QualityStatus::Waived;
        out.push_str(&format!(
            "{};{};{};{};{};{};{};{};{};{};{}\n",
            csv_field(&row.code),
            csv_field(&row.message),
            if row.blocking { "oui" } else { "non" },
            if row.completeness { "oui" } else { "non" },
            csv_field(&row.object),
            csv_field(row.status.label()),
            csv_field(&row.owner),
            csv_field(&row.note),
            csv_field(&row.due),
            if overdue { "oui" } else { "non" },
            row.history
        ));
    }
    out
}

pub(crate) fn anomalies_tsv(rows: &[AnomalyExportRow], today: &str) -> String {
    let clean = |value: &str| {
        value
            .chars()
            .map(|character| {
                if matches!(character, '\t' | '\n' | '\r') {
                    ' '
                } else {
                    character
                }
            })
            .collect::<String>()
    };
    let mut out = String::from(
        "code\tmessage\tbloquant\tcompletude\tobjet\tstatut\tproprietaire\tnote\techeance\tderogation_a_revoir\thistorique\n",
    );
    for row in rows {
        let overdue =
            !row.due.is_empty() && row.due.as_str() < today && row.status == QualityStatus::Waived;
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            clean(&row.code),
            clean(&row.message),
            if row.blocking { "oui" } else { "non" },
            if row.completeness { "oui" } else { "non" },
            clean(&row.object),
            clean(row.status.label()),
            clean(&row.owner),
            clean(&row.note),
            clean(&row.due),
            if overdue { "oui" } else { "non" },
            row.history
        ));
    }
    out
}

pub(crate) fn anomalies_markdown(rows: &[AnomalyExportRow], today: &str) -> String {
    let mut out = String::from("# Anomalies de contrôle\n\n");
    if rows.is_empty() {
        out.push_str("Aucune anomalie dans ce périmètre.\n");
        return out;
    }
    out.push_str(
        "| Code | Message | Bloquant | Objet | Statut | Propriétaire | Note | Échéance | Historique |\n",
    );
    out.push_str("|---|---|---|---|---|---|---|---|---:|\n");
    for row in rows {
        let outdated =
            !row.due.is_empty() && row.due.as_str() < today && row.status == QualityStatus::Waived;
        let due = if outdated {
            format!("{} · à revoir", row.due)
        } else {
            row.due.clone()
        };
        let cell = |value: &str| value.replace('|', "\\|").replace('\n', " ");
        out.push_str(&format!(
            "| `{}` | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            cell(&row.code),
            cell(&row.message),
            if row.blocking { "oui" } else { "non" },
            cell(&row.object),
            cell(row.status.label()),
            cell(&row.owner),
            cell(&row.note),
            cell(&due),
            row.history
        ));
    }
    out
}

pub(crate) fn quality_report(
    anomalies: &[AnomalyExportRow],
    decisions: &[(QualityDecision, String)],
    today: &str,
    scope: &str,
    data: &MapDataset,
) -> String {
    let mut out = format!("# Rapport qualité — {today}\n\n{scope}\n\n");
    out.push_str(&format!(
        "Politique : revue par défaut à {} jours, rappel {} jours, {} surcharge(s) locale(s).\n\n",
        repo().quality_policy().waiver_review_days,
        repo().quality_policy().reminder_days,
        repo().quality_scope_policies().len()
    ));
    let mut units: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut teams: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for (decision, _) in decisions {
        let Some(object_id) = decision.object_id else {
            continue;
        };
        let overdue = decision.status == QualityStatus::Waived
            && decision
                .review_due_at
                .as_deref()
                .is_some_and(|due| due < today);
        let (unit, team) = decision_ownership(data, object_id);
        let unit_entry = units.entry(unit).or_default();
        unit_entry.0 += 1;
        if overdue {
            unit_entry.1 += 1;
        }
        if team != "—" {
            let team_entry = teams.entry(team).or_default();
            team_entry.0 += 1;
            if overdue {
                team_entry.1 += 1;
            }
        }
    }
    if !units.is_empty() {
        out.push_str("## Synthèse par business unit\n\n");
        out.push_str("| Business unit | Décisions | À revoir |\n|---|---:|---:|\n");
        for (unit, (total, overdue)) in units {
            out.push_str(&format!(
                "| {} | {total} | {overdue} |\n",
                unit.replace('|', "\\|")
            ));
        }
        out.push('\n');
    }
    if !teams.is_empty() {
        out.push_str("## Synthèse par équipe\n\n");
        out.push_str("| Équipe | Décisions | À revoir |\n|---|---:|---:|\n");
        for (team, (total, overdue)) in teams {
            out.push_str(&format!(
                "| {} | {total} | {overdue} |\n",
                team.replace('|', "\\|")
            ));
        }
        out.push('\n');
    }
    out.push_str(&quality_markdown(decisions, today));
    out.push_str("\n\n");
    out.push_str(&anomalies_markdown(anomalies, today));
    out
}

pub(crate) fn quality_report_csv(
    anomalies: &[AnomalyExportRow],
    decisions: &[(QualityDecision, String)],
    today: &str,
) -> String {
    let mut out = String::from(
        "type;code;objet;statut;proprietaire;note;echeance;derogation_a_revoir;historique;message;bloquant;completude\n",
    );
    for (decision, object) in decisions {
        let overdue = decision
            .review_due_at
            .as_deref()
            .is_some_and(|due| due < today && decision.status == QualityStatus::Waived);
        out.push_str(&format!(
            "DECISION;{};{};{};{};{};{};{};{};;;\n",
            csv_field(&decision.code),
            csv_field(object),
            csv_field(decision.status.label()),
            csv_field(decision.owner.as_deref().unwrap_or("")),
            csv_field(&decision.note),
            csv_field(decision.review_due_at.as_deref().unwrap_or("")),
            if overdue { "oui" } else { "non" },
            decision.history.len()
        ));
    }
    for row in anomalies {
        let overdue =
            !row.due.is_empty() && row.due.as_str() < today && row.status == QualityStatus::Waived;
        out.push_str(&format!(
            "ANOMALIE;{};{};{};{};{};{};{};{};{};{};{}\n",
            csv_field(&row.code),
            csv_field(&row.object),
            csv_field(row.status.label()),
            csv_field(&row.owner),
            csv_field(&row.note),
            csv_field(&row.due),
            if overdue { "oui" } else { "non" },
            row.history,
            csv_field(&row.message),
            if row.blocking { "oui" } else { "non" },
            if row.completeness { "oui" } else { "non" }
        ));
    }
    out
}

pub(crate) fn quality_tsv(rows: &[(QualityDecision, String)], today: &str) -> String {
    let clean = |value: &str| {
        value
            .chars()
            .map(|character| {
                if matches!(character, '\t' | '\n' | '\r') {
                    ' '
                } else {
                    character
                }
            })
            .collect::<String>()
    };
    let mut out = String::from(
        "code\tobjet\tstatut\tproprietaire\tnote\tmise_a_jour\techeance\ta_revoir\thistorique\n",
    );
    for (decision, object) in rows {
        let overdue = decision
            .review_due_at
            .as_deref()
            .is_some_and(|due| due < today && decision.status == QualityStatus::Waived);
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            clean(&decision.code),
            clean(object),
            clean(decision.status.label()),
            clean(decision.owner.as_deref().unwrap_or("")),
            clean(&decision.note),
            clean(&decision.updated_at),
            clean(decision.review_due_at.as_deref().unwrap_or("")),
            if overdue { "oui" } else { "non" },
            decision.history.len()
        ));
    }
    out
}

fn quality_exports_csv(records: &[prefs::ExportRecord]) -> String {
    let mut out = String::from("horodatage;type;fichier;auteur\n");
    for record in records {
        out.push_str(&format!(
            "{};{};{};{}\n",
            csv_field(&record.at),
            csv_field(&record.kind),
            csv_field(&record.file),
            csv_field(record.actor.as_deref().unwrap_or(""))
        ));
    }
    out
}

pub(crate) fn quality_report_tsv(
    anomalies: &[AnomalyExportRow],
    decisions: &[(QualityDecision, String)],
    today: &str,
) -> String {
    let clean = |value: &str| {
        value
            .chars()
            .map(|character| {
                if matches!(character, '\t' | '\n' | '\r') {
                    ' '
                } else {
                    character
                }
            })
            .collect::<String>()
    };
    let mut out = String::from(
        "type\tcode\tobjet\tstatut\tproprietaire\tnote\techeance\tderogation_a_revoir\thistorique\tmessage\tbloquant\tcompletude\n",
    );
    for (decision, object) in decisions {
        let overdue = decision
            .review_due_at
            .as_deref()
            .is_some_and(|due| due < today && decision.status == QualityStatus::Waived);
        out.push_str(&format!(
            "DECISION\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t\t\t\n",
            clean(&decision.code),
            clean(object),
            clean(decision.status.label()),
            clean(decision.owner.as_deref().unwrap_or("")),
            clean(&decision.note),
            clean(decision.review_due_at.as_deref().unwrap_or("")),
            if overdue { "oui" } else { "non" },
            decision.history.len()
        ));
    }
    for row in anomalies {
        let overdue =
            !row.due.is_empty() && row.due.as_str() < today && row.status == QualityStatus::Waived;
        out.push_str(&format!(
            "ANOMALIE\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            clean(&row.code),
            clean(&row.object),
            clean(row.status.label()),
            clean(&row.owner),
            clean(&row.note),
            clean(&row.due),
            if overdue { "oui" } else { "non" },
            row.history,
            clean(&row.message),
            if row.blocking { "oui" } else { "non" },
            if row.completeness { "oui" } else { "non" }
        ));
    }
    out
}

pub(crate) fn quality_csv(rows: &[(QualityDecision, String)], today: &str) -> String {
    let mut out = String::from(
        "code;objet;statut;proprietaire;note;mise_a_jour;echeance;derogation_a_revoir;historique\n",
    );
    for (decision, object) in rows {
        let overdue = decision
            .review_due_at
            .as_deref()
            .is_some_and(|due| due < today && decision.status == QualityStatus::Waived);
        out.push_str(&format!(
            "{};{};{};{};{};{};{};{};{}\n",
            csv_field(&decision.code),
            csv_field(object),
            csv_field(decision.status.label()),
            csv_field(decision.owner.as_deref().unwrap_or("")),
            csv_field(&decision.note),
            csv_field(&decision.updated_at),
            csv_field(decision.review_due_at.as_deref().unwrap_or("")),
            if overdue { "oui" } else { "non" },
            decision.history.len()
        ));
    }
    out
}

pub(crate) fn quality_markdown(rows: &[(QualityDecision, String)], today: &str) -> String {
    let mut out = String::from("# Décisions qualité\n\n");
    if rows.is_empty() {
        out.push_str("Aucune décision enregistrée.\n");
        return out;
    }
    let open = rows
        .iter()
        .filter(|(decision, _)| decision.status == QualityStatus::Open)
        .count();
    let acknowledged = rows
        .iter()
        .filter(|(decision, _)| decision.status == QualityStatus::Acknowledged)
        .count();
    let waived = rows
        .iter()
        .filter(|(decision, _)| decision.status == QualityStatus::Waived)
        .count();
    let overdue = rows
        .iter()
        .filter(|(decision, _)| {
            decision.status == QualityStatus::Waived
                && decision
                    .review_due_at
                    .as_deref()
                    .is_some_and(|due| due < today)
        })
        .count();
    out.push_str(&format!(
        "Synthèse : {} décision(s) · {open} ouverte(s) · {acknowledged} acquittée(s) · {waived} dérogée(s) · {overdue} à revoir.\n\n",
        rows.len()
    ));
    out.push_str(
        "| Anomalie | Objet | Statut | Propriétaire | Note | Mise à jour | Échéance | Historique |\n",
    );
    out.push_str("|---|---|---|---|---|---|---|---:|\n");
    for (decision, object) in rows {
        let overdue = decision
            .review_due_at
            .as_deref()
            .is_some_and(|due| due < today && decision.status == QualityStatus::Waived);
        let due = decision
            .review_due_at
            .as_deref()
            .map(|due| {
                if overdue {
                    format!("{due} · à revoir")
                } else {
                    due.to_string()
                }
            })
            .unwrap_or_default();
        let cell = |value: &str| value.replace('|', "\\|").replace('\n', " ");
        out.push_str(&format!(
            "| `{}` | {} | {} | {} | {} | {} | {} | {} |\n",
            cell(&decision.code),
            cell(object),
            cell(decision.status.label()),
            cell(decision.owner.as_deref().unwrap_or("")),
            cell(&decision.note),
            cell(&decision.updated_at),
            cell(&due),
            decision.history.len()
        ));
    }
    out.push_str("\n## Historique détaillé\n\n");
    for (decision, object) in rows {
        if decision.history.is_empty() {
            continue;
        }
        out.push_str(&format!(
            "### `{}` — {}\n\n",
            decision.code.replace('|', "\\|"),
            object.replace('|', "\\|")
        ));
        for event in &decision.history {
            let from = event
                .from
                .map(|status| status.label())
                .unwrap_or("création");
            let owner = event.owner.as_deref().unwrap_or("sans propriétaire");
            let due = event
                .review_due_at
                .as_deref()
                .map(|due| format!(" · revue {due}"))
                .unwrap_or_default();
            let note = if event.note.trim().is_empty() {
                String::new()
            } else {
                format!(" — {}", event.note.replace('\n', " "))
            };
            out.push_str(&format!(
                "- {} : {} → {}{} · {}{}\n",
                event.at,
                from,
                event.to.label(),
                due,
                owner,
                note
            ));
        }
        out.push('\n');
    }
    out
}
