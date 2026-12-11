//! Éditeur de décision qualité attaché à une anomalie.

use crate::state::{input_value, iso_date_in_days, repo, today_iso, waiver_default_due_for, App};
use archifier_core::{ObjectId, QualityDecision, QualityStatus};
use leptos::prelude::*;

#[component]
pub(crate) fn QualityDecisionEditor(
    app: App,
    code: String,
    object_id: Option<ObjectId>,
    decision: Option<QualityDecision>,
) -> impl IntoView {
    let status = decision.as_ref().map(|d| d.status).unwrap_or_default();
    let current_status = RwSignal::new(status);
    let owner = RwSignal::new(
        decision
            .as_ref()
            .and_then(|d| d.owner.clone())
            .unwrap_or_default(),
    );
    let note = RwSignal::new(
        decision
            .as_ref()
            .map(|d| d.note.clone())
            .unwrap_or_default(),
    );
    let review_due = RwSignal::new(
        decision
            .as_ref()
            .and_then(|d| d.review_due_at.clone())
            .unwrap_or_default(),
    );
    let today = today_iso();
    let today_for_relance = today.clone();
    let role = repo().current_quality_role();
    let can_acknowledge = role.can_acknowledge();
    let can_waive = role.can_waive();
    let history = decision
        .as_ref()
        .map(|d| d.history.clone())
        .unwrap_or_default();
    let title = decision
        .as_ref()
        .map(|d| {
            format!(
                "{} · {}",
                d.owner
                    .clone()
                    .unwrap_or_else(|| "sans propriétaire".into()),
                if d.updated_at.is_empty() {
                    "date inconnue".to_string()
                } else {
                    d.updated_at.clone()
                }
            )
        })
        .unwrap_or_else(|| "Aucune décision : anomalie ouverte.".into());
    let status_key = status.as_str().to_ascii_lowercase();
    let code_for_persist = code.clone();
    let persist = Callback::new(move |next: QualityStatus| {
        let owner_value = owner.get().trim().to_string();
        let owner = (!owner_value.is_empty()).then_some(owner_value);
        let due_value = review_due.get();
        let review_due =
            (next == QualityStatus::Waived && !due_value.trim().is_empty()).then_some(due_value);
        app.run(repo().set_quality_decision(
            &code_for_persist,
            object_id,
            next,
            owner,
            note.get(),
            review_due,
        ));
    });
    let code_label = code.clone();
    let code_for_review = code.clone();
    view! {
        <span class=format!("badge quality-{status_key}") title=title>{status.label()}</span>
        <select
            class="quality-decision"
            aria-label=format!("Statut de l'anomalie {code_label}")
            disabled=!can_acknowledge
            prop:value=move || current_status.get().as_str()
            on:change=move |ev| {
                if let Some(next) = QualityStatus::parse(&input_value(&ev)) {
                    current_status.set(next);
                    if next == QualityStatus::Waived
                        && review_due.get_untracked().trim().is_empty()
                    {
                        review_due.set(waiver_default_due_for(object_id));
                    }
                    persist.run(next);
                }
            }
        >
            {QualityStatus::ALL.iter().map(|value| {
                let is_waived = *value == QualityStatus::Waived;
                view! {
                    <option value=value.as_str() disabled=is_waived && !can_waive>{value.label()}</option>
                }
            }).collect_view()}
        </select>
        {(!can_acknowledge).then(|| view! {
            <span class="muted small" title="Rôle lecteur">
                "Lecture seule"
            </span>
        })}
        {move || {
            let due = review_due.get();
            let overdue = current_status.get() == QualityStatus::Waived
                && !due.is_empty()
                && due < today;
            overdue.then(|| view! { <span class="badge expired">"Dérogation à revoir"</span> })
        }}
        {move || {
            let due = review_due.get();
            let overdue = current_status.get() == QualityStatus::Waived
                && !due.is_empty()
                && due < today_for_relance;
            overdue.then(|| view! {
                <button
                    class="btn small"
                    type="button"
                    disabled=!can_waive
                    on:click=move |_| {
                        review_due.set(waiver_default_due_for(object_id));
                        persist.run(QualityStatus::Waived);
                    }
                >
                    "Reporter selon la politique"
                </button>
            })
        }}
        <details class="quality-editor">
            <summary>"Propriétaire / note"</summary>
            <label class="field inline">
                <span>"Propriétaire"</span>
                <input
                    type="text"
                    placeholder="Nom du propriétaire"
                    prop:value=move || owner.get()
                    on:input=move |ev| owner.set(input_value(&ev))
                />
            </label>
            <label class="field inline">
                <span>"Note"</span>
                <textarea
                    rows="2"
                    placeholder="Arbitrage, dérogation, échéance…"
                    prop:value=move || note.get()
                    on:input=move |ev| note.set(input_value(&ev))
                ></textarea>
            </label>
            <label class="field inline">
                <span>"Échéance de revue (dérogation, +90 j par défaut)"</span>
                <input
                    type="date"
                    disabled=move || current_status.get() != QualityStatus::Waived || !can_waive
                    prop:value=move || review_due.get()
                    on:input=move |ev| review_due.set(input_value(&ev))
                />
            </label>
            {move || (can_waive && current_status.get() == QualityStatus::Waived).then(|| view! {
                <div class="quality-schedule">
                    <span class="muted small">"Planifier :"</span>
                    {[30_i64, 90, 180].into_iter().map(|days| view! {
                        <button
                            class="btn ghost small"
                            type="button"
                            on:click=move |_| {
                                review_due.set(iso_date_in_days(days));
                                persist.run(QualityStatus::Waived);
                            }
                        >
                            {format!("+{days} j")}
                        </button>
                    }).collect_view()}
                </div>
            })}
            {move || {
                let code = code_for_review.clone();
                (can_waive && current_status.get() == QualityStatus::Waived).then(|| view! {
                    <button
                        class="btn small ghost"
                        type="button"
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
                })
            }}
            <p class="muted small">
                "Une dérogation exige une échéance de revue et un propriétaire distinct du valideur."
            </p>
            <button
                class="btn small"
                type="button"
                disabled=move || {
                    !can_acknowledge
                        || (!can_waive && current_status.get() == QualityStatus::Waived)
                }
                on:click=move |_| persist.run(current_status.get())
            >
                "Enregistrer la décision"
            </button>
            {(!history.is_empty()).then(|| view! {
                <ul class="quality-history">
                    {history.into_iter().map(|event| {
                        let owner = event
                            .owner
                            .clone()
                            .unwrap_or_else(|| "sans propriétaire".into());
                        let actor = event
                            .actor
                            .clone()
                            .unwrap_or_else(|| "acteur inconnu".into());
                        let note = event.note.clone();
                        let due = event.review_due_at.clone().unwrap_or_default();
                        view! {
                            <li>
                                <span class="badge ghost">{event.to.label()}</span>
                                <span class="muted small">{owner}</span>
                                <span class="muted small">{format!("par {actor}")}</span>
                                <span class="muted small">{event.at}</span>
                                {(!due.is_empty()).then(|| view! {
                                    <span class="badge ghost">{format!("revue {due}")}</span>
                                })}
                                {(!note.trim().is_empty()).then(|| view! {
                                    <span>{note}</span>
                                })}
                            </li>
                        }
                    }).collect_view()}
                </ul>
            })}
        </details>
    }
}
