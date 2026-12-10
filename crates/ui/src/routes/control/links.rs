//! Onglet Liens : diagnostic des liens invalides, en lecture seule.

use super::scope::ContextSets;
use crate::state::repo;
use archifier_core::{LinkStatus, ObjectId};
use leptos::prelude::*;

#[component]
pub(crate) fn BrokenLinks(object: Option<ObjectId>, scope: Option<ContextSets>) -> impl IntoView {
    let links: Vec<_> = repo()
        .broken_links()
        .into_iter()
        .filter(|link| {
            object.is_none_or(|object| link.link.source_object_id == object)
                && scope
                    .as_ref()
                    .is_none_or(|scope| scope.contains(link.link.source_object_id))
        })
        .collect();
    view! {
        <section class="table-wrap">
            <p class="muted small">
                "Diagnostic en lecture seule : aucun lien n’est corrigé ni supprimé automatiquement."
            </p>
            {if links.is_empty() {
                view! { <p class="callout ok">"Aucun lien invalide détecté."</p> }.into_any()
            } else {
                view! {
                    <table class="table">
                        <thead>
                            <tr>
                                <th>"Code"</th>
                                <th>"Statut"</th>
                                <th>"Source"</th>
                                <th>"Cible"</th>
                                <th>"Contexte"</th>
                                <th>"Propriétaire"</th>
                            </tr>
                        </thead>
                        <tbody>
                            {links.into_iter().map(|diagnostic| {
                                let (label, badge) = match diagnostic.link.status {
                                    LinkStatus::Broken => ("Cassé", "badge expired"),
                                    LinkStatus::Archived => ("Archivé", "badge archived"),
                                    LinkStatus::Ok => ("Valide", "badge ok"),
                                };
                                let target_uri = diagnostic.link.target_uri.clone();
                                let target_view = match diagnostic.target.clone() {
                                    Some(target) => view! {
                                        <a href=target.href>{target.name.clone()}</a>
                                    }.into_any(),
                                    None => view! { <span class="muted">"objet absent"</span> }.into_any(),
                                };
                                let owner_view = match diagnostic.owner.clone() {
                                    Some(owner) => view! {
                                        <a href=owner.href>{owner.name.clone()}</a>
                                    }.into_any(),
                                    None => view! { <span class="muted">"—"</span> }.into_any(),
                                };
                                view! {
                                    <tr>
                                        <td class="mono">{diagnostic.code.clone()}</td>
                                        <td><span class=badge>{label}</span></td>
                                        <td>
                                            <a href=diagnostic.source.href.clone()>
                                                {diagnostic.source.name.clone()}
                                            </a>
                                        </td>
                                        <td>
                                            {target_view}
                                            <div class="muted small mono">{target_uri}</div>
                                        </td>
                                        <td class="mono small">{diagnostic.context.clone()}</td>
                                        <td>{owner_view}</td>
                                    </tr>
                                }
                            }).collect_view()}
                        </tbody>
                    </table>
                }.into_any()
            }}
        </section>
    }
}
