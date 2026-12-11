//! Réglages : diagnostic de stockage, export/import et administration système.
//!
//! Les contrôles qualité (anomalies, liens invalides, conformité du métamodèle)
//! sont dans `/control` ; les analyses de couverture sont dans `/analysis`.

use crate::components::{Card, PageHeader};
use crate::state::{download_text, input_value, parse_object_id, repo, storage_label, App};
use archifier_core::{QualityRole, QualityScope};
use leptos::prelude::*;

#[component]
pub fn Settings(app: App) -> impl IntoView {
    let stats = move || {
        let _ = app.version.get();
        repo().stats()
    };
    let (draft, set_draft) = signal(String::new());
    let (show_import, set_show_import) = signal(false);
    let global_policy = repo().quality_policy();
    let scope_kind = RwSignal::new(QualityScope::BusinessUnit);
    let scope_id = RwSignal::new(String::new());
    let scope_waiver = RwSignal::new(global_policy.waiver_review_days.to_string());
    let scope_reminder = RwSignal::new(global_policy.reminder_days.to_string());

    let export = move || {
        let json = repo().export_json();
        download_text("archifier-snapshot.json", &json);
        app.notify("Sauvegarde téléchargée.");
    };

    let import = move || {
        let payload = draft.get();
        match repo().load_json(&payload) {
            Ok(()) => {
                app.refresh();
                app.publish_write();
                set_draft.set(String::new());
                set_show_import.set(false);
                app.notify("Sauvegarde importée.");
            }
            Err(error) => app.fail(&error),
        }
    };

    let reset = move || {
        match repo().reset_storage() {
            Ok(()) => {
                crate::state::request_empty_start();
                // Publier avant le rechargement : les autres onglets voient le
                // référentiel remis à zéro et peuvent recharger à leur tour.
                app.publish_write();
                // Le rechargement ferme la connexion courante, ce qui débloque
                // la suppression ; le drapeau garantit un démarrage vide.
                if let Some(window) = web_sys::window() {
                    let _ = window.location().reload();
                }
            }
            Err(error) => app.fail(&error),
        }
    };

    view! {
        <main class="page">
            <PageHeader
                title="Réglages".into()
                subtitle="Stockage, sauvegarde et administration système.".into()
            />

            <div class="grid two-cols">
                <Card title="Stockage".into()>
                    <dl class="props">
                        <div><dt>"Moteur"</dt><dd>{move || storage_label()}</dd></div>
                        <div><dt>"Taille du référentiel"</dt><dd>{move || format!("{} Ko", stats().persisted_bytes / 1024)}</dd></div>
                        <div><dt>"Utilisateur"</dt><dd>{move || repo().current_user()}</dd></div>
                        <div><dt>"Date de référence"</dt><dd>{move || crate::state::fmt_date(repo().now())}</dd></div>
                    </dl>
                    {move || repo().persist_error().map(|error| view! {
                        <p class="banner error inline">{error}</p>
                    })}
                    <p class="muted small">
                        "L'historique des révisions est conservé intégralement."
                    </p>
                </Card>

                <Card title="Sauvegarde".into()>
                    <p class="muted small">
                        "Le fichier exporté contient l'intégralité du référentiel et peut être réimporté tel quel."
                    </p>
                    <div class="actions">
                        <button class="btn primary" on:click=move |_| export()>"Exporter le référentiel"</button>
                        <button class="btn" on:click=move |_| set_show_import.update(|v| *v = !*v)>"Importer"</button>
                    </div>
                    {move || show_import.get().then(|| view! {
                        <div class="editor">
                            <textarea
                                rows="8"
                                placeholder="Collez ici un contenu .archifier.json"
                                prop:value=move || draft.get()
                                on:input=move |ev| set_draft.set(input_value(&ev))
                            ></textarea>
                            <div class="actions">
                                <button class="btn primary" on:click=move |_| import()>"Remplacer le référentiel"</button>
                                <button class="btn ghost" on:click=move |_| set_show_import.set(false)>"Annuler"</button>
                            </div>
                        </div>
                    })}
                </Card>
            </div>

            <Card title="Gouvernance qualité".into()>
                <p class="muted small">
                    "Les rôles qualité sont administrés au niveau système. Un lecteur consulte, un contributeur acquitte, un approbateur déroge, un administrateur gère la politique et les rôles."
                </p>
                {move || {
                    let _ = app.version.get();
                    let current = repo().current_quality_role();
                    let can_admin = current.can_admin();
                    let users = repo().users();
                    view! {
                        <p class="muted small">
                            {format!("Rôle courant : {}. ", current.label())}
                            {if can_admin {
                                "Modification autorisée."
                            } else {
                                "Modification réservée aux administrateurs."
                            }}
                        </p>
                        <table class="table">
                            <thead>
                                <tr><th>"Utilisateur"</th><th>"Rôle qualité"</th></tr>
                            </thead>
                            <tbody>
                                {users.into_iter().map(|user| {
                                    let user_id = user.id.clone();
                                    let display_name = user.display_name.clone();
                                    let aria = format!("Rôle qualité de {display_name}");
                                    view! {
                                        <tr>
                                            <td>{user.display_name.clone()}</td>
                                            <td>
                                                <select
                                                    aria-label=aria
                                                    disabled=!can_admin
                                                    prop:value=user.quality_role.as_str()
                                                    on:change=move |ev| {
                                                        if let Some(role) =
                                                            QualityRole::parse(&input_value(&ev))
                                                        {
                                                            app.run(repo().set_quality_role(&user_id, role));
                                                        }
                                                    }
                                                >
                                                    {QualityRole::ALL.iter().map(|role| view! {
                                                        <option value=role.as_str()>{role.label()}</option>
                                                    }).collect_view()}
                                                </select>
                                            </td>
                                        </tr>
                                    }
                                }).collect_view()}
                            </tbody>
                        </table>
                    }
                }}
            </Card>

            <Card title="Politique qualité locale".into()>
                <p class="muted small">
                    {format!(
                        "Politique globale : revue à {} jours, rappel {} jours. Une surcharge d'équipe prime sur celle de la business unit, qui prime sur le global.",
                        global_policy.waiver_review_days, global_policy.reminder_days
                    )}
                </p>
                {move || {
                    let _ = app.version.get();
                    let can_admin = repo().current_quality_role().can_admin();
                    let data = repo().map_data();
                    let scope = scope_kind.get();
                    let mut entities: Vec<(String, String)> = match scope {
                        QualityScope::BusinessUnit => data
                            .business_units
                            .iter()
                            .map(|unit| (unit.id.to_string(), unit.name.clone()))
                            .collect(),
                        QualityScope::Team => data
                            .teams
                            .iter()
                            .map(|team| (team.id.to_string(), team.name.clone()))
                            .collect(),
                    };
                    entities.sort_by(|left, right| left.1.cmp(&right.1));
                    let overrides = repo().quality_scope_policies();
                    view! {
                        <div class="quality-policy-form">
                            <label class="field inline">
                                <span>"Portée"</span>
                                <select
                                    aria-label="Portée de la politique locale"
                                    disabled=!can_admin
                                    prop:value=scope.as_str()
                                    on:change=move |ev| {
                                        if let Some(next) = QualityScope::parse(&input_value(&ev)) {
                                            scope_kind.set(next);
                                            scope_id.set(String::new());
                                        }
                                    }
                                >
                                    {QualityScope::ALL.iter().map(|value| view! {
                                        <option value=value.as_str()>{value.label()}</option>
                                    }).collect_view()}
                                </select>
                            </label>
                            <label class="field inline">
                                <span>"Entité"</span>
                                <select
                                    aria-label="Entité de la politique locale"
                                    disabled=!can_admin
                                    prop:value=move || scope_id.get()
                                    on:change=move |ev| scope_id.set(input_value(&ev))
                                >
                                    <option value="">"Choisir"</option>
                                    {entities.into_iter().map(|(id, name)| view! {
                                        <option value=id>{name}</option>
                                    }).collect_view()}
                                </select>
                            </label>
                            <label class="field inline">
                                <span>"Revue (jours)"</span>
                                <input
                                    type="number"
                                    min="1"
                                    max="3650"
                                    disabled=!can_admin
                                    prop:value=move || scope_waiver.get()
                                    on:input=move |ev| scope_waiver.set(input_value(&ev))
                                />
                            </label>
                            <label class="field inline">
                                <span>"Rappel (jours)"</span>
                                <input
                                    type="number"
                                    min="1"
                                    max="90"
                                    disabled=!can_admin
                                    prop:value=move || scope_reminder.get()
                                    on:input=move |ev| scope_reminder.set(input_value(&ev))
                                />
                            </label>
                            <button
                                class="btn small"
                                type="button"
                                disabled=!can_admin
                                on:click=move |_| {
                                    let Some(id) = parse_object_id(&scope_id.get()) else {
                                        app.notify("Choisissez une équipe ou une business unit.");
                                        return;
                                    };
                                    let days = scope_waiver.get().trim().parse::<u32>().ok();
                                    let reminder = scope_reminder.get().trim().parse::<u32>().ok();
                                    app.run(repo().set_quality_scope_policy(
                                        scope_kind.get(),
                                        id,
                                        days,
                                        reminder,
                                    ));
                                }
                            >
                                "Enregistrer la surcharge"
                            </button>
                        </div>
                        <h3>"Surcharges actives"</h3>
                        {if overrides.is_empty() {
                            view! { <p class="muted small">"Aucune surcharge : la politique globale s'applique."</p> }.into_any()
                        } else {
                            view! {
                                <table class="table">
                                    <thead>
                                        <tr><th>"Portée"</th><th>"Entité"</th><th>"Revue"</th><th>"Rappel"</th><th></th></tr>
                                    </thead>
                                    <tbody>
                                        {overrides.into_iter().map(|policy| {
                                            let name = match policy.scope {
                                                QualityScope::BusinessUnit => data
                                                    .business_unit(policy.scope_id)
                                                    .map(|unit| unit.name.clone()),
                                                QualityScope::Team => data
                                                    .team(policy.scope_id)
                                                    .map(|team| team.name.clone()),
                                            }
                                            .unwrap_or_else(|| policy.scope_id.to_string());
                                            let scope = policy.scope;
                                            let id = policy.scope_id;
                                            view! {
                                                <tr>
                                                    <td>{scope.label()}</td>
                                                    <td>{name}</td>
                                                    <td>{policy.waiver_review_days.map(|days| format!("{days} jours")).unwrap_or_else(|| "hérité".into())}</td>
                                                    <td>{policy.reminder_days.map(|days| format!("{days} jours")).unwrap_or_else(|| "hérité".into())}</td>
                                                    <td>
                                                        <button
                                                            class="btn small ghost"
                                                            type="button"
                                                            disabled=!can_admin
                                                            on:click=move |_| {
                                                                app.run(repo().clear_quality_scope_policy(scope, id));
                                                            }
                                                        >
                                                            "Retirer"
                                                        </button>
                                                    </td>
                                                </tr>
                                            }
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            }.into_any()
                        }}
                    }
                }}
            </Card>

            <Card title="Contenu du référentiel".into()>
                <div class="stat-strip">
                    {move || {
                        let _ = app.version.get();
                        let data = repo().map_data();
                        view! {
                            <>
                                <span><strong>{data.products.len()}</strong>" produits"</span>
                                <span><strong>{data.teams.len()}</strong>" équipes"</span>
                                <span><strong>{data.value_streams.len()}</strong>" value streams"</span>
                                <span><strong>{data.capabilities.len()}</strong>" capacités"</span>
                                <span><strong>{data.applications.len()}</strong>" applications"</span>
                                <span><strong>{data.interfaces.len()}</strong>" interfaces"</span>
                                <span><strong>{data.nodes.len()}</strong>" nœuds"</span>
                                <span><strong>{data.business_units.len()}</strong>" business units"</span>
                            </>
                        }
                    }}
                </div>
                <h3>"Héritage MVP3"</h3>
                <div class="stat-strip">
                    {move || {
                        let s = stats();
                        view! {
                            <>
                                <span><strong>{s.domains}</strong>" espaces de vues"</span>
                                <span><strong>{s.elements}</strong>" éléments"</span>
                                <span><strong>{s.relationships}</strong>" relations"</span>
                                <span><strong>{s.interfaces}</strong>" interfaces"</span>
                                <span><strong>{s.versions}</strong>" versions"</span>
                                <span><strong>{s.diagrams}</strong>" vues"</span>
                                <span><strong>{s.stories}</strong>" stories"</span>
                                <span><strong>{s.reviews}</strong>" revues"</span>
                                <span><strong>{s.documentations}</strong>" documents"</span>
                            </>
                        }
                    }}
                </div>
            </Card>

            <Card title="Réinitialisation".into()>
                <p class="muted small">
                    "Efface définitivement le référentiel et redémarre sur une application vierge. Exportez une sauvegarde avant si nécessaire."
                </p>
                <div class="actions">
                    <button class="btn danger" on:click=move |_| reset()>
                        "Effacer toutes les données"
                    </button>
                </div>
            </Card>
        </main>
    }
}
