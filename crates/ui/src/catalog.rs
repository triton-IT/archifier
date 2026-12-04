//! `/` — Portefeuille de produits (D-025).
//!
//! L'accueil est une lecture filtrable du référentiel, pas la carte. Chaque
//! carte produit résume les relations utiles (équipe, value stream, capacités,
//! applications, interfaces) et ouvre soit la fiche produit, soit sa carte L2.
//!
//! La barre de filtres est progressive : trois facettes principales restent
//! visibles, les facettes avancées s'ouvrent à la demande. Les filtres actifs
//! sont toujours lisibles et retirables un par un.

use crate::map::create::{CreateKind, CreateTray};
use crate::router::Route;
use crate::state::{input_value, parse_object_id, repo, App};
use archifier_core::catalog::*;
use archifier_core::map::*;
use archifier_core::ObjectId;
use leptos::prelude::*;

/// Teintes stables des business units dans l'en-tête de groupe.
const GROUP_DOTS: [&str; 6] = [
    "#2f6feb", "#2f7d5a", "#a9622a", "#7a4fa3", "#a97a12", "#4f7488",
];

#[component]
pub fn ProductCatalogPage(app: App, query: ProductQuery) -> impl IntoView {
    let mut query = query;
    let requested_bu = query.business_unit_ids.first().copied();
    if requested_bu.is_none() {
        if let Some(bu) = app.context_bu.get() {
            query.business_unit_ids = vec![bu];
        }
    }
    let effective_bu = query.business_unit_ids.first().copied();
    Effect::new(move |_| {
        if let Some(bu) = effective_bu {
            if app.context_bu.get_untracked() != Some(bu) {
                app.context_bu.set(Some(bu));
            }
        }
    });
    let requested_domain = query.business_domain_ids.first().copied();
    if requested_domain.is_none() {
        if let Some(domain) = app.context_domain.get() {
            query.business_domain_ids = vec![domain];
        }
    }
    let effective_domain = query.business_domain_ids.first().copied();
    Effect::new(move |_| {
        if let Some(domain) = effective_domain {
            if app.context_domain.get_untracked() != Some(domain) {
                app.context_domain.set(Some(domain));
            }
        }
    });
    let requested_site = query.site_ids.first().copied();
    if requested_site.is_none() {
        if let Some(site) = app.context_site.get() {
            query.site_ids = vec![site];
        }
    }
    let effective_site = query.site_ids.first().copied();
    Effect::new(move |_| {
        if let Some(site) = effective_site {
            if app.context_site.get_untracked() != Some(site) {
                app.context_site.set(Some(site));
            }
        }
    });

    let open = RwSignal::new(false);
    let kind = RwSignal::new(CreateKind::Product);
    let create_bu = RwSignal::new(None::<ObjectId>);
    let create_menu_open = RwSignal::new(false);
    let data = repo().map_data();
    let catalog = product_catalog(&data, &query);

    let team_lookup: Vec<(ObjectId, String)> = data
        .teams
        .iter()
        .map(|team| (team.id, team.name.clone()))
        .collect();
    let bu_lookup: Vec<(ObjectId, String)> = data
        .business_units
        .iter()
        .map(|unit| (unit.id, unit.name.clone()))
        .collect();
    let domain_lookup: Vec<(ObjectId, String)> = data
        .domains
        .iter()
        .map(|domain| (domain.id, domain.name.clone()))
        .collect();
    let stream_lookup: Vec<(ObjectId, String)> = data
        .value_streams
        .iter()
        .map(|stream| (stream.id, stream.name.clone()))
        .collect();
    let capability_lookup: Vec<(ObjectId, String)> = data
        .capabilities
        .iter()
        .map(|capability| (capability.id, capability.name.clone()))
        .collect();
    let application_lookup: Vec<(ObjectId, String)> = data
        .applications
        .iter()
        .map(|application| (application.id, application.name.clone()))
        .collect();

    let teams: Vec<(String, String)> = team_lookup
        .iter()
        .map(|(id, label)| (id.to_string(), label.clone()))
        .collect();
    let business_units: Vec<(String, String)> = bu_lookup
        .iter()
        .map(|(id, label)| (id.to_string(), label.clone()))
        .collect();
    let domains: Vec<(String, String)> = domain_lookup
        .iter()
        .map(|(id, label)| (id.to_string(), label.clone()))
        .collect();
    let value_streams: Vec<(String, String)> = stream_lookup
        .iter()
        .map(|(id, label)| (id.to_string(), label.clone()))
        .collect();
    let capabilities: Vec<(String, String)> = capability_lookup
        .iter()
        .map(|(id, label)| (id.to_string(), label.clone()))
        .collect();
    let applications: Vec<(String, String)> = application_lookup
        .iter()
        .map(|(id, label)| (id.to_string(), label.clone()))
        .collect();

    let total = catalog.total;
    let filtered = catalog.filtered;
    let active = query.active_filter_count();
    let is_empty = data.products.is_empty();
    let advanced_active = !query.lifecycles.is_empty()
        || !query.criticalities.is_empty()
        || !query.business_domain_ids.is_empty()
        || !query.value_stream_ids.is_empty()
        || !query.capability_ids.is_empty()
        || !query.application_ids.is_empty()
        || !query.interface_levels.is_empty()
        || !query.exposures.is_empty()
        || !query.gaps.is_empty();
    let filters_open = RwSignal::new(advanced_active);

    let query_search = query.clone();
    let query_team = query.clone();
    let query_bu = query.clone();
    let query_domain = query.clone();
    let query_kind = query.clone();
    let query_lifecycle = query.clone();
    let query_criticality = query.clone();
    let query_stream = query.clone();
    let query_capability = query.clone();
    let query_application = query.clone();
    let query_level = query.clone();
    let query_exposure = query.clone();
    let query_gap = query.clone();
    let query_sort = query.clone();

    let create = move |value: CreateKind| {
        create_bu.set(None);
        kind.set(value);
        open.set(true);
    };
    let choose = move |value: CreateKind| {
        create_menu_open.set(false);
        create(value);
    };
    let create_in_bu = move |bu: Option<ObjectId>| {
        create_bu.set(bu);
        kind.set(CreateKind::Product);
        open.set(true);
    };

    let chips = active_filter_chips(
        app,
        &query,
        &team_lookup,
        &bu_lookup,
        &domain_lookup,
        &stream_lookup,
        &capability_lookup,
        &application_lookup,
    );

    let body = if is_empty {
        catalog_onboarding(app, open, kind, create_bu)
    } else if catalog.items.is_empty() {
        catalog_no_result(app)
    } else if data.business_units.is_empty() {
        view! {
            <div class="catalog-group-hint">
                <p class="muted">
                    "Le portefeuille est encore plat. Créez une business unit pour regrouper les produits par entité organisationnelle."
                </p>
                <div class="catalog-group-hint-actions">
                    <button
                        class="btn ghost small"
                        type="button"
                        on:click=move |_| {
                            create_bu.set(None);
                            kind.set(CreateKind::BusinessUnit);
                            open.set(true);
                        }
                    >
                        "Créer une business unit"
                    </button>
                    <a class="btn ghost small" href="#/business-units">"Gérer les business units"</a>
                </div>
            </div>
            <section class="catalog-grid" aria-label="Produits">
                {catalog.items.into_iter().map(product_card).collect_view()}
            </section>
        }
        .into_any()
    } else {
        let mut groups = catalog.groups;
        groups.sort_by(|a, b| {
            b.items.len().cmp(&a.items.len()).then_with(|| {
                a.business_unit_name
                    .as_deref()
                    .unwrap_or("~")
                    .cmp(b.business_unit_name.as_deref().unwrap_or("~"))
            })
        });
        view! {
            <div class="catalog-groups">
                {groups.into_iter().map(|group| {
                    let label = group
                        .business_unit_name
                        .clone()
                        .unwrap_or_else(|| "Sans business unit".into());
                    let count = group.items.len();
                    let group_bu = group.business_unit_id;
                    let dot = group_dot(group_bu);
                    view! {
                        <section class="catalog-group" aria-label=label.clone()>
                            <header class="catalog-group-head">
                                <span
                                    class="catalog-group-dot"
                                    style=format!("background:{dot}")
                                    aria-hidden="true"
                                ></span>
                                <h2>{label.clone()}</h2>
                                <span class="catalog-group-count">
                                    {plural(count, "produit", "produits")}
                                </span>
                                <div class="catalog-group-actions">
                                    <button
                                        class="catalog-group-action catalog-group-add"
                                        type="button"
                                        on:click=move |_| create_in_bu(group_bu)
                                    >
                                        <svg class="icon" aria-hidden="true"><use href="#i-plus"></use></svg>
                                        "Produit"
                                    </button>
                                    {group_bu.map(|id| view! {
                                        <a
                                            class="catalog-group-action"
                                            href=Route::BusinessUnits { focus: Some(id) }.to_hash()
                                        >
                                            "Gérer"
                                            <svg class="icon icon-xs" aria-hidden="true"><use href="#i-chevron"></use></svg>
                                        </a>
                                    })}
                                </div>
                            </header>
                            <section class="catalog-grid">
                                {group.items.into_iter().map(product_card).collect_view()}
                            </section>
                        </section>
                    }
                }).collect_view()}
            </div>
        }
        .into_any()
    };

    view! {
        <main class="page catalog-page">
            <header class="catalog-head">
                <div class="catalog-head-main">
                    <p class="catalog-eyebrow">"Portefeuille de produits"</p>
                    <h1>"Produits"</h1>
                    <p class="catalog-count">
                        <span><strong>{total}</strong>{" "}{if total > 1 { "produits" } else { "produit" }}</span>
                        {if is_empty {
                            view! {
                                <span class="catalog-count-sep" aria-hidden="true">"·"</span>
                                <span>"Portefeuille vide"</span>
                            }.into_any()
                        } else {
                            view! {
                                {(active > 0).then(|| view! {
                                    <span class="catalog-count-sep" aria-hidden="true">"·"</span>
                                    <span><strong>{filtered}</strong>{" "}{if filtered == 1 { "affiché" } else { "affichés" }}</span>
                                    <span class="catalog-count-sep" aria-hidden="true">"·"</span>
                                    <span class="catalog-count-active">
                                        {plural(active, "filtre actif", "filtres actifs")}
                                    </span>
                                })}
                            }.into_any()
                        }}
                    </p>
                </div>
                <div class="catalog-actions">
                    <a class="btn catalog-map-btn" href="#/map">
                        <svg class="icon" aria-hidden="true"><use href="#i-map"></use></svg>
                        "Carte de l'entreprise"
                    </a>
                    <div class="quick-create">
                        <button
                            class="btn primary catalog-create-btn"
                            type="button"
                            aria-haspopup="menu"
                            aria-controls="catalog-create-menu"
                            aria-expanded=move || create_menu_open.get().to_string()
                            on:click=move |_| create_menu_open.update(|open| *open = !*open)
                        >
                            <svg class="icon" aria-hidden="true"><use href="#i-plus"></use></svg>
                            "Créer"
                            <svg class="icon icon-xs" aria-hidden="true"><use href="#i-chevron"></use></svg>
                        </button>
                        {move || create_menu_open.get().then(|| view! {
                            <div class="quick-create-menu" id="catalog-create-menu" role="menu">
                                <button type="button" role="menuitem" on:click=move |_| choose(CreateKind::Product)>
                                    "Produit"
                                </button>
                                <button type="button" role="menuitem" on:click=move |_| choose(CreateKind::BusinessUnit)>
                                    "Business unit"
                                </button>
                                <button type="button" role="menuitem" on:click=move |_| choose(CreateKind::Team)>
                                    "Équipe"
                                </button>
                                <button type="button" role="menuitem" on:click=move |_| choose(CreateKind::ValueStream)>
                                    "Value stream"
                                </button>
                                <button type="button" role="menuitem" on:click=move |_| choose(CreateKind::Capability)>
                                    "Capacité"
                                </button>
                                <button type="button" role="menuitem" on:click=move |_| choose(CreateKind::Application)>
                                    "Application"
                                </button>
                                <button type="button" role="menuitem" on:click=move |_| choose(CreateKind::Node)>
                                    "Nœud"
                                </button>
                                <button type="button" role="menuitem" on:click=move |_| choose(CreateKind::Interface)>
                                    "Interface"
                                </button>
                                <a class="quick-create-manage" href="#/business-units">
                                    "Gérer les business units"
                                </a>
                            </div>
                        })}
                    </div>
                </div>
            </header>

            {(!is_empty).then(|| view! {
                <section class="catalog-filters" aria-label="Filtres produits">
                    <div class="catalog-filters-bar">
                        <div class="catalog-filters-main">
                        <label class="catalog-search">
                            <span class="sr-only">"Rechercher un produit"</span>
                            <svg class="catalog-search-icon" aria-hidden="true"><use href="#i-search"></use></svg>
                            <input
                                type="search"
                                placeholder="Rechercher un produit, une équipe…"
                                prop:value=query.search.clone()
                                on:change=move |ev| {
                                    let value = input_value(&ev);
                                    let mut next = query_search.clone();
                                    next.search = value;
                                    app.navigate(Route::Products(next));
                                }
                            />
                            <kbd class="catalog-search-kbd">"Ctrl K"</kbd>
                        </label>

                        <label class="catalog-facet">
                            <span class="catalog-facet-label">"Business unit"</span>
                            <select
                                aria-label="Business unit"
                                on:change=move |ev| {
                                    let value = input_value(&ev);
                                    let bu = parse_object_id(&value);
                                    app.context_bu.set(bu);
                                    let mut next = query_bu.clone();
                                    next.business_unit_ids = bu.into_iter().collect();
                                    app.navigate(Route::Products(next));
                                }
                            >
                                <option value="" selected=query.business_unit_ids.is_empty()>"Toutes"</option>
                                {business_units.into_iter().map(|(id, label)| {
                                    let selected = query.business_unit_ids.first().map(|value| value.to_string()).as_deref() == Some(id.as_str());
                                    view! { <option value=id selected=selected>{label}</option> }
                                }).collect_view()}
                            </select>
                        </label>

                        <label class="catalog-facet">
                            <span class="catalog-facet-label">"Équipe"</span>
                            <select
                                aria-label="Équipe"
                                on:change=move |ev| {
                                    let value = input_value(&ev);
                                    let mut next = query_team.clone();
                                    next.team_ids = parse_object_id(&value).into_iter().collect();
                                    app.navigate(Route::Products(next));
                                }
                            >
                                <option value="" selected=query.team_ids.is_empty()>"Toutes"</option>
                                {teams.into_iter().map(|(id, label)| {
                                    let selected = query.team_ids.first().map(|value| value.to_string()).as_deref() == Some(id.as_str());
                                    view! { <option value=id selected=selected>{label}</option> }
                                }).collect_view()}
                            </select>
                        </label>

                        <label class="catalog-facet">
                            <span class="catalog-facet-label">"Type"</span>
                            <select
                                aria-label="Type de produit"
                                on:change=move |ev| {
                                    let value = input_value(&ev);
                                    let mut next = query_kind.clone();
                                    next.kinds = ProductKind::parse(&value).into_iter().collect();
                                    app.navigate(Route::Products(next));
                                }
                            >
                                <option value="" selected=query.kinds.is_empty()>"Tous"</option>
                                {ProductKind::ALL.iter().map(|value| view! {
                                    <option value=(*value).as_str() selected=query.kinds.contains(value)>
                                        {(*value).label()}
                                    </option>
                                }).collect_view()}
                            </select>
                        </label>

                        <button
                            class="catalog-filters-toggle"
                            type="button"
                            aria-expanded=move || filters_open.get().to_string()
                            aria-controls="catalog-advanced-filters"
                            on:click=move |_| filters_open.update(|open| *open = !*open)
                        >
                            <svg class="icon" aria-hidden="true"><use href="#i-sliders"></use></svg>
                            "Filtres"
                            {(active > 0).then(|| view! {
                                <span class="catalog-filters-count">{active}</span>
                            })}
                        </button>

                        <label class="catalog-sort">
                            <span>"Tri"</span>
                            <select
                                aria-label="Trier les produits"
                                on:change=move |ev| {
                                    let value = input_value(&ev);
                                    let mut next = query_sort.clone();
                                    next.sort = ProductSort::parse(&value).unwrap_or_default();
                                    app.navigate(Route::Products(next));
                                }
                            >
                                {ProductSort::ALL.iter().map(|value| view! {
                                    <option value=(*value).as_str() selected=query.sort == *value>
                                        {(*value).label()}
                                    </option>
                                }).collect_view()}
                            </select>
                        </label>
                        </div>
                    </div>

                    <div
                        class="catalog-advanced"
                        class:open=move || filters_open.get()
                        id="catalog-advanced-filters"
                    >
                        <label class="catalog-filter">
                            <span>"Cycle de vie"</span>
                            <select
                                on:change=move |ev| {
                                    let value = input_value(&ev);
                                    let mut next = query_lifecycle.clone();
                                    next.lifecycles = LifecycleState::parse(&value).into_iter().collect();
                                    app.navigate(Route::Products(next));
                                }
                            >
                                <option value="" selected=query.lifecycles.is_empty()>"Tous les cycles"</option>
                                {LifecycleState::ALL.iter().map(|value| view! {
                                    <option value=(*value).as_str() selected=query.lifecycles.contains(value)>
                                        {(*value).label()}
                                    </option>
                                }).collect_view()}
                            </select>
                        </label>

                        <label class="catalog-filter">
                            <span>"Criticité"</span>
                            <select
                                on:change=move |ev| {
                                    let value = input_value(&ev);
                                    let mut next = query_criticality.clone();
                                    next.criticalities = Criticality::parse(&value).into_iter().collect();
                                    app.navigate(Route::Products(next));
                                }
                            >
                                <option value="" selected=query.criticalities.is_empty()>"Toutes"</option>
                                {Criticality::ALL.iter().map(|value| view! {
                                    <option value=(*value).as_str() selected=query.criticalities.contains(value)>
                                        {(*value).label()}
                                    </option>
                                }).collect_view()}
                            </select>
                        </label>

                        <label class="catalog-filter">
                            <span>"Domaine métier"</span>
                            <select
                                on:change=move |ev| {
                                    let value = input_value(&ev);
                                    let domain = parse_object_id(&value);
                                    app.context_domain.set(domain);
                                    let mut next = query_domain.clone();
                                    next.business_domain_ids = domain.into_iter().collect();
                                    app.navigate(Route::Products(next));
                                }
                            >
                                <option value="" selected=query.business_domain_ids.is_empty()>"Tous les domaines"</option>
                                {domains.into_iter().map(|(id, label)| {
                                    let selected = query.business_domain_ids.first().map(|value| value.to_string()).as_deref() == Some(id.as_str());
                                    view! { <option value=id selected=selected>{label}</option> }
                                }).collect_view()}
                            </select>
                        </label>

                        <label class="catalog-filter">
                            <span>"Value stream"</span>
                            <select
                                on:change=move |ev| {
                                    let value = input_value(&ev);
                                    let mut next = query_stream.clone();
                                    next.value_stream_ids = parse_object_id(&value).into_iter().collect();
                                    app.navigate(Route::Products(next));
                                }
                            >
                                <option value="" selected=query.value_stream_ids.is_empty()>"Tous les value streams"</option>
                                {value_streams.into_iter().map(|(id, label)| {
                                    let selected = query.value_stream_ids.first().map(|value| value.to_string()).as_deref() == Some(id.as_str());
                                    view! { <option value=id selected=selected>{label}</option> }
                                }).collect_view()}
                            </select>
                        </label>

                        <label class="catalog-filter">
                            <span>"Capacité"</span>
                            <select
                                on:change=move |ev| {
                                    let value = input_value(&ev);
                                    let mut next = query_capability.clone();
                                    next.capability_ids = parse_object_id(&value).into_iter().collect();
                                    app.navigate(Route::Products(next));
                                }
                            >
                                <option value="" selected=query.capability_ids.is_empty()>"Toutes les capacités"</option>
                                {capabilities.into_iter().map(|(id, label)| {
                                    let selected = query.capability_ids.first().map(|value| value.to_string()).as_deref() == Some(id.as_str());
                                    view! { <option value=id selected=selected>{label}</option> }
                                }).collect_view()}
                            </select>
                        </label>

                        <label class="catalog-filter">
                            <span>"Application"</span>
                            <select
                                on:change=move |ev| {
                                    let value = input_value(&ev);
                                    let mut next = query_application.clone();
                                    next.application_ids = parse_object_id(&value).into_iter().collect();
                                    app.navigate(Route::Products(next));
                                }
                            >
                                <option value="" selected=query.application_ids.is_empty()>"Toutes les applications"</option>
                                {applications.into_iter().map(|(id, label)| {
                                    let selected = query.application_ids.first().map(|value| value.to_string()).as_deref() == Some(id.as_str());
                                    view! { <option value=id selected=selected>{label}</option> }
                                }).collect_view()}
                            </select>
                        </label>

                        <label class="catalog-filter">
                            <span>"Niveau d'interface"</span>
                            <select
                                on:change=move |ev| {
                                    let value = input_value(&ev);
                                    let mut next = query_level.clone();
                                    next.interface_levels = InterfaceLevel::parse(&value).into_iter().collect();
                                    app.navigate(Route::Products(next));
                                }
                            >
                                <option value="" selected=query.interface_levels.is_empty()>"Tous les niveaux"</option>
                                {InterfaceLevel::ALL.iter().map(|value| view! {
                                    <option value=(*value).as_str() selected=query.interface_levels.contains(value)>
                                        {(*value).label()}
                                    </option>
                                }).collect_view()}
                            </select>
                        </label>

                        <label class="catalog-filter">
                            <span>"Exposition"</span>
                            <select
                                on:change=move |ev| {
                                    let value = input_value(&ev);
                                    let mut next = query_exposure.clone();
                                    next.exposures = InterfaceExposure::parse(&value).into_iter().collect();
                                    app.navigate(Route::Products(next));
                                }
                            >
                                <option value="" selected=query.exposures.is_empty()>"Toutes les expositions"</option>
                                {InterfaceExposure::ALL.iter().map(|value| view! {
                                    <option value=(*value).as_str() selected=query.exposures.contains(value)>
                                        {(*value).label()}
                                    </option>
                                }).collect_view()}
                            </select>
                        </label>

                        <label class="catalog-filter">
                            <span>"À compléter"</span>
                            <select
                                on:change=move |ev| {
                                    let value = input_value(&ev);
                                    let mut next = query_gap.clone();
                                    next.gaps = ProductGap::parse(&value).into_iter().collect();
                                    app.navigate(Route::Products(next));
                                }
                            >
                                <option value="" selected=query.gaps.is_empty()>"Aucun filtre de complétude"</option>
                                {ProductGap::ALL.iter().map(|value| view! {
                                    <option value=(*value).as_str() selected=query.gaps.contains(value)>
                                        {(*value).label()}
                                    </option>
                                }).collect_view()}
                            </select>
                        </label>
                    </div>

                    {(!chips.is_empty()).then(|| view! {
                        <div class="catalog-chips" aria-label="Filtres actifs">
                            {chips}
                            <a
                                class="catalog-chips-reset"
                                href="#/products"
                                on:click=move |_| {
                                    app.context_bu.set(None);
                                    app.context_domain.set(None);
                                }
                            >"Réinitialiser"</a>
                        </div>
                    })}
                </section>
            })}

            {body}

            <CreateTray app=app open=open kind=kind business_unit=create_bu />
        </main>
    }
}

/// Construit un bouton de filtre actif, retirable d'un seul geste.
fn filter_chip(label: String, remove: impl FnMut(web_sys::MouseEvent) + 'static) -> AnyView {
    view! {
        <button
            class="filter-chip"
            type="button"
            title="Retirer ce filtre"
            on:click=remove
        >
            {label}
            <span class="filter-chip-x" aria-hidden="true">"×"</span>
        </button>
    }
    .into_any()
}

fn lookup_names(ids: &[ObjectId], lookup: &[(ObjectId, String)]) -> String {
    ids.iter()
        .map(|id| {
            lookup
                .iter()
                .find(|(candidate, _)| candidate == id)
                .map(|(_, name)| name.clone())
                .unwrap_or_else(|| id.to_string())
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn short(value: &str, max: usize) -> String {
    let trimmed = value.trim();
    if trimmed.chars().count() <= max {
        trimmed.to_string()
    } else {
        format!("{}…", trimmed.chars().take(max).collect::<String>())
    }
}

#[allow(clippy::too_many_arguments)]
fn active_filter_chips(
    app: App,
    query: &ProductQuery,
    team_lookup: &[(ObjectId, String)],
    bu_lookup: &[(ObjectId, String)],
    domain_lookup: &[(ObjectId, String)],
    stream_lookup: &[(ObjectId, String)],
    capability_lookup: &[(ObjectId, String)],
    application_lookup: &[(ObjectId, String)],
) -> Vec<AnyView> {
    let mut chips = Vec::new();

    if !query.search.trim().is_empty() {
        let mut next = query.clone();
        next.search.clear();
        chips.push(filter_chip(
            format!("Recherche : « {} »", short(&query.search, 32)),
            move |_| app.navigate(Route::Products(next.clone())),
        ));
    }
    if !query.team_ids.is_empty() {
        let mut next = query.clone();
        next.team_ids.clear();
        chips.push(filter_chip(
            format!("Équipe : {}", lookup_names(&query.team_ids, team_lookup)),
            move |_| app.navigate(Route::Products(next.clone())),
        ));
    }
    if !query.business_unit_ids.is_empty() {
        let mut next = query.clone();
        next.business_unit_ids.clear();
        chips.push(filter_chip(
            format!(
                "Business unit : {}",
                lookup_names(&query.business_unit_ids, bu_lookup)
            ),
            move |_| {
                app.context_bu.set(None);
                app.navigate(Route::Products(next.clone()));
            },
        ));
    }
    if !query.business_domain_ids.is_empty() {
        let mut next = query.clone();
        next.business_domain_ids.clear();
        chips.push(filter_chip(
            format!(
                "Domaine : {}",
                lookup_names(&query.business_domain_ids, domain_lookup)
            ),
            move |_| {
                app.context_domain.set(None);
                app.navigate(Route::Products(next.clone()));
            },
        ));
    }
    if !query.kinds.is_empty() {
        let mut next = query.clone();
        next.kinds.clear();
        chips.push(filter_chip(
            format!(
                "Type : {}",
                query
                    .kinds
                    .iter()
                    .map(|value| value.label())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            move |_| app.navigate(Route::Products(next.clone())),
        ));
    }
    if !query.lifecycles.is_empty() {
        let mut next = query.clone();
        next.lifecycles.clear();
        chips.push(filter_chip(
            format!(
                "Cycle de vie : {}",
                query
                    .lifecycles
                    .iter()
                    .map(|value| value.label())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            move |_| app.navigate(Route::Products(next.clone())),
        ));
    }
    if !query.criticalities.is_empty() {
        let mut next = query.clone();
        next.criticalities.clear();
        chips.push(filter_chip(
            format!(
                "Criticité : {}",
                query
                    .criticalities
                    .iter()
                    .map(|value| value.label())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            move |_| app.navigate(Route::Products(next.clone())),
        ));
    }
    if !query.value_stream_ids.is_empty() {
        let mut next = query.clone();
        next.value_stream_ids.clear();
        chips.push(filter_chip(
            format!(
                "Value stream : {}",
                lookup_names(&query.value_stream_ids, stream_lookup)
            ),
            move |_| app.navigate(Route::Products(next.clone())),
        ));
    }
    if !query.capability_ids.is_empty() {
        let mut next = query.clone();
        next.capability_ids.clear();
        chips.push(filter_chip(
            format!(
                "Capacité : {}",
                lookup_names(&query.capability_ids, capability_lookup)
            ),
            move |_| app.navigate(Route::Products(next.clone())),
        ));
    }
    if !query.application_ids.is_empty() {
        let mut next = query.clone();
        next.application_ids.clear();
        chips.push(filter_chip(
            format!(
                "Application : {}",
                lookup_names(&query.application_ids, application_lookup)
            ),
            move |_| app.navigate(Route::Products(next.clone())),
        ));
    }
    if !query.interface_levels.is_empty() {
        let mut next = query.clone();
        next.interface_levels.clear();
        chips.push(filter_chip(
            format!(
                "Niveau d'interface : {}",
                query
                    .interface_levels
                    .iter()
                    .map(|value| value.label())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            move |_| app.navigate(Route::Products(next.clone())),
        ));
    }
    if !query.exposures.is_empty() {
        let mut next = query.clone();
        next.exposures.clear();
        chips.push(filter_chip(
            format!(
                "Exposition : {}",
                query
                    .exposures
                    .iter()
                    .map(|value| value.label())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            move |_| app.navigate(Route::Products(next.clone())),
        ));
    }
    if !query.gaps.is_empty() {
        let mut next = query.clone();
        next.gaps.clear();
        chips.push(filter_chip(
            format!(
                "À compléter : {}",
                query
                    .gaps
                    .iter()
                    .map(|value| value.label())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            move |_| app.navigate(Route::Products(next.clone())),
        ));
    }

    chips
}

fn catalog_onboarding(
    app: App,
    open: RwSignal<bool>,
    kind: RwSignal<CreateKind>,
    create_bu: RwSignal<Option<ObjectId>>,
) -> AnyView {
    view! {
        <section class="catalog-onboarding" aria-label="Premier produit">
            <div class="catalog-onboarding-copy">
                <span class="catalog-start-pill">
                    <span class="dot" aria-hidden="true"></span>
                    "Bien démarrer"
                </span>
                <h2>"Votre portefeuille est vide"</h2>
                <p class="catalog-onboarding-lede">
                    "Le produit est le point d'entrée de votre carte. Il relie une équipe, des capacités, des applications et des interfaces. Créez le premier, puis rattachez-lui son équipe responsable."
                </p>
                <div class="catalog-onboarding-actions">
                    <button
                        class="btn primary btn-large"
                        type="button"
                        on:click=move |_| {
                            create_bu.set(None);
                            kind.set(CreateKind::Product);
                            open.set(true);
                        }
                    >
                        <svg class="icon" aria-hidden="true"><use href="#i-plus"></use></svg>
                        "Créer votre premier produit"
                    </button>
                    <button
                        class="btn btn-large"
                        type="button"
                        on:click=move |_| {
                            match app.run(repo().load_demo_map()) {
                                Some(true) => app.notify("Référentiel d'exemple chargé : explorez le portefeuille, puis remplacez-le par vos produits."),
                                Some(false) => app.notify("Le référentiel contient déjà des objets : l'exemple n'a pas été chargé."),
                                None => {}
                            }
                        }
                    >
                        "Charger le référentiel d'exemple"
                    </button>
                </div>
                <a class="catalog-onboarding-link" href="#/map">
                    "Explorer la carte"
                    <svg class="icon icon-xs" aria-hidden="true"><use href="#i-arrow"></use></svg>
                </a>
                <p class="catalog-onboarding-note">
                    <svg class="icon icon-xs" aria-hidden="true"><use href="#i-lock"></use></svg>
                    "L'exemple reste local · Vous pourrez ajouter d'autres produits à tout moment."
                </p>
            </div>

            <div class="catalog-onboarding-visual" aria-hidden="true">
                <svg class="catalog-onboarding-wires" viewBox="0 0 520 400" preserveAspectRatio="none">
                    <path d="M260 94v63M260 243v67M138 200h26M356 200h26" fill="none" stroke="currentColor" stroke-width="1.3" stroke-dasharray="4 4"></path>
                </svg>
                <span class="catalog-onboarding-sat onboarding-sat-top">
                    <svg class="icon icon-xs" aria-hidden="true"><use href="#i-users"></use></svg>
                    "Équipe"
                </span>
                <span class="catalog-onboarding-sat onboarding-sat-left">
                    <svg class="icon icon-xs" aria-hidden="true"><use href="#i-layers"></use></svg>
                    "Capacités"
                </span>
                <span class="catalog-onboarding-sat onboarding-sat-right">
                    <svg class="icon icon-xs" aria-hidden="true"><use href="#i-grid"></use></svg>
                    "Applications"
                </span>
                <span class="catalog-onboarding-sat onboarding-sat-bottom">
                    <svg class="icon icon-xs" aria-hidden="true"><use href="#i-plug"></use></svg>
                    "Interfaces"
                </span>
                <div class="catalog-onboarding-ghost">
                    <span class="catalog-onboarding-ghost-plus">
                        <svg class="icon" aria-hidden="true"><use href="#i-plus"></use></svg>
                    </span>
                    <div>
                        <strong>"Votre premier produit"</strong>
                        <span>"Nom · Type · Criticité"</span>
                    </div>
                </div>
            </div>
        </section>

        <section class="catalog-start-steps" aria-label="Premiers pas">
            <div class="catalog-start-step">
                <span class="catalog-step-num">"1"</span>
                <div>
                    <strong>"Créer le produit"</strong>
                    <span>"Nom, type, cycle de vie et criticité."</span>
                </div>
            </div>
            <div class="catalog-start-step">
                <span class="catalog-step-num">"2"</span>
                <div>
                    <strong>"Rattacher l'équipe"</strong>
                    <span>"Qui est accountable du produit."</span>
                </div>
            </div>
            <div class="catalog-start-step">
                <span class="catalog-step-num">"3"</span>
                <div>
                    <strong>"Explorer la carte"</strong>
                    <span>"Capacités, applications et interfaces."</span>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn catalog_no_result(app: App) -> AnyView {
    view! {
        <section class="catalog-no-result" aria-label="Aucun produit">
            <span class="catalog-no-result-icon" aria-hidden="true">
                <svg class="icon" aria-hidden="true"><use href="#i-search"></use></svg>
            </span>
            <h2>"Aucun produit ne correspond à ces filtres."</h2>
            <p class="muted">"Élargissez un critère ou repartez du portefeuille complet."</p>
            <a
                class="btn primary"
                href="#/products"
                on:click=move |_| {
                    app.context_bu.set(None);
                    app.context_domain.set(None);
                }
            >"Réinitialiser les filtres"</a>
        </section>
    }
    .into_any()
}

fn product_card(card: ProductCard) -> AnyView {
    let href = Route::Product { id: card.id }.to_hash();
    let map = Route::Map(
        MapQuery::map_default()
            .at_scope(MapScope::product(card.id))
            .level(MapLevel::Product),
    )
    .to_hash();
    let no_team = card.team_name.is_none();
    let no_stream = card.value_stream_name.is_none();
    let team = card
        .team_name
        .clone()
        .unwrap_or_else(|| "Sans équipe".into());
    let stream = card
        .value_stream_name
        .clone()
        .unwrap_or_else(|| "Sans value stream".into());
    let stream_icon = if no_stream { "#i-alert" } else { "#i-route" };
    let other_gaps = card
        .gaps
        .iter()
        .copied()
        .filter(|gap| !matches!(gap, ProductGap::NoTeam | ProductGap::NoValueStream))
        .map(|gap| gap.label())
        .collect::<Vec<_>>();
    let total_interfaces = card.exposed_interface_count + card.consumed_interface_count;
    let capability_word = if card.capability_count > 1 {
        "capacités"
    } else {
        "capacité"
    };
    let application_word = if card.application_count > 1 {
        "applications"
    } else {
        "application"
    };
    let interface_word = if total_interfaces > 1 {
        "interfaces"
    } else {
        "interface"
    };
    let interface_title = format!(
        "{} exposée(s) · {} consommée(s)",
        card.exposed_interface_count, card.consumed_interface_count
    );

    view! {
        <article class="product-card">
            <a class="product-card-main" href=href.clone()>
                <header class="product-card-head">
                    <h2>{card.name.clone()}</h2>
                </header>
                <div class="product-card-tags">
                    <span class=kind_tag(card.kind)>{card.kind.label()}</span>
                    <span class=lifecycle_tag(card.lifecycle)>
                        <span class="tag-dot" aria-hidden="true"></span>
                        {card.lifecycle.label()}
                    </span>
                    <span class=criticality_tag(card.criticality)>
                        {card.criticality.label()}
                    </span>
                    {(card.anomaly_count > 0).then(|| view! {
                        <span class="product-card-signal">
                            <svg class="icon icon-xs" aria-hidden="true"><use href="#i-alert"></use></svg>
                            {plural(card.anomaly_count, "signal", "signaux")}
                        </span>
                    })}
                </div>
                <div class="product-card-rule"></div>
                <div class="product-card-meta">
                    <div class="product-card-meta-row" class:missing=no_team>
                        <svg class="icon icon-xs" aria-hidden="true"><use href="#i-users"></use></svg>
                        <span class="product-card-meta-key">"Équipe"</span>
                        <span class="product-card-meta-val">{team}</span>
                    </div>
                    <div class="product-card-meta-row" class:missing=no_stream>
                        <svg class="icon icon-xs" aria-hidden="true"><use href=stream_icon></use></svg>
                        <span class="product-card-meta-key">"Value stream"</span>
                        <span class="product-card-meta-val">{stream}</span>
                    </div>
                </div>
                {(!card.value_proposition.trim().is_empty()).then(|| view! {
                    <p class="product-card-value">{card.value_proposition.clone()}</p>
                })}
                {(!other_gaps.is_empty()).then(|| view! {
                    <p class="product-card-gaps">
                        <svg class="icon icon-xs" aria-hidden="true"><use href="#i-alert"></use></svg>
                        "À compléter : " {other_gaps.join(" · ")}
                    </p>
                })}
            </a>
            <footer class="product-card-foot">
                <div class="product-card-stats">
                    <span><strong>{card.capability_count}</strong> " " {capability_word}</span>
                    <span class="product-card-stats-sep" aria-hidden="true">"·"</span>
                    <span><strong>{card.application_count}</strong> " " {application_word}</span>
                    <span class="product-card-stats-sep" aria-hidden="true">"·"</span>
                    <span title=interface_title><strong>{total_interfaces}</strong> " " {interface_word}</span>
                </div>
                <div class="product-card-links">
                    <a
                        class="product-card-map"
                        href=map
                        title="Voir sur la carte"
                        aria-label="Voir sur la carte"
                    >
                        <svg class="icon icon-xs" aria-hidden="true"><use href="#i-map"></use></svg>
                        "Carte"
                    </a>
                    <a class="product-card-open" href=href>
                        "Ouvrir"
                        <svg class="icon icon-xs" aria-hidden="true"><use href="#i-arrow"></use></svg>
                    </a>
                </div>
            </footer>
        </article>
    }
    .into_any()
}

fn group_dot(id: Option<ObjectId>) -> &'static str {
    match id {
        Some(id) => {
            let hash = id
                .as_str()
                .bytes()
                .fold(0usize, |acc, byte| acc.wrapping_add(byte as usize));
            GROUP_DOTS[hash % GROUP_DOTS.len()]
        }
        None => "var(--muted)",
    }
}

fn kind_tag(kind: ProductKind) -> &'static str {
    match kind {
        ProductKind::Customer => "tag tag-kind-customer",
        ProductKind::Internal => "tag tag-kind-internal",
        ProductKind::Platform => "tag tag-kind-platform",
        ProductKind::Data => "tag tag-kind-data",
        ProductKind::Partner => "tag tag-kind-partner",
    }
}

fn lifecycle_tag(state: LifecycleState) -> &'static str {
    match state {
        LifecycleState::Idea => "tag tag-lifecycle-idea",
        LifecycleState::Discovery => "tag tag-lifecycle-discovery",
        LifecycleState::Build => "tag tag-lifecycle-build",
        LifecycleState::Run => "tag tag-lifecycle-run",
        LifecycleState::Sunset => "tag tag-lifecycle-sunset",
        LifecycleState::Retired => "tag tag-lifecycle-retired",
    }
}

fn criticality_tag(value: Criticality) -> &'static str {
    match value {
        Criticality::Critical => "tag tag-criticality-critical",
        Criticality::High => "tag tag-criticality-high",
        Criticality::Medium => "tag tag-criticality-medium",
        Criticality::Low => "tag tag-criticality-low",
    }
}

fn plural(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count <= 1 { one } else { many })
}
