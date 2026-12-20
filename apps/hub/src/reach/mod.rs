//! Where the players come from, day after day, kept for good: the numbers of the web admin's
//! Reach page (`apps/hub/README.md`, "Reach"). Counters by day only, in `reach_daily`: never an
//! address, a cookie, an id of a device or a user agent.
//!
//! A background task ([`spawn`]) runs every collector at start, then every [`EVERY`]: GitHub
//! ([`github`]: stars, releases, traffic), Discord ([`discord`]), Cloudflare ([`cloudflare`]) and
//! the hub's own tables ([`hub`]). Each runs on its own: one that fails or lacks its token stops
//! none of the others, and leaves its state in `reach_sources`. The hub counts by itself the
//! downloads of the Forge and the launcher's launches ([`routes`]); the admin reads it all
//! ([`admin`]). [`import`] pours saved answers of GitHub's traffic into the same table.

pub mod admin;
pub mod cloudflare;
pub mod discord;
pub mod github;
pub mod hub;
pub mod import;
pub mod routes;

use std::{path::Path, time::Duration};

use serde::de::DeserializeOwned;
use sqlx::PgPool;
use time::{Date, OffsetDateTime};

use crate::{ratelimit::ReachLimiter, AppState};

/// How often the collectors run.
pub const EVERY: Duration = Duration::from_secs(6 * 60 * 60);
/// The Discord server of rustcraft.
pub const DEFAULT_DISCORD_GUILD: &str = "1581064187537268768";
/// The Cloudflare zone of rustcraft.dev.
pub const DEFAULT_CLOUDFLARE_ZONE: &str = "66ea58c0c15a6ef159799d578d99062e";
/// How long a request to an API may take.
const TIMEOUT: Duration = Duration::from_secs(20);
/// The largest answer read from an API.
const MAX_BODY: usize = 8 * 1024 * 1024;

/// The sources, as `reach_sources` and the admin name them.
pub const GITHUB: &str = "github";
pub const GITHUB_TRAFFIC: &str = "github_traffic";
pub const DISCORD: &str = "discord";
pub const CLOUDFLARE: &str = "cloudflare";
pub const HUB: &str = "hub";
pub const FORGE: &str = "forge";
pub const LAUNCHER: &str = "launcher";

/// The addresses of the APIs the collectors read; none and that source is never asked (tests).
#[derive(Clone, Debug, Default)]
pub struct Endpoints {
    pub github: Option<String>,
    pub discord: Option<String>,
    pub cloudflare: Option<String>,
}

impl Endpoints {
    /// The real APIs.
    pub fn online() -> Self {
        Self {
            github: Some("https://api.github.com".into()),
            discord: Some("https://discord.com/api/v10".into()),
            cloudflare: Some("https://api.cloudflare.com/client/v4".into()),
        }
    }
}

/// The tokens of the sources, when the hub was given them. Never logged.
#[derive(Clone, Default)]
pub struct Tokens {
    pub github: Option<String>,
    pub discord: Option<String>,
    pub cloudflare: Option<String>,
}

impl std::fmt::Debug for Tokens {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // whether there is one, never what it is
        f.debug_struct("Tokens")
            .field("github", &self.github.is_some())
            .field("discord", &self.discord.is_some())
            .field("cloudflare", &self.cloudflare.is_some())
            .finish()
    }
}

/// What the collectors read with, and the limits of the hub's own counters.
pub struct Reach {
    pub endpoints: Endpoints,
    tokens: Tokens,
    pub discord_guild: String,
    pub cloudflare_zone: String,
    client: reqwest::Client,
    /// The downloads and launches counted per address.
    pub limits: ReachLimiter,
}

impl Default for Reach {
    /// One that asks no API and has no token (tests).
    fn default() -> Self {
        Self::new(
            Endpoints::default(),
            Tokens::default(),
            DEFAULT_DISCORD_GUILD.into(),
            DEFAULT_CLOUDFLARE_ZONE.into(),
        )
    }
}

impl Reach {
    pub fn new(
        endpoints: Endpoints,
        tokens: Tokens,
        discord_guild: String,
        cloudflare_zone: String,
    ) -> Self {
        let client = reqwest::Client::builder()
            .user_agent(concat!("rustcraft-hub/", env!("CARGO_PKG_VERSION")))
            .timeout(TIMEOUT)
            .build()
            .expect("a client of default TLS builds");
        let keep = |token: Option<String>| token.filter(|token| !token.trim().is_empty());
        Self {
            endpoints,
            tokens: Tokens {
                github: keep(tokens.github),
                discord: keep(tokens.discord),
                cloudflare: keep(tokens.cloudflare),
            },
            discord_guild,
            cloudflare_zone,
            client,
            limits: ReachLimiter::default(),
        }
    }

    /// The token files of the command line, read as [`crate::github::read_token`] reads one: an
    /// absent, empty or unreadable file is no token.
    pub fn read_tokens(
        github: Option<&Path>,
        discord: Option<&Path>,
        cloudflare: Option<&Path>,
    ) -> Tokens {
        let read = |path: Option<&Path>| path.and_then(crate::github::read_token);
        Tokens {
            github: read(github),
            discord: read(discord),
            cloudflare: read(cloudflare),
        }
    }

    /// Sends `request` and reads its answer as JSON.
    async fn json<T: DeserializeOwned>(&self, request: reqwest::RequestBuilder) -> Fetched<T> {
        let response = match request.send().await {
            Ok(response) => response,
            Err(error) => {
                // reqwest's error names the URL, never a header: no token in it
                tracing::debug!(%error, "an API of the Reach page did not answer");
                return Err(Fetch::Silent);
            }
        };
        let status = response.status();
        if response
            .content_length()
            .is_some_and(|length| length > MAX_BODY as u64)
        {
            return Err(Fetch::Failed(format!("an answer too large ({status})")));
        }
        let Ok(bytes) = response.bytes().await else {
            return Err(Fetch::Silent);
        };
        if !status.is_success() {
            return Err(Fetch::Refused(status.as_u16(), message(&bytes)));
        }
        if bytes.len() > MAX_BODY {
            return Err(Fetch::Failed("an answer too large".into()));
        }
        serde_json::from_slice(&bytes)
            .map_err(|error| Fetch::Failed(format!("an answer that does not parse: {error}")))
    }
}

/// Why an API gave nothing.
#[derive(Debug, PartialEq, Eq)]
enum Fetch {
    /// It did not answer.
    Silent,
    /// It refused, with its status and its message.
    Refused(u16, String),
    /// It answered something unreadable.
    Failed(String),
}

type Fetched<T> = Result<T, Fetch>;

impl Fetch {
    /// The outcome of a source that got this, with its own words for a refusal.
    fn outcome(self, refused: impl FnOnce(u16, &str) -> Option<String>) -> Outcome {
        match self {
            Fetch::Silent => Outcome::Error("it did not answer".into()),
            Fetch::Refused(status, message) => match refused(status, &message) {
                Some(reason) => Outcome::Blocked(reason),
                None if message.is_empty() => Outcome::Error(format!("it refused ({status})")),
                None => Outcome::Error(format!("it refused ({status}): {message}")),
            },
            Fetch::Failed(reason) => Outcome::Error(reason),
        }
    }
}

/// The `message` of an API's error, as GitHub, Discord and Cloudflare write one, cut short.
fn message(bytes: &[u8]) -> String {
    let value: serde_json::Value = serde_json::from_slice(bytes).unwrap_or_default();
    let text = value["message"]
        .as_str()
        .or_else(|| value["errors"][0]["message"].as_str())
        .unwrap_or_default();
    text.chars().take(200).collect()
}

/// What a collector found of its source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Ok,
    /// It may not be read: no token, or a right missing.
    Blocked(String),
    /// It did not answer, or answered something wrong.
    Error(String),
}

impl Outcome {
    pub fn status(&self) -> &'static str {
        match self {
            Outcome::Ok => "ok",
            Outcome::Blocked(_) => "blocked",
            Outcome::Error(_) => "error",
        }
    }

    pub fn reason(&self) -> Option<&str> {
        match self {
            Outcome::Ok => None,
            Outcome::Blocked(reason) | Outcome::Error(reason) => Some(reason),
        }
    }
}

/// One number of a day.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub day: Date,
    pub metric: &'static str,
    pub key: String,
    pub value: i64,
}

impl Row {
    pub fn new(day: Date, metric: &'static str, key: impl Into<String>, value: i64) -> Self {
        Self {
            day,
            metric,
            key: key.into(),
            value,
        }
    }
}

/// The longest key kept: a referrer, a path or a file's name is cut there.
pub const MAX_KEY: usize = 200;

fn key(text: &str) -> String {
    text.chars().take(MAX_KEY).collect()
}

/// Writes `rows` of `source`, each replacing the number its day had: writing them twice changes
/// nothing.
pub async fn store(db: &PgPool, source: &str, rows: &[Row]) -> Result<(), sqlx::Error> {
    upsert(db, source, rows, "EXCLUDED.value").await
}

/// As [`store`], but a number never goes down: the counts of the hub's own tables, whose rows a
/// deletion or the purge of `signins_daily` takes away later.
pub async fn store_max(db: &PgPool, source: &str, rows: &[Row]) -> Result<(), sqlx::Error> {
    upsert(
        db,
        source,
        rows,
        "GREATEST(reach_daily.value, EXCLUDED.value)",
    )
    .await
}

async fn upsert(db: &PgPool, source: &str, rows: &[Row], value: &str) -> Result<(), sqlx::Error> {
    if rows.is_empty() {
        return Ok(());
    }
    let days: Vec<Date> = rows.iter().map(|row| row.day).collect();
    let metrics: Vec<&str> = rows.iter().map(|row| row.metric).collect();
    let keys: Vec<String> = rows.iter().map(|row| key(&row.key)).collect();
    let values: Vec<i64> = rows.iter().map(|row| row.value).collect();
    // the last of two rows of one day, metric and key wins, as if written one after the other
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "INSERT INTO reach_daily (day, source, metric, key, value) \
         SELECT DISTINCT ON (day, metric, key) day, $1, metric, key, value \
         FROM unnest($2::date[], $3::text[], $4::text[], $5::bigint[]) \
             WITH ORDINALITY AS r(day, metric, key, value, n) \
         ORDER BY day, metric, key, n DESC \
         ON CONFLICT (day, source, metric, key) DO UPDATE SET value = {value}"
    )))
    .bind(source)
    .bind(&days)
    .bind(&metrics)
    .bind(&keys)
    .bind(&values)
    .execute(db)
    .await?;
    Ok(())
}

/// Adds one to a counter of `day`.
pub async fn count(
    db: &PgPool,
    day: Date,
    source: &str,
    metric: &str,
    key: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO reach_daily (day, source, metric, key, value) VALUES ($1, $2, $3, $4, 1) \
         ON CONFLICT (day, source, metric, key) DO UPDATE SET value = reach_daily.value + 1",
    )
    .bind(day)
    .bind(source)
    .bind(metric)
    .bind(self::key(key))
    .execute(db)
    .await?;
    Ok(())
}

/// Keeps what a collector found of `source` at `now`.
pub async fn set_state(
    db: &PgPool,
    source: &str,
    outcome: &Outcome,
    now: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO reach_sources (source, status, reason, last_run, last_ok) \
         VALUES ($1, $2, $3, $4, CASE WHEN $2 = 'ok' THEN $4 END) \
         ON CONFLICT (source) DO UPDATE SET status = EXCLUDED.status, \
             reason = EXCLUDED.reason, last_run = EXCLUDED.last_run, \
             last_ok = COALESCE(EXCLUDED.last_ok, reach_sources.last_ok)",
    )
    .bind(source)
    .bind(outcome.status())
    .bind(outcome.reason())
    .bind(now)
    .execute(db)
    .await?;
    Ok(())
}

/// Runs every collector once, at `now`, each on its own; what each found of its source.
pub async fn run_once(
    db: &PgPool,
    reach: &Reach,
    now: OffsetDateTime,
) -> Vec<(&'static str, Outcome)> {
    let (github, traffic, discord, cloudflare, hub) = tokio::join!(
        github::collect(db, reach, now),
        github::collect_traffic(db, reach, now),
        discord::collect(db, reach, now),
        cloudflare::collect(db, reach, now),
        hub::collect(db, now),
    );
    let outcomes = vec![
        (GITHUB, github),
        (GITHUB_TRAFFIC, traffic),
        (DISCORD, discord),
        (CLOUDFLARE, cloudflare),
        (HUB, hub),
    ];
    for (source, outcome) in &outcomes {
        match outcome {
            Outcome::Ok => tracing::debug!(source, "reach: collected"),
            Outcome::Blocked(reason) => tracing::info!(source, reason, "reach: blocked"),
            Outcome::Error(reason) => tracing::warn!(source, reason, "reach: failed"),
        }
        if let Err(error) = set_state(db, source, outcome, now).await {
            tracing::warn!(%error, source, "reach: cannot keep the state of a source");
        }
    }
    outcomes
}

/// Runs the collectors at start, then every [`EVERY`], and purges `signins_daily`.
pub fn spawn(state: AppState) {
    tokio::spawn(async move {
        let mut ticks = tokio::time::interval(EVERY);
        loop {
            ticks.tick().await;
            let now = OffsetDateTime::now_utc();
            run_once(&state.db, &state.reach, now).await;
            if let Err(error) = hub::purge_signins(&state.db, now.date()).await {
                tracing::warn!(%error, "reach: the purge of signins_daily failed");
            }
        }
    });
}

/// The day of an RFC 3339 time (`2026-12-03T00:00:00Z`), or of a date (`2026-12-03`).
pub fn day_of(text: &str) -> Option<Date> {
    if let Ok(at) = OffsetDateTime::parse(text, &time::format_description::well_known::Rfc3339) {
        return Some(at.to_offset(time::UtcOffset::UTC).date());
    }
    parse_day(text)
}

/// `YYYY-MM-DD`.
pub fn parse_day(text: &str) -> Option<Date> {
    let mut parts = text.splitn(3, '-');
    let year: i32 = parts.next()?.parse().ok()?;
    let month: u8 = parts.next()?.parse().ok()?;
    let day: u8 = parts.next()?.parse().ok()?;
    if text.len() != 10 {
        return None;
    }
    Date::from_calendar_date(year, time::Month::try_from(month).ok()?, day).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_reads_from_a_time_or_a_date() {
        let day = parse_day("2026-12-03").unwrap();
        assert_eq!(day_of("2026-12-03T00:00:00Z"), Some(day));
        assert_eq!(day_of("2026-12-03T23:30:00-02:00"), day.next_day());
        assert_eq!(day_of("2026-12-03"), Some(day));
        assert_eq!(day.to_string(), "2026-12-03");
        for wrong in ["2026-13-01", "2026-12-3", "yesterday", "", "2026-12-03x"] {
            assert_eq!(day_of(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn a_refusal_is_blocked_only_when_the_source_says_why() {
        let refused = Fetch::Refused(403, "Resource not accessible".into());
        assert_eq!(
            refused.outcome(|status, _| (status == 403).then(|| "no right".into())),
            Outcome::Blocked("no right".into())
        );
        let other = Fetch::Refused(500, String::new()).outcome(|_, _| None);
        assert_eq!(other.status(), "error");
        assert_eq!(Fetch::Silent.outcome(|_, _| None).status(), "error");
    }

    #[test]
    fn the_tokens_never_show_in_a_debug_print() {
        let tokens = Tokens {
            github: Some("github_pat_secret".into()),
            discord: None,
            cloudflare: Some("cf-secret".into()),
        };
        let printed = format!("{tokens:?}");
        assert!(!printed.contains("secret"), "{printed}");
    }

    #[test]
    fn an_empty_token_is_no_token() {
        let reach = Reach::new(
            Endpoints::default(),
            Tokens {
                github: Some("  ".into()),
                ..Tokens::default()
            },
            DEFAULT_DISCORD_GUILD.into(),
            DEFAULT_CLOUDFLARE_ZONE.into(),
        );
        assert!(reach.tokens.github.is_none());
    }

    #[test]
    fn an_error_message_is_read_and_cut_short() {
        assert_eq!(
            message(br#"{"message":"Bad credentials"}"#),
            "Bad credentials"
        );
        assert_eq!(
            message(br#"{"errors":[{"message":"not authorized"}]}"#),
            "not authorized"
        );
        assert_eq!(message(b"<html>"), "");
        let long = format!(r#"{{"message":"{}"}}"#, "x".repeat(1000));
        assert!(message(long.as_bytes()).chars().count() <= 200);
    }
}
