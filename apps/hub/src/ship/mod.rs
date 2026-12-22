//! The web admin's Ship pages: the chain from a commit of `main` to what players run
//! (`GET /v1/admin/ship`) and the releases of the Forge (`GET /v1/admin/forge`). They read GitHub
//! ([`repo`], [`releases`]), the Forge's public manifests ([`forge`]), the updater's folder (its status, the
//! auto-update's log and pause, the snapshot of its services), the machine's probe and the
//! hub's own tables. Each block that
//! cannot be read is `null` (or `stale`), and the page still shows the rest.

pub mod checks;
pub mod forge;
pub mod releases;
pub mod repo;

use std::{
    collections::HashMap,
    path::Path,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use serde::Serialize;
use tokio::sync::Mutex;

use self::{
    checks::{Place, State, PARTS},
    forge::{Forge, ForgeView, ReleaseView},
    releases::{BuildRun, Fragment, Idle, ReleasesRead},
    repo::{RepoRead, RunJson},
};
use crate::{github::GitHub, AppState};

/// How long GitHub's answers are kept with a token (5000 requests an hour), and without one (60
/// an hour per address, which the Pulse shares).
pub const CACHE_WITH_TOKEN: Duration = Duration::from_secs(30);
pub const CACHE_WITHOUT_TOKEN: Duration = Duration::from_secs(5 * 60);
/// How long the Forge's channels are kept.
const FORGE_FOR: Duration = Duration::from_secs(30);
/// The auto-update's log and pause, in the update folder (`ops/systemd/rustcraft-autoupdate.sh`).
pub const AUTOUPDATE_LOG: &str = "autoupdate.log";
pub const AUTOUPDATE_PAUSED: &str = "autoupdate.paused";
/// How long a failed release stays in the Pipeline's Needs you.
const RELEASE_FAILURE_SHOWN: Duration = Duration::from_secs(2 * 86_400);
/// The games counted by protocol on the Releases page.
const PROTOCOL_DAYS: i64 = 30;
/// The share of the disk used past which the Pipeline asks for the admin.
const DISK_FULL: f64 = 0.85;

/// The start of this hub, for `vps.up_since`.
static STARTED: std::sync::OnceLock<u64> = std::sync::OnceLock::new();

/// Marks the start of the hub; the first call wins.
pub fn mark_started() {
    STARTED.get_or_init(now);
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// What the Releases page read of GitHub, when, and the fragments read by the hash of their blob.
type ReleasesCache = (Option<(Instant, ReleasesRead)>, HashMap<String, Fragment>);

/// What the Ship pages keep between reads.
pub struct Ship {
    pub forge: Forge,
    repo: Mutex<Option<(Instant, String, RepoRead)>>,
    forge_view: Mutex<Option<(Instant, ForgeView)>>,
    releases: Mutex<ReleasesCache>,
}

impl Ship {
    /// `forge_url`: the Forge to read; none reads nothing (tests).
    pub fn new(forge_url: Option<String>) -> Self {
        Self::with_forge(Forge::new(forge_url))
    }

    /// As [`Ship::new`], reading `forge`: a test's.
    pub fn with_forge(forge: Forge) -> Self {
        mark_started();
        Self {
            forge,
            repo: Mutex::new(None),
            forge_view: Mutex::new(None),
            releases: Mutex::new((None, HashMap::new())),
        }
    }

    /// What the Releases page reads of GitHub, kept as the repository is; the last answer while
    /// GitHub does not answer.
    pub async fn releases(&self, github: &GitHub) -> ReleasesRead {
        if !github.online() {
            return ReleasesRead::default();
        }
        let keep = if github.has_token() {
            CACHE_WITH_TOKEN
        } else {
            CACHE_WITHOUT_TOKEN
        };
        let mut guard = self.releases.lock().await;
        let (cache, fragments) = &mut *guard;
        if let Some((at, read)) = cache.as_ref() {
            if at.elapsed() < keep {
                return read.clone();
            }
        }
        let read = releases::read(github, fragments).await;
        if read.release_runs.is_none() && read.released.is_none() {
            if let Some((_, last)) = cache.as_ref() {
                return last.clone();
            }
        }
        *cache = Some((Instant::now(), read.clone()));
        read
    }

    /// Forgets what was read of the runs and the Forge: an action just changed them.
    pub async fn forget(&self) {
        self.releases.lock().await.0 = None;
        *self.forge_view.lock().await = None;
    }

    /// The repository, for a machine that runs `deployed`; whether it is older than its cache
    /// (GitHub did not answer, and the last answer is kept).
    pub async fn repo(&self, github: &GitHub, deployed: &str) -> (RepoRead, bool) {
        if !github.online() {
            return (RepoRead::default(), false);
        }
        let keep = if github.has_token() {
            CACHE_WITH_TOKEN
        } else {
            CACHE_WITHOUT_TOKEN
        };
        let mut cache = self.repo.lock().await;
        if let Some((at, of, read)) = &*cache {
            if at.elapsed() < keep && of == deployed {
                return (read.clone(), false);
            }
        }
        let read = repo::read(github, deployed).await;
        // GitHub said nothing: the last answer, marked stale, rather than an empty page
        if read.commits.is_empty() && read.check_runs.is_empty() {
            if let Some((_, _, last)) = &*cache {
                return (last.clone(), true);
            }
        }
        *cache = Some((Instant::now(), deployed.to_owned(), read.clone()));
        (read, false)
    }

    /// The Forge, kept [`FORGE_FOR`]; the last view that reached it while it does not answer.
    pub async fn forge(&self) -> (ForgeView, bool) {
        let mut cache = self.forge_view.lock().await;
        if let Some((at, view)) = &*cache {
            if at.elapsed() < FORGE_FOR {
                return (view.clone(), false);
            }
        }
        let view = self.forge.look(now()).await;
        if !view.reachable {
            if let Some((_, last)) = &*cache {
                if last.reachable {
                    return (last.clone(), true);
                }
            }
        }
        *cache = Some((Instant::now(), view.clone()));
        (view, false)
    }

    /// The runs of Check last read, by id: what a rerun may name.
    pub async fn known_check_runs(&self) -> Vec<RunJson> {
        self.repo
            .lock()
            .await
            .as_ref()
            .map(|(_, _, read)| read.check_runs.clone())
            .unwrap_or_default()
    }
}

/// Unix seconds of an RFC 3339 time, as GitHub writes them.
pub fn seconds(text: Option<&str>) -> Option<u64> {
    let at =
        time::OffsetDateTime::parse(text?, &time::format_description::well_known::Rfc3339).ok()?;
    u64::try_from(at.unix_timestamp()).ok()
}

// ---- GET /v1/admin/ship --------------------------------------------------------------------

#[derive(Debug, Serialize)]
pub struct ShipView {
    pub main: Option<MainView>,
    pub check: Option<CheckView>,
    pub nightly: Option<NightlyView>,
    pub forge: ForgeSummary,
    pub vps: VpsView,
    pub players: Option<PlayersView>,
    pub commits: Vec<CommitView>,
    pub needs_you: Vec<NeedsYou>,
    /// GitHub did not answer: what is shown of it is its last answer.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub stale: bool,
}

#[derive(Debug, Serialize)]
pub struct MainView {
    pub sha: String,
    pub message: String,
    pub author: Option<String>,
    pub pushed_at: Option<u64>,
    pub ahead_of_vps: Option<u32>,
    pub compare_url: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Verdicts {
    pub ok: Option<State>,
    pub deploy_ok: Option<State>,
}

#[derive(Debug, Serialize)]
pub struct JobView {
    pub name: String,
    pub state: Option<State>,
    pub url: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct PartView {
    pub id: &'static str,
    pub label: &'static str,
    pub state: State,
    pub jobs: Vec<JobView>,
}

#[derive(Debug, Serialize)]
pub struct CheckView {
    pub run_id: u64,
    pub sha: String,
    pub url: String,
    pub state: Option<State>,
    pub started_at: Option<u64>,
    pub updated_at: Option<u64>,
    pub verdicts: Verdicts,
    pub parts: Vec<PartView>,
}

#[derive(Debug, Serialize)]
pub struct RunView {
    pub state: Option<State>,
    pub url: String,
}

#[derive(Debug, Serialize)]
pub struct NightlyView {
    pub version: String,
    pub sha: Option<String>,
    pub built_at: Option<u64>,
    pub url: Option<String>,
    pub run: Option<RunView>,
}

#[derive(Debug, Serialize)]
pub struct ChannelSummary {
    pub name: String,
    pub version: Option<String>,
    pub published_at: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct ForgeSummary {
    pub url: String,
    pub reachable: bool,
    pub channels: Vec<ChannelSummary>,
    pub releases: usize,
    /// From the machine's snapshot of its services; none without it.
    pub blobs: Option<u64>,
    pub bytes: Option<u64>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub stale: bool,
}

#[derive(Debug, Serialize)]
pub struct LastAutoupdate {
    pub at: u64,
    pub verdict: String,
    pub sha: Option<String>,
    pub reason: String,
}

#[derive(Debug, Serialize)]
pub struct Autoupdate {
    pub paused: bool,
    pub last: Option<LastAutoupdate>,
    /// What it follows: the stable channel (the official server) or `main`; none before it
    /// told (`tracking.json`).
    pub tracking: Option<crate::update::Tracking>,
}

#[derive(Debug, Serialize)]
pub struct VpsView {
    pub commit: String,
    pub protocol: u64,
    pub up_since: u64,
    /// None when the hub has no update folder.
    pub autoupdate: Option<Autoupdate>,
    pub busy: bool,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct ProtocolCount {
    pub id: i64,
    pub games: i64,
}

#[derive(Debug, Serialize)]
pub struct LauncherCount {
    pub version: String,
    pub count: i64,
}

#[derive(Debug, Serialize)]
pub struct PlayersView {
    pub online: i64,
    pub sessions_today: i64,
    pub players_today: i64,
    pub protocols: Vec<ProtocolCount>,
    /// The hub does not know the players' launchers yet: always empty.
    pub launchers: Vec<LauncherCount>,
    pub crashes_since_deploy: i64,
}

#[derive(Debug, Serialize)]
pub struct CommitView {
    pub sha: String,
    pub message: String,
    pub pushed_at: Option<u64>,
    pub check: Option<State>,
    pub nightly: bool,
    pub forge: bool,
    /// `deployed` or `rolled_back`; none when the machine never ran it.
    pub vps: Option<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct NeedsYou {
    pub kind: &'static str,
    pub text: String,
    pub href: String,
}

fn run_state(run: &RunJson) -> Option<State> {
    checks::state(&run.status, run.conclusion.as_deref())
}

/// The parts and verdicts of a run from its jobs.
fn check_view(run: &RunJson, jobs: &[repo::JobJson]) -> CheckView {
    let mut parts: Vec<PartView> = PARTS
        .iter()
        .map(|part| PartView {
            id: part.id,
            label: part.label,
            state: State::Skipped,
            jobs: Vec::new(),
        })
        .collect();
    let mut verdicts = Verdicts {
        ok: None,
        deploy_ok: None,
    };
    for job in jobs {
        let state = checks::state(&job.status, job.conclusion.as_deref());
        let Some(known) = checks::job_of(&job.name) else {
            continue;
        };
        match known.place {
            Place::Verdict if known.id == "ok" => verdicts.ok = state,
            Place::Verdict => verdicts.deploy_ok = state,
            Place::Part(id) => {
                if let Some(part) = parts.iter_mut().find(|part| part.id == id) {
                    part.jobs.push(JobView {
                        name: job.name.clone(),
                        state,
                        url: job.html_url.clone(),
                    });
                }
            }
        }
    }
    for part in &mut parts {
        let states: Vec<State> = part
            .jobs
            .iter()
            .map(|job| job.state.unwrap_or(State::Success))
            .collect();
        part.state = checks::part_state(&states);
    }
    CheckView {
        run_id: run.id,
        sha: run.head_sha.clone(),
        url: run.html_url.clone(),
        state: run_state(run),
        started_at: seconds(run.run_started_at.as_deref().or(run.created_at.as_deref())),
        updated_at: seconds(run.updated_at.as_deref()),
        verdicts,
        parts,
    }
}

/// The last line of the auto-update's log: `date\tevent\tcommit\tdetails`.
pub fn last_autoupdate(log: &str) -> Option<LastAutoupdate> {
    let line = log.lines().rev().find(|line| !line.trim().is_empty())?;
    let mut fields = line.splitn(4, '\t');
    let at = seconds(fields.next())?;
    let verdict = fields.next()?.to_owned();
    let sha = fields
        .next()
        .filter(|sha| crate::github::is_commit(sha))
        .map(str::to_owned);
    Some(LastAutoupdate {
        at,
        verdict,
        sha,
        reason: fields.next().unwrap_or("").to_owned(),
    })
}

/// The auto-update as the update folder tells it.
pub fn autoupdate(dir: &Path) -> Autoupdate {
    // the log grows a line per decision: its end is enough
    let last = std::fs::read(dir.join(AUTOUPDATE_LOG))
        .ok()
        .and_then(|bytes| {
            let tail = &bytes[bytes.len().saturating_sub(64 * 1024)..];
            last_autoupdate(&String::from_utf8_lossy(tail))
        });
    Autoupdate {
        paused: dir.join(AUTOUPDATE_PAUSED).exists(),
        last,
        tracking: std::fs::read(dir.join(crate::update::TRACKING_FILE))
            .ok()
            .and_then(|bytes| crate::update::Tracking::parse(&bytes)),
    }
}

/// The players, from the hub's tables.
async fn players(state: &AppState) -> Result<PlayersView, sqlx::Error> {
    let online: i64 = sqlx::query_scalar(
        "SELECT COALESCE(sum(players), 0)::bigint FROM realms \
         WHERE state IN ('starting', 'running')",
    )
    .fetch_one(&state.db)
    .await?;
    let (sessions_today, players_today): (i64, i64) = sqlx::query_as(
        "SELECT count(*), count(DISTINCT COALESCE(account_id::text, installation_id::text)) \
         FROM telemetry_sessions \
         WHERE started_at >= date_trunc('day', now() AT TIME ZONE 'UTC') AT TIME ZONE 'UTC'",
    )
    .fetch_one(&state.db)
    .await?;
    let protocols = sqlx::query_as(
        "SELECT game_protocol AS id, count(*) AS games FROM sessions \
         WHERE kind = 'game' AND game_protocol IS NOT NULL \
           AND last_used_at >= now() - interval '1 day' \
         GROUP BY game_protocol ORDER BY game_protocol DESC",
    )
    .fetch_all(&state.db)
    .await?;
    let crashes_since_deploy: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM telemetry_runs WHERE signature IS NOT NULL AND ended_at >= \
             COALESCE((SELECT max(finished_at) FROM deployments WHERE outcome = 'done'), \
                      (SELECT max(last_started_at) FROM hub_versions), now() - interval '1 day')",
    )
    .fetch_one(&state.db)
    .await?;
    Ok(PlayersView {
        online,
        sessions_today,
        players_today,
        protocols,
        launchers: Vec::new(),
        crashes_since_deploy,
    })
}

/// The deployments the machine ran: `(kind, from, to)` of those that ended well, newest first.
async fn deployments(
    state: &AppState,
) -> Result<Vec<(String, Option<String>, Option<String>)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT kind, from_sha, to_sha FROM deployments WHERE outcome = 'done' \
         ORDER BY COALESCE(finished_at, started_at) DESC NULLS LAST LIMIT 200",
    )
    .fetch_all(&state.db)
    .await
}

/// What the machine did with `sha`: its last deployment that names it.
fn vps_of(
    sha: &str,
    deployments: &[(String, Option<String>, Option<String>)],
) -> Option<&'static str> {
    deployments.iter().find_map(|(kind, from, to)| {
        let names = |commit: &Option<String>| {
            commit
                .as_deref()
                .is_some_and(|c| forge::same_commit(c, sha))
        };
        match kind.as_str() {
            "update" if names(to) => Some("deployed"),
            "rollback" if names(from) => Some("rolled_back"),
            "rollback" if names(to) => Some("deployed"),
            _ => None,
        }
    })
}

/// The machine's snapshot of its services ([`crate::services`]), when the hub has an update
/// folder and the snapshot was written.
fn snapshot(state: &AppState) -> Option<crate::services::Snapshot> {
    crate::services::read(state.updates.as_deref()?.dir())
}

/// `GET /v1/admin/ship`, as the admin page reads it.
pub async fn ship(state: &AppState) -> Result<ShipView, sqlx::Error> {
    let deployed = state.deployed_commit();
    let ((repo, stale), (forge_view, forge_stale), health, releases_read) = tokio::join!(
        state.ship.repo(&state.github, &deployed),
        state.ship.forge(),
        state.probe.health(),
        state.ship.releases(&state.github),
    );
    let disk = snapshot(state)
        .map(|snapshot| snapshot.forge)
        .unwrap_or_default();
    let main = repo.commits.first().map(|commit| MainView {
        sha: commit.sha.clone(),
        message: commit
            .commit
            .message
            .lines()
            .next()
            .unwrap_or("")
            .to_owned(),
        author: commit
            .author
            .as_ref()
            .map(|user| user.login.clone())
            .or_else(|| {
                commit
                    .commit
                    .author
                    .as_ref()
                    .and_then(|who| who.name.clone())
            }),
        pushed_at: seconds(
            commit
                .commit
                .committer
                .as_ref()
                .and_then(|when| when.date.as_deref()),
        ),
        ahead_of_vps: repo.compare.as_ref().map(|compare| compare.ahead_by),
        compare_url: repo
            .compare
            .as_ref()
            .map(|compare| compare.html_url.clone()),
    });
    let check = repo
        .check_runs
        .first()
        .map(|run| check_view(run, &repo.jobs));
    let nightly_entry = forge_view
        .releases
        .iter()
        .find(|release| release.channel == "nightly" && release.state == "current");
    let nightly_run = repo.nightly_run.as_ref().map(|run| RunView {
        state: run_state(run),
        url: run.html_url.clone(),
    });
    // the Forge only: the pre-release `nightly` of GitHub is an archive no longer written
    let nightly = nightly_entry.map(|entry| NightlyView {
        version: entry.version.clone(),
        sha: Some(entry.sha.clone()),
        built_at: Some(entry.published_at),
        url: nightly_run.as_ref().map(|run| run.url.clone()),
        run: nightly_run,
    });
    let forge = ForgeSummary {
        url: forge_view.url.clone(),
        reachable: forge_view.reachable,
        channels: forge_view
            .channels
            .iter()
            .map(|channel| ChannelSummary {
                name: channel.name.clone(),
                version: channel.version.clone(),
                published_at: channel.published_at,
            })
            .collect(),
        releases: forge_view
            .releases
            .iter()
            .filter(|release| release.state != "withdrawn")
            .count(),
        blobs: disk.blobs,
        bytes: disk.bytes,
        stale: forge_stale,
    };
    let updates = state.updates.as_deref();
    let vps = VpsView {
        commit: deployed.clone(),
        protocol: rustcraft_protocol::PROTOCOL_ID,
        up_since: STARTED.get().copied().unwrap_or_else(now),
        autoupdate: updates.map(|updates| autoupdate(updates.dir())),
        busy: updates.is_some_and(crate::update::Updates::busy),
    };
    let players = players(state)
        .await
        .inspect_err(|error| tracing::warn!(%error, "cannot count the players"))
        .ok();
    let deployments = deployments(state).await?;
    let commits = repo
        .commits
        .iter()
        .map(|commit| CommitView {
            sha: commit.sha.clone(),
            message: commit
                .commit
                .message
                .lines()
                .next()
                .unwrap_or("")
                .to_owned(),
            pushed_at: seconds(
                commit
                    .commit
                    .committer
                    .as_ref()
                    .and_then(|when| when.date.as_deref()),
            ),
            check: repo
                .check_runs
                .iter()
                .find(|run| run.head_sha == commit.sha)
                .and_then(run_state),
            nightly: forge_view.has_nightly_of(&commit.sha),
            forge: forge_view.has_commit(&commit.sha),
            vps: vps_of(&commit.sha, &deployments),
        })
        .collect();
    let needs_you = needs_you(
        check.as_ref(),
        vps.autoupdate.as_ref(),
        &forge_view,
        repo.dependabot,
        health.as_ref().and_then(|health| health.disk_used),
        releases_read.release_run(),
        now(),
    );
    Ok(ShipView {
        main,
        check,
        nightly,
        forge,
        vps,
        players,
        commits,
        needs_you,
        stale,
    })
}

/// What the Pipeline asks of the admin.
fn needs_you(
    check: Option<&CheckView>,
    autoupdate: Option<&Autoupdate>,
    forge: &ForgeView,
    dependabot: Option<usize>,
    disk_used: Option<f64>,
    release: Option<&BuildRun>,
    now: u64,
) -> Vec<NeedsYou> {
    let mut asks = Vec::new();
    if let Some(run) = release.filter(|run| {
        run.state == Some(State::Failure)
            && now.saturating_sub(run.updated_at.unwrap_or(0)) < RELEASE_FAILURE_SHOWN.as_secs()
    }) {
        let failed: Vec<&str> = run
            .jobs
            .iter()
            .filter(|job| job.state == Some(State::Failure))
            .map(|job| job.name.as_str())
            .collect();
        asks.push(NeedsYou {
            kind: "release",
            text: format!(
                "{} failed{}.",
                run.title,
                if failed.is_empty() {
                    String::new()
                } else {
                    format!(" in {}", failed.join(", "))
                }
            ),
            href: "/ship/releases".into(),
        });
    }
    if let Some(check) = check {
        if check.verdicts.deploy_ok == Some(State::Failure) || check.state == Some(State::Failure) {
            let failed: Vec<&str> = check
                .parts
                .iter()
                .filter(|part| part.state == State::Failure)
                .map(|part| part.label)
                .collect();
            asks.push(NeedsYou {
                kind: "blocked",
                text: format!(
                    "{} failed Check ({}): it does not reach the VPS by itself.",
                    short(&check.sha),
                    if failed.is_empty() {
                        "a verdict".to_owned()
                    } else {
                        failed.join(", ")
                    }
                ),
                href: check.url.clone(),
            });
        }
    }
    if let Some(autoupdate) = autoupdate {
        if autoupdate.paused {
            asks.push(NeedsYou {
                kind: "paused",
                text: "The auto-update is paused: main is not deployed by itself.".into(),
                href: "/machine".into(),
            });
        }
    }
    if forge.reachable
        && forge
            .channels
            .iter()
            .all(|channel| channel.version.is_none())
    {
        asks.push(NeedsYou {
            kind: "first_time",
            text: "The Forge has no channel yet: the next nightly is its first publication.".into(),
            href: "/ship/releases".into(),
        });
    }
    if let Some(open) = dependabot.filter(|open| *open > 0) {
        asks.push(NeedsYou {
            kind: "dependabot",
            text: format!("{open} pull requests of Dependabot are open."),
            href: format!(
                "https://github.com/{}/pulls?q=is%3Aopen+author%3Aapp%2Fdependabot",
                crate::github::REPOSITORY
            ),
        });
    }
    if let Some(used) = disk_used.filter(|used| *used > DISK_FULL) {
        asks.push(NeedsYou {
            kind: "disk",
            text: format!("The VPS's disk is {:.0} % full.", used * 100.0),
            href: "/machine".into(),
        });
    }
    asks
}

fn short(sha: &str) -> &str {
    &sha[..sha.len().min(8)]
}

// ---- GET /v1/admin/forge -------------------------------------------------------------------

#[derive(Debug, Serialize)]
pub struct Storage {
    pub bytes: Option<u64>,
    pub blobs: Option<u64>,
    pub stable_bytes: u64,
    pub nightly_bytes: u64,
    pub disk_free: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct Gc {
    pub last_run_at: Option<u64>,
    pub last_freed: Option<u64>,
    pub next_at: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct ForgePage {
    pub url: String,
    pub reachable: bool,
    pub channels: Vec<forge::ChannelView>,
    pub releases: Vec<ReleaseView>,
    pub storage: Storage,
    pub gc: Gc,
    /// What a new release may be numbered and its notes; none when GitHub did not tell.
    pub next: Option<NextRelease>,
    /// The newest runs of release.yml and nightly.yml; none when GitHub did not tell.
    pub runs: Option<Runs>,
    pub nightly: Option<NightlyState>,
    /// The games seen in [`PROTOCOL_DAYS`] days by the protocol they spoke.
    pub protocols: Option<Vec<ProtocolCount>>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub stale: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct NextRelease {
    pub main_version: Option<String>,
    pub released: Vec<String>,
    pub minor: String,
    pub major: Option<String>,
    pub patch: Option<String>,
    pub fragments: Option<Vec<Fragment>>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Runs {
    pub release: Option<BuildRun>,
    pub nightly: Option<BuildRun>,
}

#[derive(Clone, Debug, Serialize)]
pub struct NightlyState {
    pub paused: Option<bool>,
    pub idle: Option<Idle>,
}

impl ForgePage {
    /// The parts of what GitHub told, as the page shows them.
    pub fn github_parts(
        read: &ReleasesRead,
    ) -> (Option<NextRelease>, Option<Runs>, Option<NightlyState>) {
        let next = read.released.as_ref().map(|released| {
            let releases::Proposed {
                minor,
                major,
                patch,
            } = releases::proposed(released, read.main_version.as_deref());
            NextRelease {
                main_version: read.main_version.clone(),
                released: released.clone(),
                minor,
                major,
                patch,
                fragments: read.fragments.clone(),
            }
        });
        let runs = (read.release_runs.is_some() || read.nightly_read).then(|| Runs {
            release: read.release_run().cloned(),
            nightly: read.nightly_run.clone(),
        });
        let nightly = (read.paused.is_some() || read.nightly_read).then(|| NightlyState {
            paused: read.paused,
            idle: read.idle.clone(),
        });
        (next, runs, nightly)
    }
}

/// The games seen by protocol in [`PROTOCOL_DAYS`] days, newest protocol first.
async fn protocols(state: &AppState) -> Result<Vec<ProtocolCount>, sqlx::Error> {
    sqlx::query_as(
        "SELECT game_protocol AS id, count(*) AS games FROM sessions \
         WHERE kind = 'game' AND game_protocol IS NOT NULL \
           AND last_used_at >= now() - make_interval(days => $1::int) \
         GROUP BY game_protocol ORDER BY game_protocol DESC",
    )
    .bind(PROTOCOL_DAYS as i32)
    .fetch_all(&state.db)
    .await
}

/// `GET /v1/admin/forge`.
pub async fn forge_page(state: &AppState) -> ForgePage {
    let ((view, stale), read, protocols) = tokio::join!(
        state.ship.forge(),
        state.ship.releases(&state.github),
        protocols(state),
    );
    let protocols = protocols
        .inspect_err(|error| tracing::warn!(%error, "cannot count the games by protocol"))
        .ok();
    let (next, runs, nightly) = ForgePage::github_parts(&read);
    let disk = snapshot(state)
        .map(|snapshot| snapshot.forge)
        .unwrap_or_default();
    ForgePage {
        url: view.url.clone(),
        reachable: view.reachable,
        storage: Storage {
            bytes: disk.bytes,
            blobs: disk.blobs,
            stable_bytes: view.stable_bytes,
            nightly_bytes: view.nightly_bytes,
            disk_free: disk.disk_free,
        },
        gc: Gc {
            last_run_at: disk.gc.last_run_at,
            last_freed: disk.gc.last_freed,
            next_at: disk.gc.next_at,
        },
        channels: view.channels,
        releases: view.releases,
        next,
        runs,
        nightly,
        protocols,
        stale,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_decision_of_the_autoupdate_is_its_last_line() {
        let log = "2026-12-15T08:00:00+00:00\tidle\tadf98445\tnothing changed\n\
                   2026-12-15T08:43:59+00:00\tci-red\tad5217b6\tCheck failed: deploy-ok: failure\n\n";
        let last = last_autoupdate(log).unwrap();
        assert_eq!(last.verdict, "ci-red");
        assert_eq!(last.sha.as_deref(), Some("ad5217b6"));
        assert!(last.reason.starts_with("Check failed"));
        assert!(last.at > seconds(Some("2026-12-15T08:00:00Z")).unwrap());
        // no commit: `-`
        let paused = last_autoupdate("2026-12-15T08:00:00+00:00\tpaused\t-\tsince …").unwrap();
        assert_eq!(paused.sha, None);
        assert!(last_autoupdate("").is_none());
    }

    #[test]
    fn a_rollback_marks_the_commit_it_left() {
        let deployments = vec![
            (
                "rollback".to_owned(),
                Some("bbbbbbbb".to_owned()),
                Some("aaaaaaaa".to_owned()),
            ),
            (
                "update".to_owned(),
                Some("aaaaaaaa".to_owned()),
                Some("bbbbbbbb".to_owned()),
            ),
        ];
        assert_eq!(vps_of("bbbbbbbbcccc", &deployments), Some("rolled_back"));
        assert_eq!(vps_of("aaaaaaaacccc", &deployments), Some("deployed"));
        assert_eq!(vps_of("dddddddd", &deployments), None);
    }

    fn run(status: &str, conclusion: Option<&str>) -> RunJson {
        RunJson {
            id: 1,
            head_sha: "abcdef12".into(),
            status: status.into(),
            conclusion: conclusion.map(Into::into),
            html_url: "https://ci".into(),
            run_started_at: None,
            created_at: None,
            updated_at: None,
        }
    }

    fn job(name: &str, status: &str, conclusion: Option<&str>) -> repo::JobJson {
        repo::JobJson {
            name: name.into(),
            status: status.into(),
            conclusion: conclusion.map(Into::into),
            html_url: None,
        }
    }

    #[test]
    fn a_run_is_shown_by_part_with_its_verdicts_apart() {
        let view = check_view(
            &run("in_progress", None),
            &[
                job("hub", "completed", Some("failure")),
                job("client-e2e (1)", "in_progress", None),
                job("client-e2e (2)", "completed", Some("success")),
                job("deploy-ok", "completed", Some("failure")),
            ],
        );
        let part = |id: &str| view.parts.iter().find(|part| part.id == id).unwrap();
        assert_eq!(part("hub").state, State::Failure);
        assert_eq!(part("game").state, State::Running);
        assert_eq!(part("game").jobs.len(), 2);
        assert_eq!(part("sound").state, State::Skipped);
        assert_eq!(view.verdicts.deploy_ok, Some(State::Failure));
        assert_eq!(view.verdicts.ok, None);
        assert!(view
            .parts
            .iter()
            .all(|part| part.jobs.iter().all(|job| job.name != "deploy-ok")));
        let asks = needs_you(
            Some(&view),
            None,
            &ForgeView::default(),
            None,
            None,
            None,
            0,
        );
        assert!(asks.iter().any(|ask| ask.kind == "blocked"));
    }
}
