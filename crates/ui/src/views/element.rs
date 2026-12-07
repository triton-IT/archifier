//! Fiche d'un élément : contexte système, propriétés, relations, hiérarchie,
//! documentation et historique.

use crate::components::{
    notation_label, relation_label, Empty, EntityKind, ExportMarkdownButton, LifecycleBadge,
    Markdown, RevisionCompare,
};
use crate::design_system::{SearchSelect, SelectOption};
use crate::focus::{
    build_focus_context, focus_context_card, focus_layout, items_list, panel, panel_visible,
    visible_rows, FocusGraph, FocusLink, FocusNode, PageFilter,
};
use crate::state::{input_value, parse_object_id, repo, App};
use archifier_core::ObjectId;
use archifier_repo::ElementFilter;
use leptos::prelude::*;
use std::collections::BTreeMap;

#[component]
pub fn ElementView(app: App, id: ObjectId) -> impl IntoView {
    let detail = move || {
        let _ = app.version.get();
        repo().element_detail(id)
    };
    let (draft, set_draft) = signal(repo().documentation(id));
    let (editing, set_editing) = signal(false);

    let save = move || {
        if app
            .run(repo().set_documentation(id, &draft.get()))
            .is_some()
        {
            set_editing.set(false);
            app.notify("Documentation enregistrée.");
        }
    };

    let initial_parent = repo()
        .hierarchy(id)
        .ok()
        .and_then(|hierarchy| hierarchy.parent)
        .map(|parent| parent.id.to_string())
        .unwrap_or_default();
    let (parent_choice, set_parent_choice) = signal(initial_parent);
    let (hierarchy_error, set_hierarchy_error) = signal(None::<String>);

    let apply_parent = move || {
        let Some(parent) = parse_object_id(&parent_choice.get()) else {
            set_hierarchy_error.set(Some("Choisissez un parent dans la liste.".into()));
            return;
        };
        match repo().set_parent(id, Some(parent)) {
            Ok(()) => {
                set_hierarchy_error.set(None);
                set_parent_choice.set(parent.to_string());
                app.notify("Parent défini.");
                app.refresh();
            }
            Err(error) => {
                set_hierarchy_error.set(Some(format!("{} - {}", error.message, error.code)));
                app.fail(&error);
            }
        }
    };

    let detach = move || match repo().set_parent(id, None) {
        Ok(()) => {
            set_hierarchy_error.set(None);
            set_parent_choice.set(String::new());
            app.notify("Élément détaché de son parent.");
            app.refresh();
        }
        Err(error) => {
            set_hierarchy_error.set(Some(format!("{} - {}", error.message, error.code)));
            app.fail(&error);
        }
    };

    view! {
        <main class="page entity-page entity-focus-page">
            {move || match detail() {
                None => view! { <Empty text="Élément introuvable.".into() /> }.into_any(),
                Some(view_model) => {
                    let element = view_model.element.clone();
                    let object = element.object.clone();
                    let notation = element.notation;
                    let kind_label = repo()
                        .metamodel()
                        .profile_for(notation)
                        .and_then(|profile| profile.element_by_metaclass(&element.metaclass))
                        .map(|definition| definition.label.clone())
                        .unwrap_or_else(|| element.metaclass.clone());
                    let hierarchy = repo().hierarchy(id);

                    // Contexte système : l'élément au centre, ses relations
                    // entrantes et sortantes, son parent et ses enfants.
                    let mut left_nodes: BTreeMap<ObjectId, FocusNode> = BTreeMap::new();
                    let mut right_nodes: BTreeMap<ObjectId, FocusNode> = BTreeMap::new();
                    let mut links: Vec<FocusLink> = Vec::new();
                    for relation in &view_model.incoming {
                        let label = relation_label(notation, &relation.relation_type);
                        left_nodes.entry(relation.other_id).or_insert(FocusNode {
                            id: relation.other_id,
                            label: relation.other_name.clone(),
                            sublabel: format!("{} · {label}", relation.other_type.label()),
                            color_key: "external".into(),
                            route: relation.href.clone(),
                        });
                        links.push(FocusLink {
                            from: relation.other_id,
                            to: object.id,
                            label,
                        });
                    }
                    for relation in &view_model.outgoing {
                        let label = relation_label(notation, &relation.relation_type);
                        if !left_nodes.contains_key(&relation.other_id) {
                            right_nodes.entry(relation.other_id).or_insert(FocusNode {
                                id: relation.other_id,
                                label: relation.other_name.clone(),
                                sublabel: format!("{} · {label}", relation.other_type.label()),
                                color_key: "external".into(),
                                route: relation.href.clone(),
                            });
                        }
                        links.push(FocusLink {
                            from: object.id,
                            to: relation.other_id,
                            label,
                        });
                    }
                    if let Ok(hierarchy) = &hierarchy {
                        if let Some(parent) = &hierarchy.parent {
                            left_nodes.entry(parent.id).or_insert(FocusNode {
                                id: parent.id,
                                label: parent.name.clone(),
                                sublabel: "Élément parent".into(),
                                color_key: "external".into(),
                                route: parent.href.clone(),
                            });
                            links.push(FocusLink {
                                from: parent.id,
                                to: object.id,
                                label: "parent".into(),
                            });
                        }
                        for child in &hierarchy.children {
                            if !left_nodes.contains_key(&child.object.id) {
                                right_nodes.entry(child.object.id).or_insert(FocusNode {
                                    id: child.object.id,
                                    label: child.object.name.clone(),
                                    sublabel: "Élément enfant".into(),
                                    color_key: "external".into(),
                                    route: child.object.href.clone(),
                                });
                            }
                            links.push(FocusLink {
                                from: object.id,
                                to: child.object.id,
                                label: "enfant".into(),
                            });
                        }
                    }
                    let left: Vec<FocusNode> = left_nodes.into_values().collect();
                    let right: Vec<FocusNode> = right_nodes.into_values().collect();
                    let relation_count = view_model.incoming.len() + view_model.outgoing.len();
                    let usage_count = view_model.usages.diagrams.len()
                        + view_model.usages.stories.len()
                        + view_model.usages.interfaces.len();
                    let context = build_focus_context(FocusGraph {
                        center_id: object.id,
                        center_label: object.name.clone(),
                        center_meta: format!(
                            "{} · {} · révision {}",
                            element.metaclass,
                            notation_label(notation),
                            object.revision
                        ),
                        center_badge: Some(if relation_count <= 1 {
                            format!("{relation_count} relation")
                        } else {
                            format!("{relation_count} relations")
                        }),
                        empty_label: None,
                        inside: Vec::new(),
                        left_label: (!left.is_empty()).then_some("AMONT".into()),
                        left,
                        right_label: (!right.is_empty()).then_some("AVAL".into()),
                        right,
                        links,
                        center_legend: "Élément".into(),
                        inside_legend: None,
                        around_legend: Some("Objet lié".into()),
                    });
                    let relations_summary = if relation_count <= 1 {
                        format!("{relation_count} relation")
                    } else {
                        format!("{relation_count} relations")
                    };
                    let usage_label = if usage_count <= 1 {
                        format!("{usage_count} usage")
                    } else {
                        format!("{usage_count} usages")
                    };
                    let linked_count = context.around_count();
                    let context_summary = format!(
                        "{relations_summary} · {usage_label} · {linked_count} élément(s) lié(s)"
                    );
                    let relation_ids: Vec<ObjectId> = view_model
                        .incoming
                        .iter()
                        .chain(view_model.outgoing.iter())
                        .map(|relation| relation.other_id)
                        .collect();
                    let usage_ids: Vec<ObjectId> = view_model
                        .usages
                        .diagrams
                        .iter()
                        .chain(view_model.usages.stories.iter())
                        .chain(view_model.usages.interfaces.iter())
                        .map(|usage| usage.id)
                        .collect();
                    let mut filter_ids = context.all_ids();
                    filter_ids.extend(relation_ids.iter().copied());
                    filter_ids.extend(usage_ids.iter().copied());
                    if let Ok(hierarchy) = &hierarchy {
                        filter_ids.extend(hierarchy.parent.iter().map(|parent| parent.id));
                        filter_ids.extend(
                            hierarchy
                                .children
                                .iter()
                                .map(|child| child.object.id),
                        );
                    }
                    let filter = PageFilter::new(filter_ids, Some(object.id));
                    let context_card = focus_context_card(
                        context_summary,
                        context,
                        Some((format!("#/graph/{}", object.id), "Graphe de dépendances".into())),
                        filter.clone(),
                    );

                    let left_panels = vec![
                        panel(
                            "Propriétés",
                            if element.semantic_properties.is_empty() {
                                view! { <Empty text="Aucune propriété déclarée.".into() /> }.into_any()
                            } else {
                                view! {
                                    <dl class="props">
                                        {element.semantic_properties.clone().into_iter().map(|(key, value)| view! {
                                            <div>
                                                <dt>{key}</dt>
                                                <dd>{value.as_str().unwrap_or(&value.to_string()).to_string()}</dd>
                                            </div>
                                        }).collect_view()}
                                    </dl>
                                }.into_any()
                            },
                        ),
                        panel(
                            "Hiérarchie",
                            {match hierarchy {
                                Err(error) => view! {
                                    <p class="banner error inline">
                                        {format!("{} - {}", error.message, error.code)}
                                    </p>
                                }.into_any(),
                                Ok(hierarchy) => {
                                    let ancestors = hierarchy
                                        .ancestors
                                        .iter()
                                        .rev()
                                        .cloned()
                                        .collect::<Vec<_>>();
                                    let parent = hierarchy.parent.clone();
                                    let parent_archived = hierarchy.parent_archived;
                                    let root = hierarchy.root.clone();
                                    let children = hierarchy.children.clone();
                                    let candidates = repo().elements(&ElementFilter {
                                        notation: Some(notation),
                                        ..Default::default()
                                    });
                                    let parent_options = {
                                        let mut options =
                                            vec![SelectOption::new("", "- Aucun parent -")];
                                        options.extend(
                                            candidates
                                                .iter()
                                                .filter(|candidate| candidate.id != id)
                                                .map(|candidate| {
                                                    SelectOption::new(
                                                        candidate.id.to_string(),
                                                        candidate.name.clone(),
                                                    )
                                                }),
                                        );
                                        options
                                    };
                                    view! {
                                        <p>
                                            <strong>"Parent : "</strong>
                                            {match parent {
                                                Some(parent) => view! {
                                                    <a href=parent.href>{parent.name.clone()}</a>
                                                }.into_any(),
                                                None => view! {
                                                    <span class="muted">"aucun (racine)"</span>
                                                }.into_any(),
                                            }}
                                            {parent_archived.then(|| view! {
                                                <span class="badge archived">"parent archivé"</span>
                                            })}
                                        </p>
                                        <p class="muted small">
                                            "Fil d'Ariane : "
                                            {ancestors.into_iter().map(|ancestor| view! {
                                                <a href=ancestor.href>{ancestor.name.clone()}</a>
                                                <span>" / "</span>
                                            }).collect_view()}
                                            <strong>{root.name.clone()}</strong>
                                        </p>

                                        <h3>"Enfants directs"</h3>
                                        {items_list(
                                            &filter,
                                            "Aucun enfant direct.",
                                            children,
                                            |node| node.object.id,
                                            |node| view! {
                                                <li>
                                                    <a href=node.object.href>
                                                        {node.object.name.clone()}
                                                    </a>
                                                    <span class="badge none">
                                                        {format!("profondeur {}", node.depth)}
                                                    </span>
                                                    {node.archived_parent.then(|| view! {
                                                        <span class="badge archived">
                                                            "parent archivé"
                                                        </span>
                                                    })}
                                                </li>
                                            }.into_any(),
                                        )}

                                        <label class="field">
                                            <span>"Nouveau parent"</span>
                                            <SearchSelect
                                                aria_label="Nouveau parent"
                                                placeholder="- Aucun parent -"
                                                options=parent_options
                                                selected=parent_choice
                                                on_change=Callback::new(move |value: String| {
                                                    set_parent_choice.set(value);
                                                    set_hierarchy_error.set(None);
                                                })
                                            />
                                        </label>
                                        <div class="actions">
                                            <button
                                                class="btn primary"
                                                on:click=move |_| apply_parent()
                                            >
                                                "Définir le parent"
                                            </button>
                                            <button class="btn" on:click=move |_| detach()>
                                                "Détacher"
                                            </button>
                                        </div>
                                        {move || hierarchy_error.get().map(|message| view! {
                                            <p class="banner error inline">{message}</p>
                                        })}
                                    }.into_any()
                                }
                            }}
                            .into_any(),
                        ),
                    ];

                    let right_panels = vec![
                        panel_visible(
                            "Relations",
                            &filter,
                            relation_ids,
                            view! {
                                <div class="relations">
                                    <h3>"Sortantes"</h3>
                                    {visible_rows(
                                        &filter,
                                        "Aucune relation sortante.",
                                        view_model.outgoing.clone(),
                                        |relation| relation.other_id,
                                        move |rel| view! {
                                            <div class="relation">
                                                <span class="rel-type">{relation_label(notation, &rel.relation_type)}</span>
                                                <a href=rel.href>{rel.other_name.clone()}</a>
                                            </div>
                                        }.into_any(),
                                    )}
                                    <h3>"Entrantes"</h3>
                                    {visible_rows(
                                        &filter,
                                        "Aucune relation entrante.",
                                        view_model.incoming.clone(),
                                        |relation| relation.other_id,
                                        move |rel| view! {
                                            <div class="relation">
                                                <a href=rel.href>{rel.other_name.clone()}</a>
                                                <span class="rel-type">{relation_label(notation, &rel.relation_type)}</span>
                                            </div>
                                        }.into_any(),
                                    )}
                                </div>
                            }
                            .into_any(),
                        ),
                        panel_visible(
                            "Utilisé par",
                            &filter,
                            usage_ids,
                            view! {
                                <ul class="link-list">
                                    <li>
                                        <strong>"Vues : "</strong>
                                        {visible_rows(
                                            &filter,
                                            "aucune",
                                            view_model.usages.diagrams.clone(),
                                            |diagram| diagram.id,
                                            |diagram| view! {
                                                <a href=diagram.href>{diagram.name.clone()}</a>
                                            }.into_any(),
                                        )}
                                    </li>
                                    <li>
                                        <strong>"Stories : "</strong>
                                        {visible_rows(
                                            &filter,
                                            "aucune",
                                            view_model.usages.stories.clone(),
                                            |story| story.id,
                                            |story| view! {
                                                <a href=story.href>{story.name.clone()}</a>
                                            }.into_any(),
                                        )}
                                    </li>
                                    <li>
                                        <strong>"Interfaces : "</strong>
                                        {visible_rows(
                                            &filter,
                                            "aucune",
                                            view_model.usages.interfaces.clone(),
                                            |interface| interface.id,
                                            |interface| view! {
                                                <a href=interface.href>{interface.name.clone()}</a>
                                            }.into_any(),
                                        )}
                                    </li>
                                </ul>
                            }
                            .into_any(),
                        ),
                        panel(
                            "Documentation",
                            view! {
                                <div class="actions">
                                    <button class="btn" on:click=move |_| set_editing.update(|value| *value = !*value)>
                                        {move || if editing.get() { "Aperçu" } else { "Modifier" }}
                                    </button>
                                </div>
                                {move || if editing.get() {
                                    view! {
                                        <div class="editor">
                                            <textarea
                                                rows="10"
                                                prop:value=move || draft.get()
                                                on:input=move |ev| set_draft.set(input_value(&ev))
                                                placeholder="Markdown - liens internes : arch://element/01J."
                                            ></textarea>
                                            <div class="actions">
                                                <button class="btn primary" on:click=move |_| save()>"Enregistrer"</button>
                                                <button class="btn ghost" on:click=move |_| set_editing.set(false)>"Annuler"</button>
                                            </div>
                                        </div>
                                    }.into_any()
                                } else {
                                    view! { <Markdown markdown=draft.get() /> }.into_any()
                                }}
                            }
                            .into_any(),
                        ),
                        view! { <RevisionCompare app=app id=id /> }.into_any(),
                    ];

                    view! {
                        <header class="page-head">
                            <nav class="map-breadcrumb" aria-label="Fil d'Ariane">
                                <a href=format!("#/view/domains/{}", object.responsible_domain_id)>
                                    {view_model.domain_name.clone()}
                                </a>
                                <span>"›"</span>
                                <span aria-current="page">{object.name.clone()}</span>
                            </nav>
                            <div class="entity-title">
                                <div>
                                    <EntityKind label=kind_label icon="#i-layers" tone="tone-blue" />
                                    <h1>{object.name.clone()}</h1>
                                    <p class="muted">
                                        {element.metaclass.clone()}
                                        {" · "}
                                        {notation_label(element.notation)}
                                        {" · révision "}
                                        {object.revision}
                                    </p>
                                </div>
                                <div class="actions">
                                    <ExportMarkdownButton app=app id=id domain=false />
                                    <a class="btn" href=format!("#/graph/{}", object.id)>
                                        "Graphe de dépendances"
                                    </a>
                                </div>
                            </div>
                            <p class="muted small">
                                <LifecycleBadge lifecycle=object.lifecycle />
                            </p>
                        </header>
                        {focus_layout(left_panels, context_card, right_panels)}
                        <p class="muted small mono">
                            {"ID "} {object.id.to_string()}
                            {" · arch://element/"} {object.id.to_string()}
                        </p>
                    }.into_any()
                }
            }}
        </main>
    }
}
