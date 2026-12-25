//! The Machine page of the web admin, for admins only: what the machine's probe tells
//! ([`crate::machine`]): its health, the containers of the project and their logs, the sizes of
//! the volumes and the backups; the worlds the containers run, the slots, and what the machine
//! sent today. Deploy and Roll back are here too, for the routes of the Releases page
//! ([`super::releases`]).

use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use rustcraft_protocol::api::ErrorCode;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::ApiQuery;
use crate::{
    error::AppError,
    machine::{self, ProbeError},
    routes::ApiJson,
    sessions::AdminSession,
    update::{self, Request},
    AppState,
};

/// The word an admin types to confirm a rollback, which the page asks for too.
pub const ROLLBACK_WORD: &str = "rollback";

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/machine", get(machine))
        .route("/machine/logs/{container}", get(logs))
        .route("/machine/volumes", get(volumes))
}

/// What the probe tells, or why it tells nothing.
#[derive(Debug, Serialize)]
struct ProbeView {
    installed: bool,
    error: Option<String>,
    /// Its `GET /v1/overview`, as it is.
    overview: Option<Value>,
}

/// A world of the hub whose container may run (`rustcraft-realm-<id>`), so that the page tells
/// what each container is.
#[derive(Debug, Serialize, sqlx::FromRow)]
struct World {
    container: String,
    id: uuid::Uuid,
    /// `hosted` (a realm), `lobby` or `game` (the official server).
    kind: String,
    name: String,
    /// The game of a `game`, its id in the catalogue.
    game: Option<String>,
}

/// How many worlds may run at once, for the estimate of the memory if every slot were taken.
#[derive(Debug, Serialize)]
struct Slots {
    realms: u16,
    official: u16,
}

/// What the machine sent since midnight UTC, from the metrics of each minute (none before the
/// probe tells its network bytes).
#[derive(Debug, Serialize, sqlx::FromRow)]
struct Traffic {
    /// Unix seconds: midnight UTC today.
    since: i64,
    /// Bytes sent by the machine's network interfaces.
    sent: Option<i64>,
    /// Bytes the relay of friend invites forwarded, both ways.
    relayed: Option<i64>,
    /// Bytes the gateway of the browser game carried, both ways.
    gateway: Option<i64>,
}

#[derive(Debug, Serialize)]
struct MachinePage {
    probe: ProbeView,
    worlds: Vec<World>,
    slots: Slots,
    traffic: Traffic,
}

fn view(answer: Result<Value, ProbeError>) -> ProbeView {
    match answer {
        Ok(value) => ProbeView {
            installed: true,
            error: None,
            overview: Some(value),
        },
        Err(ProbeError::NotInstalled) => ProbeView {
            installed: false,
            error: None,
            overview: None,
        },
        Err(ProbeError::Refused(_, message) | ProbeError::Failed(message)) => ProbeView {
            installed: true,
            error: Some(message),
            overview: None,
        },
    }
}

/// `GET /v1/admin/machine`
async fn machine(
    State(state): State<AppState>,
    _session: AdminSession,
) -> Result<Json<MachinePage>, AppError> {
    let probe = state.probe.get("/v1/overview").await;
    let worlds = sqlx::query_as(
        "SELECT 'rustcraft-realm-' || id::text AS container, id, kind, name, game FROM realms \
         WHERE state <> 'archived' ORDER BY kind, name",
    )
    .fetch_all(&state.db)
    .await?;
    let traffic = sqlx::query_as(
        "SELECT extract(epoch FROM date_trunc('day', now() AT TIME ZONE 'UTC') \
                 AT TIME ZONE 'UTC')::bigint AS since, \
             sum(net_sent)::bigint AS sent, sum(relay_bytes)::bigint AS relayed, \
             sum(gateway_bytes)::bigint AS gateway \
         FROM metrics_minute \
         WHERE at >= date_trunc('day', now() AT TIME ZONE 'UTC') AT TIME ZONE 'UTC'",
    )
    .fetch_one(&state.db)
    .await?;
    Ok(Json(MachinePage {
        worlds,
        slots: Slots {
            realms: state.realms.max_running,
            official: state.realms.network_max_running,
        },
        traffic,
        probe: view(probe),
    }))
}

/// `GET /v1/admin/machine/volumes`: the volumes of the project and their size.
async fn volumes(
    State(state): State<AppState>,
    _session: AdminSession,
) -> Result<Json<ProbeView>, AppError> {
    Ok(Json(view(state.probe.get("/v1/volumes").await)))
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LogsQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    tail: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    level: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    q: Option<String>,
}

fn probe_error(error: ProbeError) -> AppError {
    match error {
        ProbeError::NotInstalled => AppError::new(
            ErrorCode::NotFound,
            "The probe is not installed on this machine.",
        ),
        ProbeError::Refused(404, message) => AppError::new(ErrorCode::NotFound, message),
        ProbeError::Refused(400, message) => AppError::new(ErrorCode::InvalidRequest, message),
        ProbeError::Refused(_, message) | ProbeError::Failed(message) => {
            AppError::new(ErrorCode::Internal, message)
        }
    }
}

/// `GET /v1/admin/machine/logs/{container}?tail=200&level=warn&q=text`: the last lines of a
/// container of the project. The probe checks the name and bounds the tail again.
async fn logs(
    State(state): State<AppState>,
    _session: AdminSession,
    Path(container): Path<String>,
    ApiQuery(query): ApiQuery<LogsQuery>,
) -> Result<Json<Value>, AppError> {
    if !machine::is_project_container(&container) {
        return Err(AppError::new(
            ErrorCode::NotFound,
            "There is no such container of the project.",
        ));
    }
    let query = serde_urlencoded::to_string(&query)
        .map_err(|_| AppError::new(ErrorCode::InvalidRequest, "The query does not encode."))?;
    let path = if query.is_empty() {
        format!("/v1/logs/{container}")
    } else {
        format!("/v1/logs/{container}?{query}")
    };
    state.probe.get(&path).await.map(Json).map_err(probe_error)
}

#[derive(Debug, Serialize)]
pub(super) struct Asked {
    id: String,
}

fn actor(session: &AdminSession) -> String {
    super::actor(session).name().to_owned()
}

/// `POST /v1/admin/releases/deploy`: as `POST /v1/update`, from the web admin: the updater fetches the newest stable where the auto-update follows the
/// stable channel (`main` with `?target=main`), else `main`, builds and restarts. Audited as
/// `hub_update_requested`.
pub(super) async fn deploy(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<update::TargetQuery>,
    session: AdminSession,
) -> Result<(StatusCode, Json<Asked>), AppError> {
    let id = update::ask(
        &state,
        Request::Update,
        query.target,
        session.account_id,
        &actor(&session),
    )
    .await?;
    Ok((StatusCode::ACCEPTED, Json(Asked { id })))
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RollbackBody {
    /// [`ROLLBACK_WORD`], typed by the admin.
    confirm: String,
}

/// `POST /v1/admin/releases/rollback` with `{"confirm": "rollback"}`: the updater puts the
/// `:previous` images back and restarts the hub on them. A migration is not undone. Audited as
/// `hub_rollback_requested`, with the commits.
pub(super) async fn rollback(
    State(state): State<AppState>,
    session: AdminSession,
    ApiJson(body): ApiJson<RollbackBody>,
) -> Result<(StatusCode, Json<Asked>), AppError> {
    if body.confirm.trim() != ROLLBACK_WORD {
        return Err(AppError::new(
            ErrorCode::InvalidRequest,
            format!("Type “{ROLLBACK_WORD}” to confirm."),
        ));
    }
    let id = update::ask(
        &state,
        Request::Rollback,
        update::Target::Followed,
        session.account_id,
        &actor(&session),
    )
    .await?;
    Ok((StatusCode::ACCEPTED, Json(Asked { id })))
}
