//! Fiche d'une business unit — portail de lecture de l'unité d'organisation.
//!
//! La business unit regroupe les produits ; elle ne les possède pas. Cette page
//! rassemble les capacités, value streams, équipes, applications, interfaces,
//! informations, technologies, initiatives et décisions qui traversent les
//! produits de la business unit.

use crate::components::{EntityKind, FavoriteButton};
use crate::entity_help::{EntityHelp, EntityHelpTopic};
use crate::map::create::{BusinessUnitCreate, CreateMenu, CreateSection, ProductCreate};
use crate::router::Route;
use crate::state::{fmt_iso_date, repo, App};
use archifier_core::map::*;
use archifier_core::ObjectId;
use leptos::prelude::*;
use std::collections::BTreeSet;

#[component]
pub fn BusinessUnitHubPage(app: App, id: ObjectId) -> AnyView {
    let data = repo().map_data();
    let Some(domain) = data.domain(id).cloned() else {
        return view! {
            <main class="page">
                <h1>"Business unit introuvable"</h1>
                <p class="muted">"Cette business unit n'existe pas dans le référentiel."</p>
                <a class="btn" href="#/business-units">"Retour aux business units"</a>
            </main>
        }
        .into_any();
    };

    // La fiche business unit devient le contexte global.
    Effect::new(move |_| {
        if app.context_bu.get_untracked() != Some(id) {
            app.context_bu.set(Some(id));
        }
    });

    let domain_scope: BTreeSet<ObjectId> = std::iter::once(id)
        .chain(
            data.business_unit_descendants(id)
                .into_iter()
                .map(|unit| unit.id),
        )
        .collect();
    let products: Vec<&Product> = data
        .products
        .iter()
        .filter(|product| {
            product
                .business_unit_id
                .is_some_and(|unit| domain_scope.contains(&unit))
        })
        .filter(|product| {
            app.context_site
                .get()
                .is_none_or(|site| data.product_has_site(product, site))
        })
        .collect();
    let product_ids: BTreeSet<ObjectId> = products.iter().map(|product| product.id).collect();

    let mut capability_ids = BTreeSet::new();
    let mut value_stream_ids = BTreeSet::new();
    let mut team_ids = BTreeSet::new();
    let subdomain_ids: BTreeSet<ObjectId> = data
        .business_units
        .iter()
        .filter(|unit| unit.id != id && domain_scope.contains(&unit.id))
        .map(|unit| unit.id)
        .collect();
    let mut application_ids = BTreeSet::new();
    for product in &products {
        capability_ids.extend(product.capability_ids.iter().copied());
        value_stream_ids.extend(product.primary_value_stream_id);
        team_ids.extend(product.accountable_team_id);
        team_ids.extend(product.contributing_team_ids.iter().copied());
        application_ids.extend(product.application_ids.iter().copied());
    }

    let mut process_ids = BTreeSet::new();
    for stream_id in &value_stream_ids {
        for stage in data
            .stages
            .iter()
            .filter(|stage| stage.value_stream_id == *stream_id)
        {
            process_ids.extend(stage.process_ids.iter().copied());
        }
    }

    let mut node_ids = BTreeSet::new();
    let mut data_object_ids = BTreeSet::new();
    for application_id in &application_ids {
        if let Some(application) = data.application(*application_id) {
            node_ids.extend(application.node_ids.iter().copied());
            data_object_ids.extend(application.data_object_ids.iter().copied());
        }
    }

    let mut interface_ids = BTreeSet::new();
    for interface in &data.interfaces {
        if interface
            .provider_product_id
            .is_some_and(|product| product_ids.contains(&product))
            || application_ids.contains(&interface.provider_object_id)
        {
            interface_ids.insert(interface.id);
        }
    }
    for consumption in &data.consumptions {
        if product_ids.contains(&consumption.consumer_object_id)
            || application_ids.contains(&consumption.consumer_object_id)
        {
            if let Some(version) = data
                .versions
                .iter()
                .find(|version| version.id == consumption.interface_version_id)
            {
                interface_ids.insert(version.interface_id);
            }
        }
    }

    let reference = app.context_date.get();
    interface_ids.retain(|id| interface_active_on(&data, *id, &reference));

    let initiatives: Vec<&Initiative> = data
        .initiatives
        .iter()
        .filter(|initiative| {
            initiative
                .product_ids
                .iter()
                .any(|id| product_ids.contains(id))
                || initiative
                    .application_ids
                    .iter()
                    .any(|id| application_ids.contains(id))
                || initiative
                    .interface_ids
                    .iter()
                    .any(|id| interface_ids.contains(id))
        })
        .collect();

    let capabilities = link_items(
        capability_ids
            .iter()
            .filter_map(|id| {
                data.capability(*id).map(|capability| {
                    (
                        Route::Capability { id: *id }.to_hash(),
                        capability.name.clone(),
                    )
                })
            })
            .collect(),
    );
    let value_streams = link_items(
        value_stream_ids
            .iter()
            .filter_map(|id| {
                data.value_stream(*id).map(|stream| {
                    (
                        Route::ValueStream { id: *id }.to_hash(),
                        stream.name.clone(),
                    )
                })
            })
            .collect(),
    );
    let business_units = link_items(
        subdomain_ids
            .iter()
            .filter_map(|id| {
                data.business_unit(*id)
                    .map(|unit| (Route::BusinessUnit { id: *id }.to_hash(), unit.name.clone()))
            })
            .collect(),
    );
    let teams = link_items(
        team_ids
            .iter()
            .filter_map(|id| {
                data.team(*id)
                    .map(|team| (Route::Team { id: *id }.to_hash(), team.name.clone()))
            })
            .collect(),
    );
    let applications = link_items(
        application_ids
            .iter()
            .filter_map(|id| {
                data.application(*id).map(|application| {
                    (
                        Route::Application { id: *id }.to_hash(),
                        application.name.clone(),
                    )
                })
            })
            .collect(),
    );
    let interfaces = link_items(
        interface_ids
            .iter()
            .filter_map(|id| {
                data.interface(*id).map(|interface| {
                    (
                        Route::MapInterface { id: *id }.to_hash(),
                        interface.name.clone(),
                    )
                })
            })
            .collect(),
    );
    let nodes = link_items(
        node_ids
            .iter()
            .filter_map(|id| {
                data.node(*id).map(|node| {
                    (
                        Route::Infrastructure { id: *id }.to_hash(),
                        node.name.clone(),
                    )
                })
            })
            .collect(),
    );
    let process_items = reference_items(&process_ids);
    let process_count = process_items.len();
    let processes = link_items(process_items);
    let information_items = reference_items(&data_object_ids);
    let information_count = information_items.len();
    let information = link_items(information_items);

    let capability_count = capability_ids.len();
    let application_count = application_ids.len();
    let subdomain_count = subdomain_ids.len();
    let interface_count = interface_ids.len();

    let organisation_body = view! {
        <div class="domain-hub-group">
            <span class="domain-hub-group-label">"Sous-unités"</span>
            {business_units}
        </div>
        <div class="domain-hub-group">
            <span class="domain-hub-group-label">"Équipes"</span>
            {teams}
        </div>
    }
    .into_any();

    let initiative_count = initiatives.len();
    let roadmap_body = if initiatives.is_empty() {
        view! {
            <p class="empty domain-hub-empty">"Aucune initiative de transformation rattachée."</p>
        }
        .into_any()
    } else {
        view! {
            <ul class="domain-hub-initiative-list">
                {initiatives.into_iter().map(|initiative| view! {
                    <li>
                        <strong>{initiative.name.clone()}</strong>
                        <span>
                            {initiative.kind.label()}
                            {" · "}
                            {initiative.start.clone()}
                            {initiative.end.clone().map(|end| format!(" → {end}")).unwrap_or_default()}
                        </span>
                    </li>
                }).collect_view()}
            </ul>
        }
        .into_any()
    };

    let decisions_body = view! {
        <p class="empty domain-hub-empty">
            "Aucune décision d'architecture rattachée à cette business unit dans le référentiel."
        </p>
    }
    .into_any();

    let product_rows = if products.is_empty() {
        view! {
            <p class="empty domain-hub-empty">"Aucun produit rattaché à cette business unit."</p>
        }
        .into_any()
    } else {
        view! {
            <div class="domain-hub-product-list">
                {products.iter().map(|product| {
                    let team = product
                        .accountable_team_id
                        .and_then(|team_id| data.team(team_id))
                        .map(|team| team.name.clone())
                        .unwrap_or_else(|| "Sans équipe".into());
                    view! {
                        <a class="domain-hub-product" href=Route::Product { id: product.id }.to_hash()>
                            <span>
                                <strong>{product.name.clone()}</strong>
                                <small>{format!("{} · {} · {}", team, product.lifecycle.label(), product.criticality.label())}</small>
                            </span>
                            <span class="domain-hub-product-meta">
                                {plural(product.capability_ids.len(), "capacité", "capacités")}
                                {" · "}
                                {plural(product.application_ids.len(), "application", "applications")}
                            </span>
                        </a>
                    }
                }).collect_view()}
            </div>
        }
        .into_any()
    };

    view! {
        <main class="page domain-hub-page">
            <header class="domain-hub-head">
                <nav class="map-breadcrumb" aria-label="Fil d'Ariane">
                    <a href="#/">"Enterprise"</a><span>"›"</span>
                    <a href="#/business-units">"Business units"</a><span>"›"</span>
                    <span aria-current="page">{domain.name.clone()}</span>
                </nav>
                <div class="entity-title domain-hub-title">
                    <div>
                        <EntityKind label="Business unit" icon="#i-sitemap" tone="tone-violet" />
                        <div class="entity-name-row">
                            <h1>{domain.name.clone()}</h1>
                            <EntityHelp topic=EntityHelpTopic::BusinessUnit />
                        </div>
                        <p class="domain-hub-description">
                            {if domain.description.trim().is_empty() {
                                "Description de la business unit à documenter.".into()
                            } else {
                                domain.description.clone()
                            }}
                        </p>
                        <div class="domain-hub-stats">
                            <span class="domain-hub-stat"><strong>{products.len()}</strong> {word(products.len(), "produit", "produits")}</span>
                            <span class="domain-hub-stat"><strong>{capability_count}</strong> {word(capability_count, "capacité", "capacités")}</span>
                            <span class="domain-hub-stat"><strong>{application_count}</strong> {word(application_count, "application", "applications")}</span>
                            <span class="domain-hub-stat"><strong>{subdomain_count}</strong> {word(subdomain_count, "sous-unité", "sous-unités")}</span>
                            <span class="domain-hub-stat"><strong>{interface_count}</strong> {word(interface_count, "interface", "interfaces")}</span>
                        </div>
                        <p class="domain-hub-note muted">
                            "Une business unit est une unité d'organisation : elle regroupe les produits et les équipes. La responsabilité produit reste portée par l'équipe accountable."
                        </p>
                        {app.context_bu.get().and_then(|bu| data.business_unit(bu)).map(|unit| view! {
                            <span class="domain-hub-context">
                                {format!("Contexte : {} · {}", unit.name, fmt_iso_date(&reference))}
                            </span>
                        })}
                    </div>
                    <div class="actions">
                        <FavoriteButton app=app id=id />
                        <a class="btn" href="#/map">"Carte de l'entreprise"</a>
                        <a class="btn" href="#/explore?type=product">"Voir les produits"</a>
                    </div>
                </div>
            </header>

            <section class="domain-hub-grid" aria-label="Lecture de la business unit">
                {hub_card(
                    "Capabilités",
                    plural(capability_count, "capacité", "capacités"),
                    "#i-layers",
                    "tone-blue",
                    capabilities,
                    Some(("Explorer les capacités", "#/library/capabilities")),
                )}
                {hub_card(
                    "Value streams",
                    plural(value_stream_ids.len(), "value stream", "value streams"),
                    "#i-route",
                    "tone-teal",
                    value_streams,
                    Some(("Explorer les value streams", "#/library/value-streams")),
                )}
                {hub_card(
                    "Organisation",
                    format!("{} · {}", plural(subdomain_count, "sous-unité", "sous-unités"), plural(team_ids.len(), "équipe", "équipes")),
                    "#i-sitemap",
                    "tone-violet",
                    organisation_body,
                    Some(("Gérer les business units", "#/business-units")),
                )}
                {hub_card(
                    "Applications",
                    plural(application_count, "application", "applications"),
                    "#i-grid",
                    "tone-orange",
                    applications,
                    Some(("Voir la carte applicative", "#/map")),
                )}
                {hub_card(
                    "Interfaces",
                    plural(interface_count, "interface", "interfaces"),
                    "#i-plug",
                    "tone-orange",
                    interfaces,
                    Some(("Explorer les interfaces", "#/library/interfaces")),
                )}
                {hub_card(
                    "Information",
                    plural(information_count, "objet de données", "objets de données"),
                    "#i-database",
                    "tone-teal",
                    information,
                    Some(("Explorer les objets", "#/library/objects")),
                )}
                {hub_card(
                    "Technology",
                    plural(node_ids.len(), "nœud", "nœuds"),
                    "#i-server",
                    "tone-slate",
                    nodes,
                    Some(("Voir l'infrastructure", "#/map")),
                )}
                {hub_card(
                    "Processus",
                    plural(process_count, "processus", "processus"),
                    "#i-process",
                    "tone-blue",
                    processes,
                    Some(("Explorer les processus", "#/library/objects")),
                )}
                {hub_card(
                    "Roadmap",
                    plural(initiative_count, "initiative", "initiatives"),
                    "#i-flag",
                    "tone-violet",
                    roadmap_body,
                    Some(("Voir les vues & stories", "#/library")),
                )}
                {hub_card(
                    "Décisions d'architecture",
                    "0 décision".to_string(),
                    "#i-check",
                    "tone-red",
                    decisions_body,
                    Some(("Voir les revues", "#/library/reviews")),
                )}
            </section>

            <div class="domain-hub-bottom">
                <section class="card domain-hub-products" aria-labelledby="domain-hub-products-title">
                    <header class="card-head domain-hub-card-head">
                        <h2 class="card-title" id="domain-hub-products-title">
                            <span class="card-icon tone-blue" aria-hidden="true">
                                <svg class="icon" aria-hidden="true"><use href="#i-product"></use></svg>
                            </span>
                            <span>"Produits de la business unit"</span>
                        </h2>
                        <span class="domain-hub-count">
                            {plural(products.len(), "produit", "produits")}
                        </span>
                    </header>
                    <div class="card-body">{product_rows}</div>
                </section>

                <div class="domain-hub-create">
                    <CreateMenu>
                        <CreateSection
                            title="Produit de la business unit".to_string()
                            description="Le produit est créé et rattaché à cette business unit.".to_string()
                        >
                            <ProductCreate app=app business_unit=id />
                        </CreateSection>
                        <CreateSection
                            title="Sous-unité".to_string()
                            description="La business unit est créée comme enfant de celle-ci.".to_string()
                        >
                            <BusinessUnitCreate app=app parent=id />
                        </CreateSection>
                    </CreateMenu>
                </div>
            </div>
        </main>
    }
    .into_any()
}

fn hub_card(
    title: &str,
    meta: String,
    icon: &'static str,
    tone: &'static str,
    body: AnyView,
    footer: Option<(&str, &str)>,
) -> AnyView {
    view! {
        <section class="card domain-hub-card">
            <header class="card-head domain-hub-card-head">
                <h2 class="card-title">
                    <span class=format!("card-icon {tone}") aria-hidden="true">
                        <svg class="icon" aria-hidden="true"><use href=icon></use></svg>
                    </span>
                    <span>{title.to_string()}</span>
                </h2>
                <span class="domain-hub-count">{meta}</span>
            </header>
            <div class="card-body">
                {body}
                {footer.map(|(label, href)| view! {
                    <a class="domain-hub-card-link" href=href.to_string()>{label.to_string()}</a>
                })}
            </div>
        </section>
    }
    .into_any()
}

fn link_items(items: Vec<(String, String)>) -> AnyView {
    if items.is_empty() {
        return view! {
            <p class="empty domain-hub-empty">"Aucun élément rattaché dans ce périmètre."</p>
        }
        .into_any();
    }
    let mut items = items;
    items.sort_by(|a, b| a.1.cmp(&b.1));
    view! {
        <ul class="detail-list">
            {items.into_iter().map(|(href, label)| view! {
                <li><a href=href>{label}</a></li>
            }).collect_view()}
        </ul>
    }
    .into_any()
}

fn reference_items(ids: &BTreeSet<ObjectId>) -> Vec<(String, String)> {
    ids.iter()
        .filter_map(|id| {
            repo()
                .object_ref(*id)
                .map(|object| (object.href, object.name))
        })
        .collect()
}

fn plural(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", word(count, one, many))
}

fn word<'a>(count: usize, one: &'a str, many: &'a str) -> &'a str {
    if count > 1 {
        many
    } else {
        one
    }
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
