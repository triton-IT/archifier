//! `#/explore` — annuaire multi-objets et espace personnel (Option B).
//!
//! La vue Produits est servie par le catalogue existant ; cette page rend les
//! autres types et la vue « Tous ». Elle ne crée aucun objet implicite et ne
//! remplace ni la Bibliothèque ni le Contrôle.

use crate::components::{ExplorerPersonal, ExplorerSavedViews, ExplorerTabs, FavoriteButton};
use crate::map::create::{CreateKind, CreateTray};
use crate::prefs;
use crate::router::Route;
use crate::state::{repo, App};
use archifier_core::catalog::{ExplorerObjectType, ExplorerQuery, ExplorerView};
use archifier_core::map::MapDataset;
use archifier_core::ObjectId;
use leptos::prelude::*;
use std::collections::BTreeSet;

#[derive(Clone)]
struct ExplorerItem {
    id: ObjectId,
    kind: ExplorerObjectType,
    name: String,
    subtitle: String,
    meta: Vec<String>,
    href: String,
}

fn object_href(kind: ExplorerObjectType, id: ObjectId) -> String {
    match kind {
        ExplorerObjectType::Product => format!("#/products/{id}"),
        ExplorerObjectType::ValueStream => format!("#/value-streams/{id}"),
        ExplorerObjectType::Capability => format!("#/capabilities/{id}"),
        ExplorerObjectType::Application => format!("#/applications/{id}"),
        ExplorerObjectType::Interface => format!("#/interfaces/{id}"),
        ExplorerObjectType::Team => format!("#/teams/{id}"),
        ExplorerObjectType::BusinessUnit => format!("#/business-units/{id}"),
        ExplorerObjectType::Infrastructure => format!("#/infrastructure/{id}"),
        ExplorerObjectType::All => "#/explore".into(),
    }
}

fn icon(kind: ExplorerObjectType) -> &'static str {
    match kind {
        ExplorerObjectType::Product => "#i-product",
        ExplorerObjectType::ValueStream => "#i-route",
        ExplorerObjectType::Capability => "#i-layers",
        ExplorerObjectType::Application => "#i-grid",
        ExplorerObjectType::Interface => "#i-plug",
        ExplorerObjectType::Team => "#i-users",
        ExplorerObjectType::BusinessUnit => "#i-sitemap",
        ExplorerObjectType::Infrastructure => "#i-server",
        ExplorerObjectType::All => "#i-search",
    }
}

fn collect_items(data: &MapDataset, kind: ExplorerObjectType) -> Vec<ExplorerItem> {
    let mut items = Vec::new();
    match kind {
        ExplorerObjectType::All => {
            for kind in ExplorerObjectType::ALL
                .iter()
                .copied()
                .filter(|kind| *kind != ExplorerObjectType::All)
            {
                items.extend(collect_items(data, kind));
            }
        }
        ExplorerObjectType::Product => {
            for product in &data.products {
                let team = product
                    .accountable_team_id
                    .and_then(|id| data.team(id))
                    .map(|team| team.name.clone())
                    .unwrap_or_else(|| "Sans équipe".into());
                items.push(ExplorerItem {
                    id: product.id,
                    kind,
                    name: product.name.clone(),
                    subtitle: format!("{} · {}", product.kind.label(), product.lifecycle.label()),
                    meta: vec![
                        team,
                        product.criticality.label().into(),
                        format!("{} capacit\u{00e9}s", product.capability_ids.len()),
                        format!("{} applications", product.application_ids.len()),
                    ],
                    href: object_href(kind, product.id),
                });
            }
        }
        ExplorerObjectType::ValueStream => {
            for stream in &data.value_streams {
                let owner = stream
                    .owner_team_id
                    .and_then(|id| data.team(id))
                    .map(|team| team.name.clone())
                    .unwrap_or_else(|| "Sans \u{00e9}quipe propri\u{00e9}taire".into());
                let stages = data
                    .stages
                    .iter()
                    .filter(|stage| stage.value_stream_id == stream.id)
                    .count();
                items.push(ExplorerItem {
                    id: stream.id,
                    kind,
                    name: stream.name.clone(),
                    subtitle: owner,
                    meta: vec![
                        format!("{stages} \u{00e9}tapes"),
                        format!(
                                "{} produits",
                                data.products
                                    .iter()
                                    .filter(|product| product.primary_value_stream_id
                                        == Some(stream.id))
                                    .count()
                            ),
                    ],
                    href: object_href(kind, stream.id),
                });
            }
        }
        ExplorerObjectType::Capability => {
            for capability in &data.capabilities {
                items.push(ExplorerItem {
                    id: capability.id,
                    kind,
                    name: capability.name.clone(),
                    subtitle: format!("Niveau {}", capability.level),
                    meta: vec![
                        capability.criticality.label().into(),
                        capability
                            .maturity
                            .map(|value| format!("Maturit\u{00e9} {value}/5"))
                            .unwrap_or_else(|| "Maturit\u{00e9} non renseign\u{00e9}e".into()),
                    ],
                    href: object_href(kind, capability.id),
                });
            }
        }
        ExplorerObjectType::Application => {
            for application in &data.applications {
                let team = application
                    .operating_team_id
                    .and_then(|id| data.team(id))
                    .map(|team| team.name.clone())
                    .unwrap_or_else(|| "Sans \u{00e9}quipe op\u{00e9}ratrice".into());
                items.push(ExplorerItem {
                    id: application.id,
                    kind,
                    name: application.name.clone(),
                    subtitle: format!(
                        "{} · {}",
                        application.kind.label(),
                        application.lifecycle.label()
                    ),
                    meta: vec![
                        team,
                        application.criticality.label().into(),
                        format!("{} composants", application.component_ids.len()),
                    ],
                    href: object_href(kind, application.id),
                });
            }
        }
        ExplorerObjectType::Interface => {
            for interface in &data.interfaces {
                let provider = data
                    .product(interface.provider_object_id)
                    .map(|product| product.name.clone())
                    .or_else(|| {
                        data.application(interface.provider_object_id)
                            .map(|application| application.name.clone())
                    })
                    .unwrap_or_else(|| "Fournisseur inconnu".into());
                items.push(ExplorerItem {
                    id: interface.id,
                    kind,
                    name: interface.name.clone(),
                    subtitle: format!(
                        "{} · {}",
                        interface.level.label(),
                        interface.exposure.label()
                    ),
                    meta: vec![
                        provider,
                        interface.criticality.label().into(),
                        interface.category.label().into(),
                    ],
                    href: object_href(kind, interface.id),
                });
            }
        }
        ExplorerObjectType::Team => {
            for team in &data.teams {
                items.push(ExplorerItem {
                    id: team.id,
                    kind,
                    name: team.name.clone(),
                    subtitle: team.topology.label().into(),
                    meta: vec![
                        format!("{} produits", data.products_of_team(team.id).len()),
                        format!("{} applications", data.applications_of_team(team.id).len()),
                        format!("{} membres", team.member_user_ids.len()),
                    ],
                    href: object_href(kind, team.id),
                });
            }
        }
        ExplorerObjectType::BusinessUnit => {
            for unit in &data.business_units {
                let parent = unit
                    .parent_id
                    .and_then(|id| data.business_unit(id))
                    .map(|parent| parent.name.clone())
                    .unwrap_or_else(|| "Racine".into());
                items.push(ExplorerItem {
                    id: unit.id,
                    kind,
                    name: unit.name.clone(),
                    subtitle: parent,
                    meta: vec![format!(
                        "{} produits",
                        data.products
                            .iter()
                            .filter(|product| product.business_unit_id == Some(unit.id))
                            .count()
                    )],
                    href: object_href(kind, unit.id),
                });
            }
        }
        ExplorerObjectType::Infrastructure => {
            for node in &data.nodes {
                let team = node
                    .provider_team_id
                    .and_then(|id| data.team(id))
                    .map(|team| team.name.clone())
                    .unwrap_or_else(|| "Sans \u{00e9}quipe fournisseuse".into());
                items.push(ExplorerItem {
                    id: node.id,
                    kind,
                    name: node.name.clone(),
                    subtitle: format!("{} · {}", node.kind.label(), node.lifecycle.label()),
                    meta: vec![
                        team,
                        node.environment
                            .map(|value| value.label().to_string())
                            .unwrap_or_else(|| "Environnement non renseign\u{00e9}".into()),
                    ],
                    href: object_href(kind, node.id),
                });
            }
        }
    }
    items
}

fn filter_items(
    items: Vec<ExplorerItem>,
    query: &ExplorerQuery,
    data: &MapDataset,
) -> Vec<ExplorerItem> {
    let needle = query.search.trim().to_lowercase();
    let ids: Option<BTreeSet<ObjectId>> = match query.view {
        ExplorerView::All => None,
        ExplorerView::Favorites => Some(prefs::favorites()),
        ExplorerView::Recent => Some(prefs::recents().into_iter().collect()),
        ExplorerView::Mine => Some(
            data.responsibility_object_ids(&repo().current_user())
                .into_iter()
                .collect(),
        ),
    };
    let mut filtered: Vec<ExplorerItem> = items
        .into_iter()
        .filter(|item| {
            (needle.is_empty()
                || item.name.to_lowercase().contains(&needle)
                || item.subtitle.to_lowercase().contains(&needle))
                && ids.as_ref().is_none_or(|ids| ids.contains(&item.id))
        })
        .collect();
    filtered.sort_by(|a, b| {
        a.kind
            .cmp(&b.kind)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then(a.id.cmp(&b.id))
    });
    filtered
}

fn card(item: ExplorerItem, app: App, show_kind: bool) -> AnyView {
    let id = item.id;
    view! {
        <article class="explorer-card">
            <div class="explorer-card-head">
                <span class="card-icon tone-blue" aria-hidden="true">
                    <svg class="icon" aria-hidden="true"><use href=icon(item.kind)></use></svg>
                </span>
                <div class="explorer-card-title">
                    <h3>{item.name.clone()}</h3>
                    {show_kind.then(|| view! {
                        <span class="explorer-card-kind">{item.kind.label()}</span>
                    })}
                </div>
                <FavoriteButton app=app id=id />
            </div>
            <p class="explorer-card-subtitle">{item.subtitle}</p>
            <div class="explorer-card-meta">
                {item.meta.into_iter().map(|value| view! { <span>{value}</span> }).collect_view()}
            </div>
            <footer class="explorer-card-foot">
                <a
                    class="explorer-card-open"
                    href=item.href
                    on:click=move |_| prefs::record_recent(id)
                >"Ouvrir" <svg class="icon icon-xs" aria-hidden="true"><use href="#i-arrow"></use></svg></a>
            </footer>
        </article>
    }
    .into_any()
}

#[component]
pub fn ExplorerPage(app: App, query: ExplorerQuery) -> impl IntoView {
    let _ = app.version.get();
    let _ = app.prefs_version.get();
    let data = repo().map_data();
    let active_kind = query.object_type;
    let items = collect_items(&data, active_kind);
    let total = items.len();
    let filtered = filter_items(items, &query, &data);
    let shown = filtered.len();
    let active_view = query.view;
    let empty_message = match (active_view, active_kind) {
        (ExplorerView::Favorites, _) => "Aucun favori. \u{00c9}toilez un objet pour le retrouver ici.",
        (ExplorerView::Mine, _) => {
            "Aucune responsabilit\u{00e9} d\u{00e9}riv\u{00e9}e. Rattachez cet utilisateur \u{00e0} une \u{00e9}quipe depuis la fiche \u{00e9}quipe."
        }
        (ExplorerView::Recent, _) => "Aucun objet consult\u{00e9} r\u{00e9}cemment.",
        (_, ExplorerObjectType::All) => "Aucun objet dans le r\u{00e9}f\u{00e9}rentiel.",
        _ => "Aucun objet ne correspond a ces filtres.",
    };

    let open = RwSignal::new(false);
    let kind = RwSignal::new(CreateKind::Product);
    let business_unit = RwSignal::new(None::<ObjectId>);
    let choose = move |value: CreateKind| {
        kind.set(value);
        open.set(true);
    };

    let groups = if active_kind == ExplorerObjectType::All {
        ExplorerObjectType::ALL
            .iter()
            .copied()
            .filter(|kind| *kind != ExplorerObjectType::All)
            .filter_map(|kind| {
                let members: Vec<ExplorerItem> = filtered
                    .iter()
                    .filter(|item| item.kind == kind)
                    .cloned()
                    .collect();
                (!members.is_empty()).then_some((kind, members))
            })
            .collect::<Vec<_>>()
    } else {
        vec![(active_kind, filtered.clone())]
    };

    let query_for_search = query.clone();
    let query_for_route = query.clone();

    view! {
        <main class="page explorer-page">
            <header class="catalog-head">
                <div class="catalog-head-main">
                    <p class="catalog-eyebrow">"Annuaire de lecture"</p>
                    <h1>"Explorer"</h1>
                    <p class="catalog-count">
                        <span><strong>{shown}</strong>{if shown > 1 { " objets" } else { " objet" }}</span>
                        <span class="catalog-count-sep" aria-hidden="true">"·"</span>
                        <span>{total}" dans le r\u{00e9}f\u{00e9}rentiel"</span>
                    </p>
                </div>
                <div class="catalog-actions">
                    <a class="btn catalog-map-btn" href="#/map">
                        <svg class="icon" aria-hidden="true"><use href="#i-map"></use></svg>
                        "Carte de l'entreprise"
                    </a>
                    <details class="quick-create" data-hover-menu="true">
                        <summary class="btn primary catalog-create-btn" role="button" aria-haspopup="menu">
                            <svg class="icon" aria-hidden="true"><use href="#i-plus"></use></svg>
                            "Cr\u{00e9}er"
                        </summary>
                        <div class="quick-create-menu" role="menu" data-menu-close>
                            <button type="button" role="menuitem" on:click=move |_| choose(CreateKind::Product)>"Produit"</button>
                            <button type="button" role="menuitem" on:click=move |_| choose(CreateKind::BusinessUnit)>"Business unit"</button>
                            <button type="button" role="menuitem" on:click=move |_| choose(CreateKind::Team)>"\u{00c9}quipe"</button>
                            <button type="button" role="menuitem" on:click=move |_| choose(CreateKind::ValueStream)>"Value stream"</button>
                            <button type="button" role="menuitem" on:click=move |_| choose(CreateKind::Capability)>"Capacit\u{00e9}"</button>
                            <button type="button" role="menuitem" on:click=move |_| choose(CreateKind::Application)>"Application"</button>
                            <button type="button" role="menuitem" on:click=move |_| choose(CreateKind::Node)>"N\u{0153}ud"</button>
                            <button type="button" role="menuitem" on:click=move |_| choose(CreateKind::Interface)>"Interface"</button>
                        </div>
                    </details>
                </div>
            </header>

            <ExplorerTabs app=app active=active_kind query=query_for_route.clone() />
            <ExplorerPersonal app=app query=query.clone() />
            <ExplorerSavedViews app=app query=query.clone() />

            <label class="catalog-search explorer-search">
                <span class="sr-only">"Rechercher un objet"</span>
                <svg class="catalog-search-icon" aria-hidden="true"><use href="#i-search"></use></svg>
                <input
                    type="search"
                    placeholder="Rechercher un objet..."
                    prop:value=query_for_search.search.clone()
                    on:change=move |ev| {
                        let mut next = query_for_search.clone();
                        next.search = crate::state::input_value(&ev);
                        next.product.search = next.search.clone();
                        app.navigate(Route::Explore(next));
                    }
                />
            </label>

            {if shown == 0 {
                view! {
                    <section class="catalog-no-result">
                        <span class="catalog-no-result-icon" aria-hidden="true">
                            <svg class="icon" aria-hidden="true"><use href="#i-search"></use></svg>
                        </span>
                        <h2>{empty_message}</h2>
                        <a class="btn primary" href="#/explore">"R\u{00e9}initialiser"</a>
                    </section>
                }.into_any()
            } else {
                view! {
                    <div class="explorer-groups">
                        {groups.into_iter().map(|(kind, members)| {
                            let shown_members: Vec<ExplorerItem> = if active_kind == ExplorerObjectType::All {
                                members.iter().take(6).cloned().collect()
                            } else {
                                members.clone()
                            };
                            let more = active_kind == ExplorerObjectType::All
                                && members.len() > shown_members.len();
                            let href = Route::Explore(ExplorerQuery {
                                object_type: kind,
                                view: active_view,
                                saved_view_id: None,
                                search: query.search.clone(),
                                product: archifier_core::catalog::ProductQuery::default(),
                            }).to_hash();
                            view! {
                                <section class="explorer-group" aria-label=kind.label()>
                                    <header class="catalog-group-head">
                                        <span class="catalog-group-dot" aria-hidden="true"></span>
                                        <h2>{kind.label()}</h2>
                                        <span class="catalog-group-count">{members.len()}</span>
                                        {more.then(|| view! {
                                            <a class="catalog-group-action" href=href>"Voir tout"</a>
                                        })}
                                    </header>
                                    <div class="explorer-grid">
                                        {shown_members.into_iter().map(|item| card(item, app, false)).collect_view()}
                                    </div>
                                </section>
                            }
                        }).collect_view()}
                    </div>
                }.into_any()
            }}

            <CreateTray app=app open=open kind=kind business_unit=business_unit />
        </main>
    }
}
