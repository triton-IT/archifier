//! Onglets Inventaire et Couverture du métamodèle.

use super::scope::ContextSets;
use crate::components::LifecycleBadge;
use crate::i18n::t;
use crate::state::repo;
use archifier_core::ObjectId;
use leptos::prelude::*;

#[component]
pub(crate) fn Inventory(object: Option<ObjectId>, scope: Option<ContextSets>) -> impl IntoView {
    let map_items: Vec<archifier_core::map::MapSearchHit> = repo()
        .map_inventory()
        .into_iter()
        .filter(|item| object.is_none_or(|object| item.object_id == object))
        .filter(|item| {
            scope
                .as_ref()
                .is_none_or(|scope| scope.contains(item.object_id))
        })
        .collect();
    let objects: Vec<_> = repo()
        .all_objects()
        .into_iter()
        .filter(|item| object.is_none_or(|id| item.id == id))
        .collect();
    view! {
        <section class="table-wrap">
            {if map_items.is_empty() && objects.is_empty() {
                view! { <p class="callout">{t("control.inventory.empty")}</p> }.into_any()
            } else {
                view! {
                    {(!map_items.is_empty()).then(|| view! {
                        <h2 class="small caps">"Carte de l'entreprise"</h2>
                        <table class="table">
                            <thead>
                                <tr><th>"Nom"</th><th>"Détail"</th></tr>
                            </thead>
                            <tbody>
                                {map_items.into_iter().map(|item| view! {
                                    <tr>
                                        <td><a href=item.route.clone()>{item.label.clone()}</a></td>
                                        <td>{item.detail.clone()}</td>
                                    </tr>
                                }).collect_view()}
                            </tbody>
                        </table>
                    })}
                    {(!objects.is_empty()).then(|| view! {
                        <h2 class="small caps">"Référentiel historique MVP3"</h2>
                        {scope.is_some().then(|| view! {
                            <p class="muted small">"Le référentiel historique n'est pas filtré par le contexte."</p>
                        })}
                        <table class="table">
                            <thead>
                                <tr>
                                    <th>"Nom"</th><th>"Type"</th><th>"Espace de vues"</th><th>"Cycle"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {objects.into_iter().map(|object| view! {
                                    <tr>
                                        <td>
                                            <a href=format!("#/view/{}/{}", object.object_type.route_segment(), object.id)>
                                                {object.name.clone()}
                                            </a>
                                        </td>
                                        <td>{object.object_type.label()}</td>
                                        <td>{object.domain_name.clone()}</td>
                                        <td><LifecycleBadge lifecycle=object.lifecycle /></td>
                                    </tr>
                                }).collect_view()}
                            </tbody>
                        </table>
                    })}
                }.into_any()
            }}
        </section>
    }
}

#[component]
pub(crate) fn Coverage() -> impl IntoView {
    let coverage = repo().metamodel().coverage();
    view! {
        <section class="table-wrap">
            <table class="table">
                <thead>
                    <tr>
                        <th>{t("control.coverage.profile")}</th>
                        <th>{t("control.coverage.classes")}</th>
                        <th>{t("control.coverage.relations")}</th>
                    </tr>
                </thead>
                <tbody>
                    {coverage.into_iter().map(|(profile, classes, relations, rules)| view! {
                        <tr>
                            <td>{profile}</td>
                            <td>{format!("{classes}")}</td>
                            <td>{format!("{relations} · {rules} règles")}</td>
                        </tr>
                    }).collect_view()}
                </tbody>
            </table>
        </section>
    }
}
