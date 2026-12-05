//! `/` — portail Enterprise Landscape.
//!
//! La page d'accueil est une lecture synthétique du référentiel, pas un
//! inventaire : capacités, valeur et business units sont trois
//! projections du même modèle. Les filtres de contexte (business unit, géographie,
//! recherche) restent locaux à la page ; ils ne cloisonnent pas les
//! espaces de modélisation.

use crate::router::{ControlTab, LibraryTab, Route};
use crate::state::{fmt_iso_date, input_value, parse_object_id, repo, App};
use archifier_core::map::*;
use archifier_core::ObjectId;
use leptos::prelude::*;
use std::collections::BTreeSet;

/// Trois projections d'un même référentiel. La business unit est l'unité
/// d'organisation ; il n'existe plus de classification métier séparée.
#[derive(Clone, Copy, PartialEq, Eq)]
enum LandscapeView {
    Capabilities,
    ValueStreams,
    BusinessUnits,
}

#[derive(Clone)]
struct CapabilityEntry {
    id: ObjectId,
    name: String,
    criticality: Criticality,
    maturity: Option<u8>,
    product_count: usize,
    application_count: usize,
}

struct CapabilityLandscape {
    capabilities: Vec<CapabilityEntry>,
    capability_count: usize,
    application_count: usize,
    business_unit_count: usize,
}

struct ValueStreamEntry {
    id: ObjectId,
    name: String,
    proposition: String,
    owner: String,
    stage_count: usize,
    product_count: usize,
    capability_count: usize,
    application_count: usize,
}

struct BusinessUnitEntry {
    id: ObjectId,
    name: String,
    description: String,
    product_count: usize,
    capability_count: usize,
    business_unit_count: usize,
    application_count: usize,
    teams: Vec<(ObjectId, String)>,
}

#[component]
pub fn LandscapePage(app: App) -> impl IntoView {
    let data = repo().map_data();
    let mode = RwSignal::new(LandscapeView::Capabilities);
    let search = RwSignal::new(String::new());

    let empty = data.is_empty();
    let reference_iso = app.context_date.get();
    let reference = fmt_iso_date(&reference_iso);
    let active_interfaces = data
        .interfaces
        .iter()
        .filter(|interface| interface_active_on(&data, interface.id, &reference_iso))
        .count();
    let bu_options: Vec<(String, String)> = data
        .business_units_in_tree_order()
        .iter()
        .map(|(unit, depth)| {
            (
                unit.id.to_string(),
                format!("{}{}", "— ".repeat(*depth), unit.name),
            )
        })
        .collect();
    let bu_names: Vec<(ObjectId, String)> = data
        .business_units
        .iter()
        .map(|unit| (unit.id, unit.name.clone()))
        .collect();
    let bu_names_scope = bu_names.clone();

    let status = if empty {
        "Référentiel vide".to_string()
    } else {
        format!(
            "Référentiel · {} · {} · {} business units",
            plural(data.capabilities.len(), "capacité", "capacités"),
            plural(data.applications.len(), "application", "applications"),
            data.business_units.len()
        )
    };

    let store = StoredValue::new(data.clone());

    let reset = move |_: web_sys::MouseEvent| {
        app.context_bu.set(None);
        search.set(String::new());
    };
    let reset_context = reset;

    let selected_bu_label = move || {
        app.context_bu
            .get()
            .and_then(|id| {
                bu_names_scope
                    .iter()
                    .find(|(candidate, _)| *candidate == id)
                    .map(|(_, name)| name.clone())
            })
            .unwrap_or_else(|| "Toutes les business units".into())
    };

    let data_objects = data
        .applications
        .iter()
        .flat_map(|application| application.data_object_ids.iter().copied())
        .collect::<BTreeSet<_>>()
        .len();
    let diagrams = repo().diagrams(None).len();
    let stories = repo().stories().len();
    let reviews = repo().reviews().len();

    let content = move || {
        let current = mode.get();
        let business_unit = app.context_bu.get();
        let site = app.context_site.get();
        let query = search.get().trim().to_lowercase();

        match current {
            LandscapeView::Capabilities => {
                let landscape = store.with_value(|data| {
                    build_capability_landscape(data, business_unit, site, &query)
                });
                if landscape.capabilities.is_empty() {
                    let action = if business_unit.is_some() || !query.is_empty() {
                        view! {
                            <button class="btn" type="button" on:click=reset>
                                "Réinitialiser le contexte"
                            </button>
                        }
                        .into_any()
                    } else {
                        view! {
                            <a class="btn" href="#/products">"Ouvrir le portefeuille produits"</a>
                        }
                        .into_any()
                    };
                    landscape_no_result(
                        "Aucune capacité dans ce périmètre.",
                        "Élargissez le contexte ou structurez les capacités depuis le portefeuille.",
                        action,
                    )
                } else {
                    render_capability_landscape(landscape)
                }
            }
            LandscapeView::ValueStreams => {
                let entries =
                    store.with_value(|data| build_value_streams(data, business_unit, site, &query));
                if entries.is_empty() {
                    let action = if business_unit.is_some() || !query.is_empty() {
                        view! {
                            <button class="btn" type="button" on:click=reset>
                                "Réinitialiser le contexte"
                            </button>
                        }
                        .into_any()
                    } else {
                        view! {
                            <a class="btn" href="#/products">"Voir les produits"</a>
                        }
                        .into_any()
                    };
                    landscape_no_result(
                        "Aucun value stream dans ce périmètre.",
                        "Les value streams apparaissent lorsqu'ils sont reliés à des produits ou des étapes.",
                        action,
                    )
                } else {
                    render_value_streams(entries)
                }
            }
            LandscapeView::BusinessUnits => {
                let entries = store
                    .with_value(|data| build_business_units(data, business_unit, site, &query));
                if entries.is_empty() {
                    let action = view! {
                        <a class="btn" href="#/business-units">"Gérer les business units"</a>
                    }
                    .into_any();
                    landscape_no_result(
                        "Aucune business unit dans ce périmètre.",
                        "Une business unit est une unité d'organisation qui regroupe les produits.",
                        action,
                    )
                } else {
                    render_business_units(entries)
                }
            }
        }
    };

    view! {
        <main class="page landscape-page">
            <header class="landscape-head">
                <div class="landscape-head-main">
                    <p class="landscape-eyebrow">"Portail d'architecture"</p>
                    <h1>"Enterprise Architecture"</h1>
                    <p class="landscape-subtitle">
                        "La lecture commune du groupe : capacités, valeur et business units."
                    </p>
                    <p class="landscape-scope-line">{status}</p>
                </div>
                <div class="landscape-head-actions">
                    <a class="btn landscape-secondary" href="#/map">
                        <svg class="icon" aria-hidden="true"><use href="#i-map"></use></svg>
                        "Ouvrir la carte"
                    </a>
                    <a class="btn landscape-secondary" href="#/products">
                        "Portefeuille produits"
                    </a>
                </div>
            </header>

            {if empty {
                landscape_empty(app)
            } else {
                view! {
                    <section class="landscape-context" aria-label="Contexte d'architecture">
                        <div class="landscape-context-filters">
                            <label class="landscape-field">
                                <span>"Business unit"</span>
                                <select
                                    aria-label="Business unit"
                                    prop:value=move || app.context_bu.get().map(|id| id.to_string()).unwrap_or_default()
                                    on:change=move |event| {
                                        app.context_bu.set(parse_object_id(&input_value(&event)));
                                    }
                                >
                                    <option value="">"Toutes les business units"</option>
                                    {bu_options.into_iter().map(|(id, label)| view! {
                                        <option value=id>{label}</option>
                                    }).collect_view()}
                                </select>
                            </label>
                            <label class="landscape-search">
                                <span class="sr-only">"Rechercher dans le paysage"</span>
                                <svg class="landscape-search-icon" aria-hidden="true"><use href="#i-search"></use></svg>
                                <input
                                    type="search"
                                    placeholder="Rechercher une capacité, un produit, une application, une interface…"
                                    prop:value=move || search.get()
                                    on:input=move |event| search.set(input_value(&event))
                                />
                            </label>
                            <button
                                class="landscape-reset"
                                type="button"
                                on:click=reset_context
                                class:hidden=move || {
                                    app.context_bu.get().is_none()
                                        && search.get().trim().is_empty()
                                }
                            >
                                "Réinitialiser"
                            </button>
                        </div>
                        <div class="landscape-context-meta">
                            <span class="landscape-context-summary">
                                <span class="landscape-context-label">"Contexte sélectionné"</span>
                                <span>{selected_bu_label}</span>
                                <span class="dot" aria-hidden="true">"·"</span>
                                <span>"État porté par les vues"</span>
                            </span>
                            <span class="landscape-context-facts">
                                <span><b>"—"</b><small>"Géographie"</small></span>
                                <span><b>"Vues"</b><small>"État d'architecture"</small></span>
                                <span><b>{reference.clone()}</b><small>"Référence"</small></span>
                            </span>
                        </div>
                    </section>

                    <section class="landscape-section" aria-labelledby="enterprise-landscape-title">
                        <header class="landscape-section-head">
                            <div>
                                <h2 id="enterprise-landscape-title">"Enterprise Landscape"</h2>
                                <p class="muted">
                                    "Vue synthétique du groupe par capacités, valeur et business units."
                                </p>
                            </div>
                            <div class="landscape-views" role="group" aria-label="Représentation du paysage">
                                <button
                                    type="button"
                                    class:active=move || mode.get() == LandscapeView::Capabilities
                                    aria-pressed=move || (mode.get() == LandscapeView::Capabilities).to_string()
                                    on:click=move |_| mode.set(LandscapeView::Capabilities)
                                >"Capacités"</button>
                                <button
                                    type="button"
                                    class:active=move || mode.get() == LandscapeView::ValueStreams
                                    aria-pressed=move || (mode.get() == LandscapeView::ValueStreams).to_string()
                                    on:click=move |_| mode.set(LandscapeView::ValueStreams)
                                >"Value streams"</button>
                                <button
                                    type="button"
                                    class:active=move || mode.get() == LandscapeView::BusinessUnits
                                    aria-pressed=move || (mode.get() == LandscapeView::BusinessUnits).to_string()
                                    on:click=move |_| mode.set(LandscapeView::BusinessUnits)
                                >"Business units"</button>
                            </div>
                        </header>

                        {content}
                    </section>

                    <section class="landscape-section" aria-labelledby="perspectives-title">
                        <header class="landscape-section-head">
                            <div>
                                <h2 id="perspectives-title">"Parcourir par perspective"</h2>
                                <p class="muted">
                                    "Une même architecture, plusieurs lectures complémentaires."
                                </p>
                            </div>
                        </header>
                        <div class="landscape-perspectives">
                            {perspective_card(
                                "Business Architecture",
                                "Capabilities · Value Streams",
                                &format!(
                                    "{} · {}",
                                    plural(data.capabilities.len(), "capacité", "capacités"),
                                    plural(data.value_streams.len(), "value stream", "value streams")
                                ),
                                &Route::Library { tab: LibraryTab::Capabilities }.to_hash(),
                                "#i-layers",
                                "tone-blue",
                                false,
                            )}
                            {perspective_card(
                                "Solution Architecture",
                                "Applications · Services",
                                &format!(
                                    "{} · {}",
                                    plural(data.products.len(), "produit", "produits"),
                                    plural(data.applications.len(), "application", "applications")
                                ),
                                &Route::Library { tab: LibraryTab::Products }.to_hash(),
                                "#i-grid",
                                "tone-violet",
                                false,
                            )}
                            {perspective_card(
                                "Data Architecture",
                                "Data domains · Data flows",
                                &plural(data_objects, "objet de données", "objets de données"),
                                &Route::Library { tab: LibraryTab::Objects }.to_hash(),
                                "#i-database",
                                "tone-teal",
                                false,
                            )}
                            {perspective_card(
                                "Integration Architecture",
                                "Interfaces · APIs · Events",
                                &plural(active_interfaces, "interface", "interfaces"),
                                &Route::Library { tab: LibraryTab::Interfaces }.to_hash(),
                                "#i-plug",
                                "tone-orange",
                                false,
                            )}
                            {perspective_card(
                                "Technology Architecture",
                                "Platforms · Infrastructure",
                                &plural(data.nodes.len(), "nœud", "nœuds"),
                                &Route::Map(MapQuery::map_default()).to_hash(),
                                "#i-server",
                                "tone-slate",
                                false,
                            )}
                            {perspective_card(
                                "Security Architecture",
                                "Trust zones · Risks · IAM",
                                "À structurer",
                                &Route::Control { tab: ControlTab::Coverage }.to_hash(),
                                "#i-lock",
                                "tone-red",
                                true,
                            )}
                        </div>
                    </section>

                    <section class="landscape-section" aria-labelledby="governance-title">
                        <header class="landscape-section-head">
                            <div>
                                <h2 id="governance-title">"Transformation & gouvernance"</h2>
                                <p class="muted">
                                    "Relier la cible, les standards et les décisions."
                                </p>
                            </div>
                        </header>
                        <div class="landscape-governance">
                            {governance_card(
                                "Roadmaps",
                                "Vues & Stories de transformation",
                                &format!(
                                    "{} vues · {} stories",
                                    diagrams,
                                    stories
                                ),
                                "#/library",
                                "#i-route",
                            )}
                            {governance_card(
                                "Standards",
                                "Couverture du métamodèle",
                                "Profil & inventaire",
                                "#/control/coverage",
                                "#i-layers",
                            )}
                            {governance_card(
                                "Décisions d'architecture",
                                "Revues d'architecture",
                                &plural(reviews, "revue", "revues"),
                                "#/library/reviews",
                                "#i-lock",
                            )}
                        </div>
                    </section>
                }
                .into_any()
            }}
        </main>
    }
}

fn landscape_empty(app: App) -> AnyView {
    view! {
        <section class="landscape-empty" aria-label="Premier référentiel">
            <div class="landscape-empty-copy">
                <span class="catalog-start-pill">
                    <span class="dot" aria-hidden="true"></span>
                    "Bien démarrer"
                </span>
                <h2>"Votre référentiel est vide"</h2>
                <p class="landscape-empty-lede">
                    "L'Enterprise Landscape se construit à partir des capacités, des produits et des applications du groupe. Chargez le référentiel d'exemple ou commencez par le portefeuille."
                </p>
                <div class="landscape-empty-actions">
                    <button
                        class="btn primary btn-large"
                        type="button"
                        on:click=move |_| {
                            match app.run(repo().load_demo_map()) {
                                Some(true) => app.notify("Référentiel d'exemple chargé : explorez le paysage, puis remplacez-le par vos objets."),
                                Some(false) => app.notify("Le référentiel contient déjà des objets : l'exemple n'a pas été chargé."),
                                None => {}
                            }
                        }
                    >
                        <svg class="icon" aria-hidden="true"><use href="#i-plus"></use></svg>
                        "Charger le référentiel d'exemple"
                    </button>
                    <a class="btn btn-large" href="#/products">"Ouvrir le portefeuille"</a>
                </div>
                <a class="landscape-onboarding-link" href="#/map">
                    "Explorer la carte"
                    <svg class="icon icon-xs" aria-hidden="true"><use href="#i-arrow"></use></svg>
                </a>
                <p class="landscape-onboarding-note">
                    <svg class="icon icon-xs" aria-hidden="true"><use href="#i-lock"></use></svg>
                    "L'exemple reste local · Vous pourrez remplacer chaque objet par vos propres données."
                </p>
            </div>
            <div class="landscape-empty-visual" aria-hidden="true">
                <div class="landscape-empty-band band-blue">
                    <span>"STRATÉGIE & PILOTAGE"</span>
                    <div><i></i><i></i><i></i></div>
                </div>
                <div class="landscape-empty-band band-green">
                    <span>"VALUE CREATION — CORE BUSINESS"</span>
                    <div><i></i><i></i><i></i><i></i><i></i><i></i></div>
                </div>
                <div class="landscape-empty-band band-amber">
                    <span>"ENTERPRISE SUPPORT"</span>
                    <div><i></i><i></i><i></i><i></i></div>
                </div>
            </div>
        </section>

        <section class="catalog-start-steps" aria-label="Premiers pas">
            <div class="catalog-start-step">
                <span class="catalog-step-num">"1"</span>
                <div>
                    <strong>"Charger l'exemple"</strong>
                    <span>"Un référentiel prêt à explorer, sans modifier vos données."</span>
                </div>
            </div>
            <div class="catalog-start-step">
                <span class="catalog-step-num">"2"</span>
                <div>
                    <strong>"Lire le paysage"</strong>
                    <span>"Capacités, value streams et business units."</span>
                </div>
            </div>
            <div class="catalog-start-step">
                <span class="catalog-step-num">"3"</span>
                <div>
                    <strong>"Ouvrir le portefeuille"</strong>
                    <span>"Créer et rattacher vos propres produits."</span>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn build_capability_landscape(
    data: &MapDataset,
    business_unit: Option<ObjectId>,
    site: Option<ObjectId>,
    query: &str,
) -> CapabilityLandscape {
    let mut capabilities = Vec::new();
    let mut all_apps = BTreeSet::new();
    let mut all_units = BTreeSet::new();

    for capability in &data.capabilities {
        let products = filtered_products(data, capability.id, business_unit, site);
        if business_unit.is_some() && products.is_empty() {
            continue;
        }
        if !capability_matches(data, capability, &products, query) {
            continue;
        }
        let applications: BTreeSet<ObjectId> = products
            .iter()
            .flat_map(|product| product.application_ids.iter().copied())
            .collect();
        all_apps.extend(applications.iter().copied());
        for product in &products {
            all_units.extend(product.business_unit_id);
        }
        capabilities.push(CapabilityEntry {
            id: capability.id,
            name: capability.name.clone(),
            criticality: capability.criticality,
            maturity: capability.maturity,
            product_count: products.len(),
            application_count: applications.len(),
        });
    }
    capabilities.sort_by(|a, b| {
        a.criticality
            .cmp(&b.criticality)
            .then_with(|| a.name.cmp(&b.name))
    });
    let capability_count = capabilities.len();

    CapabilityLandscape {
        capabilities,
        capability_count,
        application_count: all_apps.len(),
        business_unit_count: all_units.len(),
    }
}

fn build_value_streams(
    data: &MapDataset,
    business_unit: Option<ObjectId>,
    site: Option<ObjectId>,
    query: &str,
) -> Vec<ValueStreamEntry> {
    data.value_streams
        .iter()
        .filter_map(|stream| {
            let products: Vec<&Product> = data
                .products
                .iter()
                .filter(|product| product.primary_value_stream_id == Some(stream.id))
                .filter(|product| {
                    business_unit.is_none_or(|id| product.business_unit_id == Some(id))
                        && site.is_none_or(|id| data.product_has_site(product, id))
                })
                .collect();
            let text_match =
                text_matches(&stream.name, query) || text_matches(&stream.value_proposition, query);
            let product_match = products
                .iter()
                .any(|product| product_matches(data, product, query));
            if !query.is_empty() && !text_match && !product_match {
                return None;
            }
            if business_unit.is_some() && products.is_empty() {
                return None;
            }

            let stages: Vec<&ValueStreamStage> = data
                .stages
                .iter()
                .filter(|stage| stage.value_stream_id == stream.id)
                .collect();
            let mut capability_ids = BTreeSet::new();
            for stage in &stages {
                capability_ids.extend(stage.capability_ids.iter().copied());
            }
            if capability_ids.is_empty() {
                for product in &products {
                    capability_ids.extend(product.capability_ids.iter().copied());
                }
            }
            let applications = products
                .iter()
                .flat_map(|product| product.application_ids.iter().copied())
                .collect::<BTreeSet<_>>();
            let owner = stream
                .owner_team_id
                .and_then(|id| data.team(id))
                .map(|team| team.name.clone())
                .unwrap_or_else(|| "Sans équipe".into());

            Some(ValueStreamEntry {
                id: stream.id,
                name: stream.name.clone(),
                proposition: stream.value_proposition.clone(),
                owner,
                stage_count: stages.len(),
                product_count: products.len(),
                capability_count: capability_ids.len(),
                application_count: applications.len(),
            })
        })
        .collect()
}

fn build_business_units(
    data: &MapDataset,
    business_unit: Option<ObjectId>,
    site: Option<ObjectId>,
    query: &str,
) -> Vec<BusinessUnitEntry> {
    data.business_units
        .iter()
        .filter(|unit| business_unit.is_none_or(|id| id == unit.id))
        .filter(|unit| site.is_none_or(|id| data.business_unit_site(unit.id) == Some(id)))
        .filter_map(|unit| {
            let text_match =
                text_matches(&unit.name, query) || text_matches(&unit.description, query);
            let products: Vec<&Product> = data
                .products
                .iter()
                .filter(|product| product.business_unit_id == Some(unit.id))
                .filter(|product| site.is_none_or(|id| data.product_has_site(product, id)))
                .filter(|product| {
                    text_match || query.is_empty() || product_matches(data, product, query)
                })
                .collect();
            if !query.is_empty() && !text_match && products.is_empty() {
                return None;
            }

            let mut team_ids = BTreeSet::new();
            let mut capability_ids = BTreeSet::new();
            let mut application_ids = BTreeSet::new();
            for product in &products {
                team_ids.extend(product.accountable_team_id);
                team_ids.extend(product.contributing_team_ids.iter().copied());
                capability_ids.extend(product.capability_ids.iter().copied());
                application_ids.extend(product.application_ids.iter().copied());
            }
            let teams = team_ids
                .into_iter()
                .filter_map(|id| data.team(id).map(|team| (id, team.name.clone())))
                .collect();

            Some(BusinessUnitEntry {
                id: unit.id,
                name: unit.name.clone(),
                description: unit.description.clone(),
                product_count: products.len(),
                capability_count: capability_ids.len(),
                business_unit_count: data.business_unit_descendants(unit.id).len(),
                application_count: application_ids.len(),
                teams,
            })
        })
        .collect()
}

fn filtered_products(
    data: &MapDataset,
    capability_id: ObjectId,
    business_unit: Option<ObjectId>,
    site: Option<ObjectId>,
) -> Vec<&Product> {
    data.products
        .iter()
        .filter(|product| product.capability_ids.contains(&capability_id))
        .filter(|product| business_unit.is_none_or(|id| product.business_unit_id == Some(id)))
        .filter(|product| site.is_none_or(|id| data.product_has_site(product, id)))
        .collect()
}

fn capability_matches(
    data: &MapDataset,
    capability: &Capability,
    products: &[&Product],
    query: &str,
) -> bool {
    if query.is_empty() {
        return true;
    }
    if text_matches(&capability.name, query) {
        return true;
    }
    products
        .iter()
        .any(|product| product_matches(data, product, query))
}

fn product_matches(data: &MapDataset, product: &Product, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    if text_matches(&product.name, query) || text_matches(&product.value_proposition, query) {
        return true;
    }
    if product
        .accountable_team_id
        .and_then(|id| data.team(id))
        .is_some_and(|team| text_matches(&team.name, query))
    {
        return true;
    }
    if product
        .business_unit_id
        .and_then(|id| data.business_unit(id))
        .is_some_and(|unit| text_matches(&unit.name, query))
    {
        return true;
    }
    if product
        .primary_value_stream_id
        .and_then(|id| data.value_stream(id))
        .is_some_and(|stream| text_matches(&stream.name, query))
    {
        return true;
    }
    for application_id in &product.application_ids {
        if data
            .application(*application_id)
            .is_some_and(|application| text_matches(&application.name, query))
        {
            return true;
        }
        if data.interfaces.iter().any(|interface| {
            interface.provider_object_id == *application_id && text_matches(&interface.name, query)
        }) {
            return true;
        }
    }
    data.interfaces.iter().any(|interface| {
        interface.provider_product_id == Some(product.id) && text_matches(&interface.name, query)
    })
}

fn text_matches(value: &str, query: &str) -> bool {
    !query.is_empty() && value.to_lowercase().contains(query)
}

fn render_capability_landscape(landscape: CapabilityLandscape) -> AnyView {
    view! {
        <div class="landscape-scope-line">
            <span>
                {plural(landscape.capability_count, "capacité", "capacités")}
                {" · "}
                {plural(landscape.application_count, "application", "applications")}
                {" · "}
                {plural(landscape.business_unit_count, "business unit", "business units")}
            </span>
        </div>
        <div class="landscape-domains">
            {landscape.capabilities.into_iter().map(render_capability_tile).collect_view()}
        </div>
    }
    .into_any()
}

fn render_capability_tile(capability: CapabilityEntry) -> AnyView {
    let maturity_label = capability
        .maturity
        .map(|value| format!("Maturité {value}/5"))
        .unwrap_or_else(|| "Maturité à renseigner".into());
    let maturity_width = capability
        .maturity
        .map(|value| format!("{:.0}%", (f32::from(value) / 5.0 * 100.0).clamp(0.0, 100.0)))
        .unwrap_or_else(|| "0%".into());

    view! {
        <article class="landscape-domain">
            <header class="landscape-domain-head">
                <h4>
                    <a class="landscape-capability-link" href=Route::Capability { id: capability.id }.to_hash()>
                        {capability.name}
                    </a>
                </h4>
                <span class="landscape-domain-count">
                    {plural(capability.product_count, "produit", "produits")}
                </span>
            </header>
            <p class="landscape-domain-meta">
                <span>{plural(capability.application_count, "application", "applications")}</span>
                <span class="dot" aria-hidden="true">"·"</span>
                <span class=format!("tag {}", criticality_tag(capability.criticality))>
                    {capability.criticality.label()}
                </span>
            </p>
            <div class="landscape-maturity">
                <div class="landscape-maturity-bar" aria-hidden="true">
                    <span style=format!("width:{maturity_width}")></span>
                </div>
                <span class="landscape-maturity-label">{maturity_label}</span>
            </div>
        </article>
    }
    .into_any()
}

fn render_value_streams(entries: Vec<ValueStreamEntry>) -> AnyView {
    view! {
        <div class="landscape-value-streams">
            {entries.into_iter().map(|stream| view! {
                <a
                    class="landscape-value-stream"
                    href=Route::ValueStream { id: stream.id }.to_hash()
                >
                    <header>
                        <h3>{stream.name}</h3>
                        <svg class="icon icon-xs" aria-hidden="true"><use href="#i-arrow"></use></svg>
                    </header>
                    <p class="landscape-value-proposition">{stream.proposition}</p>
                    <div class="landscape-value-meta">
                        <span>{stream.owner}</span>
                        <span class="dot" aria-hidden="true">"·"</span>
                        <span>{plural(stream.stage_count, "étape", "étapes")}</span>
                    </div>
                    <footer>
                        <span>{plural(stream.product_count, "produit", "produits")}</span>
                        <span>{plural(stream.capability_count, "capacité", "capacités")}</span>
                        <span>{plural(stream.application_count, "application", "applications")}</span>
                    </footer>
                </a>
            }).collect_view()}
        </div>
    }
    .into_any()
}

fn render_business_units(entries: Vec<BusinessUnitEntry>) -> AnyView {
    view! {
        <div class="landscape-organisation">
            {entries.into_iter().map(|unit| view! {
                <article class="landscape-org-card">
                    <header>
                        <div>
                            <h3>{unit.name}</h3>
                            <p class="muted">{unit.description}</p>
                        </div>
                        <a
                            class="landscape-card-link"
                            href=Route::BusinessUnit { id: unit.id }.to_hash()
                            aria-label="Ouvrir la business unit"
                        >"Ouvrir"</a>
                    </header>
                    <div class="landscape-org-stats">
                        <span>{plural(unit.product_count, "produit", "produits")}</span>
                        <span>{plural(unit.capability_count, "capacité", "capacités")}</span>
                        <span>{plural(unit.application_count, "application", "applications")}</span>
                        <span>{plural(unit.business_unit_count, "sous-unité", "sous-unités")}</span>
                    </div>
                    {(!unit.teams.is_empty()).then(|| view! {
                        <div class="landscape-team-list">
                            {unit.teams.into_iter().map(|(id, name)| view! {
                                <a href=Route::Team { id }.to_hash()>{name}</a>
                            }).collect_view()}
                        </div>
                    })}
                </article>
            }).collect_view()}
        </div>
    }
    .into_any()
}

fn landscape_no_result(title: &str, hint: &str, action: AnyView) -> AnyView {
    view! {
        <div class="landscape-no-result">
            <span class="landscape-no-result-icon" aria-hidden="true">
                <svg class="icon" aria-hidden="true"><use href="#i-search"></use></svg>
            </span>
            <h3>{title.to_string()}</h3>
            <p class="muted">{hint.to_string()}</p>
            {action}
        </div>
    }
    .into_any()
}

fn perspective_card(
    title: &str,
    subtitle: &str,
    meta: &str,
    href: &str,
    icon: &'static str,
    tone: &'static str,
    pending: bool,
) -> AnyView {
    view! {
        <a class=format!("landscape-perspective {tone}") href=href.to_string()>
            <span class="landscape-perspective-icon" aria-hidden="true">
                <svg class="icon" aria-hidden="true"><use href=icon></use></svg>
            </span>
            <span class="landscape-perspective-body">
                <strong>{title.to_string()}</strong>
                <small>{subtitle.to_string()}</small>
            </span>
            <span class="landscape-perspective-meta">
                {if pending {
                    view! { <em>"À structurer"</em> }.into_any()
                } else {
                    view! { <span>{meta.to_string()}</span> }.into_any()
                }}
                <svg class="icon icon-xs" aria-hidden="true"><use href="#i-arrow"></use></svg>
            </span>
        </a>
    }
    .into_any()
}

fn governance_card(
    title: &str,
    subtitle: &str,
    meta: &str,
    href: &str,
    icon: &'static str,
) -> AnyView {
    view! {
        <a class="landscape-governance-card" href=href.to_string()>
            <span class="landscape-perspective-icon" aria-hidden="true">
                <svg class="icon" aria-hidden="true"><use href=icon></use></svg>
            </span>
            <span class="landscape-governance-copy">
                <strong>{title.to_string()}</strong>
                <small>{subtitle.to_string()}</small>
                <em>{meta.to_string()}</em>
            </span>
            <svg class="icon icon-xs" aria-hidden="true"><use href="#i-arrow"></use></svg>
        </a>
    }
    .into_any()
}

fn criticality_tag(value: Criticality) -> &'static str {
    match value {
        Criticality::Critical => "tag-criticality-critical",
        Criticality::High => "tag-criticality-high",
        Criticality::Medium => "tag-criticality-medium",
        Criticality::Low => "tag-criticality-low",
    }
}

fn plural(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count > 1 { many } else { one })
}

fn interface_active_on(data: &MapDataset, interface_id: ObjectId, date: &str) -> bool {
    let versions: Vec<&MapInterfaceVersion> = data
        .versions
        .iter()
        .filter(|version| version.interface_id == interface_id)
        .collect();
    versions.is_empty()
        || versions.iter().any(|version| {
            version
                .available_from
                .as_deref()
                .is_none_or(|from| from <= date)
                && version
                    .available_until
                    .as_deref()
                    .is_none_or(|until| until >= date)
        })
}
