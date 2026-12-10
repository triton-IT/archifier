//! `/analysis` — espace secondaire d'analyse.
//!
//! La couverture capacitaire est une lecture de décision : elle reste hors des
//! surfaces de conception et de lecture d'architecture. Les contrôles de
//! conformité (anomalies, liens, métamodèle) vivent dans `/control`.
//!
//! L'écran ne crée ni ne modifie aucun objet. Il expose une heatmap unique,
//! filtrée par le périmètre business unit global et, facultativement, par un
//! value stream.

use crate::design_system::{options_from_pairs, SearchSelect, SelectOption};
use crate::i18n::t;
use crate::map::pages::capability_heatmap_section;
use crate::router::Route;
use crate::state::{parse_object_id, repo, App};
use archifier_core::map::{capability_heatmap, CapabilityHeatmapScope};
use archifier_core::ObjectId;
use leptos::prelude::*;

#[component]
pub fn Analysis(
    app: App,
    value_stream: Option<ObjectId>,
    capability: Option<ObjectId>,
) -> impl IntoView {
    let _ = app.version.get();
    let context_bu = app.context_bu.get();
    let data = repo().map_data();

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
    let stream_names: Vec<(ObjectId, String)> = data
        .value_streams
        .iter()
        .map(|stream| (stream.id, stream.name.clone()))
        .collect();
    let context_bu_name = context_bu
        .and_then(|id| data.business_unit(id))
        .map(|unit| unit.name.clone());

    let selected_stream = RwSignal::new(value_stream);
    let selected_stream_value = Signal::derive(move || {
        selected_stream
            .get()
            .map(|stream_id| stream_id.to_string())
            .unwrap_or_default()
    });

    let heatmap_data = data.clone();
    let heatmap = Memo::new(move |_| {
        capability_heatmap(
            &heatmap_data,
            CapabilityHeatmapScope {
                business_unit: context_bu,
                value_stream: selected_stream.get(),
            },
        )
    });

    let section = move || {
        let heatmap = heatmap.get();
        let scope_note = match selected_stream.get() {
            Some(stream_id) => stream_names
                .iter()
                .find(|(candidate, _)| *candidate == stream_id)
                .map(|(_, name)| match &context_bu_name {
                    Some(unit) => format!("Périmètre : {name} · business unit {unit}"),
                    None => format!("Périmètre : {name}"),
                }),
            None => Some(match &context_bu_name {
                Some(unit) => format!("Périmètre : tous les value streams · business unit {unit}"),
                None => "Périmètre : tous les value streams".into(),
            }),
        };
        let controls = Some(
            view! {
                <label class="capability-heatmap-scope">
                    <span>"Value stream de lecture"</span>
                    <SearchSelect
                        aria_label="Value stream de lecture"
                        options=stream_options.clone()
                        selected=selected_stream_value
                        on_change=Callback::new(move |value: String| {
                            let next = parse_object_id(&value);
                            selected_stream.set(next);
                            if let Some(window) = web_sys::window() {
                                let route = Route::Analysis {
                                    value_stream: next,
                                    capability,
                                }
                                .to_hash();
                                let _ = window.location().set_hash(&route);
                            }
                        })
                    />
                </label>
            }
            .into_any(),
        );
        capability_heatmap_section(
            &heatmap,
            capability,
            "analysis-capability-map",
            "Couverture capacitaire",
            scope_note,
            controls,
        )
    };

    let value_stream_back = value_stream.and_then(|stream_id| {
        data.value_stream(stream_id)
            .map(|stream| (format!("#/value-streams/{stream_id}"), stream.name.clone()))
    });
    let capability_back = capability.and_then(|capability_id| {
        data.capability(capability_id).map(|capability| {
            (
                format!("#/capabilities/{capability_id}"),
                capability.name.clone(),
            )
        })
    });

    view! {
        <main class="page analysis">
            <header class="page-head">
                <h1>{t("analysis.title")}</h1>
                <p class="muted">{t("analysis.subtitle")}</p>
                <p class="muted small">
                    "Lecture de décision : couverture, maturité et écarts. Les anomalies de conformité restent dans le Contrôle."
                </p>
                <div class="actions">
                    {value_stream_back.map(|(href, name)| view! {
                        <a class="btn ghost small" href=href>{format!("Retour au value stream · {name}")}</a>
                    })}
                    {capability_back.map(|(href, name)| view! {
                        <a class="btn ghost small" href=href>{format!("Retour à la capacité · {name}")}</a>
                    })}
                    <a class="btn ghost small" href="#/control">"Ouvrir le Contrôle"</a>
                </div>
            </header>
            {section}
        </main>
    }
}
