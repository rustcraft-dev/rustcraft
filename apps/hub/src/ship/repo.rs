//! What the Pipeline reads of the repository on GitHub: the last commits of `main`, how far the
//! machine is behind, the runs of Check and the jobs of the newest, the nightly's last run, the
//! open pull requests of Dependabot. Never the releases of GitHub: the Forge holds them. A few requests at each read, which the caller
//! keeps for a while ([`super::Ship`]).

use serde::Deserialize;

use crate::github::{is_commit, GitHub};

/// The commits of `main` the Pipeline lists.
pub const COMMITS: usize = 10;
/// The runs of Check read: enough to find those of the last commits.
const CHECK_RUNS: usize = 30;

#[derive(Clone, Debug, Default, Deserialize)]
pub struct CommitJson {
    pub sha: String,
    pub commit: CommitInner,
    #[serde(default)]
    pub author: Option<UserJson>,
}

impl CommitJson {
    /// The first line of its message.
    pub fn title(&self) -> String {
        let message = &self.commit.message;
        message.lines().next().unwrap_or("").to_owned()
    }

    /// When it was committed, in Unix seconds.
    pub fn pushed_at(&self) -> Option<u64> {
        let when = self.commit.committer.as_ref()?;
        super::seconds(when.date.as_deref())
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct CommitInner {
    pub message: String,
    #[serde(default)]
    pub committer: Option<WhenJson>,
    #[serde(default)]
    pub author: Option<WhenJson>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct WhenJson {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub date: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct UserJson {
    pub login: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CompareJson {
    pub ahead_by: u32,
    pub html_url: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct RunJson {
    pub id: u64,
    pub head_sha: String,
    pub status: String,
    #[serde(default)]
    pub conclusion: Option<String>,
    pub html_url: String,
    #[serde(default)]
    pub display_title: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub run_started_at: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct RunsJson {
    pub(super) workflow_runs: Vec<RunJson>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct JobJson {
    pub id: u64,
    pub name: String,
    pub status: String,
    #[serde(default)]
    pub conclusion: Option<String>,
    #[serde(default)]
    pub started_at: Option<String>,
    #[serde(default)]
    pub completed_at: Option<String>,
    #[serde(default)]
    pub html_url: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct JobsJson {
    pub(super) jobs: Vec<JobJson>,
}

#[derive(Deserialize)]
struct PullJson {
    user: UserJson,
}

/// What was read; each part empty or none when GitHub did not tell.
#[derive(Clone, Debug, Default)]
pub struct RepoRead {
    /// Newest first.
    pub commits: Vec<CommitJson>,
    /// `compare/<machine>...main`.
    pub compare: Option<CompareJson>,
    /// The runs of Check on `main`, newest first.
    pub check_runs: Vec<RunJson>,
    /// The jobs of the newest of them.
    pub jobs: Vec<JobJson>,
    /// The newest run of the workflow Nightly.
    pub nightly_run: Option<RunJson>,
    /// The open pull requests of Dependabot; none when GitHub did not tell.
    pub dependabot: Option<usize>,
}

/// Reads the repository, for a machine that runs `deployed`.
pub async fn read(github: &GitHub, deployed: &str) -> RepoRead {
    let commits_path = format!("commits?sha=main&per_page={COMMITS}");
    let runs_path = format!("actions/workflows/check.yml/runs?branch=main&per_page={CHECK_RUNS}");
    let commits = github.fetch::<Vec<CommitJson>>(&commits_path);
    let compare = async {
        if is_commit(deployed) {
            github
                .fetch::<CompareJson>(&format!("compare/{deployed}...main"))
                .await
        } else {
            None
        }
    };
    let check_runs = github.fetch::<RunsJson>(&runs_path);
    let nightly_runs = github.fetch::<RunsJson>("actions/workflows/nightly.yml/runs?per_page=1");
    let pulls = github.fetch::<Vec<PullJson>>("pulls?state=open&per_page=100");
    let (commits, compare, check_runs, nightly_runs, pulls) =
        tokio::join!(commits, compare, check_runs, nightly_runs, pulls);
    let check_runs = check_runs
        .map(|runs| runs.workflow_runs)
        .unwrap_or_default();
    let jobs = match check_runs.first() {
        Some(run) => github
            .fetch::<JobsJson>(&format!("actions/runs/{}/jobs?per_page=100", run.id))
            .await
            .map(|jobs| jobs.jobs)
            .unwrap_or_default(),
        None => Vec::new(),
    };
    RepoRead {
        commits: commits.unwrap_or_default(),
        compare,
        check_runs,
        jobs,
        nightly_run: nightly_runs.and_then(|runs| runs.workflow_runs.into_iter().next()),
        dependabot: pulls.map(|pulls| {
            pulls
                .iter()
                .filter(|pull| pull.user.login.starts_with("dependabot"))
                .count()
        }),
    }
}
