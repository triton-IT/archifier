//! Bouton « + » dans le schéma de contexte et boîte de dialogue de création.
//!
//! La création ne vit plus dans une carte sous le schéma : le « + » ouvre la
//! liste des types disponibles, puis le formulaire s'affiche dans une boîte
//! modale. Le formulaire est celui de la fiche : mêmes champs, mêmes règles,
//! mêmes rattachements. Une écriture réussie (`app.version`) referme la boîte.

use crate::state::App;
use leptos::html::Dialog;
use leptos::prelude::*;
use std::sync::Arc;
use wasm_bindgen::JsCast;

/// Une entrée du menu « + » : un type d'objet et la fabrique de son formulaire.
///
/// La fabrique est appelée à chaque affichage de la boîte : un `AnyView` n'est
/// pas clonable et ne doit pas être réutilisé entre deux rendus.
pub struct CreateOption {
    label: String,
    description: String,
    form: Arc<dyn Fn() -> AnyView + Send + Sync>,
}

impl CreateOption {
    pub fn new(
        label: impl Into<String>,
        description: impl Into<String>,
        form: impl Fn() -> AnyView + Send + Sync + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            description: description.into(),
            form: Arc::new(form),
        }
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn form(&self) -> AnyView {
        (self.form)()
    }
}

/// Point d'entrée de création placé dans le schéma.
///
/// Le composant rend le « + » et sa boîte de dialogue. Il ne connaît ni le type
/// de fiche ni les formulaires : la fiche fournit les options, le dock porte
/// l'interaction.
#[component]
pub fn CreateDock(app: App, options: Vec<CreateOption>) -> impl IntoView {
    let options = Arc::new(options);
    let menu_options = options.clone();
    let dialog_options = options.clone();
    let menu_open = RwSignal::new(false);
    let active = RwSignal::new(None::<usize>);
    let opened_at = RwSignal::new(0_u64);
    let dialog_ref = NodeRef::<Dialog>::new();

    let close = Callback::new(move |_| active.set(None));
    let choose = Callback::new(move |index: usize| {
        // `app.version` ne bouge qu'après une écriture réussie : c'est le
        // signal fiable pour refermer la boîte sans écouter chaque formulaire.
        opened_at.set(app.version.get_untracked());
        active.set(Some(index));
        menu_open.set(false);
    });

    // Ouvre la boîte native : Échap, focus piégé et fond modal sont fournis
    // par le navigateur ; on ne réimplémente pas une fausse modale.
    Effect::new(move |_| {
        let Some(dialog) = dialog_ref.get() else {
            return;
        };
        if active.get().is_some() {
            if !dialog.open() {
                let _ = dialog.show_modal();
                if let Ok(Some(input)) = dialog.query_selector("input, select, textarea") {
                    if let Ok(element) = input.dyn_into::<web_sys::HtmlElement>() {
                        let _ = element.focus();
                    }
                }
            }
        } else if dialog.open() {
            dialog.close();
        }
    });

    // Le formulaire a écrit : on referme et le schéma se met à jour derrière.
    Effect::new(move |_| {
        if active.get().is_some() && app.version.get() != opened_at.get_untracked() {
            active.set(None);
        }
    });

    view! {
        <div class="context-create">
            <button
                class="context-create-toggle"
                type="button"
                aria-label="Créer un objet lié"
                aria-haspopup="menu"
                aria-expanded=move || menu_open.get().to_string()
                title="Créer un objet lié"
                on:click=move |_| menu_open.update(|open| *open = !*open)
            >
                "＋"
            </button>
            <Show when=move || menu_open.get()>
                <div
                    class="context-create-scrim"
                    on:click=move |_| menu_open.set(false)
                ></div>
                <div
                    class="context-create-menu"
                    role="menu"
                    aria-label="Créer un objet lié"
                    on:keydown=move |ev: web_sys::KeyboardEvent| {
                        if ev.key() == "Escape" {
                            ev.prevent_default();
                            menu_open.set(false);
                        }
                    }
                >
                    <p class="context-create-title">"Créer et lier"</p>
                    {menu_options
                        .iter()
                        .enumerate()
                        .map(|(index, option)| view! {
                            <button
                                class="context-create-item"
                                type="button"
                                role="menuitem"
                                on:click=move |_| choose.run(index)
                            >
                                <span class="context-create-icon" aria-hidden="true">"＋"</span>
                                <span class="context-create-copy">
                                    <strong>{option.label().to_string()}</strong>
                                    <small>{option.description().to_string()}</small>
                                </span>
                            </button>
                        })
                        .collect_view()}
                </div>
            </Show>
        </div>
        <dialog
            class="create-dialog"
            node_ref=dialog_ref
            aria-label="Créer un objet lié"
            on:click=move |ev: web_sys::MouseEvent| {
                if ev.target() == ev.current_target() {
                    close.run(());
                }
            }
            on:close=move |_| close.run(())
        >
            {move || {
                active
                    .get()
                    .and_then(|index| dialog_options.get(index))
                    .map(|option| {
                        view! {
                            <section class="create-dialog-card" role="document">
                                <header class="create-dialog-head">
                                    <div>
                                        <span class="create-dialog-kicker">"Nouvel objet"</span>
                                        <h2>{option.label().to_string()}</h2>
                                        <p>{option.description().to_string()}</p>
                                    </div>
                                    <button
                                        class="icon-btn"
                                        type="button"
                                        aria-label="Fermer"
                                        title="Fermer"
                                        on:click=move |_| close.run(())
                                    >
                                        "×"
                                    </button>
                                </header>
                                <div class="create-dialog-body">{option.form()}</div>
                            </section>
                        }
                    })
            }}
        </dialog>
    }
}
