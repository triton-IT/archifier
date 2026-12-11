//! Coquille applicative et primitives visuelles.
//!
//! Les primitives sont volontairement peu nombreuses et figées : les écrans les
//! consomment, ils ne les redéfinissent pas.

use crate::design_system::{SearchSelect, SelectOption};
use crate::i18n::t;
use crate::prefs;
use crate::router::{ControlTab, Route};
use crate::state::{
    download_bundle, fmt_date, fmt_iso_date, input_value, parse_object_id, repo,
    storage_is_temporary, today_iso, App,
};
use archifier_core::catalog::{ExplorerObjectType, ExplorerQuery, ExplorerView, ProductQuery};
use archifier_core::{
    ContractDiff, DiffClass, FieldDifference, Lifecycle, Notation, ObjectId, Revision,
    TemporalStatus,
};
use archifier_repo::{OpenApiImportStatus, RevisionDiff, RevisionMeta, TemporalWindow};
use leptos::prelude::*;

/// Nombre maximal de lignes du tableau de comparaison inter-onglets.
const EXTERNAL_DIFF_ROWS: usize = 100;

/// Nombre de dérogations dont l'échéance de revue est passée.
pub fn quality_overdue_count() -> usize {
    let today = today_iso();
    repo()
        .quality_decisions()
        .iter()
        .filter(|decision| {
            decision.status == archifier_core::QualityStatus::Waived
                && decision
                    .review_due_at
                    .as_deref()
                    .is_some_and(|due| due < today.as_str())
        })
        .count()
}

/// Nombre de dérogations dont la revue approche, dans la fenêtre de rappel.
pub fn quality_upcoming_count() -> usize {
    let today = today_iso();
    repo().quality_upcoming_reviews(&today).len()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum NotificationFilter {
    #[default]
    All,
    Unread,
    Expired,
    Upcoming,
}

impl NotificationFilter {
    const ALL: &'static [Self] = &[Self::All, Self::Unread, Self::Expired, Self::Upcoming];

    fn as_str(self) -> &'static str {
        match self {
            Self::All => "ALL",
            Self::Unread => "UNREAD",
            Self::Expired => "EXPIRED",
            Self::Upcoming => "UPCOMING",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_uppercase().as_str() {
            "ALL" | "TOUTES" => Some(Self::All),
            "UNREAD" | "NON_LUES" => Some(Self::Unread),
            "EXPIRED" | "ECHUES" | "ÉCHUES" => Some(Self::Expired),
            "UPCOMING" | "A_VENIR" | "À_VENIR" => Some(Self::Upcoming),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::All => "Toutes",
            Self::Unread => "Non lues",
            Self::Expired => "Dérogations échues",
            Self::Upcoming => "Revues à venir",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct QualityNotification {
    key: String,
    title: &'static str,
    detail: String,
    href: &'static str,
    severity: &'static str,
}

fn quality_notifications() -> Vec<QualityNotification> {
    let today = today_iso();
    let inventory = repo().map_inventory();
    let label = |id: Option<ObjectId>| {
        id.and_then(|id| {
            inventory
                .iter()
                .find(|hit| hit.object_id == id)
                .map(|hit| hit.label.clone())
        })
        .unwrap_or_else(|| id.map(|id| id.to_string()).unwrap_or_else(|| "—".into()))
    };
    let mut out = Vec::new();
    for decision in repo().quality_decisions() {
        if decision.status != archifier_core::QualityStatus::Waived {
            continue;
        }
        let Some(due) = decision.review_due_at.clone() else {
            continue;
        };
        if due >= today {
            continue;
        }
        let key = format!(
            "overdue:{}:{}:{}",
            decision.code,
            decision
                .object_id
                .map(|id| id.to_string())
                .unwrap_or_default(),
            due
        );
        out.push(QualityNotification {
            key,
            title: "Dérogation à revoir",
            detail: format!("{} · revue {due}", label(decision.object_id)),
            href: "#/control/decisions?overdue=1",
            severity: "expired",
        });
    }
    for decision in repo().quality_upcoming_reviews(&today) {
        let Some(due) = decision.review_due_at.clone() else {
            continue;
        };
        let key = format!(
            "upcoming:{}:{}:{}",
            decision.code,
            decision
                .object_id
                .map(|id| id.to_string())
                .unwrap_or_default(),
            due
        );
        out.push(QualityNotification {
            key,
            title: "Revue à venir",
            detail: format!("{} · revue {due}", label(decision.object_id)),
            href: "#/control/decisions",
            severity: "upcoming",
        });
    }
    out
}

/// Résumé qualité local d'un objet.
///
/// Une page de lecture n'affiche pas la liste des anomalies : elle montre un
/// signal et renvoie au Contrôle, filtré sur l'objet. Les validations
/// bloquantes restent au point d'action (formulaire, publication).
#[component]
pub fn QualitySummary(id: ObjectId, signals: usize, completeness: usize) -> impl IntoView {
    let href = Route::Control {
        tab: ControlTab::Anomalies,
        query: crate::router::ControlQuery {
            object: Some(id),
            ..Default::default()
        },
    }
    .to_hash();
    let count = |value: usize, singular: &str, plural: &str| {
        format!("{value} {}", if value <= 1 { singular } else { plural })
    };
    let detail = match (signals, completeness) {
        (0, 0) => "Aucun signal de conformité.".to_string(),
        (signals, 0) => format!("{} à arbitrer.", count(signals, "signal", "signaux")),
        (0, completeness) => {
            format!("{} de complétude.", count(completeness, "point", "points"))
        }
        (signals, completeness) => format!(
            "{} · {} de complétude.",
            count(signals, "signal", "signaux"),
            count(completeness, "point", "points")
        ),
    };
    let decisions = repo().quality_decisions();
    let acknowledged = decisions
        .iter()
        .filter(|decision| {
            decision.object_id == Some(id)
                && decision.status == archifier_core::QualityStatus::Acknowledged
        })
        .count();
    let waived = decisions
        .iter()
        .filter(|decision| {
            decision.object_id == Some(id)
                && decision.status == archifier_core::QualityStatus::Waived
        })
        .count();
    let today = today_iso();
    let overdue = decisions
        .iter()
        .filter(|decision| {
            decision.object_id == Some(id)
                && decision.status == archifier_core::QualityStatus::Waived
                && decision
                    .review_due_at
                    .as_deref()
                    .is_some_and(|due| due < today.as_str())
        })
        .count();
    let decision_detail = (acknowledged > 0 || waived > 0 || overdue > 0).then(|| {
        let mut parts = vec![
            count(acknowledged, "décision acquittée", "décisions acquittées"),
            count(waived, "dérogation", "dérogations"),
        ];
        if overdue > 0 {
            parts.push(format!(
                "{} à revoir",
                count(overdue, "dérogation", "dérogations")
            ));
        }
        parts.join(" · ")
    });
    view! {
        <p class="muted">{detail}</p>
        {decision_detail.map(|detail| view! { <p class="muted small">{detail}</p> })}
        <a class="btn small" href=href>"Ouvrir dans le Contrôle"</a>
    }
}

#[component]
fn NotificationBell(app: App) -> impl IntoView {
    let open = RwSignal::new(false);
    let filter = RwSignal::new(NotificationFilter::All);
    view! {
        <div class="notification-center">
            <button
                class="icon-btn notification-trigger"
                type="button"
                aria-label="Notifications qualité"
                aria-expanded=move || if open.get() { "true" } else { "false" }
                on:click=move |_| open.update(|value| *value = !*value)
            >
                <svg class="icon" viewBox="0 0 16 16" aria-hidden="true">
                    <path
                        d="M4 6.5a4 4 0 0 1 8 0c0 2.6.7 3.7 1.5 4.5h-11C3.3 10.2 4 9.1 4 6.5Z"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="1.4"
                        stroke-linejoin="round"
                    ></path>
                    <path
                        d="M6.4 13.2h3.2"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="1.4"
                        stroke-linecap="round"
                    ></path>
                </svg>
                {move || {
                    let _ = app.version.get();
                    let count = quality_notifications()
                        .iter()
                        .filter(|notification| {
                            !repo().is_quality_notification_read(&notification.key)
                        })
                        .count();
                    (count > 0).then(|| view! {
                        <span class="notification-count">{count}</span>
                    })
                }}
            </button>
            {move || {
                open.get().then(|| {
                    let _ = app.version.get();
                    let notifications = quality_notifications();
                    let unread = notifications
                        .iter()
                        .filter(|notification| {
                            !repo().is_quality_notification_read(&notification.key)
                        })
                        .count();
                    let all_keys: Vec<String> = notifications
                        .iter()
                        .map(|notification| notification.key.clone())
                        .collect();
                    let filter_value = filter.get();
                    let listed: Vec<QualityNotification> = notifications
                        .into_iter()
                        .filter(|notification| match filter_value {
                            NotificationFilter::All => true,
                            NotificationFilter::Unread => {
                                !repo().is_quality_notification_read(&notification.key)
                            }
                            NotificationFilter::Expired => notification.severity == "expired",
                            NotificationFilter::Upcoming => notification.severity == "upcoming",
                        })
                        .collect();
                    let empty = listed.is_empty();
                    view! {
                        <button
                            class="notification-backdrop"
                            type="button"
                            aria-label="Fermer les notifications"
                            on:click=move |_| open.set(false)
                        ></button>
                        <div
                            class="notification-panel"
                            role="dialog"
                            aria-label="Notifications qualité"
                            tabindex="-1"
                            autofocus=true
                            on:keydown=move |event| {
                                if event.key() == "Escape" {
                                    open.set(false);
                                }
                            }
                        >
                            <header>
                                <strong>"Notifications"</strong>
                                <label class="field inline notification-filter">
                                    <span>"Filtrer"</span>
                                    <select
                                        aria-label="Filtrer les notifications"
                                        prop:value=filter_value.as_str()
                                        on:change=move |event| {
                                            if let Some(next) =
                                                NotificationFilter::parse(&input_value(&event))
                                            {
                                                filter.set(next);
                                            }
                                        }
                                    >
                                        {NotificationFilter::ALL.iter().map(|value| view! {
                                            <option value=value.as_str()>{value.label()}</option>
                                        }).collect_view()}
                                    </select>
                                </label>
                                <button
                                    class="btn small ghost"
                                    type="button"
                                    disabled=unread == 0
                                    on:click=move |_| {
                                        app.run(repo().mark_quality_notifications_read(&all_keys));
                                    }
                                >
                                    "Tout marquer lu"
                                </button>
                            </header>
                            {if empty {
                                view! {
                                    <p class="muted small">"Aucune notification dans ce filtre."</p>
                                }.into_any()
                            } else {
                                view! {
                                    <ul>
                                        {listed.into_iter().map(|notification| {
                                            let key = notification.key.clone();
                                            let read = repo().is_quality_notification_read(&notification.key);
                                            let class = if read {
                                                format!("notification {} read", notification.severity)
                                            } else {
                                                format!("notification {}", notification.severity)
                                            };
                                            let href = notification.href;
                                            view! {
                                                <li class=class>
                                                    <a href=href on:click=move |_| open.set(false)>
                                                        <strong>{notification.title}</strong>
                                                        <span class="muted small">{notification.detail}</span>
                                                    </a>
                                                    {(!read).then(|| view! {
                                                        <button
                                                            class="btn small ghost"
                                                            type="button"
                                                            on:click=move |_| {
                                                                app.run(repo().mark_quality_notification_read(&key));
                                                            }
                                                        >
                                                            "Marquer lu"
                                                        </button>
                                                    })}
                                                </li>
                                            }
                                        }).collect_view()}
                                    </ul>
                                }.into_any()
                            }}
                        </div>
                    }
                })
            }}
        </div>
    }
}

#[component]
pub fn Shell(app: App, children: Children) -> impl IntoView {
    Effect::new(move |_| {
        let _ = app.context_bu.get();
        let _ = app.context_site.get();
        let _ = app.context_date.get();
        app.save_context();
    });
    let overdue_count = move || {
        let _ = app.version.get();
        quality_overdue_count()
    };
    let upcoming_count = move || {
        let _ = app.version.get();
        quality_upcoming_count()
    };
    let quality_banner_dismissed = RwSignal::new(false);

    view! {
        <div class="app">
            <IconSprite />
            <header class="topbar">
                <div class="topbar-inner">
                    <a class="brand" href="#/">
                        <span class="brand-mark" aria-hidden="true">
                            <i></i><i></i><i></i>
                        </span>
                        <span class="brand-name">{t("app.name")}</span>
                    </a>
                    <span class="tagline">{t("app.tagline")}</span>
                    <nav class="topnav" aria-label="Navigation principale">
                    <a
                        href="#/"
                        class:active=move || app.route.get().is_landscape()
                        aria-current=move || if app.route.get().is_landscape() { "page" } else { "false" }
                    >{t("nav.overview")}</a>
                    <a
                        href="#/explore"
                        class:active=move || app.route.get().is_explorer()
                        aria-current=move || if app.route.get().is_explorer() { "page" } else { "false" }
                    >{t("nav.explorer")}</a>
                    <a
                        href="#/map"
                        class:active=move || app.route.get().is_map()
                        aria-current=move || if app.route.get().is_map() { "page" } else { "false" }
                    >{t("nav.map")}</a>
                    <details class="nav-more" data-hover-menu="true">
                        <summary
                            aria-label="Plus d'espaces"
                            class:active=move || app.route.get().is_atelier()
                                || matches!(
                                    app.route.get(),
                                    Route::Library { .. }
                                        | Route::BusinessUnits { .. }
                                        | Route::Sites
                                        | Route::Control { .. }
                                        | Route::Analysis { .. }
                                        | Route::Search { .. }
                                        | Route::Settings
                                )
                        >
                            "⋯"
                            {move || {
                                let count = overdue_count();
                                (count > 0).then(|| view! {
                                    <span class="nav-alert" title="Dérogations à revoir">{count}</span>
                                })
                            }}
                        </summary>
                        <div class="nav-more-panel">
                            <a
                                href="#/atelier"
                                class:active=move || app.route.get().is_atelier()
                                aria-current=move || if app.route.get().is_atelier() { "page" } else { "false" }
                            >{t("nav.atelier")}</a>
                            <a
                                href="#/library"
                                class:active=move || matches!(app.route.get(), Route::Library { .. })
                                aria-current=move || if matches!(app.route.get(), Route::Library { .. }) { "page" } else { "false" }
                            >{t("nav.library")}</a>
                            <a
                                href="#/business-units"
                                class:active=move || app.route.get().is_organization()
                                aria-current=move || if app.route.get().is_organization() { "page" } else { "false" }
                            >{t("nav.organization")}</a>
                            <a
                                href="#/control"
                                class:active=move || matches!(app.route.get(), Route::Control { .. })
                                aria-current=move || if matches!(app.route.get(), Route::Control { .. }) { "page" } else { "false" }
                            >
                                {t("nav.control")}
                                {move || {
                                    let count = overdue_count();
                                    (count > 0).then(|| view! {
                                        <span class="nav-alert" title="Dérogations à revoir">{count}</span>
                                    })
                                }}
                            </a>
                            <a
                                href="#/analysis"
                                class:active=move || app.route.get().is_analysis()
                                aria-current=move || if app.route.get().is_analysis() { "page" } else { "false" }
                            >{t("nav.analysis")}</a>
                            <a
                                href="#/search"
                                title="Recherche globale (Ctrl+K)"
                                class:active=move || matches!(app.route.get(), Route::Search { .. })
                                aria-current=move || if matches!(app.route.get(), Route::Search { .. }) { "page" } else { "false" }
                            >{t("nav.search")}<kbd class="nav-kbd">"⌘K"</kbd></a>
                            <a
                                href="#/settings"
                                class:active=move || matches!(app.route.get(), Route::Settings)
                                aria-current=move || if matches!(app.route.get(), Route::Settings) { "page" } else { "false" }
                            >{t("nav.settings")}</a>
                        </div>
                    </details>
                </nav>
                <div class="topbar-right">
                    <ScopeMenu app=app />
                    <DateMenu app=app />
                    <a
                        href="#/search"
                        class="topbar-icon"
                        class:active=move || matches!(app.route.get(), Route::Search { .. })
                        aria-current=move || if matches!(app.route.get(), Route::Search { .. }) { "page" } else { "false" }
                        title="Recherche globale (Ctrl+K)"
                        aria-label="Recherche globale"
                    >
                        <svg class="icon" aria-hidden="true"><use href="#i-search"></use></svg>
                    </a>
                    <NotificationBell app=app />
                    <span class="top-sep" aria-hidden="true"></span>
                    <UserPicker app=app />
                </div>
                </div>
            </header>
            <Banners app=app />
            <ExternalNotice app=app />
            {move || {
                let overdue = overdue_count();
                let upcoming = upcoming_count();
                (overdue + upcoming > 0 && !quality_banner_dismissed.get()).then(|| view! {
                    <div class="quality-banner" role="status">
                        <strong>
                            "Qualité : "
                            {if overdue > 0 {
                                format!("{overdue} dérogation(s) à revoir")
                            } else {
                                String::new()
                            }}
                            {if overdue > 0 && upcoming > 0 { " · " } else { "" }}
                            {if upcoming > 0 {
                                format!("{upcoming} revue(s) à venir")
                            } else {
                                String::new()
                            }}
                            "."
                        </strong>
                        <a href={if overdue > 0 {
                            "#/control/decisions?overdue=1"
                        } else {
                            "#/control/decisions"
                        }}>"Ouvrir le journal"</a>
                        <button
                            class="icon-btn"
                            type="button"
                            aria-label="Masquer l'alerte qualité"
                            on:click=move |_| quality_banner_dismissed.set(true)
                        >
                            "×"
                        </button>
                    </div>
                })
            }}
            <div class="workspace">{children()}</div>
            <ToastHost app=app />
        </div>
    }
}

/// Jeu d'icônes local, rendu une seule fois dans la coquille.
///
/// Les tracés sont volontairement simples : aucune reproduction d'un jeu
/// normatif, seulement des repères d'action lisibles.
#[component]
fn IconSprite() -> impl IntoView {
    view! {
        <svg class="icon-sprite" aria-hidden="true" focusable="false">
            <symbol id="i-search" viewBox="0 0 16 16">
                <circle cx="7" cy="7" r="4.4" fill="none" stroke="currentColor" stroke-width="1.5"></circle>
                <path d="M10.3 10.3 14 14" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"></path>
            </symbol>
            <symbol id="i-chevron" viewBox="0 0 16 16">
                <path d="m4.5 6.2 3.5 3.5 3.5-3.5" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"></path>
            </symbol>
            <symbol id="i-sliders" viewBox="0 0 16 16">
                <path d="M2.5 5h11M2.5 11h11" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"></path>
                <circle cx="6" cy="5" r="1.7" fill="#fff" stroke="currentColor" stroke-width="1.5"></circle>
                <circle cx="10" cy="11" r="1.7" fill="#fff" stroke="currentColor" stroke-width="1.5"></circle>
            </symbol>
            <symbol id="i-map" viewBox="0 0 16 16">
                <path d="M2.5 4.2 6 2.8l4 1.4 3.5-1.4v9L10 13.2l-4-1.4-3.5 1.4z" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"></path>
                <path d="M6 2.8v9M10 4.2v9" fill="none" stroke="currentColor" stroke-width="1.4"></path>
            </symbol>
            <symbol id="i-plus" viewBox="0 0 16 16">
                <path d="M8 3.2v9.6M3.2 8h9.6" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"></path>
            </symbol>
            <symbol id="i-users" viewBox="0 0 16 16">
                <circle cx="6.2" cy="5.8" r="2.2" fill="none" stroke="currentColor" stroke-width="1.4"></circle>
                <path d="M2.5 13c0-2 1.7-3.2 3.7-3.2S9.9 11 9.9 13" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"></path>
                <path d="M10.5 4.2a1.8 1.8 0 0 1 0 3.5M11.3 10c1.3.2 2.2 1.2 2.2 2.5" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"></path>
            </symbol>
            <symbol id="i-route" viewBox="0 0 16 16">
                <circle cx="4" cy="12" r="1.6" fill="none" stroke="currentColor" stroke-width="1.4"></circle>
                <circle cx="12" cy="4" r="1.6" fill="none" stroke="currentColor" stroke-width="1.4"></circle>
                <path d="M5.6 12h3.1a3.2 3.2 0 0 0 3.2-3.2V5.6" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"></path>
            </symbol>
            <symbol id="i-step" viewBox="0 0 16 16">
                <path d="M2.5 13h3.2v-3.1h3.2V6.8h3.2V3.7h1.4" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"></path>
            </symbol>
            <symbol id="i-alert" viewBox="0 0 16 16">
                <path d="M8 2.6 14 13H2z" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"></path>
                <path d="M8 6.2v3.1" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"></path>
                <circle cx="8" cy="11.4" r=".8" fill="currentColor"></circle>
            </symbol>
            <symbol id="i-arrow" viewBox="0 0 16 16">
                <path d="M3 8h9.4M9 4.4 12.6 8 9 11.6" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"></path>
            </symbol>
            <symbol id="i-lock" viewBox="0 0 16 16">
                <rect x="3.4" y="7" width="9.2" height="6.6" rx="1.4" fill="none" stroke="currentColor" stroke-width="1.4"></rect>
                <path d="M5.6 7V5.4a2.4 2.4 0 0 1 4.8 0V7" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"></path>
            </symbol>
            <symbol id="i-layers" viewBox="0 0 16 16">
                <path d="M8 2.2 14 5 8 7.8 2 5z" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"></path>
                <path d="M2 8.2 8 11l6-2.8M2 11.2 8 14l6-2.8" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"></path>
            </symbol>
            <symbol id="i-grid" viewBox="0 0 16 16">
                <rect x="2.6" y="2.6" width="4.4" height="4.4" rx="1" fill="none" stroke="currentColor" stroke-width="1.4"></rect>
                <rect x="9" y="2.6" width="4.4" height="4.4" rx="1" fill="none" stroke="currentColor" stroke-width="1.4"></rect>
                <rect x="2.6" y="9" width="4.4" height="4.4" rx="1" fill="none" stroke="currentColor" stroke-width="1.4"></rect>
                <rect x="9" y="9" width="4.4" height="4.4" rx="1" fill="none" stroke="currentColor" stroke-width="1.4"></rect>
            </symbol>
            <symbol id="i-plug" viewBox="0 0 16 16">
                <path d="M5.4 2.4v3M10.6 2.4v3" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"></path>
                <path d="M3.4 5.4h9.2v2a4.6 4.6 0 0 1-9.2 0z" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"></path>
                <path d="M8 12v1.8" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"></path>
            </symbol>
            <symbol id="i-database" viewBox="0 0 16 16">
                <ellipse cx="8" cy="4" rx="5" ry="2" fill="none" stroke="currentColor" stroke-width="1.4"></ellipse>
                <path d="M3 4v8c0 1.1 2.2 2 5 2s5-.9 5-2V4" fill="none" stroke="currentColor" stroke-width="1.4"></path>
                <path d="M3 8c0 1.1 2.2 2 5 2s5-.9 5-2" fill="none" stroke="currentColor" stroke-width="1.4"></path>
            </symbol>
            <symbol id="i-server" viewBox="0 0 16 16">
                <rect x="2.5" y="2.5" width="11" height="4.5" rx="1" fill="none" stroke="currentColor" stroke-width="1.4"></rect>
                <rect x="2.5" y="9" width="11" height="4.5" rx="1" fill="none" stroke="currentColor" stroke-width="1.4"></rect>
                <circle cx="5" cy="4.75" r=".8" fill="currentColor"></circle>
                <circle cx="5" cy="11.25" r=".8" fill="currentColor"></circle>
            </symbol>
            <symbol id="i-product" viewBox="0 0 16 16">
                <path d="M8 2.2 13.4 5v6L8 13.8 2.6 11V5z" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"></path>
                <path d="M2.6 5 8 7.8 13.4 5M8 7.8v6" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"></path>
            </symbol>
            <symbol id="i-sitemap" viewBox="0 0 16 16">
                <rect x="6.1" y="2.2" width="3.8" height="3.1" rx=".8" fill="none" stroke="currentColor" stroke-width="1.4"></rect>
                <rect x="1.9" y="10.7" width="3.8" height="3.1" rx=".8" fill="none" stroke="currentColor" stroke-width="1.4"></rect>
                <rect x="10.3" y="10.7" width="3.8" height="3.1" rx=".8" fill="none" stroke="currentColor" stroke-width="1.4"></rect>
                <path d="M8 5.3v2.4M3.8 10.7V7.7h8.4v3" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"></path>
            </symbol>
            <symbol id="i-process" viewBox="0 0 16 16">
                <rect x="1.9" y="2.4" width="4.2" height="3.4" rx="1" fill="none" stroke="currentColor" stroke-width="1.4"></rect>
                <rect x="9.9" y="10.2" width="4.2" height="3.4" rx="1" fill="none" stroke="currentColor" stroke-width="1.4"></rect>
                <path d="M6.1 4.1h2.6a3 3 0 0 1 3 3v3.1M9.9 11.9H7.3a3 3 0 0 1-3-3V7.2" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"></path>
            </symbol>
            <symbol id="i-flag" viewBox="0 0 16 16">
                <path d="M4 2.4v11.2" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"></path>
                <path d="M4.8 3.1h6.7l-1.4 2.1 1.4 2.1H4.8z" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"></path>
            </symbol>
            <symbol id="i-check" viewBox="0 0 16 16">
                <circle cx="8" cy="8" r="5.5" fill="none" stroke="currentColor" stroke-width="1.4"></circle>
                <path d="m5.5 8.1 1.7 1.7 3.3-3.5" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"></path>
            </symbol>
            <symbol id="i-calendar" viewBox="0 0 16 16">
                <rect x="2.5" y="3.5" width="11" height="9.5" rx="1.4" fill="none" stroke="currentColor" stroke-width="1.4"></rect>
                <path d="M2.5 6.7h11M5.6 2.2v2.6M10.4 2.2v2.6" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"></path>
            </symbol>
            <symbol id="i-help" viewBox="0 0 16 16">
                <circle cx="8" cy="8" r="5.6" fill="none" stroke="currentColor" stroke-width="1.4"></circle>
                <path d="M6.4 6.2a1.7 1.7 0 1 1 2.6 1.5c-.6.4-1 .8-1 1.5" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"></path>
                <circle cx="8" cy="11.4" r=".8" fill="currentColor"></circle>
            </symbol>
        </svg>
    }
}

fn initials(name: &str) -> String {
    let parts: Vec<&str> = name.split_whitespace().collect();
    let mut out = String::new();
    if let Some(first) = parts.first().and_then(|part| part.chars().next()) {
        out.extend(first.to_uppercase());
    }
    if parts.len() > 1 {
        if let Some(last) = parts.last().and_then(|part| part.chars().next()) {
            out.extend(last.to_uppercase());
        }
    } else if let Some(first) = parts.first() {
        out = first.chars().take(2).collect::<String>().to_uppercase();
    }
    if out.is_empty() {
        "U".into()
    } else {
        out
    }
}

#[component]
fn ScopeMenu(app: App) -> impl IntoView {
    let active = move || app.context_bu.get().is_some() || app.context_site.get().is_some();
    let active_count = move || {
        let mut count = 0;
        if app.context_bu.get().is_some() {
            count += 1;
        }
        if app.context_site.get().is_some() {
            count += 1;
        }
        count
    };
    let reset = move |_| {
        app.context_bu.set(None);
        app.context_site.set(None);
    };

    view! {
        <details class="context-menu" data-hover-menu="true">
            <summary class="context-trigger scope-trigger" class:active=active title="Périmètre de lecture">
                <svg class="icon icon-xs" aria-hidden="true"><use href="#i-sliders"></use></svg>
                <span class="context-trigger-label">{t("nav.scope")}</span>
                {move || {
                    let count = active_count();
                    (count > 0).then(|| view! { <span class="context-count">{count}</span> })
                }}
                <svg class="icon context-chevron" aria-hidden="true"><use href="#i-chevron"></use></svg>
            </summary>
            <div class="context-panel scope-panel" role="group" aria-label="Périmètre de lecture">
                <header class="context-panel-head">
                    <strong>"Périmètre de lecture"</strong>
                    <button class="context-reset" type="button" on:click=reset>"Réinitialiser"</button>
                </header>
                <label class="context-field">
                    <span>"Business unit"</span>
                    {move || {
                        let _ = app.version.get();
                        let data = repo().map_data();
                        let mut options = vec![SelectOption::new("", "Toutes les BU")];
                        options.extend(data.business_units_in_tree_order().iter().map(|(unit, depth)| {
                            SelectOption::new(
                                unit.id.to_string(),
                                format!("{}{}", "— ".repeat(*depth), unit.name),
                            )
                        }));
                        view! {
                            <SearchSelect
                                aria_label="Business unit"
                                options=options
                                selected=Signal::derive(move || {
                                    app.context_bu
                                        .get()
                                        .map(|id| id.to_string())
                                        .unwrap_or_default()
                                })
                                on_change=Callback::new(move |value: String| {
                                    app.context_bu.set(parse_object_id(&value));
                                })
                            />
                        }
                    }}
                </label>
                <label class="context-field">
                    <span>"Géographie"</span>
                    {move || {
                        let _ = app.version.get();
                        let data = repo().map_data();
                        let mut options = vec![SelectOption::new("", "Toutes les géographies")];
                        options.extend(data.sites.iter().map(|site| {
                            SelectOption::new(
                                site.id.to_string(),
                                format!("{} · {}", site.name, site.kind.label()),
                            )
                        }));
                        view! {
                            <SearchSelect
                                aria_label="Géographie"
                                options=options
                                selected=Signal::derive(move || {
                                    app.context_site
                                        .get()
                                        .map(|id| id.to_string())
                                        .unwrap_or_default()
                                })
                                on_change=Callback::new(move |value: String| {
                                    app.context_site.set(parse_object_id(&value));
                                })
                            />
                        }
                    }}
                </label>
                <p class="context-note">
                    "Le périmètre s'applique au portail, à l'Explorer, à la bibliothèque, à la carte, aux inventaires et aux fiches. La date de référence se règle séparément."
                </p>
            </div>
        </details>
    }
}

#[component]
fn DateMenu(app: App) -> impl IntoView {
    let label = move || fmt_iso_date(&app.context_date.get());
    let is_today = move || app.context_date.get() == today_iso();
    let today = move |_| app.context_date.set(today_iso());

    view! {
        <details class="context-menu date-menu" data-hover-menu="true">
            <summary
                class="context-trigger date-trigger"
                class:active=move || !is_today()
                title="Date de référence"
                aria-label=move || format!("Date de référence : {}", label())
            >
                <svg class="icon icon-xs" aria-hidden="true"><use href="#i-calendar"></use></svg>
                <span class="context-trigger-label">{label}</span>
                <svg class="icon context-chevron" aria-hidden="true"><use href="#i-chevron"></use></svg>
            </summary>
            <div class="context-panel date-panel" role="group" aria-label="Date de référence">
                <header class="context-panel-head">
                    <strong>"Date de référence"</strong>
                    <button class="context-reset" type="button" on:click=today>"Aujourd'hui"</button>
                </header>
                <label class="context-field">
                    <span>"Date"</span>
                    <input
                        type="date"
                        aria-label="Date de référence"
                        prop:value=move || app.context_date.get()
                        on:change=move |event| {
                            let value = input_value(&event);
                            if !value.trim().is_empty() {
                                app.context_date.set(value);
                            }
                        }
                    />
                </label>
                <p class="context-note">
                    "La date filtre les versions d'interface sur la carte, les fiches et l'inventaire du Contrôle. Elle ne déplace aucun objet."
                </p>
            </div>
        </details>
    }
}

#[component]
fn UserPicker(app: App) -> impl IntoView {
    view! {
        {move || {
            let _ = app.version.get();
            let _ = app.prefs_version.get();
            let users = repo().users();
            let current = repo().current_user();
            if users.len() <= 1 {
                let name = users
                    .iter()
                    .find(|user| user.id == current)
                    .map(|user| user.display_name.clone())
                    .unwrap_or_else(|| "Utilisateur".into());
                return view! {
                    <span class="user-chip" title="Utilisateur courant">
                        <span class="user-avatar" aria-hidden="true">{initials(&name)}</span>
                        <span class="user-name">{name}</span>
                    </span>
                }.into_any();
            }
            view! {
                <select
                    class="user-select"
                    title="Changer d'utilisateur"
                    on:change=move |ev| {
                        let value = crate::state::input_value(&ev);
                        repo().set_current_user(value);
                        app.touch();
                        app.touch_prefs();
                    }
                >
                    {users.into_iter().map(|user| {
                        let id = user.id.clone();
                        let selected = user.id == current;
                        view! {
                            <option value=id.clone() selected=selected>{user.display_name.clone()}</option>
                        }
                    }).collect_view()}
                </select>
            }.into_any()
        }}
    }
}

#[component]
fn Banners(app: App) -> impl IntoView {
    let evicted = move || {
        let _ = app.version.get();
        repo().storage_evicted()
    };
    let persist_error = move || {
        let _ = app.version.get();
        repo().persist_error()
    };
    view! {
        <div class="banners">
            {move || storage_is_temporary().then(|| view! {
                <div class="banner error">
                    <strong>"Stockage indisponible"</strong>
                    <span>
                        "Les modifications ne seront pas conservées après la fermeture. "
                        "Exportez régulièrement une sauvegarde depuis les réglages."
                    </span>
                </div>
            })}
            {move || persist_error().map(|message| view! {
                <div class="banner error">
                    <strong>"Persistance impossible"</strong>
                    <span>{message} " — vos modifications restent en mémoire. Exportez vos données depuis les réglages."</span>
                </div>
            })}
            {move || evicted().then(|| view! {
                <div class="banner error">
                    <strong>"Stockage évincé"</strong>
                    <span>"Le navigateur a supprimé les données locales. Importez une sauvegarde depuis les réglages."</span>
                </div>
            })}
            <DemoBanner app=app />
        </div>
    }
}

/// Bandeau persistant du référentiel d'exemple.
///
/// L'exemple remplace une carte vide : le retour à un modèle normal efface
/// ses objets. Une confirmation est demandée car l'utilisateur a pu enrichir
/// l'exemple avant de vouloir repartir de zéro.
#[component]
fn DemoBanner(app: App) -> impl IntoView {
    let confirming = RwSignal::new(false);

    let leave = move |_| match app.run(repo().exit_demo_map()) {
        Some(true) => {
            confirming.set(false);
            app.notify("Référentiel d'exemple fermé : vous êtes revenu à votre modèle.");
            app.navigate(Route::Landscape);
        }
        Some(false) => {
            confirming.set(false);
            app.notify("Le référentiel d'exemple n'est plus actif.");
        }
        None => {}
    };

    view! {
        {move || {
            let _ = app.version.get();
            if !repo().map_is_demo() {
                return ().into_any();
            }
            let actions = if confirming.get() {
                view! {
                    <span class="banner-warning">
                        "Cette action supprime l'exemple et les objets que vous y avez ajoutés."
                    </span>
                    <div class="actions">
                        <button class="btn danger small" type="button" on:click=leave>
                            "Revenir au modèle d'entreprise"
                        </button>
                        <button
                            class="btn ghost small"
                            type="button"
                            on:click=move |_| confirming.set(false)
                        >
                            "Annuler"
                        </button>
                    </div>
                }.into_any()
            } else {
                view! {
                    <div class="actions">
                        <button
                            class="btn small"
                            type="button"
                            on:click=move |_| confirming.set(true)
                        >
                            "Revenir au modèle d'entreprise"
                        </button>
                    </div>
                }.into_any()
            };
            view! {
                <div class="banner demo" role="status">
                    <span class="banner-copy">
                        <strong>"Référentiel d'exemple"</strong>
                        " — explorez librement, puis revenez à votre modèle quand vous voulez."
                    </span>
                    {actions}
                </div>
            }.into_any()
        }}
    }
}

#[component]
fn ToastHost(app: App) -> impl IntoView {
    view! {
        {move || app.toast.get().map(|toast| {
            let class = if toast.error { "toast error" } else { "toast ok" };
            view! {
                <div class=class role="status" aria-live="polite">
                    <span>{toast.message}</span>
                    <button
                        class="icon-btn"
                        type="button"
                        aria-label="Fermer le message"
                        on:click=move |_| app.toast.set(None)
                    >
                        "×"
                    </button>
                </div>
            }
        })}
    }
}

/// Dialogue global d'écriture externe (T1-08, contrat §5).
///
/// Trois choix seulement : recharger, comparer, forcer. Le dialogue ne
/// déclenche aucune écriture et n'applique jamais l'état distant.
#[component]
fn ExternalNotice(app: App) -> impl IntoView {
    view! {
        {move || {
            let write = app.external_write.get();
            let note = app.external_note.get();
            let changes = app.external_diff.get();
            if write.is_none() && note.is_none() {
                return ().into_any();
            }

            let origin = write.as_ref().map(|write| {
                let tab: String = write.tab.chars().take(8).collect();
                format!(
                    "Autre onglet « {tab} », écriture à {}. Aucune donnée n'a été appliquée ici.",
                    clock_label(write.at_ms)
                )
            });

            let reload = move |_| {
                if let Some(window) = web_sys::window() {
                    // Aucun état local conservé : la page repart du snapshot.
                    let _ = window.location().reload();
                }
            };
            let compare = move |_| {
                app.external_diff.set(None);
                app.external_note.set(None);
                crate::tabs::request_snapshot();
            };
            let force = move |_| app.dismiss_external();
            let close = move |_| app.clear_external();

            let diff_view = match changes {
                Some(list) if list.is_empty() => view! {
                    <p class="muted small">
                        "Aucune différence de contenu : l'autre onglet a peut-être déjà été rechargé."
                    </p>
                }.into_any(),
                Some(list) => external_diff_view(list),
                None => ().into_any(),
            };

            view! {
                <section class="banner info" role="alertdialog" aria-label="Écriture externe">
                    <strong>"Écriture externe détectée"</strong>
                    {origin.map(|text| view! { <span>{text}</span> })}
                    {note.map(|text| view! { <span>{text}</span> })}
                    <div class="actions">
                        <button class="btn primary" on:click=reload>"Recharger"</button>
                        <button class="btn" on:click=compare>"Comparer"</button>
                        <button class="btn danger" on:click=force>"Forcer"</button>
                        <button class="btn ghost" on:click=close>"Fermer"</button>
                    </div>
                    {diff_view}
                </section>
            }.into_any()
        }}
    }
}

/// Tableau chemin / local / distant, plafonné et jamais appliqué.
fn external_diff_view(changes: Vec<FieldDifference>) -> AnyView {
    let total = changes.len();
    let shown: Vec<FieldDifference> = changes.into_iter().take(EXTERNAL_DIFF_ROWS).collect();
    let caption = if total > shown.len() {
        format!(
            "{total} changements détectés — {EXTERNAL_DIFF_ROWS} premiers affichés. Aucune fusion n'est proposée : rechargez ou forcez l'état local."
        )
    } else {
        format!("{total} changement(s) détecté(s). Aucune fusion n'est proposée : rechargez ou forcez l'état local.")
    };
    view! {
        <div class="diff">
            <p class="muted small">{caption}</p>
            <table class="table">
                <thead>
                    <tr>
                        <th>"Chemin"</th>
                        <th>"Local"</th>
                        <th>"Distant"</th>
                    </tr>
                </thead>
                <tbody>
                    {shown.into_iter().map(|change| {
                        let path = if change.path.is_empty() {
                            "(racine)".to_string()
                        } else {
                            change.path.clone()
                        };
                        view! {
                            <tr>
                                <td class="mono">{path}</td>
                                <td class="mono small">{compact_json(&change.before)}</td>
                                <td class="mono small">{compact_json(&change.after)}</td>
                            </tr>
                        }
                    }).collect_view()}
                </tbody>
            </table>
        </div>
    }
    .into_any()
}

/// Heure locale de l'avis, à la minute (`HH:MM`).
fn clock_label(at_ms: u64) -> String {
    let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(at_ms as f64));
    format!("{:02}:{:02}", date.get_hours(), date.get_minutes())
}

#[component]
pub fn Card(title: String, children: Children) -> impl IntoView {
    view! {
        <section class="card">
            <header class="card-head"><h2>{title}</h2></header>
            <div class="card-body">{children()}</div>
        </section>
    }
}

#[component]
pub fn Empty(text: String) -> impl IntoView {
    view! { <p class="empty">{text}</p> }
}

#[component]
pub fn PageHeader(title: String, subtitle: String) -> impl IntoView {
    view! {
        <header class="page-head">
            <h1>{title}</h1>
            <p class="muted">{subtitle}</p>
        </header>
    }
}

/// Repère de nature d'objet en tête de fiche.
///
/// Le type est affiché avant le nom, avec la même icône et la même tonalité que
/// les cartes du portail : sur une fiche, « Ingénierie produit » se lit d'abord
/// comme une capacité, pas comme un produit ou une application.
#[component]
pub fn EntityKind(
    #[prop(into)] label: String,
    #[prop(into)] icon: String,
    #[prop(into)] tone: String,
) -> impl IntoView {
    let root_class = format!("entity-kind {tone}");
    let icon_class = format!("card-icon {tone}");
    view! {
        <p class=root_class>
            <span class=icon_class aria-hidden="true">
                <svg class="icon" aria-hidden="true"><use href=icon></use></svg>
            </span>
            <span>{label}</span>
        </p>
    }
}

#[component]
pub fn TemporalBadge(status: Option<TemporalStatus>) -> impl IntoView {
    let (class, label) = match status {
        Some(TemporalStatus::Active) => ("badge active", "Active"),
        Some(TemporalStatus::Scheduled) => ("badge scheduled", "Planifiée"),
        Some(TemporalStatus::Expired) => ("badge expired", "Expirée"),
        None => ("badge none", "Sans version"),
    };
    view! { <span class=class>{label}</span> }
}

#[component]
pub fn LifecycleBadge(lifecycle: Lifecycle) -> impl IntoView {
    let (class, label) = match lifecycle {
        Lifecycle::Active => ("badge ok", "Actif"),
        Lifecycle::Archived => ("badge archived", "Archivé"),
    };
    view! { <span class=class>{label}</span> }
}

#[component]
pub fn Markdown(markdown: String) -> impl IntoView {
    let html = archifier_core::markdown::render(&markdown);
    if markdown.trim().is_empty() {
        return view! { <p class="empty">"Aucune documentation."</p> }.into_any();
    }
    view! { <div class="markdown" inner_html=html></div> }.into_any()
}

/// Libellé lisible d'une notation, avec la version du standard effectivement chargée.
pub fn notation_label(notation: Notation) -> &'static str {
    notation.label()
}

/// Libellé lisible d'une relation dans sa notation.
///
/// Le code du profil (`serving`, `realization`, …) n'est jamais affiché tel quel
/// dans l'interface : on retombe sur ce code uniquement si le profil ne fournit
/// pas de libellé.
pub fn relation_label(notation: Notation, relation_type: &str) -> String {
    repo()
        .metamodel()
        .profile_for(notation)
        .and_then(|profile| profile.relation(relation_type))
        .map(|relation| relation.label.clone())
        .unwrap_or_else(|| relation_type.to_string())
}

/// Famille de glyphe pour l'affichage (aucun jeu d'icônes normatif reproduit).
pub fn glyph_family(glyph: &str) -> &'static str {
    match glyph {
        "actor" => "glyph-actor",
        "event" | "event-start" | "event-end" => "glyph-event",
        "gateway-x" | "gateway-plus" | "gateway-o" => "glyph-gateway",
        "service" => "glyph-service",
        "interface" => "glyph-interface",
        "object" | "contract" | "product" | "deliverable" | "artifact" => "glyph-object",
        "process" | "subprocess" | "task" | "pool" | "lane" => "glyph-process",
        "component" | "node" | "device" | "network" | "path" | "store" => "glyph-component",
        "goal" | "driver" | "assessment" => "glyph-motivation",
        _ => "glyph-default",
    }
}

/// Icône du sprite pour un glyphe de métamodèle ou un type d'objet de carte.
///
/// Les profils décrivent des glyphes (`actor`, `component`, `gateway-x`…), pas
/// des icônes : cette table est le seul point de conversion vers le sprite
/// local. Une boîte de schéma et une entrée de palette lisent ainsi la même
/// icône.
pub fn glyph_icon(glyph: &str) -> &'static str {
    match glyph {
        "actor" | "role" | "collaboration" | "team" | "usecase" => "#i-users",
        "event" | "event-start" | "event-end" | "note" | "goal" | "driver" | "assessment"
        | "deliverable" | "workpackage" => "#i-flag",
        "gateway-x" | "gateway-plus" | "gateway-o" | "pool" | "lane" | "boundary" => "#i-sitemap",
        "service" | "interaction" | "flow" | "flow-dashed" | "value_stream" => "#i-route",
        "stage" => "#i-step",
        "interface" | "port" | "link" => "#i-plug",
        "object" | "store" | "contract" => "#i-database",
        "process" | "subprocess" | "task" | "function" => "#i-process",
        "component" | "class" | "package" | "enum" | "property" | "artifact" | "application" => {
            "#i-grid"
        }
        "node" | "device" | "network" | "path" => "#i-server",
        "product" => "#i-product",
        "capability" | "rect" => "#i-layers",
        "business_unit" => "#i-sitemap",
        "diagram" => "#i-map",
        _ => "#i-layers",
    }
}

pub fn status_word(status: Option<TemporalStatus>) -> &'static str {
    match status {
        Some(TemporalStatus::Active) => "active",
        Some(TemporalStatus::Scheduled) => "planifiée",
        Some(TemporalStatus::Expired) => "expirée",
        None => "sans version",
    }
}

pub fn date_or_dash(date: Option<time::OffsetDateTime>) -> String {
    date.map(fmt_date).unwrap_or_else(|| "—".into())
}

/// Libellé d'une fenêtre temporelle de revue, bornes ouvertes comprises.
pub fn window_label(window: Option<TemporalWindow>) -> String {
    match window {
        Some(window) => format!(
            "{} → {}",
            date_or_dash(window.start),
            date_or_dash(window.end)
        ),
        None => "aucune fenêtre".into(),
    }
}

/// Valeur JSON compacte pour une cellule ou un aperçu de filtre.
pub fn compact_value(value: &serde_json::Value) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "—".into())
}

/// Libellé français d'une classe de changement de contrat.
pub fn diff_class_label(class: DiffClass) -> &'static str {
    match class {
        DiffClass::Breaking => "Rupture",
        DiffClass::Unknown => "Inconnue",
        DiffClass::Compatible => "Compatible",
    }
}

/// Code technique d'une classe de changement (`BREAKING`, …).
pub fn diff_class_code(class: DiffClass) -> &'static str {
    match class {
        DiffClass::Breaking => "BREAKING",
        DiffClass::Unknown => "UNKNOWN",
        DiffClass::Compatible => "COMPATIBLE",
    }
}

/// Classe de badge associée à une classe de changement (styles existants).
pub fn diff_class_badge(class: DiffClass) -> &'static str {
    match class {
        DiffClass::Breaking => "badge expired",
        DiffClass::Unknown => "badge scheduled",
        DiffClass::Compatible => "badge ok",
    }
}

/// Libellé français d'un statut d'aperçu d'import OpenAPI.
pub fn openapi_status_label(status: OpenApiImportStatus) -> &'static str {
    match status {
        OpenApiImportStatus::New => "Nouveau contrat",
        OpenApiImportStatus::UpdateProposed => "Mise à jour proposée",
        OpenApiImportStatus::Unchanged => "Inchangé (empreinte déjà importée)",
    }
}

/// Code technique d'un statut d'import OpenAPI (`NEW`, …).
pub fn openapi_status_code(status: OpenApiImportStatus) -> &'static str {
    match status {
        OpenApiImportStatus::New => "NEW",
        OpenApiImportStatus::UpdateProposed => "UPDATE_PROPOSED",
        OpenApiImportStatus::Unchanged => "UNCHANGED",
    }
}

/// Classe de badge associée à un statut d'import OpenAPI.
pub fn openapi_status_badge(status: OpenApiImportStatus) -> &'static str {
    match status {
        OpenApiImportStatus::New => "badge cat",
        OpenApiImportStatus::UpdateProposed => "badge scheduled",
        OpenApiImportStatus::Unchanged => "badge none",
    }
}

/// Tableau partagé du diff de contrat : code, message, classe.
#[component]
pub fn DiffTable(diff: ContractDiff) -> impl IntoView {
    if diff.changes.is_empty() {
        return view! { <Empty text="Aucun changement détecté.".into() /> }.into_any();
    }
    view! {
        <table class="table">
            <thead>
                <tr>
                    <th>"Code"</th>
                    <th>"Changement"</th>
                    <th>"Classe"</th>
                </tr>
            </thead>
            <tbody>
                {diff.changes.into_iter().map(|change| view! {
                    <tr>
                        <td class="mono">{change.code.clone()}</td>
                        <td>
                            {change.message.clone()}
                            <div class="muted small mono">{change.path.clone()}</div>
                        </td>
                        <td>
                            <span class=diff_class_badge(change.class)>
                                {diff_class_label(change.class)}
                            </span>
                            <div class="muted small mono">{diff_class_code(change.class)}</div>
                        </td>
                    </tr>
                }).collect_view()}
            </tbody>
        </table>
    }
    .into_any()
}

// ---------------------------------------------------------------------------
// W1b — historique comparé et export Markdown
// ---------------------------------------------------------------------------

fn revision_label(meta: &RevisionMeta) -> String {
    format!(
        "r{} · {} · {}",
        meta.revision,
        fmt_date(meta.created_at),
        meta.summary
    )
}

/// Valeur JSON compacte pour une cellule de diff ; `—` quand le champ est absent.
fn compact_json(value: &Option<serde_json::Value>) -> String {
    match value {
        Some(value) => compact_value(value),
        None => "—".into(),
    }
}

/// Télécharge l'export Markdown d'un espace de vues ou d'un objet.
///
/// Le libellé distingue les deux portées ; l'erreur moteur (`EXPORT-001`,
/// `EXPORT-002`) est remontée telle quelle dans le bandeau d'échec.
#[component]
pub fn ExportMarkdownButton(app: App, id: ObjectId, domain: bool) -> impl IntoView {
    let export = move || {
        let result = if domain {
            repo().export_domain_markdown(id)
        } else {
            repo().export_object_markdown(id)
        };
        match result {
            Ok(bundle) => {
                let files = download_bundle(&bundle);
                app.notify(format!(
                    "Export Markdown « {} » : {} fichier(s) téléchargé(s).",
                    bundle.root, files
                ));
            }
            Err(error) => app.fail(&error),
        }
    };
    let label = if domain {
        "Exporter l'espace de vues en Markdown"
    } else {
        "Exporter en Markdown"
    };
    view! { <button class="btn" on:click=move |_| export()>{label}</button> }
}

/// Panneau **Historique des révisions** : sélection de deux révisions
/// comparables et diff champ par champ. L'historique de la documentation reste
/// affiché à part (§5.3).
#[component]
pub fn RevisionCompare(app: App, id: ObjectId) -> impl IntoView {
    let revisions: Vec<RevisionMeta> = repo().comparable_revisions(id);
    let documentation: Vec<RevisionMeta> = repo().documentation_history(id);
    if revisions.is_empty() {
        return view! {
            <Card title="Historique des révisions".into()>
                <Empty text="Aucune révision comparable enregistrée.".into() />
            </Card>
        }
        .into_any();
    }

    let newest = revisions.first().map(|meta| meta.revision).unwrap_or(0);
    let previous = revisions.get(1).map(|meta| meta.revision).unwrap_or(newest);
    let (from, set_from) = signal(previous.to_string());
    let (to, set_to) = signal(newest.to_string());
    let (diff, set_diff) = signal(None::<RevisionDiff>);

    let compare = move || {
        let Ok(from_revision) = from.get().trim().parse::<Revision>() else {
            app.notify("Révision de départ invalide.");
            return;
        };
        let Ok(to_revision) = to.get().trim().parse::<Revision>() else {
            app.notify("Révision d'arrivée invalide.");
            return;
        };
        match repo().revision_diff(id, from_revision, to_revision) {
            Ok(result) => set_diff.set(Some(result)),
            Err(error) => {
                set_diff.set(None);
                app.fail(&error);
            }
        }
    };

    let choices_from = revisions.clone();
    let choices_to = revisions.clone();
    let from_selected = from.get();
    let to_selected = to.get();
    let all_revisions = revisions;

    view! {
        <Card title="Historique des révisions".into()>
            <div class="form-grid">
                <label class="field">
                    <span>"Révision de départ"</span>
                    <select
                        prop:value=move || from.get()
                        on:change=move |ev| {
                            set_from.set(input_value(&ev));
                            set_diff.set(None);
                        }
                    >
                        {choices_from.iter().map(|meta| {
                            let value = meta.revision.to_string();
                            let selected = value == from_selected;
                            view! {
                                <option value=value selected=selected>{revision_label(meta)}</option>
                            }
                        }).collect_view()}
                    </select>
                </label>
                <label class="field">
                    <span>"Révision d'arrivée"</span>
                    <select
                        prop:value=move || to.get()
                        on:change=move |ev| {
                            set_to.set(input_value(&ev));
                            set_diff.set(None);
                        }
                    >
                        {choices_to.iter().map(|meta| {
                            let value = meta.revision.to_string();
                            let selected = value == to_selected;
                            view! {
                                <option value=value selected=selected>{revision_label(meta)}</option>
                            }
                        }).collect_view()}
                    </select>
                </label>
            </div>
            <div class="actions">
                <button class="btn primary" on:click=move |_| compare()>
                    "Comparer les révisions"
                </button>
            </div>

            {move || diff.get().map(|result| {
                let empty = result.changes.is_empty();
                let from = result.from;
                let to = result.to;
                let changes = result.changes;
                let count = changes.len();
                view! {
                    <div class="diff">
                        <p class="muted small mono">
                            {"r"} {from} {" → r"} {to} {" · "} {count} {" champ(s) modifié(s)"}
                        </p>
                        {if empty {
                            view! { <Empty text="Aucune différence entre ces révisions.".into() /> }.into_any()
                        } else {
                            view! {
                                <table class="table">
                                    <thead>
                                        <tr>
                                            <th>"Chemin"</th>
                                            <th>"Avant"</th>
                                            <th>"Après"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {changes.into_iter().map(|change| {
                                            let path = if change.path.is_empty() {
                                                "(racine)".to_string()
                                            } else {
                                                change.path.clone()
                                            };
                                            view! {
                                                <tr>
                                                    <td class="mono">{path}</td>
                                                    <td class="mono small">{compact_json(&change.before)}</td>
                                                    <td class="mono small">{compact_json(&change.after)}</td>
                                                </tr>
                                            }
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            }.into_any()
                        }}
                    </div>
                }
            })}

            <h3>"Révisions enregistrées"</h3>
            <ul class="timeline-list">
                {all_revisions.into_iter().map(|meta| view! {
                    <li>
                        <span class="rev">"r" {meta.revision}</span>
                        <span>{meta.summary.clone()}</span>
                        <span class="muted small">
                            {fmt_date(meta.created_at)}
                            {" · "}
                            {meta.created_by.clone()}
                        </span>
                    </li>
                }).collect_view()}
            </ul>

            <h3>"Historique de la documentation"</h3>
            {if documentation.is_empty() {
                view! { <Empty text="Aucune révision de documentation.".into() /> }.into_any()
            } else {
                view! {
                    <ul class="timeline-list">
                        {documentation.into_iter().map(|meta| view! {
                            <li>
                                <span class="rev">"r" {meta.revision}</span>
                                <span>{meta.summary.clone()}</span>
                                <span class="muted small">
                                    {fmt_date(meta.created_at)}
                                    {" · "}
                                    {meta.created_by.clone()}
                                </span>
                            </li>
                        }).collect_view()}
                    </ul>
                }.into_any()
            }}
        </Card>
    }
    .into_any()
}

// ---------------------------------------------------------------------------
// Explorer (Option B)
// ---------------------------------------------------------------------------

fn explorer_type_count(data: &archifier_core::map::MapDataset, kind: ExplorerObjectType) -> usize {
    match kind {
        ExplorerObjectType::All => {
            data.products.len()
                + data.value_streams.len()
                + data.capabilities.len()
                + data.applications.len()
                + data.interfaces.len()
                + data.teams.len()
                + data.business_units.len()
                + data.nodes.len()
        }
        ExplorerObjectType::Product => data.products.len(),
        ExplorerObjectType::ValueStream => data.value_streams.len(),
        ExplorerObjectType::Capability => data.capabilities.len(),
        ExplorerObjectType::Application => data.applications.len(),
        ExplorerObjectType::Interface => data.interfaces.len(),
        ExplorerObjectType::Team => data.teams.len(),
        ExplorerObjectType::BusinessUnit => data.business_units.len(),
        ExplorerObjectType::Infrastructure => data.nodes.len(),
    }
}

fn explorer_query_for_type(
    query: &ExplorerQuery,
    object_type: ExplorerObjectType,
    view: ExplorerView,
) -> ExplorerQuery {
    let mut next = query.clone();
    next.object_type = object_type;
    next.view = view;
    next.saved_view_id = None;
    if object_type == ExplorerObjectType::Product {
        if query.object_type != ExplorerObjectType::Product {
            next.product = ProductQuery {
                search: query.search.clone(),
                ..ProductQuery::default()
            };
        }
        next.search = next.product.search.clone();
    } else {
        next.product = ProductQuery::default();
        next.search = query.search.clone();
    }
    next
}

/// Onglets de type de l'Explorer, communs a la vue Tous et a la vue Produits.
#[component]
pub fn ExplorerTabs(app: App, active: ExplorerObjectType, query: ExplorerQuery) -> impl IntoView {
    let data = repo().map_data();
    let _ = app.version.get();
    let _ = app.prefs_version.get();
    view! {
        <nav class="explorer-tabs" aria-label="Types d'objets">
            {ExplorerObjectType::ALL.iter().map(|kind| {
                let kind = *kind;
                let href = Route::Explore(explorer_query_for_type(&query, kind, query.view)).to_hash();
                let count = explorer_type_count(&data, kind);
                view! {
                    <a
                        href=href
                        class:active=kind == active
                        aria-current=if kind == active { "page" } else { "false" }
                    >
                        {kind.label()}
                        <span class="explorer-tab-count">{count}</span>
                    </a>
                }
            }).collect_view()}
        </nav>
    }
}

/// Bandeau Mon espace : favoris, responsabilites, recents.
#[component]
pub fn ExplorerPersonal(app: App, query: ExplorerQuery) -> impl IntoView {
    let _ = app.prefs_version.get();
    let make = {
        let query = query.clone();
        move |view: ExplorerView| {
            Route::Explore(explorer_query_for_type(&query, query.object_type, view)).to_hash()
        }
    };
    let current = query.view;
    view! {
        <div class="explorer-personal" aria-label="Mon espace">
            <span class="explorer-personal-label">"Mon espace"</span>
            {ExplorerView::ALL.iter().filter(|view| **view != ExplorerView::All).map(|view| {
                let view = *view;
                view! {
                    <a
                        href=make(view)
                        class:active=view == current
                        aria-current=if view == current { "page" } else { "false" }
                    >{view.label()}</a>
                }
            }).collect_view()}
        </div>
    }
}

/// Vue sauvegardee : nommer la requete courante, la rejouer, la supprimer.
#[component]
pub fn ExplorerSavedViews(app: App, query: ExplorerQuery) -> impl IntoView {
    let name = RwSignal::new(String::new());
    let views = move || {
        let _ = app.prefs_version.get();
        prefs::saved_views()
    };
    let save = {
        let query = query.clone();
        move |_| {
            if prefs::save_view(&name.get(), &query).is_some() {
                name.set(String::new());
                app.touch_prefs();
            }
        }
    };
    view! {
        <details class="explorer-saved">
            <summary>
                "Vues sauvegard\u{00e9}es"
                <span class="explorer-tab-count">{move || views().len()}</span>
            </summary>
            <div class="explorer-saved-body">
                <div class="explorer-saved-save">
                    <input
                        type="text"
                        placeholder="Nommer cette vue\u{2026}"
                        prop:value=move || name.get()
                        on:input=move |ev| name.set(input_value(&ev))
                    />
                    <button class="btn small" type="button" on:click=save>"Enregistrer"</button>
                </div>
                {move || {
                    let items = views();
                    if items.is_empty() {
                        view! { <p class="muted small">"Aucune vue sauvegard\u{00e9}e."</p> }.into_any()
                    } else {
                        view! {
                            <ul class="explorer-saved-list">
                                {items.into_iter().map(|view| {
                                    let mut next = view.query.clone();
                                    next.saved_view_id = Some(view.id.clone());
                                    let href = Route::Explore(next).to_hash();
                                    let id = view.id.clone();
                                    view! {
                                        <li>
                                            <a href=href>{view.name.clone()}</a>
                                            <button
                                                class="icon-btn"
                                                type="button"
                                                title="Supprimer cette vue"
                                                on:click=move |_| {
                                                    prefs::delete_view(&id);
                                                    app.touch_prefs();
                                                }
                                            >"\u{00d7}"</button>
                                        </li>
                                    }
                                }).collect_view()}
                            </ul>
                        }.into_any()
                    }
                }}
            </div>
        </details>
    }
}

/// Etoile de favori, disponible sur les cartes et les fiches.
#[component]
pub fn FavoriteButton(app: App, id: ObjectId) -> impl IntoView {
    let active = move || {
        let _ = app.prefs_version.get();
        prefs::is_favorite(id)
    };
    view! {
        <button
            class="favorite-btn"
            class:active=active
            type="button"
            aria-pressed=move || active().to_string()
            title=move || if active() { "Retirer des favoris" } else { "Ajouter aux favoris" }
            on:click=move |ev| {
                ev.prevent_default();
                ev.stop_propagation();
                prefs::toggle_favorite(id);
                app.touch_prefs();
            }
        >
            {move || if active() { "\u{2605}" } else { "\u{2606}" }}
        </button>
    }
}
