//! Réglages : diagnostic de stockage, export/import et administration système.
//!
//! Les contrôles qualité (anomalies, liens invalides, conformité du métamodèle)
//! sont dans `/control` ; les analyses de couverture sont dans `/analysis`.

use crate::components::{Card, PageHeader};
use crate::state::{download_text, input_value, repo, storage_label, App};
use archifier_core::QualityRole;
use leptos::prelude::*;

#[component]
pub fn Settings(app: App) -> impl IntoView {
    let stats = move || {
        let _ = app.version.get();
        repo().stats()
    };
    let (draft, set_draft) = signal(String::new());
    let (show_import, set_show_import) = signal(false);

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
