//! Gestion des géographies (sites, régions, datacenters, cloud).
//!
//! Une géographie est une entité persistée ; elle se rattache aux business units.
//! Les produits héritent de la géographie de leur business unit, jamais d'une
//! chaîne libre.

use crate::design_system::{SearchSelect, SelectOption};
use crate::entity_help::{EntityHelp, EntityHelpTopic};
use crate::state::{input_value, parse_object_id, repo, App};
use archifier_core::map::*;
use archifier_repo::map::{NewSite, UpdateSite};
use leptos::prelude::*;

#[allow(non_snake_case)]
#[component]
pub fn SitesPage(app: App) -> impl IntoView {
    let _ = app.version.get();
    let data = repo().map_data();
    let sites = data.sites.clone();
    let has_sites = !sites.is_empty();
    let business_units = data
        .business_units_in_tree_order()
        .into_iter()
        .map(|(unit, depth)| (unit.clone(), depth))
        .collect::<Vec<_>>();
    let has_business_units = !business_units.is_empty();

    let name = RwSignal::new(String::new());
    let description = RwSignal::new(String::new());
    let kind = RwSignal::new(SiteKind::Site);

    let create = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let input = NewSite {
            name: name.get(),
            kind: kind.get(),
            description: description.get(),
            parent_site_id: None,
        };
        if let Some(_id) = app.run(repo().map_create_site(input)) {
            name.set(String::new());
            description.set(String::new());
            kind.set(SiteKind::Site);
            app.notify("Géographie créée.");
        }
    };

    let site_rows = sites
        .into_iter()
        .map(|site| {
            let id = site.id;
            let site_name = site.name.clone();
            let site_description = site.description.clone();
            let site_kind = site.kind;
            let parent_site_id = site.parent_site_id;
            let update_name = site.name.clone();
            let update_description = site.description.clone();
            let update_kind = site.kind;
            let kind_select = site.kind;
            view! {
                <li class="site-row">
                    <input
                        class="site-name"
                        type="text"
                        aria-label="Nom de la géographie"
                        prop:value=site_name
                        on:change=move |ev| {
                            app.run(repo().map_update_site(
                                id,
                                UpdateSite {
                                    name: input_value(&ev),
                                    kind: update_kind,
                                    description: update_description.clone(),
                                    parent_site_id,
                                },
                            ));
                        }
                    />
                    <select
                        aria-label="Type de géographie"
                        prop:value=site_kind.as_str()
                        on:change=move |ev| {
                            if let Some(kind) = SiteKind::parse(&input_value(&ev)) {
                                app.run(repo().map_update_site(
                                    id,
                                    UpdateSite {
                                        name: update_name.clone(),
                                        kind,
                                        description: site_description.clone(),
                                        parent_site_id,
                                    },
                                ));
                            }
                        }
                    >
                        {SiteKind::ALL.iter().copied().map(|candidate| view! {
                            <option value=candidate.as_str() selected=candidate == kind_select>
                                {candidate.label()}
                            </option>
                        }).collect_view()}
                    </select>
                    <button
                        class="icon-btn"
                        type="button"
                        aria-label="Supprimer la géographie"
                        title="Supprimer la géographie"
                        on:click=move |_| {
                            app.run(repo().map_delete_site(id));
                        }
                    >
                        "×"
                    </button>
                </li>
            }
        })
        .collect_view();

    let bu_rows = business_units
        .into_iter()
        .map(|(unit, depth)| {
            let id = unit.id;
            let label = format!("{}{}", "— ".repeat(depth), unit.name);
            let current_value = data
                .business_unit_site(id)
                .map(|id| id.to_string())
                .unwrap_or_default();
            let site_choices = {
                let mut options = vec![SelectOption::new("", "Aucune géographie")];
                options.extend(
                    data.sites
                        .iter()
                        .map(|site| SelectOption::new(site.id.to_string(), site.name.clone())),
                );
                options
            };
            let current_signal = Signal::derive({
                let current_value = current_value.clone();
                move || current_value.clone()
            });
            view! {
                <li class="site-assignment-row">
                    <span class="site-assignment-label">{label}</span>
                    <SearchSelect
                        aria_label=format!("Géographie de {}", unit.name)
                        placeholder="Aucune géographie"
                        options=site_choices
                        selected=current_signal
                        on_change=Callback::new(move |value: String| {
                            app.run(repo().map_assign_business_unit_site(
                                id,
                                parse_object_id(&value),
                            ));
                        })
                    />
                </li>
            }
        })
        .collect_view();

    view! {
        <main class="page sites-page">
            <header class="page-head">
                <nav class="map-breadcrumb" aria-label="Fil d'Ariane">
                    <a href="#/business-units">"Organisation"</a><span>"›"</span>
                    <span aria-current="page">"Géographies"</span>
                </nav>
                <div class="entity-title">
                    <div>
                        <div class="entity-name-row">
                            <h1>"Géographies"</h1>
                            <EntityHelp topic=EntityHelpTopic::Site />
                        </div>
                        <p class="muted">
                            "Régions, pays, villes, sites, datacenters et clouds. Les produits héritent de la géographie de leur business unit."
                        </p>
                    </div>
                    <a class="btn ghost" href="#/business-units">"Retour à l'organisation"</a>
                </div>
            </header>

            <section class="card">
                <header class="card-head">
                    <h2 class="card-title">
                        <span class="card-icon tone-blue" aria-hidden="true">
                            <svg class="icon" aria-hidden="true"><use href="#i-plus"></use></svg>
                        </span>
                        <span>"Nouvelle géographie"</span>
                    </h2>
                </header>
                <div class="card-body">
                    <form class="site-create" on:submit=create>
                        <input
                            type="text"
                            aria-label="Nom de la nouvelle géographie"
                            placeholder="Nom (Europe, Paris, DC Lyon…)"
                            prop:value=move || name.get()
                            on:input=move |ev| name.set(input_value(&ev))
                        />
                        <select
                            aria-label="Type de la nouvelle géographie"
                            prop:value=move || kind.get().as_str()
                            on:change=move |ev| {
                                if let Some(next) = SiteKind::parse(&input_value(&ev)) {
                                    kind.set(next);
                                }
                            }
                        >
                            {SiteKind::ALL.iter().copied().map(|candidate| view! {
                                <option value=candidate.as_str()>{candidate.label()}</option>
                            }).collect_view()}
                        </select>
                        <input
                            type="text"
                            aria-label="Description de la nouvelle géographie"
                            placeholder="Description (facultatif)"
                            prop:value=move || description.get()
                            on:input=move |ev| description.set(input_value(&ev))
                        />
                        <button class="btn primary" type="submit">"Créer"</button>
                    </form>
                </div>
            </section>

            <section class="card">
                <header class="card-head">
                    <h2 class="card-title">
                        <span class="card-icon tone-teal" aria-hidden="true">
                            <svg class="icon" aria-hidden="true"><use href="#i-map"></use></svg>
                        </span>
                        <span>"Sites"</span>
                    </h2>
                </header>
                <div class="card-body">
                    {if !has_sites {
                        view! { <p class="empty">"Aucune géographie. Créez la première ci-dessus."</p> }.into_any()
                    } else {
                        view! { <ul class="site-list">{site_rows}</ul> }.into_any()
                    }}
                </div>
            </section>

            <section class="card">
                <header class="card-head">
                    <h2 class="card-title">
                        <span class="card-icon tone-violet" aria-hidden="true">
                            <svg class="icon" aria-hidden="true"><use href="#i-sitemap"></use></svg>
                        </span>
                        <span>"Rattachement des business units"</span>
                    </h2>
                </header>
                <div class="card-body">
                    {if !has_business_units {
                        view! { <p class="empty">"Aucune business unit à rattacher."</p> }.into_any()
                    } else {
                        view! { <ul class="site-assignment-list">{bu_rows}</ul> }.into_any()
                    }}
                </div>
            </section>
        </main>
    }
}
