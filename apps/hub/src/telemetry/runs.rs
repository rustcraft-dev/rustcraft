//! The reports of the runs: how each run of a game, or of a server of the hub, ended, and what
//! tells why when it crashed (its panics with their stacks, the signal, the log, the report of the
//! system). A report replaces the last one of its run; the crashes of the same cause share a
//! signature.

use std::fmt::Write;

use axum::{
    body::Body,
    extract::{Path, State},
    http::{header::CONTENT_TYPE, HeaderMap},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use rustcraft_protocol::{
    api::ErrorCode,
    telemetry::{gunzip_limited, Gunzip, Outcome, RunReport, TELEMETRY_SCHEMA},
};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

use super::{
    admin::period,
    auth::{Installation, MaybeAccount, ServerRealm},
    ingest::{invalid, read_body},
    tokens::Reader,
    RUN_JSON_LIMIT, RUN_LIMIT,
};
use crate::{admin_web::ApiQuery, error::AppError, feed, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/v1/telemetry/runs", post(game_run))
        .route("/v1/telemetry/server-runs", post(server_run))
}

pub fn admin_routes() -> Router<AppState> {
    Router::new()
        .route("/telemetry/crashes", get(crashes))
        .route("/telemetry/runs/{id}", get(run))
        .route("/telemetry/runs/{id}/text", get(run_text))
}

/// The most runs a list holds.
const MAX_RUNS: i64 = 200;
/// The characters of a message its signature keeps.
const SIGNATURE_CHARS: usize = 160;

/// Who a report is from.
enum Sender {
    Game {
        installation: Uuid,
        account: Option<Uuid>,
    },
    Server(Uuid),
}

impl Sender {
    fn ids(&self) -> (Option<Uuid>, Option<Uuid>) {
        match self {
            Self::Game { installation, .. } => (Some(*installation), None),
            Self::Server(realm) => (None, Some(*realm)),
        }
    }
}

async fn game_run(
    State(state): State<AppState>,
    installation: Installation,
    MaybeAccount(account): MaybeAccount,
    headers: HeaderMap,
    body: Body,
) -> Result<Json<Value>, AppError> {
    let sender = Sender::Game {
        installation: installation.id,
        account,
    };
    receive(&state, installation.id, sender, &headers, body).await
}

async fn server_run(
    State(state): State<AppState>,
    realm: ServerRealm,
    headers: HeaderMap,
    body: Body,
) -> Result<Json<Value>, AppError> {
    receive(&state, realm.id, Sender::Server(realm.id), &headers, body).await
}

async fn receive(
    state: &AppState,
    id: Uuid,
    sender: Sender,
    headers: &HeaderMap,
    body: Body,
) -> Result<Json<Value>, AppError> {
    let limits = &state.telemetry.limits;
    limits.run(id, std::time::Instant::now())?;
    let bytes = read_body(headers, body, RUN_LIMIT).await?;
    let json = gunzip_limited(&bytes, RUN_JSON_LIMIT).map_err(|error| match error {
        Gunzip::TooLarge => AppError::too_large("This report is too large once decompressed."),
        Gunzip::Invalid => invalid("A report is gzip JSON."),
    })?;
    let mut value: Value = serde_json::from_slice(&json)
        .map_err(|error| invalid(format!("The report is not JSON: {error}")))?;
    if value.get("schema").and_then(Value::as_u64) != Some(u64::from(TELEMETRY_SCHEMA)) {
        return Err(invalid(format!(
            "This hub reads the telemetry schema {TELEMETRY_SCHEMA}."
        )));
    }
    without_nul(&mut value);
    let report: RunReport = serde_json::from_value(value)
        .map_err(|error| invalid(format!("The report is invalid: {error}")))?;
    store_run(&state.db, sender, report).await?;
    Ok(Json(json!({ "stored": true })))
}

/// Takes the NUL characters out: PostgreSQL keeps none, and a crash may leave any byte in a log.
fn without_nul(value: &mut Value) {
    match value {
        Value::String(text) if text.contains('\0') => *text = text.replace('\0', ""),
        Value::Array(items) => items.iter_mut().for_each(without_nul),
        Value::Object(fields) => fields.values_mut().for_each(without_nul),
        _ => {}
    }
}

/// Whether a run crashed, or went on after a panic.
pub fn crashed(report: &RunReport) -> bool {
    !matches!(report.outcome, Outcome::Quit | Outcome::Running)
        || !report.panics.is_empty()
        || (report.outcome == Outcome::Running && !report.reason.is_empty())
}

/// `message` without what changes from one crash to the next of the same cause: its first line,
/// each number a `#`.
fn plain(message: &str) -> String {
    let mut out = String::new();
    let line = message.lines().next().unwrap_or_default();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_ascii_digit() {
            // hexadecimal too, as in an address
            while chars.next_if(char::is_ascii_hexdigit).is_some()
                || chars.next_if(|c| *c == 'x').is_some()
            {}
            out.push('#');
        } else {
            out.push(c);
        }
        if out.chars().count() >= SIGNATURE_CHARS {
            break;
        }
    }
    out.trim().to_owned()
}

/// The function of a frame, `module+0x1234 function (file:line)`; none without its name, or when it
/// is part of the reporting itself.
fn function(frame: &str) -> Option<&str> {
    let (_, name) = frame.split_once(' ')?;
    let name = name.split(" (").next().unwrap_or(name).trim();
    let reporting = ["backtrace::", "rc_telemetry::native"];
    let skipped = name.is_empty() || reporting.iter().any(|part| name.contains(part));
    (!skipped).then_some(name)
}

/// What names the cause of a crash, none for a run that ended well.
fn signature(report: &RunReport) -> Option<String> {
    if !crashed(report) {
        return None;
    }
    // the panic that ended it, the last one; the first one of those it went on after
    let panic = match report.outcome {
        Outcome::Panic => report.panics.last(),
        Outcome::Quit | Outcome::Running => report.panics.first(),
        _ => None,
    };
    if let Some(panic) = panic {
        let file = panic.location.as_deref().unwrap_or("unknown");
        // `file:line:column`: the lines move from one build to the next
        let file = file.rsplitn(3, ':').last().unwrap_or(file);
        return Some(format!("panic in {file}: {}", plain(&panic.message)));
    }
    if let Some(signal) = &report.signal {
        let name = signal.name.split(' ').next().unwrap_or_default();
        let place = (signal.frames.iter().find_map(|frame| function(frame)))
            .map(str::to_owned)
            // no name, as in a library of the system: the module
            .or_else(|| {
                signal
                    .frames
                    .iter()
                    .find_map(|f| Some(f.split_once('+')?.0.to_owned()))
            });
        return Some(match place {
            Some(place) => format!("{name} in {place}"),
            None => name.to_owned(),
        });
    }
    let outcome = match report.outcome {
        Outcome::Running => "hang",
        outcome => outcome.name(),
    };
    let reason = plain(&report.reason);
    Some(if reason.is_empty() {
        outcome.to_owned()
    } else {
        format!("{outcome}: {reason}")
    })
}

/// The instant `ms` after the epoch, `now` when it is far from it: from a clock far off.
fn instant(ms: i64, now: OffsetDateTime) -> OffsetDateTime {
    OffsetDateTime::from_unix_timestamp_nanos(i128::from(ms) * 1_000_000)
        .ok()
        .filter(|at| (*at - now).abs() < time::Duration::days(super::MINUTES_DAYS))
        .unwrap_or(now)
}

/// `new` beside what the hub has of its run, `old`: what is kept. The game knows why it ended and
/// the launcher its exit code; the report of a run under way never replaces that of its end.
fn merged(old: RunReport, new: RunReport) -> RunReport {
    let from_launcher = new.reporter == "launcher" && old.reporter != "launcher";
    let late = new.outcome == Outcome::Running && old.outcome != Outcome::Running;
    let (mut kept, other) = if from_launcher || late {
        (old, new)
    } else {
        (new, old)
    };
    kept.exit_code = kept.exit_code.or(other.exit_code);
    if kept.os_report.is_empty() {
        kept.os_report = other.os_report;
    }
    if kept.outcome == Outcome::Quit && kept.exit_code.is_some_and(|code| code != 0) {
        kept.outcome = Outcome::Error;
        kept.reason = format!(
            "{}, with exit code {}",
            kept.reason,
            kept.exit_code.unwrap_or_default()
        );
    }
    kept
}

async fn store_run(db: &PgPool, sender: Sender, report: RunReport) -> Result<(), AppError> {
    let now = OffsetDateTime::now_utc();
    let (installation, realm) = sender.ids();
    let mut tx = db.begin().await?;
    // two reports of a run one after the other, whichever comes first
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1::text, 0))")
        .bind(report.run)
        .execute(&mut *tx)
        .await?;
    let old: Option<(Option<Uuid>, Option<Uuid>, Value)> = sqlx::query_as(
        "SELECT installation_id, realm_id, report FROM telemetry_runs WHERE run = $1",
    )
    .bind(report.run)
    .fetch_optional(&mut *tx)
    .await?;
    let report = match old {
        Some((i, r, _)) if (i, r) != (installation, realm) => {
            // not 403, on which the game registers anew and sends it again
            return Err(invalid("This run belongs to another installation."));
        }
        // one this hub no longer reads is replaced
        Some((_, _, old)) => match serde_json::from_value::<RunReport>(old) {
            Ok(old) => merged(old, report),
            Err(_) => report,
        },
        None => report,
    };
    let signature = signature(&report);
    let build = report.build.clone().unwrap_or_default();
    let account = match &sender {
        Sender::Game { account, .. } => *account,
        Sender::Server(_) => None,
    };
    let unknown = || "unknown".to_owned();
    let some = |text: String| if text.is_empty() { unknown() } else { text };
    let (os, gpu) = (report.machine.as_ref()).map_or_else(
        || (unknown(), unknown()),
        |machine| (machine.os.clone(), machine.gpu.clone()),
    );
    sqlx::query(
        "INSERT INTO telemetry_runs (run, installation_id, realm_id, account_id, session_id, \
             reporter, outcome, reason, signature, panics, exit_code, build_version, \
             build_commit, build_dirty, build_profile, platform, os, gpu, started_at, ended_at, \
             report) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, \
             $18, $19, $20, $21) \
         ON CONFLICT (run) DO UPDATE SET \
             account_id = COALESCE(EXCLUDED.account_id, telemetry_runs.account_id), \
             session_id = EXCLUDED.session_id, reporter = EXCLUDED.reporter, \
             outcome = EXCLUDED.outcome, reason = EXCLUDED.reason, \
             signature = EXCLUDED.signature, panics = EXCLUDED.panics, \
             exit_code = EXCLUDED.exit_code, build_version = EXCLUDED.build_version, \
             build_commit = EXCLUDED.build_commit, build_dirty = EXCLUDED.build_dirty, \
             build_profile = EXCLUDED.build_profile, platform = EXCLUDED.platform, \
             os = EXCLUDED.os, gpu = EXCLUDED.gpu, started_at = EXCLUDED.started_at, \
             ended_at = EXCLUDED.ended_at, report = EXCLUDED.report, received_at = now()",
    )
    .bind(report.run)
    .bind(installation)
    .bind(realm)
    .bind(account)
    .bind(report.session)
    .bind(&report.reporter)
    .bind(report.outcome.name())
    .bind(&report.reason)
    .bind(&signature)
    .bind(report.panics.len() as i32)
    .bind(report.exit_code)
    .bind(some(build.version))
    .bind(some(build.commit))
    .bind(build.dirty)
    .bind(some(build.profile))
    .bind(&report.platform)
    .bind(os)
    .bind(gpu)
    .bind(instant(report.started_at_ms, now))
    .bind(instant(report.ended_at_ms, now))
    .bind(serde_json::to_value(&report).unwrap_or(Value::Null))
    .execute(&mut *tx)
    .await?;
    if let (Some(account), Some(installation)) = (account, installation) {
        sqlx::query("UPDATE telemetry_installations SET account_id = $2 WHERE id = $1")
            .bind(installation)
            .bind(account)
            .execute(&mut *tx)
            .await?;
    }
    if let Some(signature) = signature {
        tell(&mut tx, report.run, &signature, realm.is_some()).await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Tells a crash on the feed of the admin, once a day for each cause.
async fn tell(
    conn: &mut sqlx::PgConnection,
    run: Uuid,
    signature: &str,
    server: bool,
) -> Result<(), sqlx::Error> {
    let told: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM admin_feed WHERE kind = 'crash' \
             AND data->>'signature' = $1 AND at > now() - interval '1 day')",
    )
    .bind(signature)
    .fetch_one(&mut *conn)
    .await?;
    if !told {
        let what = if server { "A server" } else { "The game" };
        let text = format!("{what} crashed: {signature}");
        let data = json!({ "signature": signature, "run": run });
        feed::push(conn, "crash", &text, data).await?;
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CrashesQuery {
    days: Option<i64>,
}

#[derive(sqlx::FromRow)]
struct CrashRow {
    run: Uuid,
    player: Option<String>,
    installation_id: Option<Uuid>,
    realm: Option<String>,
    session_id: Option<Uuid>,
    outcome: String,
    reason: String,
    signature: String,
    panics: i32,
    exit_code: Option<i32>,
    build_version: String,
    build_commit: String,
    build_profile: String,
    platform: String,
    os: String,
    gpu: String,
    started_at: OffsetDateTime,
    ended_at: OffsetDateTime,
}

/// The crashes since `from`, the last first.
async fn crash_rows(db: &PgPool, from: OffsetDateTime) -> Result<Vec<CrashRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT c.run, a.username::text AS player, c.installation_id, r.name AS realm, \
             c.session_id, c.outcome, c.reason, c.signature, c.panics, c.exit_code, \
             c.build_version, c.build_commit, c.build_profile, c.platform, c.os, c.gpu, \
             c.started_at, c.ended_at \
         FROM telemetry_runs c LEFT JOIN accounts a ON a.id = c.account_id \
             LEFT JOIN realms r ON r.id = c.realm_id \
         WHERE c.signature IS NOT NULL AND c.ended_at >= $1 \
         ORDER BY c.ended_at DESC LIMIT $2",
    )
    .bind(from)
    .bind(MAX_RUNS)
    .fetch_all(db)
    .await
}

/// `GET /v1/admin/telemetry/crashes?days=`: how many runs there were, and the crashes.
async fn crashes(
    State(state): State<AppState>,
    _reader: Reader,
    ApiQuery(query): ApiQuery<CrashesQuery>,
) -> Result<Json<Value>, AppError> {
    let (days, from) = period(query.days, OffsetDateTime::now_utc())?;
    let runs: i64 = sqlx::query_scalar("SELECT count(*) FROM telemetry_runs WHERE ended_at >= $1")
        .bind(from)
        .fetch_one(&state.db)
        .await?;
    let rows: Vec<Value> = crash_rows(&state.db, from)
        .await?
        .into_iter()
        .map(|row| {
            json!({
                "run": row.run,
                "player": row.player,
                "installation": row.installation_id,
                "realm": row.realm,
                "session": row.session_id,
                "outcome": row.outcome,
                "reason": row.reason,
                "signature": row.signature,
                "panics": row.panics,
                "exit_code": row.exit_code,
                "build_version": row.build_version,
                "build_commit": row.build_commit,
                "build_profile": row.build_profile,
                "platform": row.platform,
                "os": row.os,
                "gpu": row.gpu,
                "started_at": row.started_at.unix_timestamp(),
                "ended_at": row.ended_at.unix_timestamp(),
            })
        })
        .collect();
    Ok(Json(json!({
        "days": days, "runs": runs, "crashes": rows, "limit": MAX_RUNS,
    })))
}

async fn report_of(db: &PgPool, run: Uuid) -> Result<Value, AppError> {
    sqlx::query_scalar("SELECT report FROM telemetry_runs WHERE run = $1")
        .bind(run)
        .fetch_optional(db)
        .await?
        .ok_or_else(|| AppError::new(ErrorCode::NotFound, "No run has that id."))
}

/// `GET /v1/admin/telemetry/runs/{id}`: the whole report.
async fn run(
    State(state): State<AppState>,
    _reader: Reader,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, AppError> {
    Ok(Json(report_of(&state.db, id).await?))
}

/// `GET /v1/admin/telemetry/runs/{id}/text`: the whole report as plain text, for a person or an
/// agent to read.
async fn run_text(
    State(state): State<AppState>,
    _reader: Reader,
    Path(id): Path<Uuid>,
) -> Result<Response, AppError> {
    let report = serde_json::from_value(report_of(&state.db, id).await?)
        .map_err(|_| AppError::new(ErrorCode::NotFound, "This hub no longer reads that run."))?;
    let text = in_words(&report);
    Ok(([(CONTENT_TYPE, "text/plain; charset=utf-8")], text).into_response())
}

fn time_of(ms: i64) -> String {
    OffsetDateTime::from_unix_timestamp_nanos(i128::from(ms) * 1_000_000)
        .ok()
        .and_then(|at| {
            at.format(&time::format_description::well_known::Rfc3339)
                .ok()
        })
        .unwrap_or_else(|| ms.to_string())
}

/// The report of a run as text, what matters most first.
fn in_words(report: &RunReport) -> String {
    let mut out = String::new();
    let seconds = (report.ended_at_ms - report.started_at_ms) as f64 / 1000.;
    let _ = writeln!(out, "Run {}: {}", report.run, report.outcome.name());
    let _ = writeln!(out, "Why: {}", report.reason);
    if let Some(signature) = signature(report) {
        let _ = writeln!(out, "Signature: {signature}");
    }
    let _ = writeln!(
        out,
        "From {} to {} ({seconds:.1} s), told by the {}",
        time_of(report.started_at_ms),
        time_of(report.ended_at_ms),
        report.reporter,
    );
    if let Some(code) = report.exit_code {
        let _ = writeln!(out, "Exit code: {code}");
    }
    if let Some(build) = &report.build {
        let dirty = if build.dirty { ", with changes" } else { "" };
        let _ = writeln!(
            out,
            "Build: {} ({}{dirty}, {})",
            build.version, build.commit, build.profile
        );
    }
    let _ = writeln!(out, "Platform: {}", report.platform);
    if let Some(m) = &report.machine {
        let _ = writeln!(
            out,
            "Machine: {}; {}, {} threads, {} MiB; {} ({}, {})",
            m.os, m.cpu, m.cores, m.ram_mib, m.gpu, m.driver, m.backend
        );
    }
    if let Some(session) = report.session {
        let _ = writeln!(out, "Telemetry session at the end: {session}");
    }
    if !report.context.is_empty() {
        let _ = writeln!(out, "\n## What it was doing\n");
        for (name, value) in &report.context {
            let _ = writeln!(out, "{name}: {value}");
        }
    }
    if let Some(signal) = &report.signal {
        let _ = writeln!(out, "\n## {}\n", signal.name);
        for frame in &signal.frames {
            let _ = writeln!(out, "{frame}");
        }
    }
    for panic in &report.panics {
        let _ = writeln!(
            out,
            "\n## Panic of the thread {} at {}\n\n{}\nat {}\n\n{}",
            panic.thread,
            time_of(panic.at_ms),
            panic.message,
            panic.location.as_deref().unwrap_or("unknown"),
            panic.backtrace,
        );
    }
    if !report.os_report.is_empty() {
        let _ = writeln!(out, "\n## The system's report\n\n{}", report.os_report);
    }
    let _ = writeln!(out, "\n## Log\n\n{}", report.log);
    out
}

/// The crashes since `from`, for the digest: each cause once, the most frequent first.
pub async fn digest(db: &PgPool, from: OffsetDateTime) -> Result<String, sqlx::Error> {
    let mut causes: Vec<(String, Vec<CrashRow>)> = Vec::new();
    for row in crash_rows(db, from).await? {
        match causes.iter_mut().find(|(cause, _)| *cause == row.signature) {
            Some((_, rows)) => rows.push(row),
            None => causes.push((row.signature.clone(), vec![row])),
        }
    }
    causes.sort_by_key(|(_, rows)| std::cmp::Reverse(rows.len()));
    let mut out = String::from("\n## Crashes\n\n");
    if causes.is_empty() {
        out += "None.\n";
        return Ok(out);
    }
    out += "Read one whole (its stacks, its log) with `just crash <run>`, or at \
            /v1/admin/telemetry/runs/<run>/text.\n\n";
    for (cause, rows) in &causes {
        let of = |value: fn(&CrashRow) -> String| {
            let mut all: Vec<String> = rows.iter().map(value).collect();
            all.sort();
            all.dedup();
            all.join(", ")
        };
        let last = &rows[0];
        let _ = writeln!(out, "- {cause}");
        let _ = writeln!(
            out,
            "  {} time(s), the last on {} after {} s, run {}; reason: {}",
            rows.len(),
            time_of(last.ended_at.unix_timestamp() * 1000),
            (last.ended_at - last.started_at).whole_seconds(),
            last.run,
            last.reason,
        );
        let who = |row: &CrashRow| {
            (row.player.clone())
                .or_else(|| {
                    row.realm
                        .as_ref()
                        .map(|realm| format!("the server {realm}"))
                })
                .unwrap_or_else(|| "someone with no account".into())
        };
        let _ = writeln!(
            out,
            "  Of {}; on {}; builds {}.",
            of(who),
            of(|row| format!("{} ({})", row.platform, row.gpu)),
            of(|row| format!("{} {}", row.build_version, row.build_commit)),
        );
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustcraft_protocol::telemetry::{PanicReport, SignalReport};

    fn panicked(location: &str, message: &str) -> RunReport {
        RunReport {
            outcome: Outcome::Panic,
            panics: vec![PanicReport {
                at_ms: 0,
                thread: "main".into(),
                message: message.into(),
                location: Some(location.into()),
                backtrace: String::new(),
            }],
            ..Default::default()
        }
    }

    #[test]
    fn the_same_crash_of_two_builds_and_two_moments_has_one_signature() {
        let one = panicked(
            "crates/client/src/a.rs:10:3",
            "index 5 out of 4 at 0x7f3a\nmore",
        );
        let two = panicked("crates/client/src/a.rs:99:8", "index 12 out of 7 at 0x11");
        assert_eq!(signature(&one), signature(&two));
        let other = panicked("crates/client/src/b.rs:10:3", "index 5 out of 4 at 0x7f3a");
        assert_ne!(signature(&one), signature(&other));

        let signal = |address: &str, frames: &[&str]| RunReport {
            outcome: Outcome::Signal,
            signal: Some(SignalReport {
                name: format!("SIGSEGV at {address}"),
                frames: frames.iter().map(|f| f.to_string()).collect(),
            }),
            ..Default::default()
        };
        let one = signal(
            "0x8",
            &[
                "client+0x1 backtrace::trace (a.rs:1)",
                "libc.so.6+0x3",
                "client+0x2 client::draw (b.rs:7)",
            ],
        );
        let two = signal("0x10", &["client+0x9 client::draw (b.rs:9)"]);
        assert_eq!(signature(&one), signature(&two));
        assert!(signature(&one).unwrap().contains("client::draw"));
    }

    #[test]
    fn a_run_that_ended_as_asked_is_no_crash_unless_a_thread_of_it_panicked() {
        let quit = RunReport {
            outcome: Outcome::Quit,
            reason: "the app exited".into(),
            ..Default::default()
        };
        assert_eq!(signature(&quit), None);
        let survived = RunReport {
            outcome: Outcome::Quit,
            ..panicked("a.rs:1:1", "boom")
        };
        assert!(signature(&survived).is_some());
    }

    #[test]
    fn the_launcher_s_word_completes_the_game_s_and_never_hides_it() {
        let game = panicked("a.rs:1:1", "boom");
        let game = RunReport {
            reporter: "game".into(),
            ..game
        };
        let launcher = RunReport {
            reporter: "launcher".into(),
            outcome: Outcome::NoStart,
            exit_code: Some(101),
            ..Default::default()
        };
        for both in [
            merged(game.clone(), launcher.clone()),
            merged(launcher.clone(), game.clone()),
        ] {
            assert_eq!(both.outcome, Outcome::Panic);
            assert_eq!(both.exit_code, Some(101));
            assert_eq!(both.panics, game.panics);
        }
        // an interim report that comes late
        let running = RunReport {
            outcome: Outcome::Running,
            ..game.clone()
        };
        assert_eq!(merged(game, running).outcome, Outcome::Panic);
    }
}
