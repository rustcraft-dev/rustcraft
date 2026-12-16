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
//! - GitHub's ([`Runner::GitHub`]): the hub calls GitHub's API with its token at once.
//!
//! Each request is audited (`admin_action_requested`), and each change of state is told on the
//! live feed (topic `actions`).

use std::{
    io,
    path::{Path, PathBuf},
    time::Duration,
};

use rand::RngCore;
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::{audit, error::AppError, github::SendError, live::Topic, AppState};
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
        what: "deploys main on a green deploy-ok of Check",
        timer: true,
    },
    TimerInfo {
        id: "backup",
        what: "the hub's database and the worlds",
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
    NightlyStart,
    ForgePromote,
    ForgeWithdraw,
}

impl Kind {
    pub const ALL: [Kind; 13] = [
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
        Kind::NightlyStart,
        Kind::ForgePromote,
        Kind::ForgeWithdraw,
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
            Kind::NightlyStart => "nightly.start",
            Kind::ForgePromote => "forge.promote",
            Kind::ForgeWithdraw => "forge.withdraw",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }

    pub fn runner(self) -> Runner {
        match self {
            Kind::CheckRerun | Kind::NightlyStart | Kind::ForgePromote | Kind::ForgeWithdraw => {
                Runner::GitHub
            }
            _ => Runner::Vps,
        }
    }

    /// The kinds that may not run together: those of the same family (`timer.*`, `forge.*`…).
    pub fn family(self) -> &'static str {
        self.name().split('.').next().unwrap_or("")
    }

    /// The word an admin types to confirm it with `target`, when it destroys something.
    pub fn confirm_word(self, target: Option<&str>) -> Option<&'static str> {
        match self {
            Kind::ForgeGc if target == Some("run") => Some("gc"),
            Kind::CachePurge => Some("purge"),
            Kind::ContainerRestart => Some("restart"),
            Kind::ForgePromote => Some("promote"),
            Kind::ForgeWithdraw => Some("withdraw"),
            _ => None,
        }
    }
}

/// What a target may name besides the fixed lists: what the hub read last of GitHub and the
/// Forge.
#[derive(Clone, Debug, Default)]
pub struct Known {
    /// The runs of Check on `main` the Pipeline showed.
    pub check_runs: Vec<u64>,
    /// The nightlies in their channel, which may be promoted.
    pub nightlies: Vec<String>,
    /// The releases in a channel, which may be withdrawn.
    pub releases: Vec<String>,
}

fn refused(message: impl Into<String>) -> AppError {
    AppError::new(ErrorCode::InvalidRequest, message)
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
    match kind {
        Kind::AutoupdatePause | Kind::AutoupdateResume | Kind::NightlyStart => match target {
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
        Kind::CheckRerun => {
            let run = target.and_then(|target| target.parse::<u64>().ok());
            match run {
                Some(run) if known.check_runs.contains(&run) => Ok(Some(run.to_string())),
                _ => Err(refused(
                    "check.rerun takes the id of a run of Check the Pipeline shows.",
                )),
            }
        }
        Kind::ForgePromote => match target {
            Some(version) if known.nightlies.iter().any(|known| known == version) => {
                Ok(Some(version.to_owned()))
            }
            _ => Err(refused("forge.promote takes a nightly the Forge lists.")),
        },
        Kind::ForgeWithdraw => match target {
            Some(version) if known.releases.iter().any(|known| known == version) => {
                Ok(Some(version.to_owned()))
            }
            _ => Err(refused(
                "forge.withdraw takes a release a channel of the Forge lists.",
            )),
        },
    }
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
    #[serde(default)]
    pub confirm: Option<String>,
}

/// What GitHub knows of the targets now, as the Ship pages read it.
async fn known(state: &AppState) -> Known {
    let (runs, (forge, _)) = tokio::join!(state.ship.known_check_runs(), state.ship.forge());
    let listed = |withdrawn: bool| {
        forge
            .releases
            .iter()
            .filter(move |release| (release.state == "withdrawn") == withdrawn)
    };
    Known {
        check_runs: runs.iter().map(|run| run.id).collect(),
        nightlies: listed(false)
            .filter(|release| release.channel == "nightly")
            .map(|release| release.version.clone())
            .collect(),
        releases: listed(false)
            .map(|release| release.version.clone())
            .collect(),
    }
}

/// The call to GitHub's API of an action it runs.
fn github_call(kind: Kind, target: Option<&str>) -> (String, serde_json::Value) {
    let dispatch = |workflow: &str, inputs: serde_json::Value| {
        (
            format!("actions/workflows/{workflow}/dispatches"),
            json!({ "ref": "main", "inputs": inputs }),
        )
    };
    match kind {
        Kind::CheckRerun => (
            format!(
                "actions/runs/{}/rerun-failed-jobs",
                target.unwrap_or_default()
            ),
            json!({}),
        ),
        Kind::NightlyStart => dispatch("nightly.yml", json!({})),
        Kind::ForgePromote => dispatch(
            "forge-channel.yml",
            json!({ "action": "promote", "version": target }),
        ),
        _ => dispatch(
            "forge-channel.yml",
            json!({ "action": "withdraw", "version": target }),
        ),
    }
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
    let kind = Kind::parse(ask.kind.trim()).ok_or_else(|| {
        refused(format!(
            "Unknown kind {:?}: one of {}.",
            ask.kind.chars().take(40).collect::<String>(),
            Kind::ALL.map(Kind::name).join(", ")
        ))
    })?;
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
    if let Some(word) = kind.confirm_word(target.as_deref()) {
        if ask.confirm.as_deref().map(str::trim) != Some(word) {
            return Err(refused(format!("Type “{word}” to confirm.")));
        }
    }
    let updates = match kind.runner() {
        Runner::Vps => Some(crate::update::updates(state)?),
        Runner::GitHub => None,
    };
    if updates.is_some() {
        let busy: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM admin_actions WHERE runner = 'vps' \
             AND state IN ('queued', 'running') AND split_part(kind, '.', 1) = $1 \
             AND at > now() - make_interval(secs => $2))",
        )
        .bind(kind.family())
        .bind(STALE_AFTER.as_secs_f64())
        .fetch_one(&state.db)
        .await?;
        if busy {
            return Err(AppError::new(
                ErrorCode::InvalidRequest,
                format!(
                    "An action of {} runs already: wait for its end.",
                    kind.family()
                ),
            )
            .with_status(axum::http::StatusCode::CONFLICT));
        }
    }
    let mut bytes = [0u8; 8];
    rand::thread_rng().fill_bytes(&mut bytes);
    let id = hex::encode(bytes);
    let (row_state, line, result) = match updates {
        Some(updates) => {
            write_request(
                updates.dir(),
                &RequestFile {
                    id: &id,
                    kind: kind.name(),
                    target: target.as_deref(),
                    by,
                },
            )
            .map_err(|error| {
                tracing::error!(%error, "cannot write the action's request");
                AppError::new(
                    ErrorCode::Internal,
                    "Something went wrong on rustcraft's side.",
                )
            })?;
            ("queued", None, Ok(()))
        }
        None => {
            let (path, body) = github_call(kind, target.as_deref());
            match state.github.send(&path, body).await {
                Ok(()) => ("done", Some("GitHub took it.".to_owned()), Ok(())),
                Err(SendError::NoToken) => unreachable!("checked above"),
                Err(SendError::Failed(message)) => ("failed", Some(message.clone()), Err(message)),
            }
        }
    };
    let mut tx = state.db.begin().await?;
    sqlx::query(
        "INSERT INTO admin_actions (id, kind, target, runner, state, account_id, by_name, line, \
             finished_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, CASE WHEN $5 IN ('done', 'failed') THEN now() END)",
    )
    .bind(&id)
    .bind(kind.name())
    .bind(target.as_deref())
    .bind(kind.runner().name())
    .bind(row_state)
    .bind(account_id)
    .bind(by)
    .bind(line.as_deref())
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        actor,
        AUDIT_ACTION,
        Some(account_id),
        json!({ "id": id, "kind": kind.name(), "target": target }),
    )
    .await?;
    tx.commit().await?;
    tracing::info!(%id, kind = kind.name(), target, by, "an action was asked");
    state.notify(Topic::Actions);
    match result {
        Ok(()) => Ok(id),
        Err(message) => Err(AppError::new(ErrorCode::Internal, message)
            .with_status(axum::http::StatusCode::BAD_GATEWAY)),
    }
}

/// An action, as `GET /v1/admin/machine/services` lists it.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct ActionView {
    pub id: String,
    pub kind: String,
    pub target: Option<String>,
    pub state: String,
    pub by: String,
    pub at: i64,
    pub finished_at: Option<i64>,
    pub line: Option<String>,
}

/// The last [`LISTED`] actions, newest first.
pub async fn recent(db: &sqlx::PgPool) -> Result<Vec<ActionView>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, kind, target, state, by_name AS by, extract(epoch FROM at)::bigint AS at, \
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

    #[test]
    fn github_targets_are_those_the_hub_read() {
        let known = Known {
            check_runs: vec![42],
            nightlies: vec!["0.30.0-nightly.20261215".into()],
            releases: vec!["0.30.0-nightly.20261215".into(), "0.29.0".into()],
        };
        assert_eq!(
            check_target(Kind::CheckRerun, Some("42"), &known)
                .unwrap()
                .as_deref(),
            Some("42")
        );
        assert!(check_target(Kind::CheckRerun, Some("43"), &known).is_err());
        assert!(check_target(Kind::ForgePromote, Some("0.29.0"), &known).is_err());
        assert!(check_target(Kind::ForgePromote, Some("0.30.0-nightly.20261215"), &known).is_ok());
        assert!(check_target(Kind::ForgeWithdraw, Some("0.29.0"), &known).is_ok());
        assert!(check_target(Kind::ForgeWithdraw, Some("0.28.0"), &known).is_err());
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
        assert!(Kind::ForgeWithdraw.confirm_word(Some("0.29.0")).is_some());
        assert_eq!(Kind::TimerRun.confirm_word(Some("backup")), None);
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
