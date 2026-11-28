//! Sélecteur de sujet : combobox recherchable, groupée par type (ADR-026).

use crate::design::commands::SubjectChoice;
use crate::i18n::t;
use crate::state::input_value;
use archifier_core::ObjectId;
use leptos::html::Div;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

fn grouped(options: Vec<SubjectChoice>) -> Vec<(String, Vec<SubjectChoice>)> {
    let mut groups: Vec<(String, Vec<SubjectChoice>)> = Vec::new();
    for choice in options {
        if let Some((_, items)) = groups.iter_mut().find(|(kind, _)| kind == &choice.kind) {
            items.push(choice);
        } else {
            groups.push((choice.kind.clone(), vec![choice]));
        }
    }
    groups
}

#[component]
pub fn SubjectPicker(
    value: RwSignal<Option<ObjectId>>,
    choices: Vec<SubjectChoice>,
    #[prop(optional)] on_change: Option<Callback<Option<ObjectId>>>,
    #[prop(optional)] compact: bool,
    #[prop(optional, into)] aria_label: Option<String>,
) -> impl IntoView {
    let choices = StoredValue::new(choices);
    let query = RwSignal::new(String::new());
    let open = RwSignal::new(false);
    let wrap_ref = NodeRef::<Div>::new();

    let selected_label = move || {
        value
            .get()
            .and_then(|id| {
                choices.with_value(|choices| {
                    choices
                        .iter()
                        .find(|choice| choice.id == Some(id))
                        .map(|choice| choice.label.clone())
                })
            })
            .unwrap_or_else(|| t("atelier.no_subject"))
    };
    let displayed = move || {
        if open.get() {
            query.get()
        } else {
            selected_label()
        }
    };
    let filtered = move || {
        let needle = query.get().trim().to_lowercase();
        let mut all = vec![SubjectChoice {
            id: None,
            kind: String::new(),
            label: t("atelier.no_subject"),
        }];
        choices.with_value(|choices| all.extend(choices.iter().cloned()));
        all.into_iter()
            .filter(|choice| {
                needle.is_empty()
                    || choice.label.to_lowercase().contains(&needle)
                    || choice.kind.to_lowercase().contains(&needle)
            })
            .collect::<Vec<_>>()
    };

    let choose = move |choice: SubjectChoice| {
        let id = choice.id;
        value.set(id);
        query.set(String::new());
        open.set(false);
        if let Some(callback) = on_change {
            callback.run(id);
        }
    };
    let choose_first = move || {
        if let Some(first) = filtered().into_iter().next() {
            choose(first);
        }
    };
    let close = move || {
        open.set(false);
        query.set(String::new());
    };

    view! {
        <div
            class="subject-picker"
            class:compact=compact
            node_ref=wrap_ref
            on:focusout=move |ev: web_sys::FocusEvent| {
                let Some(wrap) = wrap_ref.get() else {
                    close();
                    return;
                };
                let Some(next) = ev.related_target() else {
                    close();
                    return;
                };
                if let Some(node) = next.dyn_ref::<web_sys::Node>() {
                    if !wrap.contains(Some(node)) {
                        close();
                    }
                }
            }
        >
            <input
                class="subject-input"
                type="text"
                role="combobox"
                aria-autocomplete="list"
                aria-controls="subject-menu"
                aria-label=move || aria_label.clone().unwrap_or_else(|| t("design.subject"))
                aria-expanded=move || open.get().to_string()
                placeholder=move || t("atelier.subject_search")
                prop:value=displayed
                on:focus=move |_| {
                    query.set(String::new());
                    open.set(true);
                }
                on:input=move |ev| {
                    query.set(input_value(&ev));
                    open.set(true);
                }
                on:keydown=move |ev: web_sys::KeyboardEvent| {
                    if ev.key() == "Escape" {
                        close();
                        ev.prevent_default();
                    } else if ev.key() == "Enter" {
                        ev.prevent_default();
                        choose_first();
                    }
                }
            />
            {move || {
                open.get().then(|| {
                    let options = filtered();
                    let is_empty = options.is_empty();
                    let groups = grouped(options);
                    view! {
                        <ul class="subject-menu" role="listbox" id="subject-menu">
                            {groups.into_iter().map(|(kind, choices)| view! {
                                <>
                                    {(!kind.is_empty()).then(|| view! {
                                        <li class="subject-group" role="presentation">{kind}</li>
                                    })}
                                    {choices.into_iter().map(|choice| {
                                        let selected = choice.id == value.get();
                                        let chosen = choice.clone();
                                        view! {
                                            <li
                                                class="subject-option"
                                                role="option"
                                                tabindex="-1"
                                                aria-selected=selected.to_string()
                                                on:mousedown=move |ev| ev.prevent_default()
                                                on:click=move |_| choose(chosen.clone())
                                            >
                                                {choice.label.clone()}
                                            </li>
                                        }
                                    }).collect_view()}
                                </>
                            }).collect_view()}
                            {is_empty.then(|| view! {
                                <li class="subject-empty">{t("atelier.subject_empty")}</li>
                            })}
                        </ul>
                    }
                })
            }}
        </div>
    }
}
