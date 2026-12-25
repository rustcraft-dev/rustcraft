//! What Ship › Releases reads of GitHub, beside the Forge: the newest runs of `release.yml` and
//! `nightly.yml` with their jobs, why the last nightly built nothing, whether `nightly.yml` is
//! paused (disabled), the versions released (the tags `v*`), the version of main's `Cargo.toml`,
//! and the fragments of `changelog.d/` on main, which the next release's notes are made of. And
//! what a new release may be numbered, which the hub refuses otherwise ([`crate::actions`]).
//!
//! A few requests at each read, which [`super::Ship`] keeps for a while; a fragment is read once
//! by the hash of its blob.

use std::collections::HashMap;

use base64::Engine;
use serde::{Deserialize, Serialize};

use super::{
    checks,
    repo::{JobJson, JobsJson, RunJson, RunsJson},
    seconds,
};
use crate::github::GitHub;

/// The runs of nightly.yml read to find the last one that built nothing: it runs at the end of
/// each Check of main, and most of its runs build nothing.
const NIGHTLY_RUNS: u32 = 10;
/// The most fragments read: a release gathers a few dozen.
const MAX_FRAGMENTS: usize = 200;

/// A job of a run, as the page shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RunJob {
    pub name: String,
    pub state: Option<checks::State>,
    pub started_at: Option<u64>,
    pub completed_at: Option<u64>,
    pub url: Option<String>,
}

/// A run of release.yml or nightly.yml.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BuildRun {
    pub id: u64,
    /// `release` or `nightly`.
    pub workflow: &'static str,
    pub title: String,
    pub state: Option<checks::State>,
    pub sha: String,
    pub url: String,
    pub started_at: Option<u64>,
    pub updated_at: Option<u64>,
    pub jobs: Vec<RunJob>,
}

impl BuildRun {
    pub fn running(&self) -> bool {
        self.state == Some(checks::State::Running)
    }
}

/// The last nightly that built nothing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Idle {
    pub at: Option<u64>,
    /// The notice its plan wrote (`The nightly of today is published already`), when it wrote one.
    pub reason: Option<String>,
    pub url: String,
}

/// A fragment of changelog.d/.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Fragment {
    pub file: String,
    pub kind: String,
    pub area: String,
    pub protocol: bool,
    pub text: String,
}

/// What was read; each part none when GitHub did not tell.
#[derive(Clone, Debug, Default)]
pub struct ReleasesRead {
    pub release_runs: Option<Vec<BuildRun>>,
    pub nightly_run: Option<BuildRun>,
    /// Whether the nightly runs were read at all.
    pub nightly_read: bool,
    pub idle: Option<Idle>,
    pub paused: Option<bool>,
    /// The versions of the tags `v*`, without their `v`: `0.29`, `0.28.1`.
    pub released: Option<Vec<String>>,
    pub main_version: Option<String>,
    pub fragments: Option<Vec<Fragment>>,
}

impl ReleasesRead {
    /// The newest run of release.yml.
    pub fn release_run(&self) -> Option<&BuildRun> {
        self.release_runs.as_ref()?.first()
    }
}

#[derive(Deserialize)]
struct AnnotationJson {
    #[serde(default)]
    annotation_level: Option<String>,
    #[serde(default)]
    message: Option<String>,
}

#[derive(Deserialize)]
struct WorkflowJson {
    state: String,
}

#[derive(Deserialize)]
struct RefJson {
    #[serde(rename = "ref")]
    name: String,
}

#[derive(Deserialize)]
struct ContentJson {
    #[serde(default)]
    content: Option<String>,
}

#[derive(Deserialize)]
struct EntryJson {
    name: String,
    sha: String,
    #[serde(rename = "type")]
    kind: String,
}

fn job_view(job: &JobJson) -> RunJob {
    RunJob {
        name: job.name.clone(),
        state: checks::state(&job.status, job.conclusion.as_deref()),
        // a job that waits for a runner has no start yet
        started_at: (job.status != "queued" && job.status != "waiting")
            .then(|| seconds(job.started_at.as_deref()))
            .flatten(),
        completed_at: seconds(job.completed_at.as_deref()),
        url: job.html_url.clone(),
    }
}

fn run_view(workflow: &'static str, run: &RunJson, jobs: &[JobJson]) -> BuildRun {
    BuildRun {
        id: run.id,
        workflow,
        title: run
            .display_title
            .clone()
            .or_else(|| run.name.clone())
            .unwrap_or_else(|| workflow.to_owned()),
        state: checks::state(&run.status, run.conclusion.as_deref()),
        sha: run.head_sha.clone(),
        url: run.html_url.clone(),
        started_at: seconds(run.run_started_at.as_deref()),
        updated_at: seconds(run.updated_at.as_deref()),
        jobs: jobs.iter().map(job_view).collect(),
    }
}

/// Whether a nightly that ended well built nothing: the job that publishes did not run.
fn built_nothing(run: &RunJson, jobs: &[JobJson]) -> bool {
    run.status == "completed"
        && run.conclusion.as_deref() == Some("success")
        && !jobs
            .iter()
            .any(|job| job.name == "forge" && job.conclusion.as_deref() != Some("skipped"))
}

async fn jobs(github: &GitHub, run: u64) -> Option<Vec<JobJson>> {
    github
        .fetch::<JobsJson>(&format!("actions/runs/{run}/jobs?per_page=100"))
        .await
        .map(|jobs| jobs.jobs)
}

/// The notice of the plan of a run that built nothing.
async fn idle_reason(github: &GitHub, jobs: &[JobJson]) -> Option<String> {
    let plan = jobs.iter().find(|job| job.name == "plan")?;
    let notes = github
        .fetch::<Vec<AnnotationJson>>(&format!("check-runs/{}/annotations", plan.id))
        .await?;
    notes
        .into_iter()
        .filter(|note| note.annotation_level.as_deref() == Some("notice"))
        .find_map(|note| note.message)
        .map(|message| message.lines().next().unwrap_or("").trim().to_owned())
        .filter(|message| !message.is_empty())
}

/// The version of the workspace in a `Cargo.toml`: `version = "0.29.0"` under
/// `[workspace.package]`.
pub fn workspace_version(toml: &str) -> Option<String> {
    let mut inside = false;
    for line in toml.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            inside = line == "[workspace.package]";
            continue;
        }
        if inside {
            if let Some(value) = line.strip_prefix("version") {
                let value = value.trim_start().strip_prefix('=')?.trim();
                return Some(value.trim_matches('"').to_owned()).filter(|v| numbers(v).is_some());
            }
        }
    }
    None
}

/// A fragment of changelog.d/ from its text: its header (`kind`, `area`, `protocol`) between
/// `---` lines, then its text. None when it has no header.
pub fn fragment(file: &str, text: &str) -> Option<Fragment> {
    let text = text.replace("\r\n", "\n");
    let rest = text.strip_prefix("---\n")?;
    let end = rest.find("\n---")?;
    let (header, body) = rest.split_at(end);
    let body = body.trim_start_matches("\n---").trim();
    let mut kind = String::new();
    let mut area = String::new();
    let mut protocol = false;
    for line in header.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim().to_owned();
        match key.trim() {
            "kind" => kind = value,
            "area" => area = value,
            "protocol" => protocol = value == "true",
            _ => {}
        }
    }
    Some(Fragment {
        file: file.to_owned(),
        kind,
        area,
        protocol,
        text: body.to_owned(),
    })
}

fn decode(content: &str) -> Option<String> {
    let compact: String = content.split_whitespace().collect();
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(compact)
        .ok()?;
    String::from_utf8(bytes).ok()
}

/// Reads the fragments of changelog.d/ on main; `known` keeps those read already, by the hash
/// of their blob.
async fn fragments(
    github: &GitHub,
    known: &mut HashMap<String, Fragment>,
) -> Option<Vec<Fragment>> {
    let entries = github
        .fetch::<Vec<EntryJson>>("contents/changelog.d?ref=main")
        .await?;
    let mut fragments = Vec::new();
    for entry in entries
        .iter()
        .filter(|entry| {
            entry.kind == "file" && entry.name.ends_with(".md") && entry.name != "README.md"
        })
        .take(MAX_FRAGMENTS)
    {
        if let Some(fragment) = known.get(&entry.sha) {
            fragments.push(fragment.clone());
            continue;
        }
        let Some(text) = github
            .fetch::<ContentJson>(&format!("git/blobs/{}", entry.sha))
            .await
            .and_then(|blob| blob.content)
            .and_then(|content| decode(&content))
        else {
            continue;
        };
        if let Some(fragment) = fragment(&entry.name, &text) {
            if known.len() < 4 * MAX_FRAGMENTS {
                known.insert(entry.sha.clone(), fragment.clone());
            }
            fragments.push(fragment);
        }
    }
    // the newest first, as the files are named by their day
    fragments.sort_by(|a, b| b.file.cmp(&a.file));
    Some(fragments)
}

/// Reads what the Releases page needs of GitHub.
pub async fn read(github: &GitHub, known: &mut HashMap<String, Fragment>) -> ReleasesRead {
    let release_runs = github.fetch::<RunsJson>("actions/workflows/release.yml/runs?per_page=5");
    let nightly_path = format!("actions/workflows/nightly.yml/runs?per_page={NIGHTLY_RUNS}");
    let nightly_runs = github.fetch::<RunsJson>(&nightly_path);
    let workflow = github.fetch::<WorkflowJson>("actions/workflows/nightly.yml");
    let tags = github.fetch::<Vec<RefJson>>("git/matching-refs/tags/v");
    let cargo = github.fetch::<ContentJson>("contents/Cargo.toml?ref=main");
    let (release_runs, nightly_runs, workflow, tags, cargo) =
        tokio::join!(release_runs, nightly_runs, workflow, tags, cargo);

    let release_runs = match release_runs {
        Some(runs) => {
            let mut views = Vec::new();
            for (at, run) in runs.workflow_runs.iter().enumerate() {
                // the jobs of the newest only, and of any still going
                let jobs = if at == 0 || run.status != "completed" {
                    jobs(github, run.id).await.unwrap_or_default()
                } else {
                    Vec::new()
                };
                views.push(run_view("release", run, &jobs));
            }
            Some(views)
        }
        None => None,
    };

    let nightly_read = nightly_runs.is_some();
    let mut nightly_run = None;
    let mut idle = None;
    if let Some(runs) = nightly_runs {
        for (at, run) in runs.workflow_runs.iter().enumerate() {
            let jobs = jobs(github, run.id).await;
            if at == 0 {
                let jobs = jobs.as_deref().unwrap_or_default();
                nightly_run = Some(run_view("nightly", run, jobs));
            }
            if run.status != "completed" {
                continue;
            }
            // without its jobs, nothing tells whether it built
            if let Some(jobs) = jobs.filter(|jobs| built_nothing(run, jobs)) {
                idle = Some(Idle {
                    at: seconds(run.updated_at.as_deref()),
                    reason: idle_reason(github, &jobs).await,
                    url: run.html_url.clone(),
                });
            }
            // the newest run that ended tells: built or not
            break;
        }
    }

    ReleasesRead {
        release_runs,
        nightly_run,
        nightly_read,
        idle,
        paused: workflow.map(|workflow| workflow.state.starts_with("disabled")),
        released: tags.map(|tags| {
            tags.iter()
                .filter_map(|tag| tag.name.strip_prefix("refs/tags/v"))
                .filter(|version| numbers(version).is_some())
                .map(str::to_owned)
                .collect()
        }),
        main_version: cargo
            .and_then(|file| file.content)
            .and_then(|content| decode(&content))
            .and_then(|text| workspace_version(&text)),
        fragments: fragments(github, known).await,
    }
}

// ---- the numbers of a release ---------------------------------------------------------------

/// The numbers of a version without its pre-release: `0.30.0-nightly.1` → (0, 30, 0); `v0.29`
/// → (0, 29, 0). None for what is not a version.
pub fn numbers(version: &str) -> Option<(u64, u64, u64)> {
    let core = version.trim().trim_start_matches('v');
    let core = core.split('-').next()?;
    let parts: Vec<&str> = core.split('.').collect();
    if !(2..=3).contains(&parts.len())
        || parts.iter().any(|part| {
            part.is_empty() || part.len() > 9 || !part.bytes().all(|b| b.is_ascii_digit())
        })
    {
        return None;
    }
    let number = |at: usize| parts.get(at).map_or(Some(0), |part| part.parse().ok());
    Some((number(0)?, number(1)?, number(2)?))
}

/// A version as a release is asked for and tagged: `0.30`, `0.29.1`.
pub fn written((major, minor, patch): (u64, u64, u64)) -> String {
    if patch == 0 {
        format!("{major}.{minor}")
    } else {
        format!("{major}.{minor}.{patch}")
    }
}

/// The numbers New release offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposed {
    pub minor: String,
    /// The next major, `1.0`; none when `minor` is one already.
    pub major: Option<String>,
    /// None before any release.
    pub patch: Option<String>,
}

/// The numbers New release offers: the next minor, the next major and the next patch after the
/// newest version released, or the version of main when it is newer and not released yet.
pub fn proposed(released: &[String], main: Option<&str>) -> Proposed {
    let newest = released.iter().filter_map(|version| numbers(version)).max();
    let main = main.and_then(numbers);
    let mut minor = match newest {
        Some((major, minor, _)) => (major, minor + 1, 0),
        None => main.unwrap_or((0, 1, 0)),
    };
    if let Some(main) = main.filter(|main| main.2 == 0 && *main > minor) {
        minor = main;
    }
    Proposed {
        minor: written(minor),
        major: (minor.1 != 0).then(|| written((minor.0 + 1, 0, 0))),
        patch: newest.map(|(major, minor, patch)| written((major, minor, patch + 1))),
    }
}

/// The label of a version, as every screen writes it: `v0.30`, `v0.29.1`
/// (`version_label` of the launcher).
pub fn label(version: &str) -> String {
    let version = version.trim().trim_start_matches('v');
    let (core, pre) = match version.find('-') {
        Some(at) => version.split_at(at),
        None => (version, ""),
    };
    let core = match core.strip_suffix(".0") {
        Some(short) if core.split('.').count() == 3 => short,
        _ => core,
    };
    format!("v{core}{pre}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_numbers_proposed_come_after_every_version_released() {
        let released: Vec<String> = ["0.27.1", "0.28", "0.29"].map(String::from).to_vec();
        let offered = proposed(&released, Some("0.29.0"));
        let Proposed {
            minor,
            major,
            patch,
        } = offered.clone();
        let newest = released.iter().filter_map(|v| numbers(v)).max().unwrap();
        assert!(numbers(&minor).unwrap() > newest);
        let patch = patch.unwrap();
        assert!(numbers(&patch).unwrap() > newest);
        assert!(numbers(&patch).unwrap() < numbers(&minor).unwrap());
        assert!(numbers(&minor).unwrap() < numbers(&major.unwrap()).unwrap());
        // whatever the order of the tags
        let mut reversed = released.clone();
        reversed.reverse();
        assert_eq!(proposed(&reversed, Some("0.29.0")), offered);
        // a main ahead of the tags is the minor offered; behind them, it changes nothing
        assert_eq!(
            numbers(&proposed(&released, Some("0.31.0")).minor),
            numbers("0.31.0")
        );
        assert_eq!(proposed(&released, Some("0.20.0")).minor, minor);
        assert_eq!(proposed(&[], Some("0.1.0")).patch, None);
    }

    #[test]
    fn a_major_is_offered_once_and_the_next_one_after_it() {
        // from 0.x, 1.0 is offered; a main that is 1.0 already offers it once, not twice
        let released = ["0.30".to_string()];
        let offered = proposed(&released, Some("0.30.0"));
        assert_eq!(numbers(&offered.major.unwrap()), Some((1, 0, 0)));
        let ahead = proposed(&released, Some("1.0.0"));
        assert_eq!(numbers(&ahead.minor), Some((1, 0, 0)));
        assert_eq!(ahead.major, None);
        // once it is out, what follows it
        let after = proposed(&["1.0".to_string()], Some("1.0.0"));
        assert!(numbers(&after.minor) > Some((1, 0, 0)));
        assert_eq!(numbers(&after.major.unwrap()), Some((2, 0, 0)));
    }

    #[test]
    fn a_version_is_written_as_it_is_tagged_and_read_back() {
        for version in ["0.30", "0.29.1", "1.0"] {
            assert_eq!(written(numbers(version).unwrap()), version);
            assert_eq!(numbers(&label(version)), numbers(version));
        }
        assert_eq!(numbers("0.29.0"), numbers("v0.29"));
        assert!(!label("0.29.0").ends_with(".0"));
        assert!(label("0.30.0-nightly.20261216").ends_with("-nightly.20261216"));
        for bad in ["", "latest", "0", "0.x", "0.29.1.2", "-1.0", "0..1"] {
            assert_eq!(numbers(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_version_of_main_is_that_of_the_workspace() {
        let toml = "[package]\nversion = \"9.9.9\"\n\n[workspace.package]\nedition = \"2021\"\nversion = \"0.30.0\"\n";
        assert_eq!(workspace_version(toml).as_deref(), Some("0.30.0"));
        assert_eq!(workspace_version("[package]\nversion = \"1.0.0\"\n"), None);
    }

    #[test]
    fn a_fragment_is_read_with_its_header_and_its_text() {
        let text = "---\nkind: feature        # feature | fix\narea: bedwars\nprotocol: true\n---\nEach base has a `team chest`.\n";
        let read = fragment("2026-12-09-x.md", text).unwrap();
        assert_eq!(read.kind, "feature");
        assert_eq!(read.area, "bedwars");
        assert!(read.protocol);
        assert!(read.text.starts_with("Each base"));
        assert!(!read.text.contains("---"));
        let plain = fragment("a.md", "---\nkind: fix\narea: ui\n---\nText.").unwrap();
        assert!(!plain.protocol);
        assert!(fragment("README.md", "# Changelog fragments\n").is_none());
    }

    fn run(status: &str, conclusion: Option<&str>) -> RunJson {
        RunJson {
            id: 1,
            head_sha: "abc".into(),
            status: status.into(),
            conclusion: conclusion.map(Into::into),
            html_url: "https://ci".into(),
            display_title: None,
            name: None,
            run_started_at: None,
            created_at: None,
            updated_at: None,
        }
    }

    fn job(name: &str, conclusion: Option<&str>) -> JobJson {
        JobJson {
            id: 2,
            name: name.into(),
            status: "completed".into(),
            conclusion: conclusion.map(Into::into),
            started_at: None,
            completed_at: None,
            html_url: None,
        }
    }

    #[test]
    fn a_nightly_built_nothing_when_its_publishing_job_did_not_run() {
        let done = run("completed", Some("success"));
        let skipped = [job("plan", Some("success")), job("forge", Some("skipped"))];
        assert!(built_nothing(&done, &skipped));
        let published = [job("plan", Some("success")), job("forge", Some("success"))];
        assert!(!built_nothing(&done, &published));
        // a failed run is a failure, not an idle one
        assert!(!built_nothing(&run("completed", Some("failure")), &skipped));
        assert!(!built_nothing(&run("in_progress", None), &skipped));
    }

    #[tokio::test]
    async fn a_nightly_whose_jobs_github_does_not_tell_is_not_said_to_have_built_nothing() {
        let runs = serde_json::json!({"workflow_runs": [{
            "id": 1,
            "head_sha": "abc",
            "status": "completed",
            "conclusion": "success",
            "html_url": "https://ci",
        }]});
        // the list of the runs answers, and nothing else does
        let api = axum::Router::new().route(
            "/repos/{owner}/{repo}/actions/workflows/nightly.yml/runs",
            axum::routing::get(|| async { axum::Json(runs) }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, api).await });
        let github = GitHub::new(Some(format!("http://{address}")));
        let read = read(&github, &mut HashMap::new()).await;
        assert!(read.nightly_run.is_some());
        assert_eq!(read.idle, None);
    }

    #[test]
    fn a_job_waiting_for_a_runner_has_not_started() {
        let mut waiting = job("forge", None);
        waiting.status = "queued".into();
        waiting.started_at = Some("2026-12-16T10:00:00Z".into());
        assert_eq!(job_view(&waiting).started_at, None);
        waiting.status = "in_progress".into();
        assert!(job_view(&waiting).started_at.is_some());
    }
}
