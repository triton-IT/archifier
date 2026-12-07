//! `#/business-units` — gestion de l'axe organisationnel du portefeuille.
//!
//! La business unit est une unité d'organisation : elle regroupe les produits,
//! peut avoir une business unit parente et porte la géographie. Cette page
//! expose les gestes du cycle de vie : créer, renommer, déplacer dans la
//! hiérarchie, fusionner, supprimer et rattacher les produits orphelins.

use crate::design_system::{options_from_pairs, SearchSelect, SelectOption};
use crate::router::Route;
use crate::state::{input_value, parse_object_id, repo, App};
use archifier_core::map::*;
use archifier_core::ObjectId;
use archifier_repo::map::{NewBusinessUnit, UpdateBusinessUnit};
use leptos::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq)]
struct UnitRow {
    id: ObjectId,
    name: String,
    description: String,
    parent_name: Option<String>,
    depth: usize,
    products: Vec<(ObjectId, String)>,
    children_count: usize,
    parent_choices: Vec<(String, String)>,
    merge_targets: Vec<(String, String)>,
    /// Noms des autres unités, pour valider un renommage sans se signaler soi-même.
    other_names: Vec<String>,
}

fn unit_choices(data: &MapDataset, excluded: Option<ObjectId>) -> Vec<(String, String)> {
    let excluded_ids: Vec<ObjectId> = excluded
        .map(|id| {
            let mut ids = vec![id];
            ids.extend(
                data.business_unit_descendants(id)
                    .into_iter()
                    .map(|unit| unit.id),
            );
            ids
        })
        .unwrap_or_default();
    data.business_units_in_tree_order()
        .into_iter()
        .filter(|(unit, _)| !excluded_ids.contains(&unit.id))
        .map(|(unit, depth)| {
            (
                unit.id.to_string(),
                format!("{}{}", "› ".repeat(depth), unit.name),
            )
        })
        .collect()
}

#[component]
pub fn BusinessUnitsPage(app: App, focus: Option<ObjectId>) -> impl IntoView {
    let data = repo().map_data();
    let known_names: Vec<String> = data
        .business_units
        .iter()
        .map(|unit| unit.name.clone())
        .collect();
    let all_choices = unit_choices(&data, None);
    let rows: Vec<UnitRow> = data
        .business_units_in_tree_order()
        .into_iter()
        .map(|(unit, depth)| UnitRow {
            id: unit.id,
            name: unit.name.clone(),
            description: unit.description.clone(),
            parent_name: unit
                .parent_id
                .and_then(|parent_id| data.business_unit(parent_id))
                .map(|parent| parent.name.clone()),
            depth,
            products: data
                .products
                .iter()
                .filter(|product| product.business_unit_id == Some(unit.id))
                .map(|product| (product.id, product.name.clone()))
                .collect(),
            children_count: data
                .business_units
                .iter()
                .filter(|child| child.parent_id == Some(unit.id))
                .count(),
            parent_choices: unit_choices(&data, Some(unit.id)),
            merge_targets: unit_choices(&data, Some(unit.id)),
            other_names: known_names
                .iter()
                .filter(|known| !known.eq_ignore_ascii_case(&unit.name))
                .cloned()
                .collect(),
        })
        .collect();
    let total_units = rows.len();
    let total_products = data.products.len();
    let assigned_products = data
        .products
        .iter()
        .filter(|product| {
            product
                .business_unit_id
                .is_some_and(|id| data.business_unit(id).is_some())
        })
        .count();
    let unassigned: Vec<(ObjectId, String)> = data
        .products
        .iter()
        .filter(|product| {
            product
                .business_unit_id
                .is_none_or(|id| data.business_unit(id).is_none())
        })
        .map(|product| (product.id, product.name.clone()))
        .collect();

    view! {
        <main class="page bu-page">
            <header class="page-head bu-head">
                <div>
                    <p class="catalog-eyebrow">"Axe organisationnel"</p>
                    <h1>"Organisation"</h1>
                    <p class="muted">
                        "Business units et géographies : l'organisation qui porte le portefeuille. Une business unit regroupe les produits ; elle ne les possède pas, la responsabilité reste portée par l'équipe accountable."
                    </p>
                </div>
                <div class="actions">
                    <a class="btn ghost" href="#/sites">"Géographies"</a>
                    <a class="btn ghost" href="#/explore">"Explorer"</a>
                    <a class="btn ghost" href="#/map">"Carte de l'entreprise"</a>
                </div>
            </header>

            <section class="bu-metrics" aria-label="Résumé de l'organisation">
                <div class="bu-metric">
                    <strong>{total_units}</strong>
                    <span>"business units"</span>
                </div>
                <div class="bu-metric">
                    <strong>{assigned_products}</strong>
                    <span>"produits rattachés"</span>
                </div>
                <div class="bu-metric">
                    <strong>{unassigned.len()}</strong>
                    <span>"produits sans business unit"</span>
                </div>
                <div class="bu-metric">
                    <strong>{total_products}</strong>
                    <span>"produits au total"</span>
                </div>
            </section>

            <div class="bu-layout">
                <section class="bu-list" aria-label="Business units">
                    {if rows.is_empty() {
                        view! {
                            <div class="catalog-empty">
                                <h2>"Aucune business unit pour l'instant."</h2>
                                <p class="muted">
                                    "Le portefeuille reste lisible à plat. Créez une première business unit pour regrouper les produits par entité organisationnelle."
                                </p>
                                <p class="muted small">
                                    "Une business unit peut avoir une business unit parente, sans imposer une hiérarchie complète."
                                </p>
                            </div>
                        }.into_any()
                    } else {
                        view! {
                            <div class="bu-rows">
                                {rows.into_iter().map(|row| {
                                    let focused = focus == Some(row.id);
                                    let product_count = row.products.len();
                                    let has_targets = !row.merge_targets.is_empty();
                                    view! {
                                        <article
                                            class="bu-row"
                                            class:focused=focused
                                            style=format!("--bu-depth: {}", row.depth)
                                            id=format!("bu-{}", row.id)
                                        >
                                            <header class="bu-row-head">
                                                <div class="bu-row-title">
                                                    <span class="card-icon tone-violet" aria-hidden="true">
                                                        <svg class="icon" aria-hidden="true"><use href="#i-sitemap"></use></svg>
                                                    </span>
                                                    <h2>{row.name.clone()}</h2>
                                                    <span class="badge">
                                                        {format!("{product_count} produit(s)")}
                                                    </span>
                                                    {row.parent_name.clone().map(|parent| view! {
                                                        <span class="muted small">
                                                            {format!("sous {parent}")}
                                                        </span>
                                                    })}
                                                    {(row.children_count > 0).then(|| view! {
                                                        <span class="muted small">
                                                            {format!("{} sous-unité(s)", row.children_count)}
                                                        </span>
                                                    })}
                                                </div>
                                                <p class="muted small bu-row-description">
                                                    {if row.description.trim().is_empty() {
                                                        "Aucune description.".to_string()
                                                    } else {
                                                        row.description.clone()
                                                    }}
                                                </p>
                                                {(!row.products.is_empty()).then(|| view! {
                                                    <ul class="bu-product-list">
                                                        {row.products.iter().map(|(product_id, name)| view! {
                                                            <li>
                                                                <a href=Route::Product { id: *product_id }.to_hash()>{name.clone()}</a>
                                                                <DetachProductButton
                                                                    app=app
                                                                    product=*product_id
                                                                    product_name=name.clone()
                                                                />
                                                            </li>
                                                        }).collect_view()}
                                                    </ul>
                                                })}
                                            </header>

                                            <div class="bu-row-actions">
                                                <a class="btn ghost small" href=Route::BusinessUnit { id: row.id }.to_hash()>"Ouvrir"</a>
                                                <details class="bu-action" open=focused>
                                                    <summary>"Modifier"</summary>
                                                    <div class="bu-action-body">
                                                        <EditUnitForm
                                                            app=app
                                                            unit_id=row.id
                                                            name=row.name.clone()
                                                            description=row.description.clone()
                                                            parent_name=row.parent_name.clone()
                                                            parent_choices=row.parent_choices.clone()
                                                            known_names=row.other_names.clone()
                                                        />
                                                    </div>
                                                </details>

                                                <details class="bu-action">
                                                    <summary>"Ajouter un sous-unité"</summary>
                                                    <div class="bu-action-body">
                                                        <CreateUnitForm
                                                            app=app
                                                            known_names=known_names.clone()
                                                            parent_choices=all_choices.clone()
                                                            default_parent=Some(row.id)
                                                            compact=true
                                                        />
                                                    </div>
                                                </details>

                                                {has_targets.then(|| view! {
                                                    <details class="bu-action">
                                                        <summary>"Fusionner…"</summary>
                                                        <div class="bu-action-body">
                                                            <MergeUnitForm
                                                                app=app
                                                                source=row.id
                                                                source_name=row.name.clone()
                                                                targets=row.merge_targets.clone()
                                                            />
                                                        </div>
                                                    </details>
                                                })}

                                                <details class="bu-action bu-action-danger">
                                                    <summary>"Supprimer…"</summary>
                                                    <div class="bu-action-body">
                                                        <DeleteUnitForm
                                                            app=app
                                                            unit_id=row.id
                                                            name=row.name.clone()
                                                            product_count=product_count
                                                            children_count=row.children_count
                                                            parent_name=row.parent_name.clone()
                                                        />
                                                    </div>
                                                </details>
                                            </div>
                                        </article>
                                    }
                                }).collect_view()}
                            </div>
                        }.into_any()
                    }}
                </section>

                <aside class="bu-aside">
                    <section class="card">
                        <header class="card-head">
                            <h2 class="card-title">
                                <span class="card-icon tone-blue" aria-hidden="true">
                                    <svg class="icon" aria-hidden="true"><use href="#i-plus"></use></svg>
                                </span>
                                <span>"Nouvelle business unit"</span>
                            </h2>
                        </header>
                        <div class="card-body">
                            <CreateUnitForm
                                app=app
                                known_names=known_names.clone()
                                parent_choices=all_choices.clone()
                                default_parent=None
                                compact=false
                            />
                        </div>
                    </section>

                    <section class="card">
                        <header class="card-head">
                            <h2 class="card-title">
                                <span class="card-icon tone-blue" aria-hidden="true">
                                    <svg class="icon" aria-hidden="true"><use href="#i-product"></use></svg>
                                </span>
                                <span>"Produits à rattacher"</span>
                            </h2>
                        </header>
                        <div class="card-body">
                            {if all_choices.is_empty() {
                                view! {
                                    <p class="empty">
                                        "Créez d'abord une business unit : il n'y a rien à quoi rattacher les produits."
                                    </p>
                                }.into_any()
                            } else if unassigned.is_empty() {
                                view! {
                                    <p class="empty">
                                        "Tous les produits sont rattachés à une business unit."
                                    </p>
                                }.into_any()
                            } else {
                                view! {
                                    <ul class="bu-attach-list">
                                        {unassigned.into_iter().map(|(product_id, name)| view! {
                                            <li>
                                                <a href=Route::Product { id: product_id }.to_hash()>{name.clone()}</a>
                                                <AttachProductForm
                                                    app=app
                                                    product=product_id
                                                    product_name=name
                                                    units=all_choices.clone()
                                                />
                                            </li>
                                        }).collect_view()}
                                    </ul>
                                }.into_any()
                            }}
                        </div>
                    </section>
                </aside>
            </div>
        </main>
    }
}

#[component]
fn CreateUnitForm(
    app: App,
    known_names: Vec<String>,
    parent_choices: Vec<(String, String)>,
    default_parent: Option<ObjectId>,
    compact: bool,
) -> impl IntoView {
    let name = RwSignal::new(String::new());
    let description = RwSignal::new(String::new());
    let parent = RwSignal::new(default_parent.map(|id| id.to_string()).unwrap_or_default());
    let names = StoredValue::new(known_names);
    let duplicate = move || {
        let value = name.get();
        let trimmed = value.trim();
        !trimmed.is_empty()
            && names.with_value(|names| {
                names
                    .iter()
                    .any(|known| known.eq_ignore_ascii_case(trimmed))
            })
    };
    let empty = move || name.get().trim().is_empty();
    let touched = RwSignal::new(false);
    let invalid = move || empty() || duplicate();
    let mut parent_options = vec![SelectOption::new("", "Aucune (racine)")];
    parent_options.extend(options_from_pairs(parent_choices));
    let submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let input = NewBusinessUnit {
            name: name.get(),
            description: description.get(),
            parent_id: parse_object_id(&parent.get()),
        };
        if let Some(id) = app.run(repo().map_create_business_unit(input)) {
            name.set(String::new());
            description.set(String::new());
            app.notify("Business unit créée.");
            app.navigate(Route::BusinessUnits { focus: Some(id) });
        }
    };
    view! {
        <form class="form-grid bu-form" class:compact=compact on:submit=submit>
            <label class="field">
                <span>"Nom"</span>
                <input
                    placeholder="R&D"
                    prop:value=move || name.get()
                    on:input=move |ev| {
                        name.set(input_value(&ev));
                        touched.set(true);
                    }
                    aria-invalid=move || duplicate().to_string()
                />
            </label>
            <label class="field">
                <span>"Business unit parente"</span>
                <SearchSelect
                    aria_label="Business unit parente"
                    placeholder="Aucune (racine)"
                    options=parent_options
                    selected=parent
                    on_change=Callback::new(move |value| parent.set(value))
                />
            </label>
            <label class="field field-wide">
                <span>"Description"</span>
                <input
                    placeholder="Conception, matériaux, essais et données techniques."
                    prop:value=move || description.get()
                    on:input=move |ev| description.set(input_value(&ev))
                />
            </label>
            {move || {
                if empty() && touched.get() {
                    Some(view! { <p class="field-error field-wide">"Le nom est obligatoire."</p> }.into_any())
                } else if duplicate() {
                    Some(view! { <p class="field-error field-wide">"Une business unit porte déjà ce nom."</p> }.into_any())
                } else {
                    None
                }
            }}
            <div class="actions field-wide">
                <button class="btn primary" type="submit" disabled=invalid>
                    "Créer la business unit"
                </button>
            </div>
        </form>
    }
}

#[component]
fn EditUnitForm(
    app: App,
    unit_id: ObjectId,
    name: String,
    description: String,
    parent_name: Option<String>,
    parent_choices: Vec<(String, String)>,
    known_names: Vec<String>,
) -> impl IntoView {
    let name = RwSignal::new(name);
    let description = RwSignal::new(description);
    let parent = RwSignal::new(parent_name.unwrap_or_default());
    let names = StoredValue::new(known_names);
    let duplicate = move || {
        let value = name.get();
        let trimmed = value.trim();
        !trimmed.is_empty()
            && names.with_value(|names| {
                names
                    .iter()
                    .any(|known| known.eq_ignore_ascii_case(trimmed))
            })
    };
    let empty = move || name.get().trim().is_empty();
    let touched = RwSignal::new(false);
    let invalid = move || empty() || duplicate();
    let mut parent_options = vec![SelectOption::new("", "Aucune (racine)")];
    parent_options.extend(options_from_pairs(parent_choices));
    let submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let input = UpdateBusinessUnit {
            name: name.get(),
            description: description.get(),
            parent_id: parse_object_id(&parent.get()),
        };
        if app
            .run(repo().map_update_business_unit(unit_id, input))
            .is_some()
        {
            app.notify("Business unit mise à jour.");
        }
    };
    view! {
        <form class="form-grid bu-form" on:submit=submit>
            <label class="field">
                <span>"Nom"</span>
                <input
                    prop:value=move || name.get()
                    on:input=move |ev| {
                        name.set(input_value(&ev));
                        touched.set(true);
                    }
                    aria-invalid=move || duplicate().to_string()
                />
            </label>
            <label class="field">
                <span>"Business unit parente"</span>
                <SearchSelect
                    aria_label="Business unit parente"
                    placeholder="Aucune (racine)"
                    options=parent_options
                    selected=parent
                    on_change=Callback::new(move |value| parent.set(value))
                />
            </label>
            <label class="field field-wide">
                <span>"Description"</span>
                <input
                    prop:value=move || description.get()
                    on:input=move |ev| description.set(input_value(&ev))
                />
            </label>
            {move || {
                if empty() && touched.get() {
                    Some(view! { <p class="field-error field-wide">"Le nom est obligatoire."</p> }.into_any())
                } else if duplicate() {
                    Some(view! { <p class="field-error field-wide">"Une autre business unit porte déjà ce nom."</p> }.into_any())
                } else {
                    None
                }
            }}
            <div class="actions field-wide">
                <button class="btn primary" type="submit" disabled=invalid>"Enregistrer"</button>
            </div>
        </form>
    }
}

#[component]
fn MergeUnitForm(
    app: App,
    source: ObjectId,
    source_name: String,
    targets: Vec<(String, String)>,
) -> impl IntoView {
    let target = RwSignal::new(
        targets
            .first()
            .map(|(id, _)| id.clone())
            .unwrap_or_default(),
    );
    let target_options = options_from_pairs(targets);
    let submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let Some(target_id) = parse_object_id(&target.get()) else {
            return;
        };
        if let Some(merge) = app.run(repo().map_merge_business_units(source, target_id)) {
            app.notify(format!(
                "Business unit fusionnée : {} produit(s) et {} sous-unité(s) déplacés.",
                merge.products_moved, merge.children_moved
            ));
            app.navigate(Route::BusinessUnits {
                focus: Some(target_id),
            });
        }
    };
    view! {
        <form class="form-grid bu-form" on:submit=submit>
            <p class="field-help field-wide">
                {format!(
                    "Les produits et sous-unités de « {source_name} » seront déplacés, puis « {source_name} » sera supprimé."
                )}
            </p>
            <label class="field field-wide">
                <span>"Fusionner dans"</span>
                <SearchSelect
                    aria_label="Fusionner dans"
                    options=target_options
                    selected=target
                    on_change=Callback::new(move |value| target.set(value))
                />
            </label>
            <div class="actions field-wide">
                <button class="btn" type="submit">"Fusionner"</button>
            </div>
        </form>
    }
}

#[component]
fn DeleteUnitForm(
    app: App,
    unit_id: ObjectId,
    name: String,
    product_count: usize,
    children_count: usize,
    parent_name: Option<String>,
) -> impl IntoView {
    let target = parent_name
        .map(|parent| format!("remonteront sous « {parent} »"))
        .unwrap_or_else(|| "reviendront à la racine".to_string());
    view! {
        <form class="form-grid bu-form" on:submit=move |ev: web_sys::SubmitEvent| {
            ev.prevent_default();
            if let Some(removal) = app.run(repo().map_delete_business_unit(unit_id)) {
                app.notify(format!(
                    "Business unit supprimée : {} produit(s) détaché(s), {} sous-unité(s) replacé(s).",
                    removal.products_detached, removal.children_reparented
                ));
                app.navigate(Route::BusinessUnits { focus: None });
            }
        }>
            <p class="field-help field-wide">
                {format!(
                    "« {name} » sera supprimé. {product_count} produit(s) seront détachés ; {children_count} sous-unité(s) {target}."
                )}
            </p>
            <div class="actions field-wide">
                <button class="btn danger" type="submit">"Supprimer définitivement"</button>
            </div>
        </form>
    }
}

#[component]
fn DetachProductButton(app: App, product: ObjectId, product_name: String) -> impl IntoView {
    view! {
        <form class="inline-form bu-detach-form" on:submit=move |ev: web_sys::SubmitEvent| {
            ev.prevent_default();
            if app.run(repo().map_set_product_business_unit(product, None)).is_some() {
                app.notify(format!("« {product_name} » détaché de sa business unit."));
            }
        }>
            <button class="btn ghost small" type="submit">"Détacher"</button>
        </form>
    }
}

#[component]
fn AttachProductForm(
    app: App,
    product: ObjectId,
    product_name: String,
    units: Vec<(String, String)>,
) -> impl IntoView {
    let value = RwSignal::new(units.first().map(|(id, _)| id.clone()).unwrap_or_default());
    let choices = options_from_pairs(units);
    view! {
        <form class="inline-form bu-attach-form" on:submit=move |ev: web_sys::SubmitEvent| {
            ev.prevent_default();
            if let Some(unit_id) = parse_object_id(&value.get()) {
                if app.run(repo().map_set_product_business_unit(product, Some(unit_id))).is_some() {
                    app.notify(format!("« {product_name} » rattaché à sa business unit."));
                }
            }
        }>
            <SearchSelect
                aria_label=format!("Business unit de {product_name}")
                options=choices
                selected=value
                on_change=Callback::new(move |next| value.set(next))
            />
            <button class="btn small" type="submit">"Rattacher"</button>
        </form>
    }
}
