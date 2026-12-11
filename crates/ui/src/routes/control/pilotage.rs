//! Pilotage : indicateurs de gouvernance et tendance des décisions qualité.
//!
//! Le pilotage reste dans l'espace Contrôle : il ne pose aucun indicateur sur
//! les pages de conception ou de lecture.

use crate::state::{repo, today_iso, App};
use archifier_core::QualityStatus;
use leptos::prelude::*;
use time::macros::format_description;
use time::{Date, Duration};

fn parse_date(value: &str) -> Option<Date> {
    Date::parse(
        value.get(0..10)?,
        format_description!("[year]-[month]-[day]"),
    )
    .ok()
}

fn short_date(date: Date) -> String {
    format!("{:02}/{:02}", date.day(), u8::from(date.month()))
}

struct WeekBucket {
    start: Date,
    end: Date,
    label: String,
    created: usize,
    acknowledged: usize,
    waived: usize,
    reopened: usize,
    reviewed: usize,
    total: usize,
}

#[component]
pub(crate) fn Pilotage(app: App) -> impl IntoView {
    let _ = app.version.get();
    let today_label = today_iso();
    let today = parse_date(&today_label)
        .unwrap_or(Date::from_calendar_date(1970, time::Month::January, 1).unwrap_or(Date::MIN));
    let decisions = repo().quality_decisions();
    let total = decisions.len();
    let open = decisions
        .iter()
        .filter(|decision| decision.status == QualityStatus::Open)
        .count();
    let acknowledged = decisions
        .iter()
        .filter(|decision| decision.status == QualityStatus::Acknowledged)
        .count();
    let waived = decisions
        .iter()
        .filter(|decision| decision.status == QualityStatus::Waived)
        .count();
    let overdue = decisions
        .iter()
        .filter(|decision| {
            decision.status == QualityStatus::Waived
                && decision
                    .review_due_at
                    .as_deref()
                    .is_some_and(|due| due < today_label.as_str())
        })
        .count();
    let upcoming = repo().quality_upcoming_reviews(&today_label).len();
    let without_owner = decisions
        .iter()
        .filter(|decision| {
            decision
                .owner
                .as_deref()
                .map(str::trim)
                .is_none_or(str::is_empty)
        })
        .count();
    let without_note = decisions
        .iter()
        .filter(|decision| decision.note.trim().is_empty())
        .count();
    let waived_without_due = decisions
        .iter()
        .filter(|decision| {
            decision.status == QualityStatus::Waived
                && decision.review_due_at.as_deref().is_none_or(str::is_empty)
        })
        .count();
    let overdue_rate = if waived == 0 {
        0
    } else {
        overdue * 100 / waived
    };
    let open_ages: Vec<i64> = decisions
        .iter()
        .filter(|decision| decision.status == QualityStatus::Open)
        .filter_map(|decision| {
            decision
                .history
                .first()
                .and_then(|event| parse_date(&event.at))
                .map(|created| (today - created).whole_days().max(0))
        })
        .collect();
    let average_age = if open_ages.is_empty() {
        0
    } else {
        open_ages.iter().sum::<i64>() / open_ages.len() as i64
    };
    let oldest_age = open_ages.iter().copied().max().unwrap_or(0);

    let mut buckets: Vec<WeekBucket> = Vec::new();
    for offset in (0..8).rev() {
        let end = today - Duration::days(offset as i64 * 7);
        let start = end - Duration::days(6);
        buckets.push(WeekBucket {
            start,
            end,
            label: format!("{} → {}", short_date(start), short_date(end)),
            created: 0,
            acknowledged: 0,
            waived: 0,
            reopened: 0,
            reviewed: 0,
            total: 0,
        });
    }
    for decision in &decisions {
        for event in &decision.history {
            let Some(date) = parse_date(&event.at) else {
                continue;
            };
            let Some(bucket) = buckets
                .iter_mut()
                .find(|bucket| date >= bucket.start && date <= bucket.end)
            else {
                continue;
            };
            match (event.from, event.to) {
                (None, _) => bucket.created += 1,
                (Some(QualityStatus::Waived), QualityStatus::Waived) => bucket.reviewed += 1,
                (Some(_), QualityStatus::Waived) => bucket.waived += 1,
                (Some(_), QualityStatus::Acknowledged) => bucket.acknowledged += 1,
                (Some(_), QualityStatus::Open) => bucket.reopened += 1,
            }
            bucket.total += 1;
        }
    }

    view! {
        <section class="quality-pilotage">
            <p class="muted small">
                "Pilotage de la gouvernance qualité. Les signaux restent dans le Contrôle : aucune page de conception ou de lecture n'affiche ces indicateurs."
            </p>
            <div class="stat-strip">
                <span><strong>{total}</strong>" décision(s)"</span>
                <span><strong>{open}</strong>" ouverte(s)"</span>
                <span><strong>{acknowledged}</strong>" acquittée(s)"</span>
                <span><strong>{waived}</strong>" dérogée(s)"</span>
                <span><strong>{overdue}</strong>" à revoir"</span>
                <span><strong>{upcoming}</strong>" revue(s) à venir"</span>
            </div>
            <div class="grid two-cols">
                <div class="card">
                    <h2>"Qualité des décisions"</h2>
                    <dl class="props">
                        <div><dt>"Sans propriétaire"</dt><dd>{without_owner}</dd></div>
                        <div><dt>"Sans note"</dt><dd>{without_note}</dd></div>
                        <div><dt>"Dérogations sans échéance"</dt><dd>{waived_without_due}</dd></div>
                        <div><dt>"Taux de dérogations échues"</dt><dd>{format!("{overdue_rate} %")}</dd></div>
                        <div><dt>"Âge moyen des décisions ouvertes"</dt><dd>{format!("{average_age} j")}</dd></div>
                        <div><dt>"Plus ancienne décision ouverte"</dt><dd>{format!("{oldest_age} j")}</dd></div>
                    </dl>
                </div>
                <div class="card">
                    <h2>"Actions de pilotage"</h2>
                    <p class="muted small">
                        "Les revues échues et à venir se traitent dans le journal des décisions. Une revue clôturée replanifie immédiatement la suivante."
                    </p>
                    <div class="actions">
                        <a class="btn small" href="#/control/decisions">"Ouvrir le journal"</a>
                        <a class="btn small ghost" href="#/control/decisions?overdue=1">"Dérogations à revoir"</a>
                    </div>
                    {(!decisions.is_empty()).then(|| view! {
                        <p class="muted small">
                            "Le rapport qualité consolidé et le plan de revue restent exportables depuis le journal."
                        </p>
                    })}
                </div>
            </div>
            <div class="card quality-trend">
                <h2>"Tendance sur 8 semaines"</h2>
                <table class="table">
                    <thead>
                        <tr>
                            <th>"Semaine"</th>
                            <th>"Créées"</th>
                            <th>"Acquittées"</th>
                            <th>"Dérogées"</th>
                            <th>"Rouvertes"</th>
                            <th>"Revues"</th>
                            <th>"Total"</th>
                        </tr>
                    </thead>
                    <tbody>
                        {buckets.into_iter().map(|bucket| view! {
                            <tr>
                                <td class="mono small">{bucket.label}</td>
                                <td>{bucket.created}</td>
                                <td>{bucket.acknowledged}</td>
                                <td>{bucket.waived}</td>
                                <td>{bucket.reopened}</td>
                                <td>{bucket.reviewed}</td>
                                <td>{bucket.total}</td>
                            </tr>
                        }).collect_view()}
                    </tbody>
                </table>
                <p class="muted small">
                    "Les événements de décision sont comptés depuis l'historique persisté ; une décision créée directement en dérogation compte une création."
                </p>
            </div>
        </section>
    }
}
