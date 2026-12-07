//! Design system Archifier — primitives d'interface partagées.
//!
//! Les jetons visuels restent la source unique des couleurs, tailles et
//! espacements (`assets/tokens.css`). Ce module expose les composants qui
//! composent avec ces jetons. Première brique : un sélecteur filtrable pour
//! les références d'objets (équipes, produits, capacités, value streams…).

use crate::state::input_value;
use leptos::html::{Button, Div, Input};
use leptos::prelude::*;
use wasm_bindgen::JsCast;

/// Une entrée de sélecteur : valeur technique et libellé lisible.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
}

impl SelectOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }
}

impl From<(String, String)> for SelectOption {
    fn from((value, label): (String, String)) -> Self {
        Self { value, label }
    }
}

impl From<(&str, &str)> for SelectOption {
    fn from((value, label): (&str, &str)) -> Self {
        Self::new(value, label)
    }
}

/// Transforme une liste `(valeur, libellé)` en options de sélecteur.
pub fn options_from_pairs(pairs: Vec<(String, String)>) -> Vec<SelectOption> {
    pairs.into_iter().map(SelectOption::from).collect()
}

/// Normalise une chaîne pour la recherche : casse et accents français ignorés.
fn fold(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            'à' | 'â' | 'ä' | 'á' | 'ã' | 'À' | 'Â' | 'Ä' | 'Á' | 'Ã' => out.push('a'),
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => out.push('e'),
            'î' | 'ï' | 'í' | 'ì' | 'Î' | 'Ï' | 'Í' | 'Ì' => out.push('i'),
            'ô' | 'ö' | 'ó' | 'ò' | 'õ' | 'Ô' | 'Ö' | 'Ó' | 'Ò' | 'Õ' => out.push('o'),
            'ù' | 'û' | 'ü' | 'ú' | 'Ù' | 'Û' | 'Ü' | 'Ú' => out.push('u'),
            'ç' | 'Ç' => out.push('c'),
            'ñ' | 'Ñ' => out.push('n'),
            'œ' | 'Œ' => out.push_str("oe"),
            'æ' | 'Æ' => out.push_str("ae"),
            other => out.extend(other.to_lowercase()),
        }
    }
    out
}

/// Filtre les options sur leur libellé, sans tenir compte de la casse ni des accents.
pub fn filter_options(options: &[SelectOption], query: &str) -> Vec<SelectOption> {
    let needle = fold(query.trim());
    options
        .iter()
        .filter(|option| needle.is_empty() || fold(&option.label).contains(&needle))
        .cloned()
        .collect()
}

/// Sélecteur filtrable en deux zones : un déclencheur qui affiche la valeur
/// courante, puis un panneau avec champ de recherche et liste.
///
/// Fermé, il se comporte comme un select : curseur pointeur, pas de curseur
/// texte ni de sélection. Ouvert, le champ de recherche dédié reçoit le focus
/// et accepte la saisie. `↑` / `↓` parcourent, `Entrée` choisit, `Échap`
/// referme.
///
/// Il est destiné aux **références d'objets** (listes longues et évolutives).
/// Les énumérations courtes et figées gardent un `<select>` natif.
#[component]
pub fn SearchSelect(
    /// Options affichées dans le menu.
    options: Vec<SelectOption>,
    /// Valeur sélectionnée, contrôlée par l'appelant.
    #[prop(into)]
    selected: Signal<String>,
    /// Appelé avec la valeur de l'option choisie.
    on_change: Callback<String>,
    /// Libellé accessible du champ.
    #[prop(optional, into)]
    aria_label: String,
    /// Texte affiché quand aucun choix n'est encore fait.
    #[prop(optional, into)]
    placeholder: String,
    /// Classe additionnelle sur le conteneur.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let query = RwSignal::new(String::new());
    let active = RwSignal::new(0usize);
    let root_ref = NodeRef::<Div>::new();
    let trigger_ref = NodeRef::<Button>::new();
    let search_ref = NodeRef::<Input>::new();
    let options = StoredValue::new(options);
    let placeholder = StoredValue::new(if placeholder.trim().is_empty() {
        "Sélectionner…".to_string()
    } else {
        placeholder
    });

    let selected_label = move || {
        let value = selected.get();
        options.with_value(|options| {
            options
                .iter()
                .find(|option| option.value == value)
                .map(|option| option.label.clone())
                .unwrap_or_default()
        })
    };

    let filtered = move || options.with_value(|options| filter_options(options, &query.get()));

    let close = move || {
        // Le focus peut sortir pendant que le composant est démonté : ignorer
        // une écriture sur un signal déjà libéré évite un panic wasm.
        let _ = open.try_set(false);
        let _ = query.try_set(String::new());
    };

    let open_menu = move || {
        let current = selected.get_untracked();
        let index = options.with_value(|options| {
            options
                .iter()
                .position(|option| option.value == current)
                .unwrap_or(0)
        });
        query.set(String::new());
        active.set(index);
        open.set(true);
    };

    let choose = move |value: String| {
        // Fermer et replacer le focus avant d'appeler l'appelant : la sélection
        // peut naviguer et démonter le composant.
        let _ = open.try_set(false);
        let _ = query.try_set(String::new());
        if let Some(trigger) = trigger_ref.get() {
            let _ = trigger.focus();
        }
        on_change.run(value);
    };

    // Le champ de recherche vit dans le panneau : on lui donne le focus dès
    // l'ouverture pour que la saisie soit immédiatement possible.
    Effect::new(move |_| {
        if open.try_get() == Some(true) {
            if let Some(search) = search_ref.get() {
                let _ = search.focus();
            }
        }
    });

    let on_input = move |event: web_sys::Event| {
        query.set(input_value(&event));
        active.set(0);
    };

    let on_search_keydown = move |event: web_sys::KeyboardEvent| {
        let count = filtered().len();
        match event.key().as_str() {
            "ArrowDown" => {
                event.prevent_default();
                if count > 0 {
                    active.update(|index| *index = (*index + 1) % count);
                }
            }
            "ArrowUp" => {
                event.prevent_default();
                if count > 0 {
                    active.update(|index| *index = (*index + count - 1) % count);
                }
            }
            "Enter" => {
                event.prevent_default();
                if let Some(option) = filtered().get(active.get()).cloned() {
                    choose(option.value);
                }
            }
            "Escape" => {
                event.prevent_default();
                close();
                if let Some(trigger) = trigger_ref.get() {
                    let _ = trigger.focus();
                }
            }
            _ => {}
        }
    };

    let on_trigger_click = move |_| {
        if open.get() {
            close();
        } else {
            open_menu();
        }
    };

    let on_trigger_keydown = move |event: web_sys::KeyboardEvent| match event.key().as_str() {
        "ArrowDown" | "ArrowUp" => {
            event.prevent_default();
            if !open.get() {
                open_menu();
            }
        }
        "Escape" => {
            if open.get() {
                event.prevent_default();
                close();
            }
        }
        _ => {}
    };

    let on_focusout = move |event: web_sys::FocusEvent| {
        // Pendant un démontage (navigation après sélection), les signaux locaux
        // peuvent déjà être libérés : ne rien faire.
        if open.try_get() != Some(true) {
            return;
        }
        let Some(root) = root_ref.get() else {
            close();
            return;
        };
        let Some(next) = event.related_target() else {
            close();
            return;
        };
        if let Some(node) = next.dyn_ref::<web_sys::Node>() {
            if !root.contains(Some(node)) {
                close();
            }
        }
    };

    let is_empty = move || selected_label().is_empty();
    let display_label = move || {
        let label = selected_label();
        if label.trim().is_empty() {
            placeholder.get_value()
        } else {
            label
        }
    };

    let container_class = move || {
        let mut classes = String::from("ds-select");
        if open.get() {
            classes.push_str(" is-open");
        }
        if !class.trim().is_empty() {
            classes.push(' ');
            classes.push_str(&class);
        }
        classes
    };

    view! {
        <div class=container_class node_ref=root_ref on:focusout=on_focusout>
            <button
                type="button"
                class="ds-select-trigger"
                role="combobox"
                aria-haspopup="listbox"
                aria-expanded=move || open.get().to_string()
                aria-label=aria_label.clone()
                node_ref=trigger_ref
                on:click=on_trigger_click
                on:keydown=on_trigger_keydown
            >
                <svg class="ds-select-icon" aria-hidden="true"><use href="#i-search"></use></svg>
                <span class="ds-select-value" class:is-placeholder=is_empty>
                    {display_label}
                </span>
                <svg class="ds-select-chevron" aria-hidden="true"><use href="#i-chevron"></use></svg>
            </button>
            <div class="ds-select-popover" class:hidden=move || !open.get()>
                <div class="ds-select-search-row">
                    <span class="ds-select-search-field">
                        <svg class="ds-select-search-icon" aria-hidden="true">
                            <use href="#i-search"></use>
                        </svg>
                        <input
                            class="ds-select-search"
                            type="text"
                            role="searchbox"
                            autocomplete="off"
                            spellcheck="false"
                            aria-autocomplete="list"
                            aria-label="Rechercher une option"
                            placeholder="Rechercher…"
                            node_ref=search_ref
                            prop:value=move || query.get()
                            on:input=on_input
                            on:keydown=on_search_keydown
                        />
                    </span>
                </div>
                <div
                    class="ds-select-menu"
                    role="listbox"
                    on:mousedown=move |event| event.prevent_default()
                >
                    {move || {
                        let entries = filtered();
                        if entries.is_empty() {
                            return view! {
                                <p class="ds-select-empty">"Aucun résultat."</p>
                            }.into_any();
                        }
                        entries.into_iter().enumerate().map(|(index, option)| {
                            let value = option.value.clone();
                            let is_active = move || active.get() == index;
                            let is_selected = {
                                let value = value.clone();
                                move || selected.get() == value
                            };
                            let aria_selected = {
                                let value = value.clone();
                                move || (selected.get() == value).to_string()
                            };
                            let choose_value = {
                                let value = value.clone();
                                move || choose(value.clone())
                            };
                            view! {
                                <button
                                    type="button"
                                    role="option"
                                    class="ds-select-option"
                                    class:active=is_active
                                    class:selected=is_selected
                                    aria-selected=aria_selected
                                    on:mouseenter=move |_| active.set(index)
                                    on:click=move |_| choose_value()
                                >
                                    <span>{option.label}</span>
                                </button>
                            }
                        }).collect_view().into_any()
                    }}
                </div>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<SelectOption> {
        vec![
            SelectOption::new("", "Toutes"),
            SelectOption::new("1", "Équipe Conception Pneu"),
            SelectOption::new("2", "Équipe Matériaux & Mélanges"),
        ]
    }

    #[test]
    fn filtering_is_case_and_accent_insensitive() {
        let filtered = filter_options(&sample(), "conception");
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].value, "1");

        let filtered = filter_options(&sample(), "materiaux");
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].value, "2");
    }

    #[test]
    fn empty_query_keeps_every_option() {
        assert_eq!(filter_options(&sample(), "  ").len(), 3);
    }

    #[test]
    fn pair_conversion_preserves_value_and_label() {
        let options = options_from_pairs(vec![("id-1".into(), "Libellé".into())]);
        assert_eq!(options[0].value, "id-1");
        assert_eq!(options[0].label, "Libellé");
    }
}
