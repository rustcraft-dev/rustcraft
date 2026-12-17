//! Who sends what: `GET /v1/admin/telemetry/senders`, for the admins only. Each account whose
//! games send their performance or their Claude reports, or that turned one of them on: what its
//! switches and its games say, when it last sent, what the hub holds of it. It only shows: what was
//! sent goes with its time, or with the account.

use axum::{extract::State, Json};
use serde_json::{json, Value};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{error::AppError, sessions::AdminSession, AppState};

/// The most accounts listed.
const MAX_SENDERS: i64 = 500;

#[derive(sqlx::FromRow)]
struct SenderRow {
    id: Uuid,
    player: String,
    telemetry: bool,
    claude_reports: bool,
    performance_last: Option<OffsetDateTime>,
    claude_last: Option<OffsetDateTime>,
    claude_consent: Option<String>,
    claude_requests: i64,
    claude_bytes: i64,
    snapshot_bytes: i64,
}

/// What the games of an account do with its performance: `account_on` (its switch is on),
/// `on` (a game of it sends whatever the switch says), `account_off`.
fn performance_state(row: &SenderRow) -> &'static str {
    if row.telemetry {
        "account_on"
    } else if row.performance_last.is_some() {
        "on"
    } else {
        "account_off"
    }
}

/// The same of its Claude reports, by the choice its last report was sent with.
fn claude_state(row: &SenderRow) -> &'static str {
    match row.claude_consent.as_deref() {
        Some("on") => "on",
        _ if row.claude_reports => "account_on",
        _ => "account_off",
    }
}

fn unix(at: Option<OffsetDateTime>) -> Option<i64> {
    at.map(OffsetDateTime::unix_timestamp)
}

pub(super) async fn senders(
    State(state): State<AppState>,
    _admin: AdminSession,
) -> Result<Json<Value>, AppError> {
    let rows: Vec<SenderRow> = sqlx::query_as(
        "WITH perf AS (SELECT account_id, max(last_at) AS last FROM telemetry_sessions \
                 WHERE account_id IS NOT NULL GROUP BY account_id), \
             runs AS (SELECT account_id, max(ended_at) AS last FROM telemetry_runs \
                 WHERE account_id IS NOT NULL GROUP BY account_id), \
             snaps AS (SELECT s.account_id, sum(p.bytes)::bigint AS bytes \
                 FROM telemetry_snapshots p JOIN telemetry_sessions s ON s.id = p.session_id \
                 WHERE s.account_id IS NOT NULL GROUP BY s.account_id), \
             claude AS (SELECT account_id, max(last_at) AS last, \
                 (array_agg(consent ORDER BY last_at DESC))[1] AS consent \
                 FROM claude_sessions GROUP BY account_id), \
             requests AS (SELECT account_id, count(*) AS n, sum(bytes)::bigint AS bytes \
                 FROM claude_requests GROUP BY account_id) \
         SELECT a.id, a.username::text AS player, a.telemetry, a.claude_reports, \
             GREATEST(perf.last, runs.last) AS performance_last, claude.last AS claude_last, \
             claude.consent AS claude_consent, COALESCE(requests.n, 0) AS claude_requests, \
             COALESCE(requests.bytes, 0) AS claude_bytes, \
             COALESCE(snaps.bytes, 0) AS snapshot_bytes \
         FROM accounts a LEFT JOIN perf ON perf.account_id = a.id \
             LEFT JOIN runs ON runs.account_id = a.id \
             LEFT JOIN snaps ON snaps.account_id = a.id \
             LEFT JOIN claude ON claude.account_id = a.id \
             LEFT JOIN requests ON requests.account_id = a.id \
         WHERE a.telemetry OR a.claude_reports OR perf.last IS NOT NULL \
             OR runs.last IS NOT NULL OR claude.last IS NOT NULL \
         ORDER BY GREATEST(perf.last, runs.last, claude.last) DESC NULLS LAST, a.username \
         LIMIT $1",
    )
    .bind(MAX_SENDERS)
    .fetch_all(&state.db)
    .await?;
    let anonymous: i64 =
        sqlx::query_scalar("SELECT count(*) FROM telemetry_installations WHERE account_id IS NULL")
            .fetch_one(&state.db)
            .await?;
    let performance = rows
        .iter()
        .filter(|row| performance_state(row) != "account_off")
        .count();
    let claude = rows
        .iter()
        .filter(|row| claude_state(row) != "account_off" || row.claude_requests > 0)
        .count();
    let held: i64 = rows
        .iter()
        .map(|row| row.claude_bytes + row.snapshot_bytes)
        .sum();
    let senders: Vec<Value> = rows
        .iter()
        .map(|row| {
            json!({
                "account": row.id,
                "player": row.player,
                "performance": {
                    "state": performance_state(row),
                    "account": row.telemetry,
                    "last_sent": unix(row.performance_last),
                    "snapshot_bytes": row.snapshot_bytes,
                },
                "claude": {
                    "state": claude_state(row),
                    "account": row.claude_reports,
                    "consent": row.claude_consent,
                    "last_sent": unix(row.claude_last),
                    "requests": row.claude_requests,
                    "bytes": row.claude_bytes,
                },
            })
        })
        .collect();
    Ok(Json(json!({
        "performance": performance,
        "claude": claude,
        "held_bytes": held,
        "anonymous_installations": anonymous,
        "senders": senders,
        "limit": MAX_SENDERS,
    })))
}
