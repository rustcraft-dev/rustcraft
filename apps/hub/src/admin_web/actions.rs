//! The actions of the web admin, for admins only: `POST /v1/admin/requests` asks for one
//! ([`crate::actions`]), and `GET /v1/admin/machine/services` shows the timers of the machine,
//! its sites and the last actions, beside what `GET /v1/admin/machine` gives already.

use axum::{
    extract::State,
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::Serialize;

use crate::{
    actions::{self, ActionView, Ask, TIMERS},
    error::AppError,
    routes::ApiJson,
    services::{self, Timer},
    sessions::AdminSession,
    ship, AppState,
};

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/requests", post(request))
        .route("/machine/services", get(services_page))
}

#[derive(Debug, Serialize)]
struct Asked {
    id: String,
}

/// `POST /v1/admin/requests` `{"kind", "target"?, "confirm"?}`: 202 with the action's id.
async fn request(
    State(state): State<AppState>,
    session: AdminSession,
    ApiJson(ask): ApiJson<Ask>,
) -> Result<(StatusCode, Json<Asked>), AppError> {
    let actor = super::actor(&session).name().to_owned();
    let id = actions::ask(&state, ask, session.account_id, &session.username, &actor).await?;
    Ok((StatusCode::ACCEPTED, Json(Asked { id })))
}

/// A timer, as the Services page shows it.
#[derive(Debug, Serialize)]
struct TimerView {
    id: &'static str,
    unit: String,
    what: &'static str,
    state: String,
    last_at: Option<u64>,
    last_result: Option<String>,
    last_line: Option<String>,
    next_at: Option<u64>,
}

/// A site, as the Services page shows it.
#[derive(Debug, Serialize)]
struct SiteView {
    id: &'static str,
    url: &'static str,
    built_at: Option<u64>,
    commit: Option<String>,
    /// The status its last check by the probe got; none without the probe.
    status: Option<u16>,
}

#[derive(Debug, Serialize)]
struct ServicesPage {
    timers: Vec<TimerView>,
    sites: Vec<SiteView>,
    actions: Vec<ActionView>,
    /// When the machine wrote what the timers and sites show; none before its first snapshot
    /// (or without an update folder), and then their states are `missing`.
    snapshot_at: Option<u64>,
    /// The snapshot is older than a few minutes: its timer stopped.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    stale: bool,
    /// Whether the hub has a token for the actions GitHub runs; without it they answer 503,
    /// and the pages grey their buttons before any is tried.
    github_actions: bool,
}

/// The sites of the project, as the Services page lists them.
const SITES: &[(&str, &str)] = &[
    ("site", "https://rustcraft.dev"),
    ("account", "https://rustcraft.dev/account/"),
    ("status", "https://rustcraft.dev/status/"),
    ("wiki", "https://rustcraft.dev/wiki/"),
    ("play", "https://play.rustcraft.dev"),
];

/// `GET /v1/admin/machine/services`
async fn services_page(
    State(state): State<AppState>,
    _session: AdminSession,
) -> Result<Json<ServicesPage>, AppError> {
    let dir = state
        .updates
        .as_deref()
        .map(|updates| updates.dir().to_owned());
    let snapshot = dir.as_deref().and_then(services::read);
    let paused = dir
        .as_deref()
        .is_some_and(|dir| dir.join(ship::AUTOUPDATE_PAUSED).exists());
    let timers = TIMERS
        .iter()
        .map(|info| {
            let seen: Timer = snapshot
                .as_ref()
                .and_then(|snapshot| snapshot.timers.iter().find(|timer| timer.id == info.id))
                .cloned()
                .unwrap_or_default();
            let mut state = if seen.state.is_empty() {
                "missing".to_owned()
            } else {
                seen.state
            };
            if info.id == "autoupdate" && paused && state == "active" {
                state = "paused".to_owned();
            }
            TimerView {
                id: info.id,
                unit: if seen.unit.is_empty() {
                    format!(
                        "rustcraft-{}.{}",
                        info.id,
                        if info.timer { "timer" } else { "service" }
                    )
                } else {
                    seen.unit
                },
                what: info.what,
                state,
                last_at: seen.last_at,
                last_result: seen.last_result,
                last_line: seen.last_line,
                next_at: seen.next_at,
            }
        })
        .collect();
    let checks = state
        .probe
        .get("/v1/overview")
        .await
        .ok()
        .and_then(|overview| overview["sites"].as_array().cloned())
        .unwrap_or_default();
    let status_of = |url: &str| {
        checks.iter().find_map(|check| {
            let checked = check["url"].as_str()?;
            (checked.trim_end_matches('/') == url.trim_end_matches('/'))
                .then(|| {
                    check["status"]
                        .as_u64()
                        .and_then(|status| u16::try_from(status).ok())
                })
                .flatten()
        })
    };
    let sites = SITES
        .iter()
        .map(|(id, url)| {
            let built = snapshot
                .as_ref()
                .and_then(|snapshot| snapshot.sites.iter().find(|site| site.id == *id));
            SiteView {
                id,
                url,
                built_at: built.and_then(|site| site.built_at),
                commit: built
                    .and_then(|site| site.commit.clone())
                    .filter(|commit| crate::github::is_commit(commit)),
                status: status_of(url),
            }
        })
        .collect();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let snapshot_at = snapshot.as_ref().map(|snapshot| snapshot.at);
    Ok(Json(ServicesPage {
        timers,
        sites,
        actions: actions::recent(&state.db).await?,
        snapshot_at,
        stale: snapshot_at.is_some_and(|at| now.saturating_sub(at) > services::STALE_AFTER),
        github_actions: state.github.has_token(),
    }))
}
