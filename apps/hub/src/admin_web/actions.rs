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

/// The answers of the Ship and Machine pages, as the web admin reads them: a sample of each,
/// once with every field there and once with every field that may be missing missing, written
/// to `apps/web/admin/src/lib/api/hub-samples.ts`, which the admin's type-check holds against
/// its types (`satisfies`). A field added, renamed or made nullable here, and not there, fails
/// one side: this test while the file differs, then `bun run check:admin`.
#[cfg(test)]
mod samples {
    use std::path::Path;

    use super::*;
    use crate::ship::{
        checks::State,
        forge::{ChannelView, Download, ProtocolView, ReleaseView},
        releases::{BuildRun, Fragment, Idle, RunJob},
        Autoupdate, ChannelSummary, CheckView, CommitView, ForgePage, ForgeSummary, Gc, JobView,
        LastAutoupdate, LauncherCount, MainView, NeedsYou, NextRelease, NightlyState, NightlyView,
        PartView, PlayersView, ProtocolCount, RunView, Runs, ShipView, Storage, Verdicts, VpsView,
    };

    const SHA: &str = "73ef1c5437a3abebbb4f178d0473304cc717d59e";
    const AT: u64 = 1_797_000_000;

    fn ship(full: bool) -> ShipView {
        let some = |value: u64| full.then_some(value);
        let text = |value: &str| full.then(|| value.to_owned());
        ShipView {
            main: Some(MainView {
                sha: SHA.into(),
                message: "fix(hub): a commit".into(),
                author: text("eztaah"),
                pushed_at: some(AT),
                ahead_of_vps: full.then_some(4),
                compare_url: text("https://github.com/rustcraft-dev/rustcraft/compare/a...b"),
            }),
            check: full.then(|| CheckView {
                run_id: 49_490_720_029,
                sha: SHA.into(),
                url: "https://github.com/rustcraft-dev/rustcraft/actions/runs/1".into(),
                state: Some(State::Running),
                started_at: Some(AT),
                updated_at: Some(AT),
                verdicts: Verdicts {
                    ok: Some(State::Success),
                    deploy_ok: None,
                },
                parts: vec![PartView {
                    id: "game",
                    label: "Game",
                    state: State::Skipped,
                    jobs: vec![JobView {
                        name: "client-unit".into(),
                        state: Some(State::Failure),
                        url: None,
                    }],
                }],
            }),
            nightly: Some(NightlyView {
                version: "0.29.0-nightly.20261215".into(),
                sha: text(SHA),
                built_at: some(AT),
                url: text("https://github.com/rustcraft-dev/rustcraft/releases/tag/nightly"),
                run: full.then(|| RunView {
                    state: Some(State::Cancelled),
                    url: "https://github.com/rustcraft-dev/rustcraft/actions/runs/2".into(),
                }),
            }),
            forge: ForgeSummary {
                url: "https://dl.rustcraft.dev".into(),
                reachable: full,
                channels: vec![ChannelSummary {
                    name: "nightly".into(),
                    version: text("0.29.0-nightly.20261215"),
                    published_at: some(AT),
                }],
                releases: 3,
                blobs: some(12),
                bytes: some(1_000_000),
                stale: !full,
            },
            vps: VpsView {
                commit: SHA.into(),
                protocol: 213,
                up_since: AT,
                autoupdate: full.then(|| Autoupdate {
                    paused: false,
                    last: Some(LastAutoupdate {
                        at: AT,
                        verdict: "ci-red".into(),
                        sha: None,
                        reason: "Check failed".into(),
                    }),
                    tracking: Some(crate::update::Tracking {
                        track: "stable".into(),
                        version: Some("0.30.0".into()),
                        commit: Some(SHA.into()),
                        checked_at: Some(AT),
                    }),
                }),
                busy: false,
            },
            players: full.then(|| PlayersView {
                online: 2,
                sessions_today: 5,
                players_today: 3,
                protocols: vec![ProtocolCount { id: 213, games: 5 }],
                launchers: vec![LauncherCount {
                    version: "v0.6".into(),
                    count: 4,
                }],
                crashes_since_deploy: 0,
            }),
            commits: vec![CommitView {
                sha: SHA.into(),
                message: "fix(hub): a commit".into(),
                pushed_at: some(AT),
                check: full.then_some(State::Skipped),
                nightly: full,
                forge: full,
                vps: full.then_some("rolled_back"),
            }],
            needs_you: vec![NeedsYou {
                kind: "paused",
                text: "The auto-update is paused.".into(),
                href: "/machine".into(),
            }],
            stale: !full,
        }
    }

    fn forge(full: bool) -> ForgePage {
        let some = |value: u64| full.then_some(value);
        let text = |value: &str| full.then(|| value.to_owned());
        ForgePage {
            url: "https://dl.rustcraft.dev".into(),
            reachable: full,
            channels: vec![ChannelView {
                name: "stable".into(),
                version: full.then(|| "0.28.0".into()),
                published_at: some(AT),
                signed: full,
                platforms: vec!["linux".into()],
                keeps: "forever".into(),
                releases: Vec::new(),
                withdrawn: Vec::new(),
            }],
            releases: vec![ReleaseView {
                version: "0.29.0-nightly.20261215".into(),
                channel: "nightly".into(),
                sha: SHA.into(),
                published_at: AT,
                bytes: 840,
                new_bytes: some(720),
                state: if full { "expiring" } else { "withdrawn" }.into(),
                expires_at: some(AT),
                platforms: vec!["windows".into()],
                protocol: full.then(|| ProtocolView {
                    id: 218,
                    hash: Some("0x1b9bec6e9ab5d655".into()),
                }),
                world_format: some(11),
                launcher: text("0.8"),
                notes: text("- A note."),
                downloads: vec![Download {
                    platform: "windows-x86_64".into(),
                    name: "rustcraft-nightly-windows-x86_64.zip".into(),
                    url: text(
                        "https://dl.rustcraft.dev/v1/files/ab/rustcraft-nightly-windows-x86_64.zip",
                    ),
                    size: 840,
                }],
            }],
            storage: Storage {
                bytes: some(50_000),
                blobs: some(1),
                stable_bytes: 840,
                nightly_bytes: 1_680,
                disk_free: some(5_000_000_000),
            },
            gc: Gc {
                last_run_at: some(AT),
                last_freed: some(123),
                next_at: some(AT),
            },
            next: full.then(|| NextRelease {
                main_version: Some("0.30.0".into()),
                released: vec!["0.29".into()],
                minor: "0.30".into(),
                major: Some("1.0".into()),
                patch: Some("0.29.1".into()),
                fragments: Some(vec![Fragment {
                    file: "2026-12-16-a.md".into(),
                    kind: "feature".into(),
                    area: "ui".into(),
                    protocol: true,
                    text: "A change.".into(),
                }]),
            }),
            runs: full.then(|| Runs {
                release: Some(BuildRun {
                    id: 1,
                    workflow: "release",
                    title: "Release v0.30 from 0.30.0-nightly.20261216".into(),
                    state: Some(State::Running),
                    sha: SHA.into(),
                    url: "https://github.com/rustcraft-dev/rustcraft/actions/runs/1".into(),
                    started_at: some(AT),
                    updated_at: some(AT),
                    jobs: vec![RunJob {
                        name: "forge".into(),
                        state: Some(State::Skipped),
                        started_at: None,
                        completed_at: None,
                        url: None,
                    }],
                }),
                nightly: None,
            }),
            nightly: full.then(|| NightlyState {
                paused: Some(false),
                idle: Some(Idle {
                    at: some(AT),
                    reason: None,
                    url: "https://github.com/rustcraft-dev/rustcraft/actions/runs/2".into(),
                }),
            }),
            protocols: full.then(|| vec![ProtocolCount { id: 218, games: 2 }]),
            stale: !full,
        }
    }

    fn services(full: bool) -> ServicesPage {
        let some = |value: u64| full.then_some(value);
        let text = |value: &str| full.then(|| value.to_owned());
        ServicesPage {
            timers: vec![TimerView {
                id: "backup",
                unit: "rustcraft-backup.timer".into(),
                what: "the hub's database and the worlds",
                state: if full { "active" } else { "missing" }.into(),
                last_at: some(AT),
                last_result: text("failure"),
                last_line: text("pg_dump: done"),
                next_at: some(AT),
            }],
            sites: vec![SiteView {
                id: "site",
                url: "https://rustcraft.dev",
                built_at: some(AT),
                commit: text(SHA),
                status: full.then_some(200),
            }],
            actions: vec![ActionView {
                id: "0123456789abcdef".into(),
                kind: "timer.run".into(),
                target: text("backup"),
                params: full.then(|| serde_json::json!({ "after_run": "1" })),
                state: if full { "done" } else { "queued" }.into(),
                by: "eztaah".into(),
                at: AT as i64,
                finished_at: full.then_some(AT as i64),
                line: text("started rustcraft-backup.service"),
            }],
            snapshot_at: some(AT),
            stale: !full,
            github_actions: full,
        }
    }

    fn json(value: &impl Serialize) -> String {
        serde_json::to_string(value).unwrap()
    }

    fn samples() -> String {
        let pair = |full: String, empty: String| format!("[\n\t{full},\n\t{empty}\n]");
        format!(
            "// Written by the hub's test admin_web::actions::samples (apps/hub/src/admin_web/actions.rs):\n\
             // UPDATE_HUB_SAMPLES=1 cargo test samples, in apps/hub. Never by hand. The answers of the\n\
             // hub as it serializes them, which the type-check of the admin holds against its types.\n\
             import type {{ ShipPage }} from './ship.ts';\n\
             import type {{ ForgePage }} from './forge.ts';\n\
             import type {{ ServicesPage }} from './services.ts';\n\
             import type {{ Action }} from './requests.ts';\n\n\
             export const ship = {} satisfies ShipPage[];\n\n\
             export const forge = {} satisfies ForgePage[];\n\n\
             export const services = {} satisfies ServicesPage[];\n\n\
             export const actions = {} satisfies Action[];\n",
            pair(json(&ship(true)), json(&ship(false))),
            pair(json(&forge(true)), json(&forge(false))),
            pair(json(&services(true)), json(&services(false))),
            pair(
                json(&services(true).actions[0]),
                json(&services(false).actions[0])
            ),
        )
    }

    #[test]
    fn the_admin_reads_the_answers_of_ship_and_machine_as_the_hub_writes_them() {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../web/admin/src/lib/api/hub-samples.ts");
        let written = samples();
        if std::env::var_os("UPDATE_HUB_SAMPLES").is_some() {
            std::fs::write(&path, &written).unwrap();
        }
        let kept = std::fs::read_to_string(&path).unwrap_or_default();
        assert!(
            kept == written,
            "{} differs from what the hub writes: run UPDATE_HUB_SAMPLES=1 cargo test samples in \
             apps/hub, then bun run check:admin in apps/web",
            path.display()
        );
    }
}
