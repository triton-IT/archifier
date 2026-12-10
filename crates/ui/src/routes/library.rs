//! `/library` et `/library/domains/:id` — espace secondaire (VD-15).

use crate::focus::{
    build_focus_context, focus_context_card, focus_layout, inventory_panel, items_list, panel,
    panel_visible, FocusGraph, FocusLink, FocusNode, PageFilter,
};
use crate::i18n::t;
use crate::router::{LibraryTab, Route};
use crate::state::{business_unit_scope, input_value, repo, App};
use archifier_repo::ViewFilter;
use leptos::prelude::*;
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Eq)]
enum InventoryKind {
    Products,
    Teams,
    ValueStreams,
    Capabilities,
}

/// Icône et tonalité associées au type d'objet affiché par une carte.
fn inventory_icon(kind: InventoryKind) -> (&'static str, &'static str) {
    match kind {
        InventoryKind::Products => ("#i-product", "tone-blue"),
        InventoryKind::Teams => ("#i-users", "tone-violet"),
        InventoryKind::ValueStreams => ("#i-route", "tone-teal"),
        InventoryKind::Capabilities => ("#i-layers", "tone-blue"),
    }
}

/// Icône et tonalité associées à un objet natif de la carte.
fn object_icon(kind: archifier_core::map::MapObjectKind) -> (&'static str, &'static str) {
    use archifier_core::map::MapObjectKind;
    match kind {
        MapObjectKind::Product => ("#i-product", "tone-blue"),
        MapObjectKind::Application | MapObjectKind::Component => ("#i-grid", "tone-orange"),
        MapObjectKind::Node => ("#i-server", "tone-slate"),
        MapObjectKind::Capability => ("#i-layers", "tone-blue"),
        MapObjectKind::Team => ("#i-users", "tone-violet"),
        MapObjectKind::Stage => ("#i-step", "tone-teal"),
        MapObjectKind::Interface => ("#i-plug", "tone-orange"),
    }
}

#[component]
pub fn Library(app: App, tab: LibraryTab) -> impl IntoView {
    let version = app.version;
    let _ = version.get();
    let query = RwSignal::new(String::new());
    let intent = RwSignal::new(None::<archifier_core::ViewIntent>);
    let notation = RwSignal::new(None::<archifier_core::DiagramNotation>);
    let publication = RwSignal::new(None::<archifier_core::PublicationStatus>);
    let architecture_state = RwSignal::new(None::<archifier_core::ArchitectureState>);
    let (new_space, set_new_space) = signal(String::new());
    let create_space = move |_| {
        let name = new_space.get();
        if name.trim().is_empty() {
            app.notify(t("library.space.name_required"));
            return;
        }
        if app.run(repo().create_domain(&name, "")).is_some() {
            set_new_space.set(String::new());
            app.notify(t("library.space.created"));
        }
    };
    let tabs = [
        (LibraryTab::Views, "library.views"),
        (LibraryTab::Products, "library.products"),
        (LibraryTab::Teams, "library.teams"),
        (LibraryTab::ValueStreams, "library.value_streams"),
        (LibraryTab::Capabilities, "library.capabilities"),
        (LibraryTab::BusinessUnits, "library.domains"),
        (LibraryTab::Objects, "library.objects"),
        (LibraryTab::Interfaces, "library.interfaces"),
        (LibraryTab::Stories, "library.stories"),
        (LibraryTab::Reviews, "library.reviews"),
    ];
    view! {
        <main class="page library">
            <header class="page-head">
                <h1>{t("library.title")}</h1>
                <p class="muted">"Retrouver un objet du référentiel ou une vue authored. Le portail reste le point d'entrée."</p>
            </header>
            <nav class="tabs" aria-label=t("library.title")>
                {tabs.into_iter().map(|(value, key)| {
                    let href = Route::Library { tab: value.clone() }.to_hash();
                    view! {
                        <a class="tab" class:active=tab == value href=href>{t(key)}</a>
                    }
                }).collect_view()}
            </nav>
            {(tab == LibraryTab::Views).then(|| view! {
                <div class="library-filters">
                    <input
                        placeholder=t("library.search")
                        prop:value=move || query.get()
                        on:input=move |ev| query.set(input_value(&ev))
                    />
                    <select aria-label=t("library.filter.intent") on:change=move |ev| {
                        intent.set(archifier_core::ViewIntent::parse(&input_value(&ev)));
                    }>
                        <option value="">{t("library.filter.all")}</option>
                        {archifier_core::ViewIntent::ALL.into_iter().map(|value| view! {
                            <option value=value.key()>{t(value.label_key())}</option>
                        }).collect_view()}
                    </select>
                    <select aria-label=t("library.filter.publication") on:change=move |ev| {
                        publication.set(match input_value(&ev).as_str() {
                            "PUBLISHED" => Some(archifier_core::PublicationStatus::Published),
                            "DRAFT" => Some(archifier_core::PublicationStatus::Draft),
                            "WITHDRAWN" => Some(archifier_core::PublicationStatus::Withdrawn),
                            _ => None,
                        });
                    }>
                        <option value="">{t("library.filter.all")}</option>
                        <option value="PUBLISHED">"Publiées"</option>
                        <option value="DRAFT">"Brouillons"</option>
                        <option value="WITHDRAWN">"Retirées"</option>
                    </select>
                    <select aria-label="État d'architecture" on:change=move |ev| {
                        architecture_state.set(archifier_core::ArchitectureState::parse(&input_value(&ev)));
                    }>
                        <option value="">"Tous les états"</option>
                        {archifier_core::ArchitectureState::ALL.iter().copied().map(|state| view! {
                            <option value=state.as_str()>{state.label()}</option>
                        }).collect_view()}
                    </select>
                </div>
            })}
            {match tab {
                LibraryTab::Views => view! {
                    <section class="covers">
                        {move || {
                            let filter = ViewFilter {
                                domain_id: None,
                                intent: intent.get(),
                                notation: notation.get(),
                                publication: publication.get(),
                                architecture_state: architecture_state.get(),
                                owner: None,
                                query: Some(query.get()),
                            };
                            let cards = repo().view_cards(&filter);
                            if cards.is_empty() {
                                return view! { <p class="callout">{t("library.empty")}</p> }.into_any();
                            }
                            let free_domain = repo().free_view_domain();
                            cards.into_iter().map(|card| {
                                let design = format!("#/design/{}", card.id);
                                let reading = format!("#/view/diagrams/{}", card.id);
                                let subject_label = if let Some(name) = card.subject_name.clone() {
                                    name
                                } else if card.subject_id.is_some() {
                                    t("library.cover.subject_missing")
                                } else if Some(card.domain_id) != free_domain {
                                    card.domain_name.clone()
                                } else {
                                    t("atelier.free_view")
                                };
                                view! {
                                    <article class="cover">
                                        <a class="cover-link" href=reading>
                                            {cover_vignette(&card)}
                                            <h2>{card.title.clone()}</h2>
                                        </a>
                                        <div class="cover-meta">
                                            <span class="badge">{t(card.intent.label_key())}</span>
                                            <span class="badge ghost">{card.architecture_state.label()}</span>
                                            <span class="muted small">{subject_label}</span>
                                            <span class="muted small">
                                                {t("library.cover.nodes").replace("{count}", &card.node_count.to_string())}
                                            </span>
                                            {if card.draft_count > 0 {
                                                view! { <span class="badge warn">{t("library.cover.drafts").replace("{count}", &card.draft_count.to_string())}</span> }.into_any()
                                            } else { ().into_any() }}
                                        </div>
                                        <div class="cover-actions">
                                            <a class="btn ghost small" href=design>{t("library.open_design")}</a>
                                        </div>
                                    </article>
                                }
                            }).collect_view().into_any()
                        }}
                    </section>
                }.into_any(),
                LibraryTab::Products => view! {
                    <ContextInventory app=app kind=InventoryKind::Products />
                }.into_any(),
                LibraryTab::Teams => view! {
                    <ContextInventory app=app kind=InventoryKind::Teams />
                }.into_any(),
                LibraryTab::ValueStreams => view! {
                    <ContextInventory app=app kind=InventoryKind::ValueStreams />
                }.into_any(),
                LibraryTab::Capabilities => view! {
                    <ContextInventory app=app kind=InventoryKind::Capabilities />
                }.into_any(),
                LibraryTab::BusinessUnits => view! {
                    <section class="domain-list">
                        <div class="library-space-create">
                            <label class="field inline">
                                <span>{t("library.space.new")}</span>
                                <input
                                    type="text"
                                    placeholder=t("library.space.placeholder")
                                    prop:value=move || new_space.get()
                                    on:input=move |ev| set_new_space.set(input_value(&ev))
                                />
                            </label>
                            <button class="btn primary small" on:click=create_space>
                                {t("library.space.create")}
                            </button>
                        </div>
                        <p class="muted small">{t("library.space.hint")}</p>
                        {move || {
                            let _ = app.version.get();
                            let data = repo().map_data();
                            view! {
                                <>
                                    <h2 class="small caps">"Business units"</h2>
                                    {data.business_units_in_tree_order().into_iter().map(|(unit, depth)| {
                                        view! {
                                            <a class="card domain-row" href=Route::BusinessUnit { id: unit.id }.to_hash()>
                                                <strong class="card-title">
                                                    <span class="card-icon tone-violet" aria-hidden="true">
                                                        <svg class="icon" aria-hidden="true"><use href="#i-sitemap"></use></svg>
                                                    </span>
                                                    <span>{format!("{}{}", "› ".repeat(depth), unit.name)}</span>
                                                </strong>
                                                <span class="muted small">{unit.description.clone()}</span>
                                                <span class="counts">"Business unit · unité d'organisation"</span>
                                            </a>
                                        }
                                    }).collect_view()}
                                    <h2 class="small caps">"Espaces de vues"</h2>
                                    {repo().domains().into_iter()
                                        .filter(|domain| domain.slug != archifier_repo::FREE_VIEW_DOMAIN_SLUG)
                                        .map(|domain| {
                                        let href = Route::DomainSummary { id: domain.id }.to_hash();
                                        view! {
                                            <a class="card domain-row" href=href>
                                                <strong class="card-title">
                                                    <span class="card-icon tone-blue" aria-hidden="true">
                                                        <svg class="icon" aria-hidden="true"><use href="#i-layers"></use></svg>
                                                    </span>
                                                    <span>{domain.name.clone()}</span>
                                                </strong>
                                                <span class="muted small">{domain.description.clone()}</span>
                                                <span class="counts">
                                                    {format!("Espace de vues · {} vues · {} interfaces · {} éléments", domain.counts.diagrams, domain.counts.interfaces, domain.counts.elements)}
                                                </span>
                                            </a>
                                        }
                                    }).collect_view()}
                                </>
                            }.into_any()
                        }}
                    </section>
                }.into_any(),
                LibraryTab::Objects => view! {
                    <MapInventoryAll />
                }.into_any(),
                LibraryTab::Interfaces => view! {
                    <MapInventory kind=archifier_core::map::MapObjectKind::Interface />
                }.into_any(),
                LibraryTab::Stories => view! {
                    <SummaryList items=repo().stories() title_key="library.stories" />
                }.into_any(),
                LibraryTab::Reviews => view! {
                    <SummaryList items=repo().reviews() title_key="library.reviews" />
                }.into_any(),
            }}
        </main>
    }
}

/// Inventaire contextuel des objets de carte. Le contexte global (business unit +
/// géographie) filtre les produits, puis les équipes, value streams et capacités
/// qui les traversent. Aucun objet n'est dupliqué : la liste est une lecture.
#[component]
fn ContextInventory(app: App, kind: InventoryKind) -> impl IntoView {
    view! {
        {move || {
            let _ = app.version.get();
            let business_unit = app.context_bu.get();
            let site = app.context_site.get();
            let data = repo().map_data();
            let scope: Option<BTreeSet<archifier_core::ObjectId>> = business_unit
                .map(|id| business_unit_scope(&data, &[id]).into_iter().collect());
            let products: Vec<&archifier_core::map::Product> = data
                .products
                .iter()
                .filter(|product| {
                    scope.as_ref().is_none_or(|scope| {
                        product
                            .business_unit_id
                            .is_some_and(|id| scope.contains(&id))
                    })
                })
                .filter(|product| site.is_none_or(|id| data.product_has_site(product, id)))
                .collect();
            let has_context = business_unit.is_some() || site.is_some();

            let mut rows: Vec<(String, String, String)> = Vec::new();
            match kind {
                InventoryKind::Products => {
                    for product in &products {
                        let unit = product
                            .business_unit_id
                            .and_then(|id| data.business_unit(id))
                            .map(|unit| unit.name.clone())
                            .unwrap_or_else(|| "Sans business unit".into());
                        let team = product
                            .accountable_team_id
                            .and_then(|id| data.team(id))
                            .map(|team| team.name.clone())
                            .unwrap_or_else(|| "Sans équipe".into());
                        rows.push((
                            format!("#/products/{}", product.id),
                            product.name.clone(),
                            format!(
                                "{} · {} · {} applications",
                                unit,
                                team,
                                product.application_ids.len()
                            ),
                        ));
                    }
                }
                InventoryKind::Teams => {
                    let ids: BTreeSet<archifier_core::ObjectId> = if has_context {
                        let mut ids = BTreeSet::new();
                        for product in &products {
                            ids.extend(product.accountable_team_id);
                            ids.extend(product.contributing_team_ids.iter().copied());
                        }
                        ids
                    } else {
                        data.teams.iter().map(|team| team.id).collect()
                    };
                    for id in ids {
                        if let Some(team) = data.team(id) {
                            let count = products
                                .iter()
                                .filter(|product| {
                                    product.accountable_team_id == Some(id)
                                        || product.contributing_team_ids.contains(&id)
                                })
                                .count();
                            rows.push((
                                format!("#/teams/{id}"),
                                team.name.clone(),
                                format!("{count} produit(s) dans le contexte"),
                            ));
                        }
                    }
                }
                InventoryKind::ValueStreams => {
                    let ids: BTreeSet<archifier_core::ObjectId> = if has_context {
                        products
                            .iter()
                            .filter_map(|product| product.primary_value_stream_id)
                            .collect()
                    } else {
                        data.value_streams.iter().map(|stream| stream.id).collect()
                    };
                    for id in ids {
                        if let Some(stream) = data.value_stream(id) {
                            let owner = stream
                                .owner_team_id
                                .and_then(|team| data.team(team))
                                .map(|team| team.name.clone())
                                .unwrap_or_else(|| "Sans équipe".into());
                            let stages = data
                                .stages
                                .iter()
                                .filter(|stage| stage.value_stream_id == id)
                                .count();
                            rows.push((
                                format!("#/value-streams/{id}"),
                                stream.name.clone(),
                                format!("{owner} · {stages} étapes"),
                            ));
                        }
                    }
                }
                InventoryKind::Capabilities => {
                    let ids: BTreeSet<archifier_core::ObjectId> = if has_context {
                        products
                            .iter()
                            .flat_map(|product| product.capability_ids.iter().copied())
                            .collect()
                    } else {
                        data.capabilities
                            .iter()
                            .map(|capability| capability.id)
                            .collect()
                    };
                    for id in ids {
                        if let Some(capability) = data.capability(id) {
                            let count = products
                                .iter()
                                .filter(|product| product.capability_ids.contains(&id))
                                .count();
                            rows.push((
                                format!("#/capabilities/{id}"),
                                capability.name.clone(),
                                format!(
                                    "{} · {count} produit(s)",
                                    capability.criticality.label()
                                ),
                            ));
                        }
                    }
                }
            }
            rows.sort_by(|a, b| a.1.cmp(&b.1));
            let (icon, tone) = inventory_icon(kind);

            let context = [
                business_unit
                    .and_then(|id| data.business_unit(id))
                    .map(|unit| unit.name.clone()),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" · ");

            view! {
                <>
                    {(!context.is_empty()).then(|| view! {
                        <p class="muted small">{format!("Contexte : {context}")}</p>
                    })}
                    {if rows.is_empty() {
                        view! {
                            <p class="callout">
                                "Aucun objet de ce type dans le contexte sélectionné."
                            </p>
                        }.into_any()
                    } else {
                        view! {
                            <section class="domain-list">
                                {rows.into_iter().map(|(href, label, detail)| view! {
                                    <a class="card domain-row" href=href>
                                        <strong class="card-title">
                                            <span class=format!("card-icon {tone}") aria-hidden="true">
                                                <svg class="icon" aria-hidden="true"><use href=icon></use></svg>
                                            </span>
                                            <span>{label}</span>
                                        </strong>
                                        <span class="muted small">{detail}</span>
                                    </a>
                                }).collect_view()}
                            </section>
                        }.into_any()
                    }}
                </>
            }.into_any()
        }}
    }
}

/// Liste d'objets natifs v0.4. La Bibliothèque reste un espace secondaire :
/// la carte est le point d'entrée, pas cette liste.
#[component]
fn MapInventory(kind: archifier_core::map::MapObjectKind) -> impl IntoView {
    let items: Vec<archifier_core::map::MapSearchHit> = repo()
        .map_inventory()
        .into_iter()
        .filter(|item| item.kind == kind)
        .collect();
    if items.is_empty() {
        return view! {
            <p class="callout">
                "Aucun objet de ce type. Créez-le depuis la carte, sans formulaire modal."
            </p>
        }
        .into_any();
    }
    let (icon, tone) = object_icon(kind);
    view! {
        <section class="domain-list">
            {items.into_iter().map(|item| view! {
                <a class="card domain-row" href=item.route.clone()>
                    <strong class="card-title">
                        <span class=format!("card-icon {tone}") aria-hidden="true">
                            <svg class="icon" aria-hidden="true"><use href=icon></use></svg>
                        </span>
                        <span>{item.label.clone()}</span>
                    </strong>
                    <span class="muted small">{item.detail.clone()}</span>
                </a>
            }).collect_view()}
        </section>
    }
    .into_any()
}

/// Inventaire complet des objets natifs v0.4, sans filtre de type.
#[component]
fn MapInventoryAll() -> impl IntoView {
    let items = repo().map_inventory();
    if items.is_empty() {
        return view! {
            <p class="callout">
                "Aucun objet de carte. Créez-le depuis la carte, sans formulaire modal."
            </p>
        }
        .into_any();
    }
    view! {
        <section class="domain-list">
            {items.into_iter().map(|item| {
                let (icon, tone) = object_icon(item.kind);
                view! {
                    <a class="card domain-row" href=item.route.clone()>
                        <strong class="card-title">
                            <span class=format!("card-icon {tone}") aria-hidden="true">
                                <svg class="icon" aria-hidden="true"><use href=icon></use></svg>
                            </span>
                            <span>{item.label.clone()}</span>
                        </strong>
                        <span class="muted small">{item.detail.clone()}</span>
                    </a>
                }
            }).collect_view()}
        </section>
    }
    .into_any()
}

fn cover_vignette(card: &archifier_repo::ViewCard) -> AnyView {
    let (min_x, min_y, max_x, max_y) =
        card.mini_nodes
            .iter()
            .fold((f64::MAX, f64::MAX, f64::MIN, f64::MIN), |acc, node| {
                (
                    acc.0.min(node.x),
                    acc.1.min(node.y),
                    acc.2.max(node.x + node.w),
                    acc.3.max(node.y + node.h),
                )
            });
    let (min_x, min_y, max_x, max_y) = if card.mini_nodes.is_empty() {
        (0.0, 0.0, 800.0, 600.0)
    } else {
        (min_x - 20.0, min_y - 20.0, max_x + 20.0, max_y + 20.0)
    };
    let width = (max_x - min_x).max(1.0);
    let height = (max_y - min_y).max(1.0);
    view! {
        <svg class="cover-canvas" viewBox=format!("{} {} {} {}", min_x, min_y, width, height) role="img" aria-label=card.title.clone()>
            {card.mini_nodes.iter().map(|node| view! {
                <rect
                    x=format!("{:.1}", node.x) y=format!("{:.1}", node.y)
                    width=format!("{:.1}", node.w) height=format!("{:.1}", node.h)
                    rx="6"
                ></rect>
            }).collect_view()}
        </svg>
    }
    .into_any()
}

#[component]
fn SummaryList(
    items: Vec<archifier_core::ObjectSummary>,
    title_key: &'static str,
) -> impl IntoView {
    view! {
        <section class="object-list">
            <h2>{t(title_key)}</h2>
            <ul class="link-list">
                {items.into_iter().map(|item| {
                    let href = format!("#/view/{}/{}", item.object_type.route_segment(), item.id);
                    view! {
                        <li><a href=href>{item.name.clone()}</a></li>
                    }
                }).collect_view()}
            </ul>
        </section>
    }
}

#[component]
pub fn DomainSummary(app: App, id: archifier_core::ObjectId) -> impl IntoView {
    let _ = app;
    let overview = repo().domain_overview(id);
    match overview {
        Ok(overview) => {
            let exposed: Vec<FocusNode> = overview
                .exposed_interfaces
                .iter()
                .map(|row| FocusNode {
                    id: row.id,
                    label: row.name.clone(),
                    sublabel: format!("Interface · {}", row.category.label()),
                    color_key: "external".into(),
                    route: row.href.clone(),
                })
                .collect();
            let consumed: Vec<FocusNode> = overview
                .consumed_interfaces
                .iter()
                .map(|row| FocusNode {
                    id: row.id,
                    label: row.name.clone(),
                    sublabel: format!("Interface · {}", row.category.label()),
                    color_key: "external".into(),
                    route: row.href.clone(),
                })
                .collect();
            let mut links: Vec<FocusLink> = exposed
                .iter()
                .map(|interface| FocusLink {
                    from: id,
                    to: interface.id,
                    label: "expose".into(),
                })
                .collect();
            links.extend(consumed.iter().map(|interface| FocusLink {
                from: interface.id,
                to: id,
                label: "consomme".into(),
            }));
            let context = build_focus_context(FocusGraph {
                center_id: id,
                center_label: overview.domain.name.clone(),
                center_meta: "Espace de vues · responsabilité".into(),
                center_badge: Some(format!("{} interface(s)", exposed.len() + consumed.len())),
                empty_label: None,
                inside: Vec::new(),
                left_label: (!exposed.is_empty()).then_some("INTERFACES EXPOSÉES".into()),
                left: exposed,
                right_label: (!consumed.is_empty()).then_some("INTERFACES CONSOMMÉES".into()),
                right: consumed,
                links,
                center_legend: "Espace de vues".into(),
                inside_legend: None,
                around_legend: Some("Interface".into()),
            });
            let exposed_rows = overview.exposed_interfaces;
            let consumed_rows = overview.consumed_interfaces;
            let context_summary = format!(
                "{} interface(s) exposée(s) · {} interface(s) consommée(s) · {} vue(s) publiée(s)",
                exposed_rows.len(),
                consumed_rows.len(),
                overview.published_diagrams.len()
            );
            let exposed_ids: Vec<_> = exposed_rows.iter().map(|row| row.id).collect();
            let consumed_ids: Vec<_> = consumed_rows.iter().map(|row| row.id).collect();
            let view_ids: Vec<_> = overview
                .published_diagrams
                .iter()
                .map(|diagram| diagram.id)
                .collect();
            let filter = PageFilter::new(
                context
                    .all_ids()
                    .into_iter()
                    .chain(exposed_ids.iter().copied())
                    .chain(consumed_ids.iter().copied())
                    .chain(view_ids.iter().copied()),
                Some(id),
            );
            let context_card = focus_context_card(context_summary, context, None, filter.clone());

            let left_panels = vec![
                panel(
                    "Dépendances entrantes",
                    if overview.dependencies_in.is_empty() {
                        view! { <p class="empty">"Aucune dépendance entrante."</p> }.into_any()
                    } else {
                        view! {
                            <ul class="detail-list">
                                {overview.dependencies_in.into_iter().map(|link| view! {
                                    <li>
                                        <span>{link.domain_name.clone()}</span>
                                        <span class="muted small">{link.via.join(", ")}</span>
                                    </li>
                                }).collect_view()}
                            </ul>
                        }
                        .into_any()
                    },
                ),
                inventory_panel(
                    "Exposition",
                    &filter,
                    exposed_ids,
                    items_list(
                        &filter,
                        t("library.domain.exposed"),
                        exposed_rows,
                        |row| row.id,
                        |row| {
                            view! {
                            <li>
                                <a href=format!("#/view/interfaces/{}", row.id)>{row.name.clone()}</a>
                                <span class="muted small">{row.category.label()}</span>
                            </li>
                        }.into_any()
                        },
                    ),
                ),
            ];

            let right_panels = vec![
                panel_visible(
                    "Vues publiées",
                    &filter,
                    view_ids,
                    items_list(
                        &filter,
                        "Aucune vue publiée.",
                        overview.published_diagrams,
                        |item| item.id,
                        |item| {
                            view! {
                            <li><a href=format!("#/design/{}", item.id)>{item.name.clone()}</a></li>
                        }.into_any()
                        },
                    ),
                ),
                panel(
                    "Dépendances sortantes",
                    if overview.dependencies_out.is_empty() {
                        view! { <p class="empty">"Aucune dépendance sortante."</p> }.into_any()
                    } else {
                        view! {
                            <ul class="detail-list">
                                {overview.dependencies_out.into_iter().map(|link| view! {
                                    <li>
                                        <span>{link.domain_name.clone()}</span>
                                        <span class="muted small">{link.via.join(", ")}</span>
                                    </li>
                                }).collect_view()}
                            </ul>
                        }
                        .into_any()
                    },
                ),
                inventory_panel(
                    "Consommation",
                    &filter,
                    consumed_ids,
                    items_list(
                        &filter,
                        t("library.domain.consumed"),
                        consumed_rows,
                        |row| row.id,
                        |row| {
                            view! {
                            <li>
                                <a href=format!("#/view/interfaces/{}", row.id)>{row.name.clone()}</a>
                                <span class="muted small">{row.category.label()}</span>
                            </li>
                        }.into_any()
                        },
                    ),
                ),
            ];

            view! {
                <main class="page entity-page entity-focus-page">
                    <header class="page-head">
                        <nav class="map-breadcrumb" aria-label="Fil d'Ariane">
                            <a href="#/library/business-units">{t("library.domains")}</a>
                            <span>"›"</span>
                            <span aria-current="page">{overview.domain.name.clone()}</span>
                        </nav>
                        <div class="entity-title">
                            <div>
                                <h1>{overview.domain.name.clone()}</h1>
                                <p class="muted">{overview.domain.description.clone()}</p>
                            </div>
                        </div>
                    </header>
                    {focus_layout(left_panels, context_card, right_panels)}
                </main>
            }
            .into_any()
        }
        Err(_) => view! {
            <main class="page">
                <h1>{t("state.not_found.title")}</h1>
                <a class="btn" href="#/library/business-units">{t("library.domains")}</a>
            </main>
        }
        .into_any(),
    }
}
