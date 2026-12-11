//! `/control` — espace secondaire : inventaire, anomalies, couverture, exports.
//! Aucune création d'objet depuis le Contrôle (VD-16).

mod anomalies;
mod decisions;
mod editor;
mod exports;
mod inventory;
mod links;
mod ownership;
mod pilotage;
mod scope;

use crate::design_system::{options_from_pairs, SearchSelect, SelectOption};
use crate::i18n::t;
use crate::router::{ControlQuery, ControlTab, Route};
use crate::state::{parse_object_id, repo, today_iso, App};
use archifier_core::QualityStatus;
use leptos::prelude::*;

use scope::context_sets;

#[component]
pub fn Control(app: App, tab: ControlTab, query: ControlQuery) -> impl IntoView {
    let data = repo().map_data();
    let effective_business_unit = query.business_unit.or(app.context_bu.get());
    let effective_value_stream = query.value_stream;
    let scope = context_sets(
        &data,
        effective_business_unit,
        app.context_site.get(),
        effective_value_stream,
        &app.context_date.get(),
    );

    let counts_line = {
        let query = query.clone();
        move || {
            let _ = app.version.get();
            let _ = app.context_bu.get();
            let _ = app.context_site.get();
            let _ = app.context_date.get();
            let data = repo().map_data();
            let views = repo().stats().diagrams;
            let today = today_iso();
            let overdue = repo()
                .quality_decisions()
                .iter()
                .filter(|decision| {
                    decision.status == QualityStatus::Waived
                        && decision
                            .review_due_at
                            .as_deref()
                            .is_some_and(|due| due < today.as_str())
                })
                .count();
            let overdue_suffix = if overdue > 0 {
                format!(" · {overdue} dérogation(s) à revoir")
            } else {
                String::new()
            };
            let scope = context_sets(
                &data,
                query
                    .business_unit
                    .or_else(|| app.context_bu.get_untracked()),
                app.context_site.get_untracked(),
                query.value_stream,
                &app.context_date.get_untracked(),
            );
            let (products, teams, applications, interfaces, suffix) = match scope {
                Some(scope) => (
                    scope.products.len(),
                    scope.teams.len(),
                    scope.applications.len(),
                    scope.interfaces.len(),
                    " · périmètre",
                ),
                None => (
                    data.products.len(),
                    data.teams.len(),
                    data.applications.len(),
                    data.interfaces.len(),
                    "",
                ),
            };
            format!(
                "{} produits · {} équipes · {} applications · {} interfaces · {} vues{}{}",
                products, teams, applications, interfaces, views, suffix, overdue_suffix
            )
        }
    };
    let stream_options = {
        let mut streams: Vec<(String, String)> = data
            .value_streams
            .iter()
            .map(|stream| (stream.id.to_string(), stream.name.clone()))
            .collect();
        streams.sort_by(|left, right| left.1.cmp(&right.1));
        let mut options = vec![SelectOption::new("", "Tous les value streams")];
        options.extend(options_from_pairs(streams));
        options
    };
    let selected_stream = Signal::derive({
        let value_stream = query.value_stream;
        move || {
            value_stream
                .map(|stream_id| stream_id.to_string())
                .unwrap_or_default()
        }
    });
    let query_for_change = query.clone();
    let query_for_tabs = query.clone();
    let tab_for_change = tab.clone();
    let object = query.object;
    let tabs = [
        (ControlTab::Anomalies, "control.anomalies"),
        (ControlTab::Links, "control.links"),
        (ControlTab::Decisions, "control.decisions"),
        (ControlTab::Pilotage, "control.pilotage"),
        (ControlTab::Inventory, "control.inventory"),
        (ControlTab::Coverage, "control.coverage"),
        (ControlTab::Exports, "control.exports"),
    ];
    view! {
        <main class="page control">
            <header class="page-head">
                <h1>{t("control.title")}</h1>
                <p class="muted">{t("control.subtitle")}</p>
                <p class="muted small">{counts_line}</p>
                <div class="control-scope">
                    <label class="capability-heatmap-scope">
                        <span>"Value stream de lecture"</span>
                        <SearchSelect
                            aria_label="Value stream de lecture"
                            options=stream_options
                            selected=selected_stream
                            on_change=Callback::new(move |value: String| {
                                let next = parse_object_id(&value);
                                let mut next_query = query_for_change.clone();
                                next_query.value_stream = next;
                                if let Some(window) = web_sys::window() {
                                    let route = Route::Control {
                                        tab: tab_for_change.clone(),
                                        query: next_query,
                                    }
                                    .to_hash();
                                    let _ = window.location().set_hash(&route);
                                }
                            })
                        />
                    </label>
                </div>
                { (effective_business_unit.is_some() || effective_value_stream.is_some()).then(|| view! {
                    <p class="muted small">
                        "Périmètre appliqué à tout le Contrôle ; les exports restent globaux."
                    </p>
                })}
                {object
                    .filter(|_| matches!(
                        tab,
                        ControlTab::Anomalies
                            | ControlTab::Links
                            | ControlTab::Decisions
                            | ControlTab::Inventory
                    ))
                    .map(|_| {
                        let mut without_object = query_for_tabs.clone();
                        without_object.object = None;
                        view! {
                            <p class="muted small">
                                "Vue filtrée sur un objet. "
                                <a href=Route::Control {
                                    tab: tab.clone(),
                                    query: without_object,
                                }.to_hash()>
                                    "Retirer le filtre objet"
                                </a>
                            </p>
                        }
                    })}
            </header>
            <nav class="tabs" aria-label=t("control.title")>
                {tabs.into_iter().map(|(value, key)| {
                    let href = Route::Control {
                        tab: value.clone(),
                        query: query_for_tabs.clone(),
                    }
                    .to_hash();
                    view! { <a class="tab" class:active=tab == value href=href>{t(key)}</a> }
                }).collect_view()}
            </nav>
            {match tab {
                ControlTab::Anomalies => {
                    view! {
                        <anomalies::Anomalies
                            app=app
                            object=object
                            scope=scope.clone()
                            overdue=query.overdue
                            query=query.clone()
                        />
                    }
                    .into_any()
                }
                ControlTab::Links => {
                    view! { <links::BrokenLinks object=object scope=scope.clone() /> }.into_any()
                }
                ControlTab::Decisions => {
                    view! { <decisions::Decisions app=app object=object scope=scope.clone() overdue=query.overdue /> }
                        .into_any()
                }
                ControlTab::Pilotage => view! { <pilotage::Pilotage app=app /> }.into_any(),
                ControlTab::Inventory => {
                    view! { <inventory::Inventory object=object scope=scope.clone() /> }.into_any()
                }
                ControlTab::Coverage => view! { <inventory::Coverage /> }.into_any(),
                ControlTab::Exports => view! { <exports::Exports app=app /> }.into_any(),
            }}
        </main>
    }
}
