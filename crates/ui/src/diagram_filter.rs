//! Filtres de type communs aux schémas authored.
//!
//! Un filtre masque des nœuds **et** les arêtes dont une extrémité disparaît.
//! Il ne touche ni à la géométrie, ni au cadrage : c'est un état de lecture
//! local, jamais une commande de vue.

use crate::design::commands::{interface_type_key, NodeFacts};
use crate::i18n::{t, tf};
use crate::state::{is_checked, repo};
use archifier_core::{DiagramLayout, ObjectId};
use leptos::prelude::*;
use std::collections::{HashMap, HashSet};

/// Une ligne du panneau de filtres : un type d'objet et son effectif.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeOption {
    pub key: String,
    pub label: String,
    pub count: usize,
    /// Le type du sujet de la vue reste toujours visible.
    pub locked: bool,
}

/// Clé stable d'un objet, alignée sur `NodeFacts::type_key`.
pub fn object_type_key(id: ObjectId) -> Option<String> {
    let repository = repo();
    if let Some(element) = repository.element(id) {
        return Some(format!(
            "element:{}:{}",
            element.notation.as_str(),
            element.metaclass
        ));
    }
    if let Some(interface) = repository.interface_detail(id) {
        return Some(interface_type_key(interface.interface.category));
    }
    if repository.diagram_detail(id).is_some() {
        return Some("diagram".to_string());
    }
    repository
        .map_data()
        .object_label(id)
        .map(|(kind, _)| format!("map:{}", kind.as_str()))
}

/// Type verrouillé du schéma : celui de son objet principal.
pub fn subject_type_key(subject_id: Option<ObjectId>) -> Option<String> {
    subject_id.and_then(object_type_key)
}

/// Agrège des couples `(clé de type, libellé)` en lignes de filtre.
///
/// Le type du sujet est verrouillé et remonte en tête de liste.
pub fn group_type_options<I>(items: I, subject_type: Option<&str>) -> Vec<TypeOption>
where
    I: IntoIterator<Item = (String, String)>,
{
    let mut grouped: HashMap<String, (String, usize)> = HashMap::new();
    for (key, label) in items {
        let entry = grouped.entry(key).or_insert_with(|| (label, 0));
        entry.1 += 1;
    }

    let mut options: Vec<TypeOption> = grouped
        .into_iter()
        .map(|(key, (label, count))| TypeOption {
            locked: subject_type == Some(key.as_str()),
            key,
            label,
            count,
        })
        .collect();
    options.sort_by(|left, right| {
        (!left.locked, left.label.to_lowercase(), left.key.clone()).cmp(&(
            !right.locked,
            right.label.to_lowercase(),
            right.key.clone(),
        ))
    });
    options
}

/// Agrège les nœuds d'un schéma authored par type.
pub fn type_options(
    facts: &HashMap<String, NodeFacts>,
    subject_type: Option<&str>,
) -> Vec<TypeOption> {
    group_type_options(
        facts
            .values()
            .map(|fact| (fact.type_key.clone(), fact.type_label.clone())),
        subject_type,
    )
}

/// Nœuds encore visibles après application des types masqués.
pub fn visible_node_ids(
    layout: &DiagramLayout,
    facts: &HashMap<String, NodeFacts>,
    hidden: &HashSet<String>,
) -> HashSet<String> {
    layout
        .nodes
        .iter()
        .filter(|node| {
            facts
                .get(&node.id)
                .map(|fact| !hidden.contains(&fact.type_key))
                .unwrap_or(true)
        })
        .map(|node| node.id.clone())
        .collect()
}

/// Panneau de filtres partagé par l'Atelier et les schémas de Story.
///
/// `on_fit` est optionnel : quand il est fourni, le panneau expose l'action
/// explicite « Recadrer sur le visible ». Le filtrage lui-même ne déplace
/// jamais la caméra.
#[component]
pub fn DiagramTypeFilter(
    #[prop(into)] options: Signal<Vec<TypeOption>>,
    hidden: RwSignal<HashSet<String>>,
    #[prop(optional)] on_fit: Option<Callback<()>>,
    #[prop(optional, into)] class: String,
) -> AnyView {
    let hidden_count = move || {
        let hidden = hidden.get();
        options
            .get()
            .iter()
            .filter(|option| hidden.contains(&option.key))
            .map(|option| option.count)
            .sum::<usize>()
    };
    let summary_label = move || {
        let count = hidden_count();
        if count == 0 {
            t("diagram.filters")
        } else {
            tf("diagram.filters.active", &[("count", count.to_string())])
        }
    };
    let reset = move |_| hidden.set(HashSet::new());
    let fit_view = on_fit.map(|fit| {
        view! {
            <button
                type="button"
                class="btn ghost small"
                on:click=move |_| fit.run(())
            >
                {t("diagram.filters.fit")}
            </button>
        }
    });

    view! {
        <details
            class=format!("diagram-filters {class}")
            class:is-empty=move || options.get().is_empty()
            data-popover="true"
            on:click=move |ev| ev.stop_propagation()
        >
            <summary class="btn ghost small" aria-label=t("diagram.filters")>
                {summary_label}
            </summary>
            <div class="diagram-filter-menu" role="group" aria-label=t("diagram.filters")>
                <p class="muted small">{t("diagram.filters.hint")}</p>
                {move || {
                    let hidden_now = hidden.get();
                    options.get().into_iter().map(|option| {
                        let key_for_checked = option.key.clone();
                        let key_for_change = option.key.clone();
                        let checked = !hidden_now.contains(&key_for_checked);
                        let locked = option.locked;
                        view! {
                            <label class="diagram-filter-option" class:locked=locked>
                                <input
                                    type="checkbox"
                                    prop:checked=checked
                                    disabled=locked
                                    on:change=move |ev| {
                                        if is_checked(&ev) {
                                            hidden.update(|set| {
                                                set.remove(&key_for_change);
                                            });
                                        } else {
                                            hidden.update(|set| {
                                                set.insert(key_for_change.clone());
                                            });
                                        }
                                    }
                                />
                                <span class="diagram-filter-label">{option.label}</span>
                                <span class="diagram-filter-count">{option.count}</span>
                                {locked.then(|| view! {
                                    <span class="badge ghost">{t("diagram.filters.subject")}</span>
                                })}
                            </label>
                        }
                    }).collect_view()
                }}
                <div class="diagram-filter-actions">
                    <button
                        type="button"
                        class="btn ghost small"
                        disabled=move || hidden.get().is_empty()
                        on:click=reset
                    >
                        {t("diagram.filters.reset")}
                    </button>
                    {fit_view}
                </div>
            </div>
        </details>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;
    use archifier_core::{DiagramNode, NodeKind};

    fn fact(key: &str, label: &str) -> NodeFacts {
        NodeFacts {
            name: label.into(),
            type_key: key.into(),
            type_label: label.into(),
            domain_name: String::new(),
            glyph: "rect".into(),
            temporal: None,
            version_label: None,
            archived: false,
        }
    }

    fn node(id: &str) -> DiagramNode {
        DiagramNode {
            id: id.into(),
            object_id: ObjectId::from_parts(1, 1),
            kind: NodeKind::Element,
            version_id: None,
            x: 0.0,
            y: 0.0,
            w: 100.0,
            h: 60.0,
            layer_id: None,
            zone_id: None,
            collapsed: false,
            port: None,
            style_override: Default::default(),
        }
    }

    #[test]
    fn type_options_lock_the_subject_and_sort_by_label() {
        let mut facts = HashMap::new();
        facts.insert(
            "a".into(),
            fact("element:ARCHIMATE:ApplicationComponent", "Composant"),
        );
        facts.insert(
            "b".into(),
            fact("element:ARCHIMATE:ApplicationComponent", "Composant"),
        );
        facts.insert(
            "c".into(),
            fact("interface:application", "Interface Applicatif"),
        );

        let options = type_options(&facts, Some("element:ARCHIMATE:ApplicationComponent"));
        assert_eq!(options.len(), 2);
        assert!(options[0].locked);
        assert_eq!(options[0].count, 2);
        assert!(!options[1].locked);
    }

    #[test]
    fn hidden_type_removes_nodes_and_keeps_unknown_facts_visible() {
        let mut facts = HashMap::new();
        facts.insert("a".into(), fact("ta", "A"));
        facts.insert("b".into(), fact("tb", "B"));
        let layout = DiagramLayout {
            nodes: vec![node("a"), node("b"), node("unknown")],
            ..Default::default()
        };
        let hidden = HashSet::from(["ta".to_string()]);
        let visible = visible_node_ids(&layout, &facts, &hidden);
        assert!(!visible.contains("a"));
        assert!(visible.contains("b"));
        assert!(visible.contains("unknown"));
    }
}
