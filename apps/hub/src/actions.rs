//! The actions an admin asks for from the web admin (`POST /v1/admin/requests`): each is a
//! [`Kind`] of a closed list, with a target of a closed list, and the word that confirms it when
//! it destroys something. Nothing here builds a command: the hub only says which entry of the
//! lists was asked.
//!
//! - The machine's ([`Runner::Vps`]): the hub leaves `request/action-<id>.json` in the update
//!   folder, the only place it writes to; `rustcraft-actions.path` starts the executor
//!   (`ops/systemd/rustcraft-actions.sh`, root), which checks the kind and the target against
//!   its own lists again, runs the fixed command of that entry, and writes `actions/<id>.json`.
//!   [`spawn_watch`] follows those files into the table `admin_actions`.
//! - GitHub's ([`Runner::GitHub`]): the hub calls GitHub's API with its token at once. Those of
//!   Ship › Releases dispatch `release.yml` (`release.start`, with the nightly it is made from
//!   and its summary in `params`) and `forge-channel.yml` (`forge.withdraw`, `forge.restore`),
//!   cancel or rerun a run, and disable or enable `nightly.yml` (`nightly.pause`,
//!   `nightly.resume`). `forge.promote` is gone: a stable release is numbered and has notes.
//!
//! Once a run of `release.yml` ends well, the hub runs Check on main (`check.start`: the push of
//! the workflow's token starts none, and the machine deploys on its deploy-ok) and asks the
//! machine to rebuild the sites, once per run ([`spawn_release_watch`]).
//!
//! Each request is audited (`admin_action_requested`), and each change of state is told on the
//! live feed (topic `actions`).

use std::{
    io,
    path::{Path, PathBuf},
    time::Duration,
};

use rand::Rng;
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::{
    audit,
    error::AppError,
    github::SendError,
    live::Topic,
    ship::{
        checks::State,
        forge::ProtocolView,
        releases::{self, BuildRun},
    },
    AppState,
};
use rustcraft_protocol::api::ErrorCode;

/// The folder of the executor's results, in the update folder.
pub const RESULTS_DIR: &str = "actions";
/// The prefix of a request's file in `request/`.
pub const REQUEST_PREFIX: &str = "action-";
/// The action of the audit log.
pub const AUDIT_ACTION: &str = "admin_action_requested";
/// A request the executor did not take within this is failed: it is not installed, or stopped.
pub const UNTAKEN_AFTER: Duration = Duration::from_secs(10 * 60);
/// An action still running this long after it was asked is failed: its executor died.
pub const STALE_AFTER: Duration = Duration::from_secs(3 * 3600);
/// The actions `GET /v1/admin/machine/services` lists.
pub const LISTED: i64 = 20;
/// A release asked this recently counts as building, while GitHub has not shown its run yet.
const RELEASE_STARTING: Duration = Duration::from_secs(5 * 60);
/// The longest summary of a release.
const SUMMARY_LENGTH: usize = 600;
/// A run of release.yml that ended well this recently, and not before, rebuilds the sites: not
/// the releases of before this hub watched.
const REBUILD_WITHIN: Duration = Duration::from_secs(12 * 3600);
/// How often the hub looks whether a release ended.
const RELEASE_WATCH_EVERY: Duration = Duration::from_secs(60);

/// Who runs an action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Runner {
    Vps,
    GitHub,
}

impl Runner {
    pub fn name(self) -> &'static str {
        match self {
            Runner::Vps => "vps",
            Runner::GitHub => "github",
        }
    }
}

/// A timer of the project that the executor may start, stop or run: `rustcraft-<id>.timer`
/// and `rustcraft-<id>.service`. The executor's list (`TIMERS` of `rustcraft-actions.sh`) is
/// the same, which a test checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimerInfo {
    pub id: &'static str,
    /// What it does, as the Services page says it.
    pub what: &'static str,
    /// Whether it has a timer: else it runs at boot only, and is never paused.
    pub timer: bool,
}

pub const TIMERS: &[TimerInfo] = &[
    TimerInfo {
        id: "autoupdate",
        what: "deploys each new stable version (or main, where AUTO_TRACK=main)",
        timer: true,
    },
    TimerInfo {
        id: "backup",
        what: "a dump of the hub's database, on this machine; the worlds are not backed up",
        timer: true,
    },
    TimerInfo {
        id: "forge-gc",
        what: "removes what no channel of the Forge keeps",
        timer: true,
    },
    TimerInfo {
        id: "web-update",
        what: "the game in the browser, play.rustcraft.dev",
        timer: true,
    },
    TimerInfo {
        id: "site-update",
        what: "builds rustcraft.dev again after a release or a push of the site",
        timer: true,
    },
    TimerInfo {
        id: "codebase",
        what: "the live figures of rustcraft.dev/code",
        timer: true,
    },
    TimerInfo {
        id: "docker-firewall",
        what: "keeps Docker's ports behind the firewall",
        timer: false,
    },
];

/// The sites the executor rebuilds from `apps/web`.
pub const REBUILT_SITES: &[&str] = &["site", "account", "status"];
/// The containers the executor may restart: never the hub, nor its database.
pub const RESTARTED_CONTAINERS: &[&str] = &["realm-agent"];
/// The hosts of the zone whose cache may be purged by prefix: those Cloudflare proxies and
/// caches.
pub const PURGED_HOSTS: &[&str] = &["rustcraft.dev", "dl.rustcraft.dev"];
/// The longest prefix of URL purged.
const PREFIX_LENGTH: usize = 200;

/// An action of the closed list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    AutoupdatePause,
    AutoupdateResume,
    TimerRun,
    TimerPause,
    TimerResume,
    SitesRebuild,
    ForgeGc,
    CachePurge,
    ContainerRestart,
    CheckRerun,
    CheckStart,
    NightlyStart,
    NightlyPause,
    NightlyResume,
    ReleaseStart,
    ReleaseCancel,
    ReleaseRerun,
    ForgeWithdraw,
    ForgeRestore,
}

impl Kind {
    pub const ALL: [Kind; 19] = [
        Kind::AutoupdatePause,
        Kind::AutoupdateResume,
        Kind::TimerRun,
        Kind::TimerPause,
        Kind::TimerResume,
        Kind::SitesRebuild,
        Kind::ForgeGc,
        Kind::CachePurge,
        Kind::ContainerRestart,
        Kind::CheckRerun,
        Kind::CheckStart,
        Kind::NightlyStart,
        Kind::NightlyPause,
        Kind::NightlyResume,
        Kind::ReleaseStart,
        Kind::ReleaseCancel,
        Kind::ReleaseRerun,
        Kind::ForgeWithdraw,
        Kind::ForgeRestore,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Kind::AutoupdatePause => "autoupdate.pause",
            Kind::AutoupdateResume => "autoupdate.resume",
            Kind::TimerRun => "timer.run",
            Kind::TimerPause => "timer.pause",
            Kind::TimerResume => "timer.resume",
            Kind::SitesRebuild => "sites.rebuild",
            Kind::ForgeGc => "forge.gc",
            Kind::CachePurge => "cache.purge",
            Kind::ContainerRestart => "container.restart",
            Kind::CheckRerun => "check.rerun",
            Kind::CheckStart => "check.start",
            Kind::NightlyStart => "nightly.start",
            Kind::NightlyPause => "nightly.pause",
            Kind::NightlyResume => "nightly.resume",
            Kind::ReleaseStart => "release.start",
            Kind::ReleaseCancel => "release.cancel",
            Kind::ReleaseRerun => "release.rerun",
            Kind::ForgeWithdraw => "forge.withdraw",
            Kind::ForgeRestore => "forge.restore",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }

    pub fn runner(self) -> Runner {
        match self {
            Kind::CheckRerun
            | Kind::CheckStart
            | Kind::NightlyStart
            | Kind::NightlyPause
            | Kind::NightlyResume
            | Kind::ReleaseStart
            | Kind::ReleaseCancel
            | Kind::ReleaseRerun
            | Kind::ForgeWithdraw
            | Kind::ForgeRestore => Runner::GitHub,
            _ => Runner::Vps,
        }
    }

    /// The kinds that may not run together: those of the same family (`timer.*`, `forge.*`…).
    pub fn family(self) -> &'static str {
        self.name().split('.').next().unwrap_or("")
    }

    /// The word an admin types to confirm it with `target`, when it destroys something or ships
    /// a release: for `release.start`, the version as it reads (`v0.30`).
    pub fn confirm_word(self, target: Option<&str>) -> Option<String> {
        let word = match self {
            Kind::ForgeGc if target == Some("run") => "gc",
            Kind::CachePurge => "purge",
            Kind::ContainerRestart => "restart",
            Kind::ForgeWithdraw => "withdraw",
            Kind::ForgeRestore => "restore",
            Kind::ReleaseCancel => "cancel",
            Kind::ReleaseStart => return target.map(releases::label),
            _ => return None,
        };
        Some(word.to_owned())
    }
}

/// The kind named `name`, or why not: an old admin may still send `forge.promote`.
pub fn parse_kind(name: &str) -> Result<Kind, AppError> {
    if name == "forge.promote" {
        return Err(refused(
            "forge.promote is gone: a stable release is made from a nightly with New release \
             (release.start), with its number and its notes. Reload the admin.",
        ));
    }
    Kind::parse(name).ok_or_else(|| {
        refused(format!(
            "Unknown kind {:?}: one of {}.",
            name.chars().take(40).collect::<String>(),
            Kind::ALL.map(Kind::name).join(", ")
        ))
    })
}

/// A release of the Forge, as a new release compares with it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Built {
    pub version: String,
    pub protocol: Option<ProtocolView>,
}

/// What a target may name besides the fixed lists: what the hub read last of GitHub and the
/// Forge.
#[derive(Clone, Debug, Default)]
pub struct Known {
    /// The runs of Check on `main` the Pipeline showed.
    pub check_runs: Vec<u64>,
    /// The nightlies in their channel, which a release may be made from.
    pub nightlies: Vec<Built>,
    /// The stable releases in their channel, which a patch follows.
    pub stables: Vec<Built>,
    /// The releases in a channel, which may be withdrawn.
    pub releases: Vec<String>,
    /// The releases withdrawn from a channel, which may be restored.
    pub withdrawn: Vec<String>,
    /// The versions released: the tags `v*` and the stable releases; none when GitHub did not
    /// tell the tags.
    pub released: Option<Vec<String>>,
    /// The runs of release.yml and nightly.yml going on, which may be cancelled.
    pub running: Vec<u64>,
    /// Those that ended badly, whose failed jobs may run again.
    pub failed: Vec<u64>,
    /// A run of release.yml goes on.
    pub release_building: bool,
}

/// What `release.start` takes besides its target, the version.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// The Forge's version of the nightly it is made from: `0.30.0-nightly.20261216`.
    #[serde(default)]
    pub nightly: Option<String>,
    /// The first lines of its page.
    #[serde(default)]
    pub summary: Option<String>,
}

fn refused(message: impl Into<String>) -> AppError {
    AppError::new(ErrorCode::InvalidRequest, message)
}

fn conflict(message: impl Into<String>) -> AppError {
    AppError::new(ErrorCode::InvalidRequest, message).with_status(axum::http::StatusCode::CONFLICT)
}

/// The target of `kind` once checked against its list, as the request file names it; refused
/// with why otherwise.
pub fn check_target(
    kind: Kind,
    target: Option<&str>,
    known: &Known,
) -> Result<Option<String>, AppError> {
    let target = target.map(str::trim).filter(|target| !target.is_empty());
    let one_of = |list: &[&str]| -> Result<Option<String>, AppError> {
        match target {
            Some(target) if list.contains(&target) => Ok(Some(target.to_owned())),
            _ => Err(refused(format!(
                "{} takes one of: {}.",
                kind.name(),
                list.join(", ")
            ))),
        }
    };
    let run_of = |list: &[u64], what: &str| -> Result<Option<String>, AppError> {
        match target.and_then(|target| target.parse::<u64>().ok()) {
            Some(run) if list.contains(&run) => Ok(Some(run.to_string())),
            _ => Err(refused(format!("{} takes the id of {what}.", kind.name()))),
        }
    };
    let version_of = |list: &[String], what: &str| -> Result<Option<String>, AppError> {
        match target {
            Some(version) if list.iter().any(|known| known == version) => {
                Ok(Some(version.to_owned()))
            }
            _ => Err(refused(format!("{} takes {what}.", kind.name()))),
        }
    };
    match kind {
        Kind::AutoupdatePause
        | Kind::AutoupdateResume
        | Kind::CheckStart
        | Kind::NightlyStart
        | Kind::NightlyPause
        | Kind::NightlyResume => match target {
            None => Ok(None),
            Some(_) => Err(refused(format!("{} takes no target.", kind.name()))),
        },
        Kind::TimerRun => one_of(&TIMERS.iter().map(|timer| timer.id).collect::<Vec<_>>()),
        Kind::TimerPause | Kind::TimerResume => one_of(
            &TIMERS
                .iter()
                // the auto-update pauses by its own pair, which the script reads
                .filter(|timer| timer.timer && timer.id != "autoupdate")
                .map(|timer| timer.id)
                .collect::<Vec<_>>(),
        ),
        Kind::SitesRebuild => one_of(&[REBUILT_SITES, &["all"]].concat()),
        Kind::ForgeGc => one_of(&["dry-run", "run"]),
        Kind::ContainerRestart => one_of(RESTARTED_CONTAINERS),
        Kind::CachePurge => match target {
            Some("all") => Ok(Some("all".to_owned())),
            Some(prefix) => purge_prefix(prefix).map(Some).ok_or_else(|| {
                refused(format!(
                    "cache.purge takes all, or a prefix of a URL of {}.",
                    PURGED_HOSTS.join(" or ")
                ))
            }),
            None => Err(refused("cache.purge takes all, or a prefix of a URL.")),
        },
        Kind::CheckRerun => run_of(&known.check_runs, "a run of Check the Pipeline shows"),
        Kind::ReleaseCancel => run_of(&known.running, "a build of a release or a nightly under way"),
        Kind::ReleaseRerun => run_of(&known.failed, "a build of a release or a nightly that failed"),
        Kind::ForgeWithdraw => {
            version_of(&known.releases, "a release a channel of the Forge lists")
        }
        Kind::ForgeRestore => version_of(&known.withdrawn, "a release withdrawn from a channel"),
        Kind::ReleaseStart => match target {
            Some(version) if release_number(version).is_some() => Ok(Some(version.to_owned())),
            _ => Err(refused(
                "release.start takes the version to release, written as it is tagged: 0.30 or 0.29.1.",
            )),
        },
    }
}

/// The numbers of a version to release, written as it is tagged: `0.30` (a minor) or `0.29.1`
/// (a patch); never `0.30.0`, `v0.30` or a pre-release.
pub fn release_number(version: &str) -> Option<(u64, u64, u64)> {
    let numbers = releases::numbers(version)?;
    (releases::written(numbers) == version).then_some(numbers)
}

/// What `kind` takes besides its target, once checked: only `release.start` takes any.
pub fn check_params(
    kind: Kind,
    target: Option<&str>,
    params: Option<&Params>,
    known: &Known,
) -> Result<Option<Params>, AppError> {
    if kind != Kind::ReleaseStart {
        return match params {
            None => Ok(None),
            Some(_) => Err(refused(format!("{} takes no params.", kind.name()))),
        };
    }
    let version = target.unwrap_or_default();
    let wanted = release_number(version)
        .ok_or_else(|| refused("release.start takes a version: 0.30 or 0.29.1."))?;
    let label = releases::label(version);
    let params = params.cloned().unwrap_or_default();
    let nightly_version = params.nightly.as_deref().map(str::trim).unwrap_or_default();
    let nightly = known
        .nightlies
        .iter()
        .find(|nightly| nightly.version == nightly_version)
        .ok_or_else(|| {
            refused("release.start takes params.nightly: a nightly the nightly channel of the Forge lists.")
        })?;
    let summary = params.summary.as_deref().map(str::trim).unwrap_or_default();
    if summary.is_empty() || summary.chars().count() > SUMMARY_LENGTH {
        return Err(refused(format!(
            "release.start takes params.summary: one to {SUMMARY_LENGTH} characters."
        )));
    }
    if summary.chars().any(|c| c.is_control() && c != '\n') {
        return Err(refused("The summary holds a control character."));
    }
    let released = known.released.as_ref().ok_or_else(|| {
        refused("GitHub did not tell the versions released: try again in a minute.")
    })?;
    let out: Vec<(u64, u64, u64)> = released
        .iter()
        .filter_map(|version| releases::numbers(version))
        .collect();
    if out.contains(&wanted) {
        return Err(conflict(format!("{label} is released already.")));
    }
    if out.iter().any(|done| *done > wanted) {
        return Err(refused(format!(
            "{label} is older than a version released already."
        )));
    }
    if wanted.2 > 0 {
        // a patch follows the newest stable of its line, and speaks its protocol
        let base = known
            .stables
            .iter()
            .filter_map(|stable| {
                let numbers = releases::numbers(&stable.version)?;
                (!stable.version.contains('-') && (numbers.0, numbers.1) == (wanted.0, wanted.1))
                    .then_some((numbers, stable))
            })
            .max_by_key(|(numbers, _)| *numbers)
            .map(|(_, stable)| stable)
            .ok_or_else(|| {
                refused(format!(
                    "No stable release of the line of {label} to patch: take a minor version."
                ))
            })?;
        match (&nightly.protocol, &base.protocol) {
            (Some(new), Some(old)) if new.same(old) => {}
            (Some(new), Some(old)) => {
                return Err(refused(format!(
                    "A patch cannot change the protocol ({} → {}): take a minor version.",
                    old.id, new.id
                )))
            }
            _ => {
                return Err(refused(format!(
                    "The protocol of {nightly_version} or of {} is unknown: a patch must keep it, take a minor version.",
                    releases::label(&base.version)
                )))
            }
        }
    }
    Ok(Some(Params {
        nightly: Some(nightly.version.clone()),
        summary: Some(summary.to_owned()),
    }))
}

/// A prefix of URL to purge, as Cloudflare takes it (`rustcraft.dev/wiki/`, no scheme): of one
/// of [`PURGED_HOSTS`], with the characters of a path only; none otherwise.
pub fn purge_prefix(text: &str) -> Option<String> {
    let text = text.strip_prefix("https://").unwrap_or(text);
    let (host, path) = text.split_once('/').unwrap_or((text, ""));
    let fine = text.len() <= PREFIX_LENGTH
        && PURGED_HOSTS.contains(&host)
        && !path.contains("..")
        && path
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'.' | b'_' | b'-' | b'~'));
    fine.then(|| format!("{host}/{path}"))
}

/// A request to the executor, as it is written to `request/action-<id>.json`.
#[derive(Debug, Serialize)]
struct RequestFile<'a> {
    id: &'a str,
    kind: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    target: Option<&'a str>,
    by: &'a str,
}

/// The executor's result, `actions/<id>.json`.
#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct ResultFile {
    pub state: String,
    #[serde(default)]
    pub line: Option<String>,
    #[serde(default)]
    pub finished_at: Option<u64>,
}

fn request_path(dir: &Path, id: &str) -> PathBuf {
    dir.join(crate::update::REQUEST_DIR)
        .join(format!("{REQUEST_PREFIX}{id}.json"))
}

/// Leaves the request, written aside then renamed, so that the executor never reads half of it.
fn write_request(dir: &Path, request: &RequestFile) -> io::Result<()> {
    let folder = dir.join(crate::update::REQUEST_DIR);
    let partial = folder.join(format!(".{REQUEST_PREFIX}{}.part", request.id));
    std::fs::write(&partial, serde_json::to_vec(request)?)?;
    std::fs::rename(&partial, request_path(dir, request.id))
}

/// The executor's result of `id`; none before it wrote one.
pub fn read_result(dir: &Path, id: &str) -> Option<ResultFile> {
    let bytes = std::fs::read(dir.join(RESULTS_DIR).join(format!("{id}.json"))).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// A body of `POST /v1/admin/requests`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    pub kind: String,
    #[serde(default)]
    pub target: Option<String>,
    /// Only `release.start`'s: `{"nightly", "summary"}`.
    #[serde(default)]
    pub params: Option<Params>,
    #[serde(default)]
    pub confirm: Option<String>,
}

/// What a run of the Releases page allows: cancelled while it runs, rerun once it failed.
fn runs_known(runs: impl Iterator<Item = BuildRun>, known: &mut Known) {
    for run in runs {
        match run.state {
            Some(State::Running) => known.running.push(run.id),
            Some(State::Failure | State::Cancelled) => known.failed.push(run.id),
            _ => {}
        }
    }
}

/// What GitHub and the Forge know of the targets now, as the Ship pages read them.
async fn known(state: &AppState) -> Known {
    let (runs, (forge, _), read) = tokio::join!(
        state.ship.known_check_runs(),
        state.ship.forge(),
        state.ship.releases(&state.github)
    );
    let listed = |withdrawn: bool| {
        forge
            .releases
            .iter()
            .filter(move |release| (release.state == "withdrawn") == withdrawn)
    };
    let built = |release: &crate::ship::forge::ReleaseView| Built {
        version: release.version.clone(),
        protocol: release.protocol.clone(),
    };
    let mut known = Known {
        check_runs: runs.iter().map(|run| run.id).collect(),
        nightlies: listed(false)
            .filter(|release| release.channel == "nightly")
            .map(built)
            .collect(),
        stables: listed(false)
            .filter(|release| release.channel == "stable")
            .map(built)
            .collect(),
        releases: listed(false)
            .map(|release| release.version.clone())
            .collect(),
        withdrawn: listed(true)
            .map(|release| release.version.clone())
            .collect(),
        released: read.released.clone().map(|mut released| {
            // a stable of the Forge is released, tagged or not
            released.extend(
                forge
                    .releases
                    .iter()
                    .filter(|release| release.channel == "stable" && !release.version.contains('-'))
                    .map(|release| release.version.clone()),
            );
            released
        }),
        release_building: read.release_runs.iter().flatten().any(BuildRun::running),
        ..Known::default()
    };
    runs_known(
        read.release_runs
            .clone()
            .into_iter()
            .flatten()
            .chain(read.nightly_run.clone()),
        &mut known,
    );
    known
}

/// The call to GitHub's API of an action it runs: its method, its path and its body.
fn github_call(
    kind: Kind,
    target: Option<&str>,
    params: Option<&Params>,
) -> (reqwest::Method, String, serde_json::Value) {
    let post = |path: String, body: serde_json::Value| (reqwest::Method::POST, path, body);
    let dispatch = |workflow: &str, inputs: serde_json::Value| {
        post(
            format!("actions/workflows/{workflow}/dispatches"),
            json!({ "ref": "main", "inputs": inputs }),
        )
    };
    let target = target.unwrap_or_default();
    match kind {
        Kind::CheckRerun | Kind::ReleaseRerun => post(
            format!("actions/runs/{target}/rerun-failed-jobs"),
            json!({}),
        ),
        Kind::ReleaseCancel => post(format!("actions/runs/{target}/cancel"), json!({})),
        // the whole of Check on main, as a push would: a push of the workflow's token starts
        // none, and the machine deploys on its deploy-ok
        Kind::CheckStart => dispatch("check.yml", json!({})),
        Kind::NightlyPause => (
            reqwest::Method::PUT,
            "actions/workflows/nightly.yml/disable".into(),
            json!({}),
        ),
        Kind::NightlyResume => (
            reqwest::Method::PUT,
            "actions/workflows/nightly.yml/enable".into(),
            json!({}),
        ),
        Kind::ReleaseStart => {
            let params = params.cloned().unwrap_or_default();
            dispatch(
                "release.yml",
                json!({
                    "nightly": params.nightly.unwrap_or_default(),
                    "version": target,
                    "summary": params.summary.unwrap_or_default(),
                }),
            )
        }
        Kind::ForgeRestore => dispatch(
            "forge-channel.yml",
            json!({ "action": "restore", "version": target }),
        ),
        Kind::ForgeWithdraw => dispatch(
            "forge-channel.yml",
            json!({ "action": "withdraw", "version": target }),
        ),
        // the rest runs on the machine
        _ => dispatch("nightly.yml", json!({})),
    }
}

/// Whether an action of the machine of `family` runs already.
async fn vps_busy(state: &AppState, family: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM admin_actions WHERE runner = 'vps' \
         AND state IN ('queued', 'running') AND split_part(kind, '.', 1) = $1 \
         AND at > now() - make_interval(secs => $2))",
    )
    .bind(family)
    .bind(STALE_AFTER.as_secs_f64())
    .fetch_one(&state.db)
    .await
}

fn new_id() -> String {
    let mut bytes = [0u8; 8];
    rand::rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

/// Who asked for an action: an admin, or the hub itself.
struct Asker<'a> {
    account_id: Option<Uuid>,
    by: &'a str,
    actor: &'a str,
}

/// The row of an action and its line of the audit log.
#[allow(clippy::too_many_arguments)]
async fn record(
    state: &AppState,
    id: &str,
    kind: Kind,
    target: Option<&str>,
    params: Option<serde_json::Value>,
    row_state: &str,
    line: Option<&str>,
    asker: &Asker<'_>,
) -> Result<(), AppError> {
    let mut tx = state.db.begin().await?;
    sqlx::query(
        "INSERT INTO admin_actions (id, kind, target, params, runner, state, account_id, by_name, \
             line, finished_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, \
             CASE WHEN $6 IN ('done', 'failed') THEN now() END)",
    )
    .bind(id)
    .bind(kind.name())
    .bind(target)
    .bind(&params)
    .bind(kind.runner().name())
    .bind(row_state)
    .bind(asker.account_id)
    .bind(asker.by)
    .bind(line)
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        asker.actor,
        AUDIT_ACTION,
        asker.account_id,
        json!({ "id": id, "kind": kind.name(), "target": target, "params": params }),
    )
    .await?;
    tx.commit().await?;
    tracing::info!(%id, kind = kind.name(), target, by = asker.by, "an action was asked");
    state.notify(Topic::Actions);
    Ok(())
}

/// Leaves a request for the machine's executor and records it.
async fn ask_machine(
    state: &AppState,
    kind: Kind,
    target: Option<&str>,
    params: Option<serde_json::Value>,
    asker: &Asker<'_>,
) -> Result<String, AppError> {
    let updates = crate::update::updates(state)?;
    if vps_busy(state, kind.family()).await? {
        return Err(conflict(format!(
            "An action of {} runs already: wait for its end.",
            kind.family()
        )));
    }
    let id = new_id();
    write_request(
        updates.dir(),
        &RequestFile {
            id: &id,
            kind: kind.name(),
            target,
            by: asker.by,
        },
    )
    .map_err(|error| {
        tracing::error!(%error, "cannot write the action's request");
        AppError::new(
            ErrorCode::Internal,
            "Something went wrong on rustcraft's side.",
        )
    })?;
    record(state, &id, kind, target, params, "queued", None, asker).await?;
    Ok(id)
}

/// Asks for `ask` as the admin `account_id` named `by` (`actor` in the audit log): the id of
/// the action.
pub async fn ask(
    state: &AppState,
    ask: Ask,
    account_id: Uuid,
    by: &str,
    actor: &str,
) -> Result<String, AppError> {
    let kind = parse_kind(ask.kind.trim())?;
    if kind.runner() == Runner::GitHub && !state.github.has_token() {
        return Err(AppError::new(
            ErrorCode::Internal,
            "The hub has no GitHub token: the actions GitHub runs are closed (apps/hub/README.md, \"The web admin's actions\").",
        )
        .with_status(axum::http::StatusCode::SERVICE_UNAVAILABLE));
    }
    let known = if kind.runner() == Runner::GitHub {
        known(state).await
    } else {
        Known::default()
    };
    let target = check_target(kind, ask.target.as_deref(), &known)?;
    let params = check_params(kind, target.as_deref(), ask.params.as_ref(), &known)?;
    if kind == Kind::ReleaseStart {
        // one release at a time: the one GitHub runs, or one asked a moment ago it does not show yet
        let asked: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM admin_actions WHERE kind = 'release.start' \
             AND state = 'done' AND at > now() - make_interval(secs => $1))",
        )
        .bind(RELEASE_STARTING.as_secs_f64())
        .fetch_one(&state.db)
        .await?;
        if known.release_building || asked {
            return Err(conflict(
                "A release is building already: one at a time. Wait for its end, or cancel it.",
            ));
        }
    }
    if let Some(word) = kind.confirm_word(target.as_deref()) {
        if ask.confirm.as_deref().map(str::trim) != Some(word.as_str()) {
            return Err(refused(format!("Type “{word}” to confirm.")));
        }
    }
    let params_json = params
        .as_ref()
        .map(|params| serde_json::to_value(params).unwrap_or_default());
    let asker = Asker {
        account_id: Some(account_id),
        by,
        actor,
    };
    if kind.runner() == Runner::Vps {
        return ask_machine(state, kind, target.as_deref(), params_json, &asker).await;
    }
    let id = new_id();
    let (method, path, body) = github_call(kind, target.as_deref(), params.as_ref());
    let (row_state, line, result) = match state.github.send(method, &path, body).await {
        Ok(()) => ("done", "GitHub took it.".to_owned(), Ok(())),
        Err(SendError::NoToken) => unreachable!("checked above"),
        Err(SendError::Failed(message)) => ("failed", message.clone(), Err(message)),
    };
    record(
        state,
        &id,
        kind,
        target.as_deref(),
        params_json,
        row_state,
        Some(&line),
        &asker,
    )
    .await?;
    // the runs and the channels changed: the next read asks again
    state.ship.forget().await;
    match result {
        Ok(()) => Ok(id),
        Err(message) => Err(AppError::new(ErrorCode::Internal, message)
            .with_status(axum::http::StatusCode::BAD_GATEWAY)),
    }
}

/// The run of release.yml whose success rebuilds the sites and runs Check now: one that ended
/// well within [`REBUILD_WITHIN`] of `now`, and not a try on the Forge's `test/`.
pub fn rebuild_due(run: &BuildRun, now: u64) -> bool {
    run.workflow == "release"
        && run.state == Some(State::Success)
        && !run.title.contains("(try")
        && run
            .updated_at
            .is_some_and(|at| now.saturating_sub(at) < REBUILD_WITHIN.as_secs())
}

/// The tries of an action the hub asks for itself after a run before it gives up.
const AFTER_RUN_TRIES: i64 = 3;

/// Whether the hub still has to ask `kind` after the run `run_id`: never asked, or failed fewer
/// than [`AFTER_RUN_TRIES`] times.
async fn due_after(state: &AppState, kind: Kind, run_id: &str) -> Result<bool, sqlx::Error> {
    let (held, failed): (bool, i64) = sqlx::query_as(
        "SELECT COALESCE(bool_or(state <> 'failed'), false), count(*) FILTER (WHERE state = 'failed') \
         FROM admin_actions WHERE kind = $1 AND params ->> 'after_run' = $2",
    )
    .bind(kind.name())
    .bind(run_id)
    .fetch_one(&state.db)
    .await?;
    Ok(!held && failed < AFTER_RUN_TRIES)
}

/// One look of [`spawn_release_watch`]: after a release that ended well, once per run, the hub
/// asks GitHub to run Check on main (the push of the commit `release:` by the workflow's token
/// started none, and the machine deploys on its deploy-ok) and the machine to rebuild the sites
/// (the download page lists the new stable). The ids of the actions asked.
pub async fn after_release(state: &AppState) -> Result<Vec<String>, AppError> {
    let read = state.ship.releases(&state.github).await;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let Some(run) = read.release_run().filter(|run| rebuild_due(run, now)) else {
        return Ok(Vec::new());
    };
    let run_id = run.id.to_string();
    let params = json!({ "after_run": run_id });
    let asker = Asker {
        account_id: None,
        by: "hub",
        actor: "hub",
    };
    let mut asked = Vec::new();
    if state.github.has_token() && due_after(state, Kind::CheckStart, &run_id).await? {
        let id = new_id();
        let (method, path, body) = github_call(Kind::CheckStart, None, None);
        let (row_state, line) = match state.github.send(method, &path, body).await {
            Ok(()) => ("done", "GitHub took it.".to_owned()),
            Err(SendError::NoToken) => ("failed", "The hub has no GitHub token.".to_owned()),
            Err(SendError::Failed(message)) => ("failed", message),
        };
        record(
            state,
            &id,
            Kind::CheckStart,
            None,
            Some(params.clone()),
            row_state,
            Some(&line),
            &asker,
        )
        .await?;
        asked.push(id);
    }
    // a rebuild under way waits: the next look asks
    if state.updates.is_some()
        && due_after(state, Kind::SitesRebuild, &run_id).await?
        && !vps_busy(state, Kind::SitesRebuild.family()).await?
    {
        let id = ask_machine(state, Kind::SitesRebuild, Some("all"), Some(params), &asker).await?;
        asked.push(id);
    }
    if !asked.is_empty() {
        tracing::info!(run = %run.id, "a release was published: Check runs on main, the sites are rebuilt");
    }
    Ok(asked)
}

/// Runs Check and rebuilds the sites after each release that ends well ([`after_release`]),
/// when the hub can read GitHub.
pub fn spawn_release_watch(state: AppState) {
    if !state.github.online() {
        return;
    }
    tokio::spawn(async move {
        let mut ticks = tokio::time::interval(RELEASE_WATCH_EVERY);
        loop {
            ticks.tick().await;
            if let Err(error) = after_release(&state).await {
                tracing::warn!(?error, "cannot follow a release that ended");
            }
        }
    });
}

/// An action, as `GET /v1/admin/machine/services` lists it.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct ActionView {
    pub id: String,
    pub kind: String,
    pub target: Option<String>,
    /// What it took besides its target (`release.start`'s nightly and summary).
    pub params: Option<serde_json::Value>,
    pub state: String,
    pub by: String,
    pub at: i64,
    pub finished_at: Option<i64>,
    pub line: Option<String>,
}

/// The last [`LISTED`] actions, newest first.
pub async fn recent(db: &sqlx::PgPool) -> Result<Vec<ActionView>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, kind, target, params, state, by_name AS by, \
             extract(epoch FROM at)::bigint AS at, \
             extract(epoch FROM finished_at)::bigint AS finished_at, line \
         FROM admin_actions ORDER BY at DESC, id LIMIT $1",
    )
    .bind(LISTED)
    .fetch_all(db)
    .await
}

/// How often the executor's results are read.
const WATCH_EVERY: Duration = Duration::from_secs(3);

/// Follows the actions of the machine that have not ended: their result files into the table,
/// a request the executor never took, or an action whose executor died, as failed. Tells the
/// topic `actions` at each change.
pub fn spawn_watch(state: AppState) {
    let Some(updates) = state.updates.clone() else {
        return;
    };
    tokio::spawn(async move {
        let mut ticks = tokio::time::interval(WATCH_EVERY);
        loop {
            ticks.tick().await;
            match watch_once(&state, updates.dir()).await {
                Ok(true) => state.notify(Topic::Actions),
                Ok(false) => {}
                Err(error) => tracing::warn!(%error, "cannot follow the actions"),
            }
        }
    });
}

/// One look of [`spawn_watch`]: whether an action changed.
pub async fn watch_once(state: &AppState, dir: &Path) -> Result<bool, sqlx::Error> {
    let open: Vec<(String, String, Option<String>, i64)> = sqlx::query_as(
        "SELECT id, state, line, extract(epoch FROM now() - at)::bigint FROM admin_actions \
         WHERE runner = 'vps' AND state IN ('queued', 'running')",
    )
    .fetch_all(&state.db)
    .await?;
    let mut changed = false;
    for (id, was, line, age) in open {
        let age = u64::try_from(age).unwrap_or(0);
        let next = match read_result(dir, &id) {
            Some(result)
                if ["queued", "running", "done", "failed"].contains(&result.state.as_str()) =>
            {
                Some((result.state, result.line))
            }
            _ if age > STALE_AFTER.as_secs() => Some((
                "failed".to_owned(),
                Some("The machine's executor never ended it.".to_owned()),
            )),
            _ if age > UNTAKEN_AFTER.as_secs() && request_path(dir, &id).exists() => Some((
                "failed".to_owned(),
                Some(
                    "The machine's executor did not take it: is rustcraft-actions.path installed?"
                        .to_owned(),
                ),
            )),
            _ => None,
        };
        let Some((next, next_line)) = next else {
            continue;
        };
        if next == was && next_line == line {
            continue;
        }
        sqlx::query(
            "UPDATE admin_actions SET state = $2, line = $3, \
                 finished_at = CASE WHEN $2 IN ('done', 'failed') THEN now() END \
             WHERE id = $1",
        )
        .bind(&id)
        .bind(&next)
        .bind(next_line.map(|line| line.chars().take(500).collect::<String>()))
        .execute(&state.db)
        .await?;
        changed = true;
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_reads_back_from_its_name() {
        for kind in Kind::ALL {
            assert_eq!(Kind::parse(kind.name()), Some(kind));
        }
        assert_eq!(Kind::parse("timer.run;reboot"), None);
        assert_eq!(Kind::parse(""), None);
    }

    #[test]
    fn a_target_off_its_list_is_refused() {
        let known = Known::default();
        assert!(check_target(Kind::TimerRun, Some("backup"), &known).is_ok());
        assert!(check_target(Kind::TimerRun, Some("ssh"), &known).is_err());
        assert!(check_target(Kind::TimerRun, Some("backup; reboot"), &known).is_err());
        assert!(check_target(Kind::TimerRun, None, &known).is_err());
        // the auto-update has its own pair, a service without a timer none
        assert!(check_target(Kind::TimerPause, Some("autoupdate"), &known).is_err());
        assert!(check_target(Kind::TimerPause, Some("docker-firewall"), &known).is_err());
        assert!(check_target(Kind::AutoupdatePause, Some("x"), &known).is_err());
        assert!(check_target(Kind::ContainerRestart, Some("hub"), &known).is_err());
        assert!(check_target(Kind::ContainerRestart, Some("db"), &known).is_err());
        assert!(check_target(Kind::SitesRebuild, Some("all"), &known).is_ok());
        assert!(check_target(Kind::SitesRebuild, Some("admin"), &known).is_err());
    }

    fn built(version: &str, protocol: Option<(u64, &str)>) -> Built {
        Built {
            version: version.into(),
            protocol: protocol.map(|(id, hash)| ProtocolView {
                id,
                hash: Some(hash.into()),
            }),
        }
    }

    const NIGHTLY: &str = "0.30.0-nightly.20261216";

    fn known() -> Known {
        Known {
            check_runs: vec![42],
            nightlies: vec![
                built(NIGHTLY, Some((218, "0xnew"))),
                built("0.29.0-nightly.20261215", Some((213, "0xold"))),
            ],
            stables: vec![built("0.29.0", Some((213, "0xold")))],
            releases: vec![NIGHTLY.into(), "0.29.0".into()],
            withdrawn: vec!["0.28.0".into()],
            released: Some(vec!["0.28".into(), "0.29".into()]),
            running: vec![7],
            failed: vec![8],
            release_building: false,
        }
    }

    fn params(nightly: &str, summary: &str) -> Params {
        Params {
            nightly: Some(nightly.into()),
            summary: Some(summary.into()),
        }
    }

    #[test]
    fn github_targets_are_those_the_hub_read() {
        let known = known();
        assert_eq!(
            check_target(Kind::CheckRerun, Some("42"), &known)
                .unwrap()
                .as_deref(),
            Some("42")
        );
        assert!(check_target(Kind::CheckRerun, Some("43"), &known).is_err());
        assert!(check_target(Kind::ForgeWithdraw, Some("0.29.0"), &known).is_ok());
        assert!(check_target(Kind::ForgeWithdraw, Some("0.28.0"), &known).is_err());
        // only a withdrawn release comes back
        assert!(check_target(Kind::ForgeRestore, Some("0.28.0"), &known).is_ok());
        assert!(check_target(Kind::ForgeRestore, Some("0.29.0"), &known).is_err());
        // a build is cancelled while it runs, rerun once it failed
        assert!(check_target(Kind::ReleaseCancel, Some("7"), &known).is_ok());
        assert!(check_target(Kind::ReleaseCancel, Some("8"), &known).is_err());
        assert!(check_target(Kind::ReleaseRerun, Some("8"), &known).is_ok());
        assert!(check_target(Kind::ReleaseRerun, Some("42"), &known).is_err());
        assert!(check_target(Kind::NightlyPause, Some("x"), &known).is_err());
        assert!(check_target(Kind::NightlyResume, None, &known).is_ok());
    }

    #[test]
    fn an_old_admin_asking_to_promote_is_told_what_replaced_it() {
        let error = parse_kind("forge.promote").unwrap_err();
        assert!(error.message.contains("release.start"));
        assert!(parse_kind("release.start").is_ok());
        assert!(parse_kind("release.start;x").is_err());
    }

    #[test]
    fn a_release_is_numbered_as_it_is_tagged() {
        let known = known();
        for good in ["0.30", "0.29.1"] {
            assert!(
                check_target(Kind::ReleaseStart, Some(good), &known).is_ok(),
                "{good}"
            );
        }
        for bad in ["0.30.0", "v0.30", "0.30-rc.1", "latest", "0.30;x", ""] {
            assert!(
                check_target(Kind::ReleaseStart, Some(bad), &known).is_err(),
                "{bad}"
            );
        }
    }

    #[test]
    fn a_release_takes_a_nightly_of_its_channel_and_a_summary() {
        let known = known();
        let ok = |version: &str, params: &Params| {
            check_params(Kind::ReleaseStart, Some(version), Some(params), &known)
        };
        let made = ok("0.30", &params(NIGHTLY, "  Portals to the other worlds.  "))
            .unwrap()
            .unwrap();
        assert_eq!(made.nightly.as_deref(), Some(NIGHTLY));
        assert_eq!(
            made.summary.as_deref(),
            Some("Portals to the other worlds.")
        );
        assert!(ok("0.30", &params("0.29.0", "x")).is_err());
        assert!(ok("0.30", &params("0.31.0-nightly.1", "x")).is_err());
        assert!(ok("0.30", &params(NIGHTLY, "   ")).is_err());
        assert!(ok("0.30", &params(NIGHTLY, &"x".repeat(SUMMARY_LENGTH + 1))).is_err());
        assert!(ok("0.30", &params(NIGHTLY, "a\u{1b}[31m")).is_err());
        assert!(ok("0.30", &params(NIGHTLY, "two\nlines")).is_ok());
        assert!(check_params(Kind::ReleaseStart, Some("0.30"), None, &known).is_err());
        // no other kind takes params
        assert!(check_params(
            Kind::ForgeWithdraw,
            Some("0.29.0"),
            Some(&params(NIGHTLY, "x")),
            &known
        )
        .is_err());
        assert_eq!(
            check_params(Kind::ForgeWithdraw, Some("0.29.0"), None, &known).unwrap(),
            None
        );
    }

    #[test]
    fn a_number_released_already_or_older_is_refused() {
        let known = known();
        let asked = |version: &str| {
            check_params(
                Kind::ReleaseStart,
                Some(version),
                Some(&params(NIGHTLY, "x")),
                &known,
            )
        };
        assert!(asked("0.29").is_err());
        assert!(asked("0.28").is_err());
        assert!(asked("0.28.1").is_err());
        assert!(asked("0.30").is_ok());
        // a stable of the Forge counts, tagged or not
        let mut untagged = known.clone();
        untagged.released = Some(vec!["0.30".into()]);
        assert!(check_params(
            Kind::ReleaseStart,
            Some("0.30"),
            Some(&params(NIGHTLY, "x")),
            &untagged
        )
        .is_err());
        // without the tags, nothing can be told new
        let mut silent = known.clone();
        silent.released = None;
        assert!(check_params(
            Kind::ReleaseStart,
            Some("0.31"),
            Some(&params(NIGHTLY, "x")),
            &silent
        )
        .is_err());
    }

    #[test]
    fn a_patch_that_changes_the_protocol_is_refused() {
        let known = known();
        let patch = |nightly: &str| {
            check_params(
                Kind::ReleaseStart,
                Some("0.29.1"),
                Some(&params(nightly, "x")),
                &known,
            )
        };
        // the newest nightly speaks another protocol than 0.29: refused; the one before does not
        assert!(patch(NIGHTLY).is_err());
        assert!(patch("0.29.0-nightly.20261215").is_ok());
        // a minor may change it
        assert!(check_params(
            Kind::ReleaseStart,
            Some("0.30"),
            Some(&params(NIGHTLY, "x")),
            &known
        )
        .is_ok());
        // an unknown protocol cannot be told the same
        let mut unknown = known.clone();
        unknown.nightlies[1].protocol = None;
        assert!(check_params(
            Kind::ReleaseStart,
            Some("0.29.1"),
            Some(&params("0.29.0-nightly.20261215", "x")),
            &unknown
        )
        .is_err());
        // a patch of a line with no stable
        assert!(check_params(
            Kind::ReleaseStart,
            Some("0.31.1"),
            Some(&params("0.29.0-nightly.20261215", "x")),
            &known
        )
        .is_err());
    }

    #[test]
    fn each_action_of_github_calls_its_own_endpoint() {
        let made = params(NIGHTLY, "The summary.");
        let (method, path, body) = github_call(Kind::ReleaseStart, Some("0.30"), Some(&made));
        assert_eq!(method, reqwest::Method::POST);
        assert!(path.ends_with("release.yml/dispatches"));
        assert_eq!(body["ref"], "main");
        assert_eq!(body["inputs"]["version"], "0.30");
        assert_eq!(body["inputs"]["nightly"], NIGHTLY);
        assert_eq!(body["inputs"]["summary"], "The summary.");
        let (_, path, body) = github_call(Kind::ForgeRestore, Some("0.28.0"), None);
        assert!(path.ends_with("forge-channel.yml/dispatches"));
        assert_eq!(body["inputs"]["action"], "restore");
        assert_eq!(body["inputs"]["version"], "0.28.0");
        let (_, path, body) = github_call(Kind::ForgeWithdraw, Some("0.29.0"), None);
        assert_eq!(body["inputs"]["action"], "withdraw");
        assert!(path.ends_with("forge-channel.yml/dispatches"));
        let (method, path, _) = github_call(Kind::ReleaseCancel, Some("7"), None);
        assert_eq!(
            (method, path.as_str()),
            (reqwest::Method::POST, "actions/runs/7/cancel")
        );
        let (_, path, _) = github_call(Kind::ReleaseRerun, Some("8"), None);
        assert_eq!(path, "actions/runs/8/rerun-failed-jobs");
        // pausing the nightly disables its workflow, by PUT
        let (method, pause, _) = github_call(Kind::NightlyPause, None, None);
        let (_, resume, _) = github_call(Kind::NightlyResume, None, None);
        assert_eq!(method, reqwest::Method::PUT);
        assert!(pause.ends_with("nightly.yml/disable"));
        assert!(resume.ends_with("nightly.yml/enable"));
        // every kind of GitHub calls somewhere of its own
        let mut calls: Vec<String> = Kind::ALL
            .into_iter()
            .filter(|kind| kind.runner() == Runner::GitHub)
            .map(|kind| {
                let (method, path, body) = github_call(kind, Some("1"), Some(&made));
                format!("{method} {path} {}", body["inputs"]["action"])
            })
            .collect();
        let count = calls.len();
        calls.sort();
        calls.dedup();
        // check.rerun and release.rerun share the endpoint of a rerun
        assert_eq!(calls.len(), count - 1);
        // Check runs on main, whole, as a push would
        let (_, path, body) = github_call(Kind::CheckStart, None, None);
        assert!(path.ends_with("check.yml/dispatches"));
        assert_eq!(body["ref"], "main");
    }

    fn run(state: Option<State>, updated_at: u64) -> BuildRun {
        BuildRun {
            id: 9,
            workflow: "release",
            title: "Release v0.30".into(),
            state,
            sha: "abc".into(),
            url: "https://ci".into(),
            started_at: None,
            updated_at: Some(updated_at),
            jobs: Vec::new(),
        }
    }

    #[test]
    fn only_a_release_that_just_ended_well_rebuilds_the_sites() {
        let now = 10 * 86_400;
        assert!(rebuild_due(&run(Some(State::Success), now - 60), now));
        assert!(!rebuild_due(&run(Some(State::Failure), now - 60), now));
        assert!(!rebuild_due(&run(Some(State::Running), now - 60), now));
        // one of before the hub watched
        assert!(!rebuild_due(
            &run(Some(State::Success), now - 3 * 86_400),
            now
        ));
        let mut nightly = run(Some(State::Success), now - 60);
        nightly.workflow = "nightly";
        assert!(!rebuild_due(&nightly, now));
        // a try on the Forge's test/ publishes nothing players see
        let mut tried = run(Some(State::Success), now - 60);
        tried.title = "Release v0.30 from 0.30.0-nightly.20261216 (try on test/)".into();
        assert!(!rebuild_due(&tried, now));
    }

    #[test]
    fn the_table_of_actions_takes_their_params() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations");
        let added = std::fs::read_dir(dir)
            .unwrap()
            .filter_map(Result::ok)
            .map(|entry| std::fs::read_to_string(entry.path()).unwrap_or_default())
            .any(|sql| sql.contains("ALTER TABLE admin_actions ADD COLUMN params jsonb"));
        assert!(
            added,
            "no migration adds admin_actions.params, which ask() writes"
        );
    }

    #[test]
    fn only_a_path_of_a_cached_host_is_purged() {
        assert_eq!(
            purge_prefix("https://rustcraft.dev/wiki/").as_deref(),
            Some("rustcraft.dev/wiki/")
        );
        assert_eq!(
            purge_prefix("dl.rustcraft.dev/v1/").as_deref(),
            Some("dl.rustcraft.dev/v1/")
        );
        assert_eq!(
            purge_prefix("rustcraft.dev").as_deref(),
            Some("rustcraft.dev/")
        );
        assert_eq!(purge_prefix("example.com/"), None);
        assert_eq!(purge_prefix("hub.rustcraft.dev/"), None);
        assert_eq!(purge_prefix("rustcraft.dev/a b"), None);
        assert_eq!(purge_prefix("rustcraft.dev/$(reboot)"), None);
        assert_eq!(purge_prefix("rustcraft.dev/../x"), None);
    }

    #[test]
    fn what_destroys_asks_for_its_word() {
        assert_eq!(Kind::ForgeGc.confirm_word(Some("dry-run")), None);
        assert!(Kind::ForgeGc.confirm_word(Some("run")).is_some());
        assert!(Kind::CachePurge.confirm_word(Some("all")).is_some());
        for kind in [Kind::ForgeWithdraw, Kind::ForgeRestore, Kind::ReleaseCancel] {
            assert!(
                kind.confirm_word(Some("0.29.0")).is_some(),
                "{}",
                kind.name()
            );
        }
        assert_eq!(Kind::TimerRun.confirm_word(Some("backup")), None);
        assert_eq!(Kind::NightlyPause.confirm_word(None), None);
        // a release is confirmed by its version as it reads
        assert_eq!(
            Kind::ReleaseStart.confirm_word(Some("0.30")),
            Some(releases::label("0.30"))
        );
        assert_ne!(
            Kind::ReleaseStart.confirm_word(Some("0.30")),
            Kind::ReleaseStart.confirm_word(Some("0.29.1"))
        );
    }

    /// The executor's lists, as `rustcraft-actions.sh` writes them: `NAME=(a b c)`.
    fn script_list(script: &str, name: &str) -> Vec<String> {
        let start = script
            .find(&format!("\n{name}=("))
            .unwrap_or_else(|| panic!("rustcraft-actions.sh has no {name}"));
        let rest = &script[start + name.len() + 3..];
        rest[..rest.find(')').unwrap()]
            .split_whitespace()
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn the_executor_has_the_same_lists_as_the_hub() {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ops/systemd/rustcraft-actions.sh");
        let script = std::fs::read_to_string(path).expect("the executor is in the checkout");
        let vps: Vec<String> = Kind::ALL
            .into_iter()
            .filter(|kind| kind.runner() == Runner::Vps)
            .map(|kind| kind.name().to_owned())
            .collect();
        assert_eq!(script_list(&script, "KINDS"), vps);
        let timers: Vec<String> = TIMERS.iter().map(|timer| timer.id.to_owned()).collect();
        assert_eq!(script_list(&script, "TIMERS"), timers);
        let paused: Vec<String> = TIMERS
            .iter()
            .filter(|timer| timer.timer && timer.id != "autoupdate")
            .map(|timer| timer.id.to_owned())
            .collect();
        assert_eq!(script_list(&script, "PAUSABLE"), paused);
        assert_eq!(script_list(&script, "SITES"), REBUILT_SITES);
        assert_eq!(script_list(&script, "CONTAINERS"), RESTARTED_CONTAINERS);
        assert_eq!(script_list(&script, "PURGED_HOSTS"), PURGED_HOSTS);
    }
}
