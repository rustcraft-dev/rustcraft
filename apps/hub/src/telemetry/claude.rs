//! The Claude reports (docs/reference/architecture/telemetry.md, "Claude reports"): the story of
//! each request made to `/claude`, which a game sends once it is finished when its player agreed
//! (`POST /v1/telemetry/claude`), and the admin's reads of them under `/v1/admin/claude/`: the
//! overview, the requests, one request, the tools, the incidents of a body played by Claude, and
//! the digest for an agent. Kept [`CLAUDE_DAYS`] days.

use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fmt::Write,
};

use axum::{
    body::Body,
    extract::{Path, State},
    http::{header::CONTENT_TYPE, HeaderMap},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use rustcraft_protocol::{
    api::ErrorCode,
    telemetry::{gunzip_limited, Gunzip},
};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use sqlx::{PgConnection, PgPool};
use time::{format_description::well_known::Rfc3339, OffsetDateTime};
use uuid::Uuid;

use super::{
    admin::period,
    auth::{Installation, MaybeAccount},
    ingest::{invalid, read_body},
    tokens::Reader,
};
use crate::{admin_web::ApiQuery, audit, error::AppError, AppState};

/// The schema of a report this hub reads.
pub const CLAUDE_SCHEMA: u64 = 1;
/// How long the reports are kept, in days.
pub const CLAUDE_DAYS: i64 = 30;
/// The largest report, compressed as sent, then decompressed.
pub const CLAUDE_LIMIT: usize = 4 * 1024 * 1024;
pub const CLAUDE_JSON_LIMIT: usize = 16 * 1024 * 1024;
/// The reports an installation sends in 24 hours.
pub const CLAUDE_PER_DAY: i64 = 500;
/// The most lines of each list of a report.
pub const MAX_LINES: usize = 5000;
/// The most images of a request, and the largest one.
pub const MAX_IMAGES: usize = 2;
pub const IMAGE_LIMIT: usize = 512 * 1024;
/// The most signals of a request, and the longest name of one.
const MAX_SIGNALS: usize = 16;
const SIGNAL_CHARS: usize = 64;
/// The times of one tool a request keeps, for the medians.
const TIMES_KEPT: usize = 500;
/// The most requests a list holds.
const MAX_REQUESTS: i64 = 200;
/// The most lines of the chronology a request's page is given.
const TIMELINE_SHOWN: usize = 2000;
/// A tool that fails more than this share of its calls is marked.
pub const TOOL_FAILING: f64 = 0.08;
/// The requests a build needs, and the one before it, to be compared.
const BUILD_MIN_REQUESTS: i64 = 10;

/// What a friend's message is replaced with.
pub const FRIEND_MESSAGE: &str = "message from a friend";

/// The kinds of request, as the game decides them; anything else is `other`.
pub const KINDS: [&str; 6] = ["question", "build", "propose", "script", "routine", "play"];
pub const OUTCOMES: [&str; 5] = ["succeeded", "corrected", "failed", "abandoned", "running"];
pub const ORIGINS: [&str; 5] = ["player", "friend", "routine", "watch", "agent"];

pub fn routes() -> Router<AppState> {
    Router::new().route("/v1/telemetry/claude", post(receive))
}

pub fn admin_routes() -> Router<AppState> {
    Router::new()
        .route("/claude/overview", get(overview))
        .route("/claude/requests", get(requests))
        .route("/claude/requests/{id}", get(request))
        .route("/claude/requests/{id}/text", get(request_text))
        .route("/claude/requests/{id}/images/{kind}", get(image))
        .route("/claude/tools", get(tools))
        .route("/claude/incidents", get(incidents))
        .route("/claude/digest", get(digest))
}

fn forbidden(message: &str) -> AppError {
    AppError::new(ErrorCode::Forbidden, message)
}

fn known(value: &str, known: &[&str], other: &str) -> String {
    if known.contains(&value) {
        value.to_owned()
    } else {
        other.to_owned()
    }
}

fn text(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn number(value: &Value, key: &str) -> f64 {
    value
        .get(key)
        .and_then(Value::as_f64)
        .filter(|x| x.is_finite())
        .unwrap_or(0.)
}

fn int(value: &Value, key: &str) -> Option<i64> {
    value.get(key).and_then(Value::as_i64)
}

/// The NUL characters out (PostgreSQL keeps none), and anything that looks like a key of the
/// Anthropic API cut, should the game's filter have missed one.
pub fn scrubbed(value: &mut Value) {
    match value {
        Value::String(text) => {
            if text.contains('\0') {
                *text = text.replace('\0', "");
            }
            if text.contains("sk-ant-") {
                *text = without_keys(text);
            }
        }
        Value::Array(items) => items.iter_mut().for_each(scrubbed),
        Value::Object(fields) => fields.values_mut().for_each(scrubbed),
        _ => {}
    }
}

/// `text` with each `sk-ant-…` cut to its prefix.
fn without_keys(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("sk-ant-") {
        out.push_str(&rest[..at]);
        out.push_str("sk-ant-[removed]");
        rest = &rest[at + "sk-ant-".len()..];
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
            .unwrap_or(rest.len());
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// A list of lines of the report: objects only, [`MAX_LINES`] at most.
fn lines(report: &Value, key: &str) -> Result<Vec<Value>, AppError> {
    let Some(value) = report.get(key) else {
        return Ok(Vec::new());
    };
    let items = value
        .as_array()
        .ok_or_else(|| invalid(format!("{key} is a list.")))?;
    if items.len() > MAX_LINES {
        return Err(invalid(format!("{key} holds {MAX_LINES} lines at most.")));
    }
    if !items.iter().all(Value::is_object) {
        return Err(invalid(format!("Each line of {key} is an object.")));
    }
    Ok(items.clone())
}

/// A tool's calls, failures, times and the count of each reason of its failures.
type ToolSums<N, W> = (N, N, Vec<f64>, W);

/// Each tool's calls, failures, times and reasons, from the answers of the `claude` lines.
pub fn tool_figures(claude: &[Value]) -> Value {
    let mut tools: BTreeMap<String, ToolSums<i64, BTreeMap<String, i64>>> = BTreeMap::new();
    for line in claude {
        if line.get("ev").and_then(Value::as_str) != Some("answered") {
            continue;
        }
        let tool = text(line, "tool");
        if tool.is_empty() {
            continue;
        }
        let entry = tools.entry(tool).or_default();
        entry.0 += 1;
        if entry.2.len() < TIMES_KEPT {
            if let Some(ms) = line.get("ms").and_then(Value::as_f64) {
                entry.2.push(ms);
            }
        }
        if line.get("ok").and_then(Value::as_bool) == Some(false) {
            entry.1 += 1;
            // the game writes the answer of a tool whole in `text`; `why` when it says it apart
            let mut why = text(line, "why");
            if why.is_empty() {
                why = text(line, "text")
                    .lines()
                    .next()
                    .unwrap_or_default()
                    .to_string();
            }
            let why: String = why.chars().take(120).collect();
            *entry.3.entry(why).or_default() += 1;
        }
    }
    let map: Map<String, Value> = tools
        .into_iter()
        .map(|(tool, (calls, failed, ms, why))| {
            (
                tool,
                json!({ "calls": calls, "failed": failed, "ms": ms, "why": why }),
            )
        })
        .collect();
    Value::Object(map)
}

/// The image of a report: its kind and its bytes, a JPEG.
fn image_of(value: &Value) -> Result<(String, Vec<u8>), AppError> {
    let kind = text(value, "kind");
    if kind != "before" && kind != "after" {
        return Err(invalid("An image is `before` or `after`."));
    }
    let bytes = STANDARD
        .decode(text(value, "jpeg"))
        .map_err(|_| invalid("An image is base64."))?;
    if bytes.len() > IMAGE_LIMIT {
        return Err(AppError::too_large(format!(
            "An image is {IMAGE_LIMIT} bytes at most."
        )));
    }
    if !bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Err(invalid("An image is a JPEG."));
    }
    Ok((kind, bytes))
}

/// The instant `ms` after the epoch, `now` when it is not within the period kept or the next
/// day: from a clock far off.
fn instant(ms: Option<i64>, now: OffsetDateTime) -> OffsetDateTime {
    ms.and_then(|ms| OffsetDateTime::from_unix_timestamp_nanos(i128::from(ms) * 1_000_000).ok())
        .filter(|at| {
            *at >= now - time::Duration::days(CLAUDE_DAYS + 1) && *at <= now + time::Duration::DAY
        })
        .unwrap_or(now)
}

async fn receive(
    State(state): State<AppState>,
    installation: Installation,
    MaybeAccount(account): MaybeAccount,
    headers: HeaderMap,
    body: Body,
) -> Result<Json<Value>, AppError> {
    let Some(account) = account else {
        return Err(forbidden(
            "Claude reports are sent by a game logged in to an account.",
        ));
    };
    state
        .telemetry
        .limits
        .claude(installation.id, std::time::Instant::now())?;
    let bytes = read_body(&headers, body, CLAUDE_LIMIT).await?;
    let json = gunzip_limited(&bytes, CLAUDE_JSON_LIMIT).map_err(|error| match error {
        Gunzip::TooLarge => AppError::too_large("This report is too large once decompressed."),
        Gunzip::Invalid => invalid("A report is gzip JSON."),
    })?;
    let mut report: Value = serde_json::from_slice(&json)
        .map_err(|error| invalid(format!("The report is not JSON: {error}")))?;
    if report.get("schema").and_then(Value::as_u64) != Some(CLAUDE_SCHEMA) {
        return Err(invalid(format!(
            "This hub reads the Claude reports of schema {CLAUDE_SCHEMA}."
        )));
    }
    let consent = text(&report, "consent");
    if consent != "account" && consent != "on" {
        return Err(invalid("consent is `account` or `on`."));
    }
    let agreed: bool = sqlx::query_scalar("SELECT claude_reports FROM accounts WHERE id = $1")
        .bind(account)
        .fetch_one(&state.db)
        .await?;
    if consent == "account" && !agreed {
        return Err(forbidden(
            "This account does not send its Claude reports: turn them on on the account page.",
        ));
    }
    scrubbed(&mut report);
    store(
        &state.db,
        installation.id,
        account,
        &consent,
        report,
        json.len(),
    )
    .await?;
    Ok(Json(json!({ "stored": true })))
}

async fn store(
    db: &PgPool,
    installation: Uuid,
    account: Uuid,
    consent: &str,
    report: Value,
    bytes: usize,
) -> Result<(), AppError> {
    let now = OffsetDateTime::now_utc();
    let session = report.get("session").cloned().unwrap_or(Value::Null);
    let session_id = session
        .get("id")
        .and_then(Value::as_str)
        .and_then(|id| Uuid::parse_str(id).ok())
        .ok_or_else(|| invalid("session.id is a UUID."))?;
    let mut request = match report.get("request") {
        Some(Value::Object(fields)) => Value::Object(fields.clone()),
        _ => return Err(invalid("request is an object.")),
    };
    let n = int(&request, "n")
        .and_then(|n| i32::try_from(n).ok())
        .filter(|n| *n >= 0)
        .ok_or_else(|| invalid("request.n is a number."))?;
    let origin = known(&text(&request, "origin"), &ORIGINS, "player");
    if origin == "friend" {
        request["message"] = json!(FRIEND_MESSAGE);
    }
    let signals: Vec<String> = match request.get("signals") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(items)) if items.len() <= MAX_SIGNALS => items
            .iter()
            .filter_map(Value::as_str)
            .map(|name| name.chars().take(SIGNAL_CHARS).collect())
            .collect(),
        Some(_) => {
            return Err(invalid(format!(
                "request.signals is a list of {MAX_SIGNALS} names at most."
            )))
        }
    };
    let claude = lines(&report, "claude")?;
    let timeline = lines(&report, "timeline")?;
    let effects = lines(&report, "effects")?;
    let incidents = lines(&report, "incidents")?;
    let images = match report.get("images") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(items)) if items.len() <= MAX_IMAGES => {
            let images = items.iter().map(image_of).collect::<Result<Vec<_>, _>>()?;
            let kinds: HashSet<&String> = images.iter().map(|(kind, _)| kind).collect();
            if kinds.len() != images.len() {
                return Err(invalid("A request has one image of each kind."));
            }
            images
        }
        Some(_) => {
            return Err(invalid(format!(
                "images is a list of {MAX_IMAGES} at most."
            )))
        }
    };
    let build = session.get("build").cloned().unwrap_or(Value::Null);
    let some = |text: String| {
        if text.is_empty() {
            "unknown".to_owned()
        } else {
            text
        }
    };
    let build_commit = some(text(&build, "commit"));
    let seed = match session.get("seed") {
        Some(Value::Number(seed)) => Some(seed.to_string()),
        Some(Value::String(seed)) => Some(seed.clone()),
        _ => None,
    };
    let optional = |key: &str| Some(text(&session, key)).filter(|text| !text.is_empty());
    let tools = tool_figures(&claude);
    let kept = json!({
        "request": request,
        "claude": claude,
        "timeline": timeline,
        "effects": effects,
    });

    let mut tx = db.begin().await?;
    let sent_today: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM claude_requests r JOIN claude_sessions s ON s.id = r.session_id \
         WHERE s.installation_id = $1 AND r.received_at > now() - interval '1 day'",
    )
    .bind(installation)
    .fetch_one(&mut *tx)
    .await?;
    if sent_today >= CLAUDE_PER_DAY {
        return Err(AppError::new(
            ErrorCode::RateLimited,
            "This installation sent its share of Claude reports for the day.",
        )
        .retry_after(60 * 60));
    }
    let owner: Option<Uuid> =
        sqlx::query_scalar("SELECT installation_id FROM claude_sessions WHERE id = $1")
            .bind(session_id)
            .fetch_optional(&mut *tx)
            .await?;
    if owner.is_some_and(|owner| owner != installation) {
        // not 403, on which the game would drop all its reports
        return Err(invalid("This session belongs to another installation."));
    }
    tell_consent(&mut tx, account, consent).await?;
    sqlx::query(
        "INSERT INTO claude_sessions (id, installation_id, account_id, consent, build_version, \
             build_commit, build_dirty, build_profile, platform, seed, mode, difficulty, models, \
             started_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14) \
         ON CONFLICT (id) DO UPDATE SET account_id = EXCLUDED.account_id, \
             consent = EXCLUDED.consent, last_at = now()",
    )
    .bind(session_id)
    .bind(installation)
    .bind(account)
    .bind(consent)
    .bind(some(text(&build, "version")))
    .bind(&build_commit)
    .bind(build.get("dirty").and_then(Value::as_bool).unwrap_or(false))
    .bind(some(text(&build, "profile")))
    .bind(some(text(&session, "platform")))
    .bind(seed)
    .bind(optional("mode"))
    .bind(optional("difficulty"))
    .bind(session.get("models").cloned().unwrap_or(json!({})))
    .bind(instant(int(&session, "started_at_ms"), now))
    .execute(&mut *tx)
    .await?;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO claude_requests (session_id, account_id, n, follows, thread, origin, kind, \
             outcome, message, language, model, build_commit, signals, cost_usd, duration_ms, \
             turns, started_at, bytes, tools, incidents, report) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, \
             $18, $19, $20, $21) \
         ON CONFLICT (session_id, n) DO UPDATE SET account_id = EXCLUDED.account_id, \
             follows = EXCLUDED.follows, thread = EXCLUDED.thread, origin = EXCLUDED.origin, \
             kind = EXCLUDED.kind, outcome = EXCLUDED.outcome, message = EXCLUDED.message, \
             language = EXCLUDED.language, model = EXCLUDED.model, \
             build_commit = EXCLUDED.build_commit, signals = EXCLUDED.signals, \
             cost_usd = EXCLUDED.cost_usd, duration_ms = EXCLUDED.duration_ms, \
             turns = EXCLUDED.turns, started_at = EXCLUDED.started_at, bytes = EXCLUDED.bytes, \
             tools = EXCLUDED.tools, incidents = EXCLUDED.incidents, report = EXCLUDED.report, \
             received_at = now() \
         RETURNING id",
    )
    .bind(session_id)
    .bind(account)
    .bind(n)
    .bind(int(&request, "follows").and_then(|n| i32::try_from(n).ok()))
    .bind(
        int(&request, "thread")
            .and_then(|n| i32::try_from(n).ok())
            .unwrap_or(0),
    )
    .bind(&origin)
    .bind(known(&text(&request, "kind"), &KINDS, "other"))
    .bind(known(&text(&request, "outcome"), &OUTCOMES, "running"))
    .bind(text(&request, "message"))
    .bind(text(&request, "language"))
    .bind(text(&request, "model"))
    .bind(&build_commit)
    .bind(&signals)
    .bind(number(&request, "cost_usd").max(0.))
    .bind(int(&request, "duration_ms").unwrap_or(0).max(0))
    .bind(
        int(&request, "turns")
            .and_then(|n| i32::try_from(n).ok())
            .unwrap_or(0)
            .max(0),
    )
    .bind(instant(int(&request, "started_at_ms"), now))
    .bind(i32::try_from(bytes).unwrap_or(i32::MAX))
    .bind(tools)
    .bind(Value::Array(incidents))
    .bind(kept)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM claude_images WHERE request_id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    for (kind, jpeg) in images {
        sqlx::query("INSERT INTO claude_images (request_id, kind, jpeg) VALUES ($1, $2, $3)")
            .bind(id)
            .bind(kind)
            .bind(jpeg)
            .execute(&mut *tx)
            .await?;
    }
    sqlx::query("UPDATE telemetry_installations SET account_id = $2 WHERE id = $1")
        .bind(installation)
        .bind(account)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

/// Writes to the audit log that the account's games send their reports by `consent`, when its
/// last report of the period kept said otherwise or there was none.
async fn tell_consent(
    conn: &mut PgConnection,
    account: Uuid,
    consent: &str,
) -> Result<(), sqlx::Error> {
    let last: Option<String> = sqlx::query_scalar(
        "SELECT consent FROM claude_sessions WHERE account_id = $1 ORDER BY last_at DESC LIMIT 1",
    )
    .bind(account)
    .fetch_optional(&mut *conn)
    .await?;
    if last.as_deref() != Some(consent) {
        audit::record(
            conn,
            audit::SELF,
            "claude_reports_sent",
            Some(account),
            json!({ "from": "game", "consent": consent }),
        )
        .await?;
    }
    Ok(())
}

// ---------------------------------------------------------------- the admin's reads

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DaysQuery {
    days: Option<i64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RequestsQuery {
    days: Option<i64>,
    kind: Option<String>,
    /// `true`: only the requests with a signal.
    signals: Option<bool>,
}

#[derive(sqlx::FromRow, Clone)]
struct Row {
    id: i64,
    session_id: Uuid,
    player: Option<String>,
    n: i32,
    follows: Option<i32>,
    origin: String,
    kind: String,
    outcome: String,
    message: String,
    model: String,
    build_commit: String,
    signals: Vec<String>,
    cost_usd: f64,
    duration_ms: i64,
    turns: i32,
    started_at: OffsetDateTime,
}

const ROW: &str = "SELECT r.id, r.session_id, a.username::text AS player, r.n, r.follows, \
     r.origin, r.kind, r.outcome, r.message, r.model, r.build_commit, r.signals, r.cost_usd, \
     r.duration_ms, r.turns, r.started_at \
     FROM claude_requests r LEFT JOIN accounts a ON a.id = r.account_id";

impl Row {
    /// No signal, and it ended as asked.
    fn went_well(&self) -> bool {
        self.signals.is_empty() && self.outcome == "succeeded"
    }

    fn to_json(&self) -> Value {
        json!({
            "id": self.id,
            "session": self.session_id,
            "player": self.player,
            "n": self.n,
            "follows": self.follows,
            "origin": self.origin,
            "kind": self.kind,
            "outcome": self.outcome,
            "message": self.message,
            "model": self.model,
            "build_commit": self.build_commit,
            "signals": self.signals,
            "cost_usd": self.cost_usd,
            "duration_ms": self.duration_ms,
            "turns": self.turns,
            "started_at": self.started_at.unix_timestamp(),
        })
    }
}

async fn rows_since(db: &PgPool, from: OffsetDateTime) -> Result<Vec<Row>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{ROW} WHERE r.started_at >= $1 ORDER BY r.started_at DESC, r.id DESC"
    )))
    .bind(from)
    .fetch_all(db)
    .await
}

fn share(part: usize, all: usize) -> f64 {
    if all == 0 {
        0.
    } else {
        part as f64 / all as f64
    }
}

/// What a build is said to be against the one before it: `worse`, `not_worse`, or `few` when
/// either has too few requests to tell.
fn verdict(this: (i64, f64, f64), before: Option<(i64, f64, f64)>) -> &'static str {
    let Some(before) = before else { return "few" };
    if this.0 < BUILD_MIN_REQUESTS || before.0 < BUILD_MIN_REQUESTS {
        return "few";
    }
    // a tenth fewer requests that went well, or half again the cost of one
    let (well, cost) = (this.1, this.2);
    if well < before.1 - 0.10 || (before.2 > 0. && cost > before.2 * 1.5) {
        "worse"
    } else {
        "not_worse"
    }
}

/// Each build of the period, the first seen first: its requests, the share that went well, the
/// cost of one.
fn builds(rows: &[Row]) -> Vec<Value> {
    let mut seen: Vec<(String, OffsetDateTime, Vec<&Row>)> = Vec::new();
    for row in rows.iter().rev() {
        match seen
            .iter_mut()
            .find(|(commit, ..)| *commit == row.build_commit)
        {
            Some((.., all)) => all.push(row),
            None => seen.push((row.build_commit.clone(), row.started_at, vec![row])),
        }
    }
    let mut before = None;
    let mut out = Vec::new();
    for (commit, first, all) in seen {
        let well = share(all.iter().filter(|r| r.went_well()).count(), all.len());
        let cost = all.iter().map(|r| r.cost_usd).sum::<f64>() / all.len() as f64;
        let figures = (all.len() as i64, well, cost);
        out.push(json!({
            "commit": commit,
            "first_at": first.unix_timestamp(),
            "requests": all.len(),
            "went_well": well,
            "cost_usd": cost,
            "verdict": verdict(figures, before),
        }));
        before = Some(figures);
    }
    out.reverse();
    out
}

fn ranked(counts: HashMap<String, i64>) -> Vec<(String, i64)> {
    let mut list: Vec<(String, i64)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    list
}

/// `GET /v1/admin/claude/overview?days=`.
async fn overview(
    State(state): State<AppState>,
    _reader: Reader,
    ApiQuery(query): ApiQuery<DaysQuery>,
) -> Result<Json<Value>, AppError> {
    let (days, from) = period(query.days.or(Some(14)), OffsetDateTime::now_utc())?;
    let rows = rows_since(&state.db, from).await?;
    let players: HashSet<&Option<String>> = rows.iter().map(|r| &r.player).collect();
    let sessions: HashSet<Uuid> = rows.iter().map(|r| r.session_id).collect();
    let mut kinds: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    let mut signals = HashMap::new();
    for row in &rows {
        let entry = kinds.entry(row.kind.as_str()).or_default();
        entry.0 += 1;
        entry.1 += usize::from(row.went_well());
        for signal in &row.signals {
            *signals.entry(signal.clone()).or_default() += 1;
        }
    }
    let cost: f64 = rows.iter().map(|r| r.cost_usd).sum();
    let latest: Vec<Value> = (rows.iter().filter(|r| !r.signals.is_empty()))
        .take(5)
        .map(Row::to_json)
        .collect();
    Ok(Json(json!({
        "days": days,
        "requests": rows.len(),
        "players": players.len(),
        "sessions": sessions.len(),
        "went_well": share(rows.iter().filter(|r| r.went_well()).count(), rows.len()),
        "with_signals": rows.iter().filter(|r| !r.signals.is_empty()).count(),
        "cost_usd": cost,
        "kinds": kinds.into_iter().map(|(kind, (all, well))| json!({
            "kind": kind, "requests": all, "went_well": share(well, all),
        })).collect::<Vec<_>>(),
        "signals": ranked(signals).into_iter().map(|(signal, count)| json!({
            "signal": signal, "count": count,
        })).collect::<Vec<_>>(),
        "builds": builds(&rows),
        "latest": latest,
    })))
}

/// `GET /v1/admin/claude/requests?days=&kind=&signals=true`: the last first.
async fn requests(
    State(state): State<AppState>,
    _reader: Reader,
    ApiQuery(query): ApiQuery<RequestsQuery>,
) -> Result<Json<Value>, AppError> {
    let (days, from) = period(query.days.or(Some(14)), OffsetDateTime::now_utc())?;
    let kind = query.kind.filter(|kind| !kind.is_empty() && kind != "all");
    let rows: Vec<Row> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{ROW} WHERE r.started_at >= $1 AND ($2::text IS NULL OR r.kind = $2) \
         AND (NOT $3 OR cardinality(r.signals) > 0) \
         ORDER BY r.started_at DESC, r.id DESC LIMIT $4"
    )))
    .bind(from)
    .bind(kind)
    .bind(query.signals.unwrap_or(false))
    .bind(MAX_REQUESTS)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(json!({
        "days": days,
        "requests": rows.iter().map(Row::to_json).collect::<Vec<_>>(),
        "limit": MAX_REQUESTS,
    })))
}

fn not_found() -> AppError {
    AppError::new(ErrorCode::NotFound, "No Claude report has that id.")
}

#[derive(sqlx::FromRow)]
struct Whole {
    #[sqlx(flatten)]
    row: Row,
    consent: String,
    build_version: String,
    build_profile: String,
    platform: String,
    seed: Option<String>,
    mode: Option<String>,
    difficulty: Option<String>,
    models: Value,
    tools: Value,
    incidents: Value,
    report: Value,
    images: Vec<String>,
}

async fn whole(db: &PgPool, id: i64) -> Result<Whole, AppError> {
    sqlx::query_as(
        "SELECT r.id, r.session_id, a.username::text AS player, r.n, r.follows, r.origin, \
             r.kind, r.outcome, r.message, r.model, r.build_commit, r.signals, r.cost_usd, \
             r.duration_ms, r.turns, r.started_at, s.consent, s.build_version, s.build_profile, \
             s.platform, s.seed, s.mode, s.difficulty, s.models, r.tools, r.incidents, r.report, \
             ARRAY(SELECT kind FROM claude_images i WHERE i.request_id = r.id ORDER BY kind DESC) \
                 AS images \
         FROM claude_requests r JOIN claude_sessions s ON s.id = r.session_id \
             LEFT JOIN accounts a ON a.id = r.account_id \
         WHERE r.id = $1",
    )
    .bind(id)
    .fetch_optional(db)
    .await?
    .ok_or_else(not_found)
}

/// The text of a bench case (`agent/bench/cases.ron`) to replay a request, the game's own
/// when it made one (`request.record.case`), else one proposed from what the hub knows: its
/// checks are to be written.
fn case_of(whole: &Whole) -> String {
    let record = whole.report.pointer("/request/record");
    if let Some(case) = record.and_then(|r| r.get("case")).and_then(Value::as_str) {
        return case.to_owned();
    }
    let seed = whole.seed.as_deref().unwrap_or("0");
    format!(
        "(id: \"request-{}\", request: {:?},\n world: Seed(seed: {seed}),\n checks: [], minutes: 5)",
        whole.row.id, whole.row.message
    )
}

/// The text of an arena trial (`agent/brain/arena.rs`) for the first incident of a body played
/// by Claude: the game's own when it made one (`trial`), else none.
fn trial_of(whole: &Whole) -> Option<String> {
    let incidents = whole.incidents.as_array()?;
    incidents
        .iter()
        .find_map(|incident| incident.get("trial").and_then(Value::as_str))
        .map(str::to_owned)
}

/// `GET /v1/admin/claude/requests/{id}`: the whole report, but its images (`…/images/{kind}`).
async fn request(
    State(state): State<AppState>,
    _reader: Reader,
    Path(id): Path<i64>,
) -> Result<Json<Value>, AppError> {
    let whole = whole(&state.db, id).await?;
    let mut out = whole.row.to_json();
    let report = &whole.report;
    let timeline: Vec<Value> = (report.get("timeline").and_then(Value::as_array))
        .map(|lines| lines.iter().take(TIMELINE_SHOWN).cloned().collect())
        .unwrap_or_default();
    let shown = timeline.len();
    let lines_of = |key: &str| report.get(key).cloned().unwrap_or(json!([]));
    out["session"] = json!({
        "id": whole.row.session_id,
        "consent": whole.consent,
        "build_version": whole.build_version,
        "build_profile": whole.build_profile,
        "platform": whole.platform,
        "seed": whole.seed,
        "mode": whole.mode,
        "difficulty": whole.difficulty,
        "models": whole.models,
    });
    out["record"] = report
        .pointer("/request/record")
        .cloned()
        .unwrap_or(json!({}));
    out["context"] = report
        .pointer("/request/context")
        .cloned()
        .unwrap_or(json!(""));
    out["prompt"] = report
        .pointer("/request/prompt")
        .cloned()
        .unwrap_or(json!(""));
    out["timeline"] = Value::Array(timeline);
    out["timeline_cut"] = json!(report
        .get("timeline")
        .and_then(Value::as_array)
        .is_some_and(|all| all.len() > shown));
    out["claude"] = lines_of("claude");
    out["effects"] = lines_of("effects");
    out["incidents"] = whole.incidents.clone();
    out["tools"] = whole.tools.clone();
    out["images"] = json!(whole.images);
    out["case"] = json!(case_of(&whole));
    out["trial"] = json!(trial_of(&whole));
    Ok(Json(out))
}

/// `GET /v1/admin/claude/requests/{id}/images/{kind}`: `image/jpeg`.
async fn image(
    State(state): State<AppState>,
    _reader: Reader,
    Path((id, kind)): Path<(i64, String)>,
) -> Result<Response, AppError> {
    let jpeg: Vec<u8> =
        sqlx::query_scalar("SELECT jpeg FROM claude_images WHERE request_id = $1 AND kind = $2")
            .bind(id)
            .bind(kind)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(not_found)?;
    Ok(([(CONTENT_TYPE, "image/jpeg")], jpeg).into_response())
}

/// `GET /v1/admin/claude/requests/{id}/text`: the request as plain text, for an agent.
async fn request_text(
    State(state): State<AppState>,
    _reader: Reader,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    let whole = whole(&state.db, id).await?;
    Ok((
        [(CONTENT_TYPE, "text/plain; charset=utf-8")],
        in_words(&whole),
    )
        .into_response())
}

fn time_of(at: OffsetDateTime) -> String {
    at.format(&Rfc3339).unwrap_or_default()
}

fn seconds(ms: i64) -> String {
    format!("{:.1} s", ms as f64 / 1000.)
}

/// A line of the black box in a few words: `t src ev {the rest}`, cut to `chars`.
pub fn line_in_words(line: &Value, chars: usize) -> String {
    let t = line.get("t_ms").and_then(Value::as_i64).unwrap_or(0);
    let src = text(line, "src");
    let ev = text(line, "ev");
    let rest: Map<String, Value> = (line.as_object().into_iter().flatten())
        .filter(|(key, _)| {
            !matches!(
                key.as_str(),
                "t_ms" | "tick" | "day" | "req" | "thread" | "src" | "ev"
            )
        })
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    let rest = Value::Object(rest).to_string();
    let mut out = format!("{:>7} {src}/{ev} {rest}", seconds(t));
    if out.chars().count() > chars {
        out = out.chars().take(chars).collect::<String>() + "…";
    }
    out
}

fn in_words(whole: &Whole) -> String {
    let row = &whole.row;
    let mut out = String::new();
    let _ = writeln!(
        out,
        "Claude request #{} ({}, from the {}): {}",
        row.id, row.kind, row.origin, row.outcome
    );
    let _ = writeln!(out, "Message: {}", row.message);
    let _ = writeln!(
        out,
        "Signals: {}",
        if row.signals.is_empty() {
            "none".to_owned()
        } else {
            row.signals.join(", ")
        }
    );
    let _ = writeln!(
        out,
        "{} on {}, {} turns, {:.3} $, model {}",
        seconds(row.duration_ms),
        time_of(row.started_at),
        row.turns,
        row.cost_usd,
        row.model
    );
    let _ = writeln!(
        out,
        "Of {}; build {} {} ({}), {}; world seed {}, {} {}; request {} of session {}{}",
        row.player.as_deref().unwrap_or("an account deleted"),
        whole.build_version,
        row.build_commit,
        whole.build_profile,
        whole.platform,
        whole.seed.as_deref().unwrap_or("unknown"),
        whole.mode.as_deref().unwrap_or(""),
        whole.difficulty.as_deref().unwrap_or(""),
        row.n,
        row.session_id,
        row.follows
            .map(|n| format!(", follows request {n}"))
            .unwrap_or_default(),
    );
    if let Some(incidents) = whole.incidents.as_array().filter(|list| !list.is_empty()) {
        let _ = writeln!(out, "\n## Incidents\n");
        for incident in incidents {
            let _ = writeln!(
                out,
                "- {}: {} ({}){}",
                text(incident, "type"),
                text(incident, "goal"),
                text(incident, "reason"),
                Some(text(incident, "summary"))
                    .filter(|s| !s.is_empty())
                    .map(|s| format!(". {s}"))
                    .unwrap_or_default()
            );
            let _ = writeln!(out, "  {incident}");
        }
    }
    if let Some(tools) = whole.tools.as_object().filter(|tools| !tools.is_empty()) {
        let _ = writeln!(out, "\n## Tools\n");
        for (tool, figures) in tools {
            let _ = writeln!(
                out,
                "- {tool}: {} calls, {} failed {}",
                number(figures, "calls"),
                number(figures, "failed"),
                figures.get("why").map(Value::to_string).unwrap_or_default()
            );
        }
    }
    let context = whole
        .report
        .pointer("/request/context")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !context.is_empty() {
        let _ = writeln!(out, "\n## Context Claude was given\n\n{context}");
    }
    let _ = writeln!(out, "\n## What happened\n");
    for line in (whole.report.get("timeline").and_then(Value::as_array))
        .into_iter()
        .flatten()
    {
        let _ = writeln!(out, "{}", line_in_words(line, 400));
    }
    let _ = writeln!(out, "\n## Claude, whole\n");
    for line in (whole.report.get("claude").and_then(Value::as_array))
        .into_iter()
        .flatten()
    {
        let _ = writeln!(out, "{line}");
    }
    let _ = writeln!(out, "\n## Bench case\n\n{}", case_of(whole));
    if let Some(trial) = trial_of(whole) {
        let _ = writeln!(out, "\n## Arena trial\n\n{trial}");
    }
    out
}

/// Each tool of the requests since `from`: calls, the share that failed, the median time and
/// the most frequent failure, the tools that fail most first.
async fn tool_rows(db: &PgPool, from: OffsetDateTime) -> Result<Vec<Value>, sqlx::Error> {
    let all: Vec<Value> =
        sqlx::query_scalar("SELECT tools FROM claude_requests WHERE started_at >= $1")
            .bind(from)
            .fetch_all(db)
            .await?;
    let mut tools: BTreeMap<String, ToolSums<f64, HashMap<String, i64>>> = BTreeMap::new();
    for request in &all {
        for (tool, figures) in request.as_object().into_iter().flatten() {
            let entry = tools.entry(tool.clone()).or_default();
            entry.0 += number(figures, "calls");
            entry.1 += number(figures, "failed");
            if let Some(ms) = figures.get("ms").and_then(Value::as_array) {
                entry.2.extend(ms.iter().filter_map(Value::as_f64));
            }
            for (why, count) in figures
                .get("why")
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
            {
                *entry.3.entry(why.clone()).or_default() += count.as_i64().unwrap_or(0);
            }
        }
    }
    let mut rows: Vec<(f64, Value)> = tools
        .into_iter()
        .map(|(tool, (calls, failed, mut ms, why))| {
            ms.sort_by(f64::total_cmp);
            let median = ms.get(ms.len() / 2).copied();
            let failing = if calls > 0. { failed / calls } else { 0. };
            let top = ranked(why).into_iter().next().map(|(why, _)| why);
            (
                failing,
                json!({
                    "tool": tool,
                    "calls": calls,
                    "failed": failed,
                    "failure_rate": failing,
                    "failing": failing > TOOL_FAILING,
                    "median_ms": median,
                    "top_failure": top,
                }),
            )
        })
        .collect();
    rows.sort_by(|a, b| b.0.total_cmp(&a.0));
    Ok(rows.into_iter().map(|(_, row)| row).collect())
}

/// `GET /v1/admin/claude/tools?days=`.
async fn tools(
    State(state): State<AppState>,
    _reader: Reader,
    ApiQuery(query): ApiQuery<DaysQuery>,
) -> Result<Json<Value>, AppError> {
    let (days, from) = period(query.days.or(Some(14)), OffsetDateTime::now_utc())?;
    Ok(Json(json!({
        "days": days,
        "failing_above": TOOL_FAILING,
        "tools": tool_rows(&state.db, from).await?,
    })))
}

/// The incidents since `from`, grouped by what the body was after and why it stopped, the most
/// frequent first.
async fn incident_rows(db: &PgPool, from: OffsetDateTime) -> Result<Vec<Value>, sqlx::Error> {
    let all: Vec<(i64, Uuid, Value)> = sqlx::query_as(
        "SELECT id, account_id, incidents FROM claude_requests \
         WHERE started_at >= $1 AND jsonb_array_length(incidents) > 0 ORDER BY started_at DESC",
    )
    .bind(from)
    .fetch_all(db)
    .await?;
    type Group = (String, i64, HashSet<Uuid>, i64, String);
    let mut groups: Vec<((String, String), Group)> = Vec::new();
    for (id, account, incidents) in &all {
        for incident in incidents.as_array().into_iter().flatten() {
            let key = (text(incident, "goal"), text(incident, "reason"));
            let index = match groups.iter().position(|(k, _)| *k == key) {
                Some(index) => index,
                None => {
                    let group = (
                        text(incident, "type"),
                        0,
                        HashSet::new(),
                        *id,
                        text(incident, "summary"),
                    );
                    groups.push((key, group));
                    groups.len() - 1
                }
            };
            let group = &mut groups[index].1;
            group.1 += 1;
            group.2.insert(*account);
        }
    }
    groups.sort_by_key(|(_, group)| std::cmp::Reverse(group.1));
    Ok(groups
        .into_iter()
        .map(
            |((goal, reason), (kind, times, players, example, summary))| {
                json!({
                    "type": kind,
                    "goal": goal,
                    "reason": reason,
                    "times": times,
                    "players": players.len(),
                    "example": example,
                    "summary": summary,
                })
            },
        )
        .collect())
}

/// `GET /v1/admin/claude/incidents?days=`.
async fn incidents(
    State(state): State<AppState>,
    _reader: Reader,
    ApiQuery(query): ApiQuery<DaysQuery>,
) -> Result<Json<Value>, AppError> {
    let (days, from) = period(query.days.or(Some(14)), OffsetDateTime::now_utc())?;
    Ok(Json(json!({
        "days": days,
        "incidents": incident_rows(&state.db, from).await?,
    })))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DigestQuery {
    since: Option<String>,
}

/// `GET /v1/admin/claude/digest?since=<RFC 3339>` (the last 24 hours by default): `text/plain`.
async fn digest(
    State(state): State<AppState>,
    _reader: Reader,
    ApiQuery(query): ApiQuery<DigestQuery>,
) -> Result<Response, AppError> {
    let now = OffsetDateTime::now_utc();
    let from = match query.since.as_deref() {
        None | Some("") => now - time::Duration::days(1),
        Some(text) => OffsetDateTime::parse(text, &Rfc3339).map_err(|_| {
            AppError::new(
                ErrorCode::InvalidRequest,
                "since is a time in RFC 3339: 2026-12-03T00:00:00Z.",
            )
        })?,
    };
    if from >= now {
        return Err(AppError::new(
            ErrorCode::InvalidRequest,
            "since is a time in the past.",
        ));
    }
    let text = write_digest(&state.db, from, now).await?;
    Ok(([(CONTENT_TYPE, "text/plain; charset=utf-8")], text).into_response())
}

/// The digest of the Claude reports since `from`, for an agent: the requests that went wrong
/// first, then the tools that fail, the incidents, the signals and the builds.
pub async fn write_digest(
    db: &PgPool,
    from: OffsetDateTime,
    now: OffsetDateTime,
) -> Result<String, sqlx::Error> {
    let rows = rows_since(db, from).await?;
    let mut out = String::new();
    let _ = writeln!(
        out,
        "# Claude reports from {} to {}\n",
        time_of(from),
        time_of(now)
    );
    let players: HashSet<&Option<String>> = rows.iter().map(|r| &r.player).collect();
    let well = rows.iter().filter(|r| r.went_well()).count();
    let _ = writeln!(
        out,
        "{} request(s) of {} player(s); {} went well ({:.0} %); {:.2} $ in all.",
        rows.len(),
        players.len(),
        well,
        share(well, rows.len()) * 100.,
        rows.iter().map(|r| r.cost_usd).sum::<f64>(),
    );
    let _ = writeln!(
        out,
        "Read one whole (its context, its chronology, Claude's lines, a bench case) with \
         `just claude-digest <id>`, or at /v1/admin/claude/requests/<id>/text.\n"
    );
    let _ = writeln!(out, "## Requests that went wrong\n");
    let mut wrong: Vec<&Row> = rows.iter().filter(|r| !r.went_well()).collect();
    // the failed and abandoned first, then by their signals
    wrong.sort_by_key(|r| {
        (
            !matches!(r.outcome.as_str(), "failed" | "abandoned"),
            std::cmp::Reverse(r.signals.len()),
        )
    });
    if wrong.is_empty() {
        let _ = writeln!(out, "None.");
    }
    for row in &wrong {
        let message: String = row.message.chars().take(200).collect();
        let _ = writeln!(
            out,
            "- #{} {} ({}), {}: \"{message}\"",
            row.id, row.kind, row.origin, row.outcome
        );
        let _ = writeln!(
            out,
            "  signals: {}; {}, {:.3} $, {} turns; of {}; build {}",
            if row.signals.is_empty() {
                "none".to_owned()
            } else {
                row.signals.join(", ")
            },
            seconds(row.duration_ms),
            row.cost_usd,
            row.turns,
            row.player.as_deref().unwrap_or("an account deleted"),
            row.build_commit,
        );
    }
    let _ = writeln!(out, "\n## Tools that fail\n");
    let tools = tool_rows(db, from).await?;
    let failing: Vec<&Value> = tools
        .iter()
        .filter(|t| number(t, "failed") > 0.)
        .take(10)
        .collect();
    if failing.is_empty() {
        let _ = writeln!(out, "None.");
    }
    for tool in failing {
        let _ = writeln!(
            out,
            "- {}: {} of {} calls failed ({:.1} %){}; most often: {}",
            text(tool, "tool"),
            number(tool, "failed"),
            number(tool, "calls"),
            number(tool, "failure_rate") * 100.,
            if tool["failing"] == true {
                ", above the mark"
            } else {
                ""
            },
            tool.get("top_failure")
                .and_then(Value::as_str)
                .unwrap_or("unknown"),
        );
    }
    let _ = writeln!(out, "\n## Incidents of bodies played by Claude\n");
    let incidents = incident_rows(db, from).await?;
    if incidents.is_empty() {
        let _ = writeln!(out, "None.");
    }
    for incident in &incidents {
        let _ = writeln!(
            out,
            "- {} after {}: {} ({} time(s), {} player(s); example #{}){}",
            text(incident, "type"),
            text(incident, "goal"),
            text(incident, "reason"),
            number(incident, "times"),
            number(incident, "players"),
            number(incident, "example"),
            Some(text(incident, "summary"))
                .filter(|s| !s.is_empty())
                .map(|s| format!(". {s}"))
                .unwrap_or_default(),
        );
    }
    let mut signals = HashMap::new();
    for row in &rows {
        for signal in &row.signals {
            *signals.entry(signal.clone()).or_default() += 1;
        }
    }
    let _ = writeln!(out, "\n## Signals\n");
    let signals = ranked(signals);
    if signals.is_empty() {
        let _ = writeln!(out, "None.");
    }
    for (signal, count) in signals {
        let _ = writeln!(out, "- {signal}: {count}");
    }
    let _ = writeln!(out, "\n## Each build, the last first\n");
    for build in builds(&rows) {
        let _ = writeln!(
            out,
            "- {}: {} request(s), {:.0} % went well, {:.3} $ a request; against the one before: {}",
            text(&build, "commit"),
            number(&build, "requests"),
            number(&build, "went_well") * 100.,
            number(&build, "cost_usd"),
            text(&build, "verdict"),
        );
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_left_in_a_report_is_cut_wherever_it_is() {
        let mut report = json!({
            "request": {"message": "my key is sk-ant-api03-AbC_d-9 ok", "n": 1},
            "claude": [{"text": "sk-ant-x\u{0}y"}],
        });
        scrubbed(&mut report);
        let all = report.to_string();
        assert!(!all.contains("AbC_d"), "{all}");
        assert!(!all.contains("\\u0000"), "{all}");
        assert!(all.contains(" ok"), "the text around a key stays: {all}");
    }

    #[test]
    fn the_tools_are_counted_from_their_answers_only() {
        let lines = vec![
            json!({"ev": "called", "tool": "body_break"}),
            json!({"ev": "answered", "tool": "body_break", "ok": true, "ms": 40}),
            json!({"ev": "answered", "tool": "body_break", "ok": false, "ms": 50, "why": "far"}),
            json!({"ev": "answered", "tool": "body_break", "ok": false, "ms": 60, "why": "far"}),
            json!({"ev": "text", "text": "done"}),
            json!({"ev": "answered", "tool": "build", "ok": false, "text": "not free\nat 1 2 3"}),
        ];
        let figures = tool_figures(&lines);
        assert_eq!(
            figures["build"]["why"]["not free"], 1,
            "the first line of the answer"
        );
        let tool = &figures["body_break"];
        assert_eq!(tool["calls"], 3);
        assert_eq!(tool["failed"], 2);
        assert_eq!(tool["why"]["far"], 2);
        assert_eq!(figures.as_object().unwrap().len(), 2);
    }

    #[test]
    fn a_build_is_worse_only_against_one_with_enough_requests() {
        let enough = BUILD_MIN_REQUESTS;
        assert_eq!(verdict((enough, 0.5, 0.1), None), "few");
        assert_eq!(verdict((enough, 0.5, 0.1), Some((1, 0.9, 0.1))), "few");
        assert_eq!(
            verdict((enough, 0.5, 0.1), Some((enough, 0.9, 0.1))),
            "worse"
        );
        assert_eq!(
            verdict((enough, 0.9, 0.5), Some((enough, 0.9, 0.1))),
            "worse"
        );
        assert_eq!(
            verdict((enough, 0.9, 0.1), Some((enough, 0.85, 0.1))),
            "not_worse"
        );
    }

    #[test]
    fn an_image_that_is_no_jpeg_is_refused() {
        let jpeg = STANDARD.encode([0xFF, 0xD8, 0xFF, 0xE0, 1, 2]);
        assert!(image_of(&json!({"kind": "before", "jpeg": jpeg})).is_ok());
        assert!(image_of(&json!({"kind": "during", "jpeg": jpeg})).is_err());
        let png = STANDARD.encode(b"\x89PNG\r\n");
        assert!(image_of(&json!({"kind": "after", "jpeg": png})).is_err());
    }
}
