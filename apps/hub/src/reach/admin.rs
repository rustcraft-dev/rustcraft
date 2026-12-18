//! The web admin's Reach page, admins only: `GET /v1/admin/reach/summary` (the week's numbers,
//! the days, the funnel, the sources) and `GET /v1/admin/reach/details` (referrers, paths,
//! countries, downloads, launches, protocols, returns, stars, Discord). Their JSON is the
//! contract of `apps/hub/README.md`, "Reach". A number the hub does not have is `null` with a
//! `status`, never a made-up one.

use std::collections::{BTreeMap, HashMap};

use axum::{extract::State, routing::get, Json, Router};
use rustcraft_protocol::api::ErrorCode;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use time::{Date, Duration, OffsetDateTime};

use super::{
    hub::{self, returned, returned_so_far, SIGNINS_DAYS},
    CLOUDFLARE, DISCORD, FORGE, GITHUB, GITHUB_TRAFFIC, HUB, LAUNCHER,
};
use crate::{admin_web::ApiQuery, deployments, error::AppError, sessions::AdminSession, AppState};

/// Days as `YYYY-MM-DD`, times as RFC 3339, in the JSON.
mod text {
    use serde::Serializer;
    use time::{format_description::well_known::Rfc3339, Date, OffsetDateTime};

    pub fn day<S: Serializer>(day: &Date, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(day)
    }

    pub fn day_opt<S: Serializer>(day: &Option<Date>, serializer: S) -> Result<S::Ok, S::Error> {
        match day {
            Some(day) => serializer.collect_str(day),
            None => serializer.serialize_none(),
        }
    }

    pub fn time_opt<S: Serializer>(
        at: &Option<OffsetDateTime>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match at.and_then(|at| at.format(&Rfc3339).ok()) {
            Some(text) => serializer.serialize_str(&text),
            None => serializer.serialize_none(),
        }
    }
}

/// The weeks of sign-up the returns list.
const RETENTION_WEEKS: i64 = 26;
/// The most rows of a list of the details.
const MAX_ITEMS: usize = 50;
/// A day before any number of the page, as the lower bound of "every day": Postgres refuses
/// [`Date::MIN`], older than its dates.
fn beginning() -> Date {
    Date::from_calendar_date(2000, time::Month::January, 1).expect("a date")
}

/// The source of `signins_daily`, as `sources` names it.
const SIGNINS: &str = "signins";

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/reach/summary", get(summary))
        .route("/reach/details", get(details))
}

#[derive(Debug, Deserialize)]
struct DaysQuery {
    days: Option<i64>,
}

fn days(query: DaysQuery) -> Result<i64, AppError> {
    match query.days {
        None => Ok(30),
        Some(days @ (30 | 90)) => Ok(days),
        Some(_) => Err(AppError::new(
            ErrorCode::InvalidRequest,
            "days is 30 or 90.",
        )),
    }
}

/// The state of a source, as `sources` lists it.
#[derive(Clone, Debug, Serialize)]
pub struct SourceView {
    pub source: &'static str,
    /// `ok`, `blocked`, `error`, or `not_collected` before its first run.
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(serialize_with = "text::time_opt")]
    pub last_run: Option<OffsetDateTime>,
    #[serde(serialize_with = "text::time_opt")]
    pub last_ok: Option<OffsetDateTime>,
    #[serde(serialize_with = "text::day_opt")]
    pub kept_since: Option<Date>,
    pub keeps: String,
}

/// One of the week's numbers.
#[derive(Debug, Serialize)]
pub struct Kpi {
    pub id: &'static str,
    pub value: Option<f64>,
    pub previous: Option<f64>,
    /// `ok`, `blocked` or `not_collected`.
    pub status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    pub source: &'static str,
    /// The source began within the window: the number covers part of it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub partial: bool,
}

#[derive(Debug, Serialize)]
pub struct Week {
    #[serde(serialize_with = "text::day")]
    pub from: Date,
    #[serde(serialize_with = "text::day")]
    pub to: Date,
    pub kpis: Vec<Kpi>,
}

#[derive(Debug, Serialize)]
pub struct DayRow {
    #[serde(serialize_with = "text::day")]
    pub day: Date,
    pub site_visitors: Option<i64>,
    pub github_visitors: Option<i64>,
    pub downloads: Option<i64>,
    pub new_accounts: i64,
    pub players: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct Step {
    pub step: &'static str,
    pub value: Option<i64>,
    pub status: &'static str,
}

#[derive(Debug, Serialize)]
pub struct Summary {
    pub days: i64,
    pub week: Week,
    pub daily: Vec<DayRow>,
    pub funnel: Vec<Step>,
    pub sources: Vec<SourceView>,
}

/// The sums by day of a metric of a source (every key), from `from` to `to`.
async fn by_day(
    db: &PgPool,
    source: &str,
    metric: &str,
    from: Date,
    to: Date,
) -> Result<BTreeMap<Date, i64>, sqlx::Error> {
    let rows: Vec<(Date, i64)> = sqlx::query_as(
        "SELECT day, sum(value)::bigint FROM reach_daily \
         WHERE source = $1 AND metric = $2 AND day BETWEEN $3 AND $4 GROUP BY day",
    )
    .bind(source)
    .bind(metric)
    .bind(from)
    .bind(to)
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().collect())
}

/// The sums by key of a metric of a source over `from` to `to`, the most first.
async fn by_key(
    db: &PgPool,
    source: &str,
    metric: &str,
    from: Date,
    to: Date,
) -> Result<Vec<(String, i64)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT key, sum(value)::bigint AS total FROM reach_daily \
         WHERE source = $1 AND metric = $2 AND day BETWEEN $3 AND $4 \
         GROUP BY key ORDER BY total DESC, key",
    )
    .bind(source)
    .bind(metric)
    .bind(from)
    .bind(to)
    .fetch_all(db)
    .await
}

/// The new downloads of GitHub's releases each day they were read: the total of the day less
/// that of the day read before it. None on the first day read, whose total has no "before".
pub fn release_deltas(totals: &BTreeMap<Date, i64>) -> BTreeMap<Date, i64> {
    totals
        .iter()
        .zip(totals.iter().skip(1))
        .map(|((_, before), (day, total))| (*day, (total - before).max(0)))
        .collect()
}

/// The downloads of each day: those of `/get/` and the new ones of GitHub's releases; a day
/// neither has is left out.
async fn downloads_by_day(
    db: &PgPool,
    from: Date,
    to: Date,
) -> Result<BTreeMap<Date, i64>, sqlx::Error> {
    let mut days = by_day(db, FORGE, "download", from, to).await?;
    // every total, so that the first day of the window has the one before it
    let totals = by_day(db, GITHUB, "release_downloads", beginning(), to).await?;
    for (day, new) in release_deltas(&totals) {
        if day >= from {
            *days.entry(day).or_default() += new;
        }
    }
    Ok(days)
}

/// The sum of the days of `days` from `from` to `to`; none when it has none of them.
fn sum(days: &BTreeMap<Date, i64>, from: Date, to: Date) -> Option<i64> {
    let mut any = false;
    let total = days
        .range(from..=to)
        .map(|(_, value)| {
            any = true;
            *value
        })
        .sum();
    any.then_some(total)
}

/// The states of the sources.
pub async fn sources(db: &PgPool) -> Result<Vec<SourceView>, sqlx::Error> {
    type StateRow = (
        String,
        String,
        Option<String>,
        OffsetDateTime,
        Option<OffsetDateTime>,
    );
    let states: Vec<StateRow> =
        sqlx::query_as("SELECT source, status, reason, last_run, last_ok FROM reach_sources")
            .fetch_all(db)
            .await?;
    let states: HashMap<String, StateRow> =
        states.into_iter().map(|row| (row.0.clone(), row)).collect();
    let since: HashMap<String, Date> = sqlx::query_as::<_, (String, Date)>(
        "SELECT source, min(day) FROM reach_daily GROUP BY source",
    )
    .fetch_all(db)
    .await?
    .into_iter()
    .collect();
    let accounts_since: Option<Date> =
        sqlx::query_scalar("SELECT (min(created_at) AT TIME ZONE 'UTC')::date FROM accounts")
            .fetch_one(db)
            .await?;
    let signins_since = hub::signins_since(db).await?;
    let mut views = Vec::new();
    for source in [
        GITHUB,
        GITHUB_TRAFFIC,
        DISCORD,
        CLOUDFLARE,
        FORGE,
        LAUNCHER,
        HUB,
    ] {
        let kept_since = match source {
            HUB => accounts_since,
            _ => since.get(source).copied(),
        };
        let view = match states.get(source) {
            Some((_, status, reason, last_run, last_ok)) => SourceView {
                source,
                status: status.clone(),
                reason: reason.clone(),
                last_run: Some(*last_run),
                last_ok: *last_ok,
                kept_since,
                keeps: "forever".into(),
            },
            // counted by the hub itself, with no collector: there once it counted one
            None if matches!(source, FORGE | LAUNCHER) && kept_since.is_some() => SourceView {
                source,
                status: "ok".into(),
                reason: None,
                last_run: None,
                last_ok: None,
                kept_since,
                keeps: "forever".into(),
            },
            None => SourceView {
                source,
                status: "not_collected".into(),
                reason: Some(match source {
                    FORGE => "no download counted yet".into(),
                    LAUNCHER => "no launch counted yet".into(),
                    _ => "not run yet".into(),
                }),
                last_run: None,
                last_ok: None,
                kept_since,
                keeps: "forever".into(),
            },
        };
        views.push(view);
    }
    views.push(SourceView {
        source: SIGNINS,
        status: if signins_since.is_some() {
            "ok"
        } else {
            "not_collected"
        }
        .into(),
        reason: signins_since
            .is_none()
            .then(|| "no account seen since the hub began to note them".into()),
        last_run: None,
        last_ok: None,
        kept_since: signins_since,
        keeps: format!("{SIGNINS_DAYS} days"),
    });
    Ok(views)
}

/// The status of a number of `source`: `ok` when there is one, else what keeps it away.
fn status_of(
    value: Option<f64>,
    source: &'static str,
    sources: &[SourceView],
    from: Date,
) -> (&'static str, Option<String>, bool) {
    let view = sources.iter().find(|view| view.source == source);
    let partial = view
        .and_then(|view| view.kept_since)
        .is_some_and(|since| since > from);
    if value.is_some() {
        return ("ok", None, partial);
    }
    match view {
        Some(view) if view.status == "blocked" => ("blocked", view.reason.clone(), false),
        Some(view) => ("not_collected", view.reason.clone(), false),
        None => ("not_collected", None, false),
    }
}

fn kpi(
    id: &'static str,
    source: &'static str,
    value: Option<f64>,
    previous: Option<f64>,
    sources: &[SourceView],
    from: Date,
) -> Kpi {
    let (status, reason, partial) = status_of(value, source, sources, from);
    Kpi {
        id,
        value,
        previous,
        status,
        reason,
        source,
        partial,
    }
}

/// The accounts made each day from `from` to `to`.
async fn accounts_by_day(
    db: &PgPool,
    from: Date,
    to: Date,
) -> Result<BTreeMap<Date, i64>, sqlx::Error> {
    let rows: Vec<(Date, i64)> = sqlx::query_as(
        "SELECT (created_at AT TIME ZONE 'UTC')::date AS day, count(*) FROM accounts \
         WHERE created_at >= $1::date::timestamp AT TIME ZONE 'UTC' \
             AND created_at < ($2::date + 1)::timestamp AT TIME ZONE 'UTC' GROUP BY 1",
    )
    .bind(from)
    .bind(to)
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().collect())
}

/// The accounts seen from `from` to `to`: in `signins_daily`, and those whose game session was
/// last used then (what the hub knew before `signins_daily`).
async fn played(db: &PgPool, from: Date, to: Date) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*) FROM ( \
             SELECT account FROM signins_daily WHERE day BETWEEN $1 AND $2 \
             UNION \
             SELECT s.account_id FROM sessions s \
             WHERE s.kind = 'game' \
                 AND s.last_used_at >= $1::date::timestamp AT TIME ZONE 'UTC' \
                 AND s.last_used_at < ($2::date + 1)::timestamp AT TIME ZONE 'UTC' \
         ) seen",
    )
    .bind(from)
    .bind(to)
    .fetch_one(db)
    .await
}

/// The week that ended yesterday, from `today`: its first and last days.
pub fn week_of(today: Date) -> (Date, Date) {
    let to = today - Duration::days(1);
    (to - Duration::days(6), to)
}

/// `GET /v1/admin/reach/summary?days=30|90`.
async fn summary(
    State(state): State<AppState>,
    _admin: AdminSession,
    ApiQuery(query): ApiQuery<DaysQuery>,
) -> Result<Json<Summary>, AppError> {
    let days = days(query)?;
    Ok(Json(
        build_summary(&state.db, OffsetDateTime::now_utc().date(), days).await?,
    ))
}

/// The summary, on `today`, over `days`.
pub async fn build_summary(db: &PgPool, today: Date, days: i64) -> Result<Summary, sqlx::Error> {
    let sources = sources(db).await?;
    let (from, to) = week_of(today);
    let week = Duration::days(7);
    let (before_from, before_to) = (from - week, to - week);
    let start = (today - Duration::days(days - 1)).min(before_from);

    let site = by_day(db, CLOUDFLARE, "visitors", start, today).await?;
    let github = by_day(db, GITHUB_TRAFFIC, "view_uniques", start, today).await?;
    let downloads = downloads_by_day(db, start, today).await?;
    let accounts = accounts_by_day(db, start, today).await?;
    let seen: BTreeMap<Date, i64> = sqlx::query_as::<_, (Date, i64)>(
        "SELECT day, count(*) FROM signins_daily WHERE day BETWEEN $1 AND $2 GROUP BY day",
    )
    .bind(start)
    .bind(today)
    .fetch_all(db)
    .await?
    .into_iter()
    .collect();
    let kept_players = by_day(db, HUB, "players", start, today).await?;
    let signins_since = hub::signins_since(db).await?;
    let stars = by_day(db, GITHUB, "stars", beginning(), today).await?;
    let members = by_day(db, DISCORD, "members", before_from, to).await?;
    let first_launches: i64 = sqlx::query_scalar(
        "SELECT COALESCE(sum(value), 0)::bigint FROM reach_daily \
         WHERE source = $1 AND metric = 'launch' AND key LIKE 'first/%' \
             AND day BETWEEN $2 AND $3",
    )
    .bind(LAUNCHER)
    .bind(from)
    .bind(to)
    .fetch_one(db)
    .await?;
    let launches_kept = sources
        .iter()
        .any(|view| view.source == LAUNCHER && view.kept_since.is_some());

    let f = |value: Option<i64>| value.map(|value| value as f64);
    let accounts_in = |a: Date, b: Date| accounts.range(a..=b).map(|(_, n)| n).sum::<i64>();
    let stars_by =
        |day: Date| (!stars.is_empty()).then(|| stars.range(..=day).map(|(_, n)| n).sum::<i64>());
    let last_members = |a: Date, b: Date| members.range(a..=b).next_back().map(|(_, n)| *n);
    let return_d7 = |end: Date| async move {
        let cohort = hub::cohort(db, end - Duration::days(13), end - Duration::days(7)).await?;
        Ok::<_, sqlx::Error>(returned(&cohort, 7, today, signins_since).map(|(_, share)| share))
    };

    let kpis = vec![
        kpi(
            "site_visitors",
            CLOUDFLARE,
            f(sum(&site, from, to)),
            f(sum(&site, before_from, before_to)),
            &sources,
            from,
        ),
        kpi(
            "github_visitors",
            GITHUB_TRAFFIC,
            f(sum(&github, from, to)),
            f(sum(&github, before_from, before_to)),
            &sources,
            from,
        ),
        kpi(
            "downloads",
            if sum(&downloads, from, to).is_some() {
                FORGE
            } else {
                GITHUB
            },
            f(sum(&downloads, from, to)),
            f(sum(&downloads, before_from, before_to)),
            &sources,
            from,
        ),
        kpi(
            "new_accounts",
            HUB,
            Some(accounts_in(from, to) as f64),
            Some(accounts_in(before_from, before_to) as f64),
            &sources,
            from,
        ),
        {
            let mut played = kpi(
                "played_30d",
                SIGNINS,
                Some(played(db, to - Duration::days(29), to).await? as f64),
                Some(played(db, before_to - Duration::days(29), before_to).await? as f64),
                &sources,
                from,
            );
            played.partial = signins_since.is_none_or(|since| since > to - Duration::days(29));
            played
        },
        kpi(
            "return_d7",
            SIGNINS,
            return_d7(to).await?,
            return_d7(before_to).await?,
            &sources,
            from,
        ),
        kpi(
            "stars",
            GITHUB,
            f(stars_by(to)),
            f(stars_by(before_to)),
            &sources,
            from,
        ),
        kpi(
            "discord_members",
            DISCORD,
            f(last_members(from, to)),
            f(last_members(before_from, before_to)),
            &sources,
            from,
        ),
    ];

    let daily = (0..days)
        .rev()
        .map(|back| {
            let day = today - Duration::days(back);
            let players = if signins_since.is_some_and(|since| day >= since) {
                Some(seen.get(&day).copied().unwrap_or(0))
            } else {
                kept_players.get(&day).copied()
            };
            DayRow {
                day,
                site_visitors: site.get(&day).copied(),
                github_visitors: github.get(&day).copied(),
                downloads: downloads.get(&day).copied(),
                new_accounts: accounts.get(&day).copied().unwrap_or(0),
                players,
            }
        })
        .collect();

    let cohort = hub::cohort(db, from, to).await?;
    let value_of = |id: &str| -> Option<i64> {
        kpis.iter()
            .find(|kpi| kpi.id == id)
            .and_then(|kpi| kpi.value)
            .map(|value| value as i64)
    };
    let step = |step: &'static str, value: Option<i64>| Step {
        step,
        value,
        status: if value.is_some() {
            "ok"
        } else {
            "not_collected"
        },
    };
    let blocked = |id: &str| {
        kpis.iter()
            .find(|kpi| kpi.id == id)
            .is_some_and(|kpi| kpi.status == "blocked")
    };
    let mut funnel = vec![
        step("site", value_of("site_visitors")),
        step("github", value_of("github_visitors")),
        step("download", value_of("downloads")),
        step("first_launch", launches_kept.then_some(first_launches)),
        step("account", value_of("new_accounts")),
        step("d1", returned_so_far(&cohort, 1, signins_since)),
        step("d7", returned_so_far(&cohort, 7, signins_since)),
    ];
    for (step, id) in funnel
        .iter_mut()
        .zip(["site_visitors", "github_visitors", "downloads"])
    {
        if step.value.is_none() && blocked(id) {
            step.status = "blocked";
        }
    }

    Ok(Summary {
        days,
        week: Week { from, to, kpis },
        daily,
        funnel,
        sources,
    })
}

#[derive(Debug, Serialize)]
pub struct Visited {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub referrer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    pub views: i64,
    pub uniques: i64,
}

#[derive(Debug, Serialize)]
pub struct Keyed {
    pub key: String,
    pub value: i64,
}

#[derive(Debug, Default, Serialize)]
pub struct DownloadsBy {
    pub platform: Vec<Keyed>,
    pub version: Vec<Keyed>,
    pub channel: Vec<Keyed>,
}

#[derive(Debug, Serialize)]
pub struct Launch {
    pub kind: String,
    pub platform: String,
    pub version: String,
    pub value: i64,
}

#[derive(Debug, Serialize)]
pub struct ReleaseFile {
    pub key: String,
    pub total: i64,
    #[serde(serialize_with = "text::day")]
    pub day: Date,
}

#[derive(Debug, Serialize)]
pub struct Country {
    pub country: String,
    pub requests: i64,
}

#[derive(Debug, Serialize)]
pub struct RetentionWeek {
    /// Its Monday.
    #[serde(serialize_with = "text::day")]
    pub week: Date,
    pub accounts: i64,
    pub d1: Option<f64>,
    pub d7: Option<f64>,
    pub d30: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct StarsDay {
    #[serde(serialize_with = "text::day")]
    pub day: Date,
    pub total: i64,
}

#[derive(Debug, Serialize)]
pub struct DiscordDay {
    #[serde(serialize_with = "text::day")]
    pub day: Date,
    pub members: Option<i64>,
    pub online: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct Invite {
    pub code: String,
    pub uses: i64,
    #[serde(serialize_with = "text::day")]
    pub day: Date,
}

#[derive(Debug, Serialize)]
pub struct Details {
    pub days: i64,
    #[serde(serialize_with = "text::day_opt")]
    pub traffic_day: Option<Date>,
    pub referrers: Vec<Visited>,
    pub paths: Vec<Visited>,
    pub countries: Vec<Country>,
    pub downloads_by: DownloadsBy,
    pub github_releases: Vec<ReleaseFile>,
    pub launches: Vec<Launch>,
    pub protocols: Vec<deployments::GameCount>,
    pub retention: Vec<RetentionWeek>,
    pub stars: Vec<StarsDay>,
    pub discord: Vec<DiscordDay>,
    pub discord_invites: Vec<Invite>,
    pub sources: Vec<SourceView>,
}

/// `GET /v1/admin/reach/details?days=30|90`.
async fn details(
    State(state): State<AppState>,
    _admin: AdminSession,
    ApiQuery(query): ApiQuery<DaysQuery>,
) -> Result<Json<Details>, AppError> {
    let days = days(query)?;
    Ok(Json(
        build_details(&state.db, OffsetDateTime::now_utc().date(), days).await?,
    ))
}

/// The rows of the last day `metric` has of `source`, by key: that day and its rows.
async fn last_day(
    db: &PgPool,
    source: &str,
    metrics: &[&str],
) -> Result<Option<(Date, HashMap<(String, String), i64>)>, sqlx::Error> {
    let metrics: Vec<String> = metrics.iter().map(|m| (*m).to_owned()).collect();
    let day: Option<Date> = sqlx::query_scalar(
        "SELECT max(day) FROM reach_daily WHERE source = $1 AND metric = ANY($2)",
    )
    .bind(source)
    .bind(&metrics)
    .fetch_one(db)
    .await?;
    let Some(day) = day else {
        return Ok(None);
    };
    let rows: Vec<(String, String, i64)> = sqlx::query_as(
        "SELECT metric, key, value FROM reach_daily \
         WHERE source = $1 AND metric = ANY($2) AND day = $3",
    )
    .bind(source)
    .bind(&metrics)
    .bind(day)
    .fetch_all(db)
    .await?;
    Ok(Some((
        day,
        rows.into_iter()
            .map(|(metric, key, value)| ((metric, key), value))
            .collect(),
    )))
}

/// The items of `prefix` (`referrer` or `path`) of a day's traffic, the most viewed first.
fn visited(rows: &HashMap<(String, String), i64>, prefix: &str) -> Vec<Visited> {
    let views = format!("{prefix}_views");
    let uniques = format!("{prefix}_uniques");
    let mut items: Vec<Visited> = rows
        .iter()
        .filter(|((metric, _), _)| *metric == views)
        .map(|((_, key), value)| Visited {
            referrer: (prefix == "referrer").then(|| key.clone()),
            path: (prefix == "path").then(|| key.clone()),
            views: *value,
            uniques: rows
                .get(&(uniques.clone(), key.clone()))
                .copied()
                .unwrap_or(0),
        })
        .collect();
    items.sort_by(|a, b| {
        b.views
            .cmp(&a.views)
            .then_with(|| a.referrer.cmp(&b.referrer))
            .then_with(|| a.path.cmp(&b.path))
    });
    items.truncate(MAX_ITEMS);
    items
}

/// The downloads of `/get/` (keys `<channel>/<platform>/<version>`) summed by each part.
pub fn downloads_by(keys: &[(String, i64)]) -> DownloadsBy {
    let mut parts: [BTreeMap<String, i64>; 3] = Default::default();
    for (key, value) in keys {
        let mut split = key.splitn(3, '/');
        let (Some(channel), Some(platform), Some(version)) =
            (split.next(), split.next(), split.next())
        else {
            continue;
        };
        for (part, name) in parts.iter_mut().zip([channel, platform, version]) {
            *part.entry(name.to_owned()).or_default() += value;
        }
    }
    let sorted = |part: BTreeMap<String, i64>| {
        let mut items: Vec<Keyed> = part
            .into_iter()
            .map(|(key, value)| Keyed { key, value })
            .collect();
        items.sort_by(|a, b| b.value.cmp(&a.value).then_with(|| a.key.cmp(&b.key)));
        items
    };
    let [channel, platform, version] = parts;
    DownloadsBy {
        platform: sorted(platform),
        version: sorted(version),
        channel: sorted(channel),
    }
}

/// The Monday of the week of `day`.
pub fn monday(day: Date) -> Date {
    day - Duration::days(i64::from(day.weekday().number_days_from_monday()))
}

/// The details, on `today`, over `days`.
pub async fn build_details(db: &PgPool, today: Date, days: i64) -> Result<Details, sqlx::Error> {
    let from = today - Duration::days(days - 1);
    let traffic = last_day(
        db,
        GITHUB_TRAFFIC,
        &[
            "referrer_views",
            "referrer_uniques",
            "path_views",
            "path_uniques",
        ],
    )
    .await?;
    let (traffic_day, referrers, paths) = match &traffic {
        Some((day, rows)) => (Some(*day), visited(rows, "referrer"), visited(rows, "path")),
        None => (None, Vec::new(), Vec::new()),
    };
    let countries = by_key(db, CLOUDFLARE, "country_requests", from, today)
        .await?
        .into_iter()
        .take(MAX_ITEMS)
        .map(|(country, requests)| Country { country, requests })
        .collect();
    let downloads = downloads_by(&by_key(db, FORGE, "download", from, today).await?);
    let github_releases = match last_day(db, GITHUB, &["release_downloads"]).await? {
        Some((day, rows)) => {
            let mut files: Vec<ReleaseFile> = rows
                .into_iter()
                .map(|((_, key), total)| ReleaseFile { key, total, day })
                .collect();
            files.sort_by(|a, b| b.total.cmp(&a.total).then_with(|| a.key.cmp(&b.key)));
            files
        }
        None => Vec::new(),
    };
    let launches = by_key(db, LAUNCHER, "launch", from, today)
        .await?
        .into_iter()
        .filter_map(|(key, value)| {
            let mut split = key.splitn(3, '/');
            Some(Launch {
                kind: split.next()?.to_owned(),
                platform: split.next()?.to_owned(),
                version: split.next()?.to_owned(),
                value,
            })
        })
        .collect();
    let protocols = deployments::games(db).await?;

    let signins_since = hub::signins_since(db).await?;
    let this_week = monday(today);
    let first_week = this_week - Duration::days(7 * (RETENTION_WEEKS - 1));
    let accounts = hub::cohort(db, first_week, today).await?;
    let retention = (0..RETENTION_WEEKS)
        .map(|back| {
            let week = this_week - Duration::days(7 * back);
            let cohort: Vec<(Date, Option<Date>)> = accounts
                .iter()
                .copied()
                .filter(|(made, _)| monday(*made) == week)
                .collect();
            let share = |after| returned(&cohort, after, today, signins_since).map(|(_, s)| s);
            RetentionWeek {
                week,
                accounts: cohort.len() as i64,
                d1: share(1),
                d7: share(7),
                d30: share(30),
            }
        })
        .collect();

    let mut total = 0;
    let stars = by_day(db, GITHUB, "stars", beginning(), today)
        .await?
        .into_iter()
        .map(|(day, new)| {
            total += new;
            StarsDay { day, total }
        })
        .collect();
    let members = by_day(db, DISCORD, "members", from, today).await?;
    let online = by_day(db, DISCORD, "online", from, today).await?;
    let mut discord_days: Vec<Date> = members.keys().chain(online.keys()).copied().collect();
    discord_days.sort();
    discord_days.dedup();
    let discord = discord_days
        .into_iter()
        .map(|day| DiscordDay {
            day,
            members: members.get(&day).copied(),
            online: online.get(&day).copied(),
        })
        .collect();
    let discord_invites = match last_day(db, DISCORD, &["invite_uses"]).await? {
        Some((day, rows)) => {
            let mut invites: Vec<Invite> = rows
                .into_iter()
                .map(|((_, code), uses)| Invite { code, uses, day })
                .collect();
            invites.sort_by(|a, b| b.uses.cmp(&a.uses).then_with(|| a.code.cmp(&b.code)));
            invites
        }
        None => Vec::new(),
    };
    Ok(Details {
        days,
        traffic_day,
        referrers,
        paths,
        countries,
        downloads_by: downloads,
        github_releases,
        launches,
        protocols,
        retention,
        stars,
        discord,
        discord_invites,
        sources: sources(db).await?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reach::parse_day;

    fn day(text: &str) -> Date {
        parse_day(text).unwrap()
    }

    #[test]
    fn the_new_downloads_of_releases_are_the_differences_of_their_totals() {
        let totals: BTreeMap<Date, i64> = [
            (day("2026-12-01"), 100),
            (day("2026-12-03"), 130),
            (day("2026-12-04"), 125),
        ]
        .into();
        let deltas = release_deltas(&totals);
        // the first day read has no "before"; a total that went down (a file removed) is no
        // negative download
        assert!(!deltas.contains_key(&day("2026-12-01")));
        assert!(deltas[&day("2026-12-03")] > 0);
        assert_eq!(deltas[&day("2026-12-04")], 0);
    }

    #[test]
    fn a_window_without_a_day_has_no_sum() {
        let days: BTreeMap<Date, i64> = [(day("2026-12-05"), 4)].into();
        assert_eq!(sum(&days, day("2026-12-01"), day("2026-12-03")), None);
        assert_eq!(sum(&days, day("2026-12-01"), day("2026-12-07")), Some(4));
    }

    #[test]
    fn the_downloads_are_summed_by_each_part_of_their_key() {
        let keys = vec![
            ("stable/linux-x86_64/0.29".to_owned(), 3),
            ("stable/windows-x86_64/0.29".to_owned(), 5),
            ("nightly/linux-x86_64/0.30-nightly.1".to_owned(), 2),
            ("broken".to_owned(), 100),
        ];
        let by = downloads_by(&keys);
        let total = |items: &[Keyed]| items.iter().map(|item| item.value).sum::<i64>();
        let counted: i64 = keys[..3].iter().map(|(_, value)| value).sum();
        for part in [&by.platform, &by.version, &by.channel] {
            assert_eq!(
                total(part),
                counted,
                "a key that does not split is left out"
            );
            assert!(part.windows(2).all(|pair| pair[0].value >= pair[1].value));
        }
    }

    #[test]
    fn a_week_of_sign_up_begins_on_its_monday() {
        let sunday = day("2026-12-20");
        let monday_of = monday(sunday);
        assert_eq!(monday_of.weekday(), time::Weekday::Monday);
        assert!(monday_of <= sunday && sunday - monday_of < Duration::days(7));
        assert_eq!(monday(monday_of), monday_of);
    }

    #[test]
    fn the_week_ends_yesterday() {
        let today = day("2026-12-18");
        let (from, to) = week_of(today);
        assert!(to < today && to - from == Duration::days(6));
    }

    #[test]
    fn a_traffic_item_keeps_its_uniques() {
        let rows: HashMap<(String, String), i64> = [
            (("referrer_views".into(), "Google".into()), 10),
            (("referrer_uniques".into(), "Google".into()), 7),
            (("referrer_views".into(), "Bing".into()), 20),
            (("path_views".into(), "/x".into()), 1),
        ]
        .into();
        let referrers = visited(&rows, "referrer");
        assert_eq!(referrers.len(), 2);
        assert!(referrers[0].views >= referrers[1].views);
        let google = referrers
            .iter()
            .find(|item| item.referrer.as_deref() == Some("Google"))
            .unwrap();
        assert_eq!((google.views, google.uniques), (10, 7));
        assert!(referrers.iter().all(|item| item.path.is_none()));
    }
}
