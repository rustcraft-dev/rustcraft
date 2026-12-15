//! The jobs of the workflow Check (`.github/workflows/check.yml`) grouped into the parts the web
//! admin's Pipeline shows, and the verdicts (`ok`, `deploy-ok`). A test reads `check.yml`: a job
//! with no part, or a part of a job that is gone, fails it.

use serde::Serialize;

/// A part of Check, as the Pipeline shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    pub id: &'static str,
    pub label: &'static str,
}

/// The parts, in the order the page shows them.
pub const PARTS: &[Part] = &[
    Part {
        id: "plan",
        label: "Plan",
    },
    Part {
        id: "game",
        label: "Game",
    },
    Part {
        id: "server",
        label: "Server",
    },
    Part {
        id: "mods",
        label: "Mods",
    },
    Part {
        id: "hub",
        label: "Hub",
    },
    Part {
        id: "admin",
        label: "Admin",
    },
    Part {
        id: "launcher",
        label: "Launcher",
    },
    Part {
        id: "web",
        label: "Web",
    },
    Part {
        id: "android",
        label: "Android",
    },
    Part {
        id: "sound",
        label: "Sound",
    },
    Part {
        id: "lint",
        label: "Lint",
    },
    Part {
        id: "install",
        label: "Install",
    },
    Part {
        id: "e2e-all",
        label: "e2e-all",
    },
];

/// Where a job of `check.yml` goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// One of [`PARTS`], by its id.
    Part(&'static str),
    /// `ok` or `deploy-ok`: shown as the verdicts, not as a part.
    Verdict,
}

/// How GitHub names a job's runs: its id, `<id> (<matrix values>)` for a matrix, or its `name:`
/// when it has one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApiName {
    /// The id, or the id and its matrix in brackets.
    Id,
    /// A `name:` that starts with this text (the rest comes from the matrix).
    Prefix(&'static str),
    /// A `name:` made of the matrix alone: the runs no other job claims.
    Rest,
}

/// A job of `check.yml`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Job {
    pub id: &'static str,
    pub place: Place,
    pub api: ApiName,
}

const fn job(id: &'static str, part: &'static str) -> Job {
    Job {
        id,
        place: Place::Part(part),
        api: ApiName::Id,
    }
}

/// Every job of `check.yml`, and where it goes.
pub const JOBS: &[Job] = &[
    job("plan", "plan"),
    job("fmt", "lint"),
    job("test-hygiene", "lint"),
    job("clippy", "lint"),
    job("web-check", "web"),
    job("android-check", "android"),
    job("shared-server", "server"),
    job("native-mods", "mods"),
    job("client-unit", "game"),
    job("client-e2e", "game"),
    job("hub", "hub"),
    job("hub-admin", "admin"),
    job("launcher", "launcher"),
    job("launcher-macos", "launcher"),
    job("launcher-installer", "launcher"),
    job("audio-lint", "sound"),
    Job {
        id: "install-linux",
        place: Place::Part("install"),
        api: ApiName::Rest,
    },
    Job {
        id: "install-play",
        place: Place::Part("install"),
        api: ApiName::Prefix("just play ("),
    },
    job("e2e-all", "e2e-all"),
    job("e2e-report", "e2e-all"),
    Job {
        id: "deploy-ok",
        place: Place::Verdict,
        api: ApiName::Id,
    },
    Job {
        id: "ok",
        place: Place::Verdict,
        api: ApiName::Id,
    },
];

/// The job of `check.yml` a run named `name` by GitHub belongs to; the one of [`ApiName::Rest`]
/// when no other claims it.
pub fn job_of(name: &str) -> Option<&'static Job> {
    let claimed = JOBS.iter().find(|job| match job.api {
        ApiName::Id => {
            name == job.id
                || name
                    .strip_prefix(job.id)
                    .is_some_and(|rest| rest.starts_with(" ("))
        }
        ApiName::Prefix(prefix) => name.starts_with(prefix),
        ApiName::Rest => false,
    });
    claimed.or_else(|| JOBS.iter().find(|job| job.api == ApiName::Rest))
}

/// The state of a run or a job, as the page shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Running,
    Success,
    Failure,
    Cancelled,
    /// A job the plan did not call for; never a run's.
    Skipped,
}

/// The state of a run or job from GitHub's `status` and `conclusion`; none for a run that ended
/// in a way of its own (neutral, stale…).
pub fn state(status: &str, conclusion: Option<&str>) -> Option<State> {
    Some(match (status, conclusion) {
        ("completed", Some("success" | "neutral")) => State::Success,
        ("completed", Some("failure" | "timed_out" | "startup_failure")) => State::Failure,
        ("completed", Some("cancelled")) => State::Cancelled,
        ("completed", Some("skipped")) => State::Skipped,
        ("completed", _) => return None,
        _ => State::Running,
    })
}

/// The state of a part from those of its jobs: red when one failed, then cancelled, then
/// running; skipped when none ran; green otherwise.
pub fn part_state(jobs: &[State]) -> State {
    for state in [State::Failure, State::Cancelled, State::Running] {
        if jobs.contains(&state) {
            return state;
        }
    }
    if jobs.iter().all(|state| *state == State::Skipped) {
        State::Skipped
    } else {
        State::Success
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    /// The jobs of `check.yml`, each with its `name:` when it has one.
    fn workflow_jobs() -> Vec<(String, Option<String>)> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../.github/workflows/check.yml");
        let text = std::fs::read_to_string(&path).expect("check.yml is in the checkout");
        let jobs = text.split("\njobs:\n").nth(1).expect("check.yml has jobs");
        let mut found = Vec::new();
        for line in jobs.lines() {
            let indented = line.len() - line.trim_start().len();
            if indented == 2 && line.trim_end().ends_with(':') && !line.trim().starts_with('#') {
                found.push((line.trim().trim_end_matches(':').to_owned(), None));
            } else if indented == 4 {
                if let (Some(name), Some(last)) =
                    (line.trim().strip_prefix("name: "), found.last_mut())
                {
                    last.1.get_or_insert_with(|| name.trim().to_owned());
                }
            }
        }
        assert!(!found.is_empty(), "no job read from {}", path.display());
        found
    }

    #[test]
    fn every_job_of_check_has_a_part_and_every_part_a_job() {
        let jobs = workflow_jobs();
        let read: BTreeSet<&str> = jobs.iter().map(|(id, _)| id.as_str()).collect();
        let known: BTreeSet<&str> = JOBS.iter().map(|job| job.id).collect();
        let missing: Vec<_> = read.difference(&known).collect();
        assert!(
            missing.is_empty(),
            "jobs of check.yml with no part in ship::checks::JOBS: {missing:?}"
        );
        let gone: Vec<_> = known.difference(&read).collect();
        assert!(
            gone.is_empty(),
            "jobs of ship::checks::JOBS no longer in check.yml: {gone:?}"
        );
        for job in JOBS {
            if let Place::Part(part) = job.place {
                assert!(
                    PARTS.iter().any(|known| known.id == part),
                    "{}: no part {part}",
                    job.id
                );
            }
        }
        for part in PARTS {
            assert!(
                JOBS.iter().any(|job| job.place == Place::Part(part.id)),
                "the part {} has no job",
                part.id
            );
        }
    }

    #[test]
    fn each_job_is_named_as_github_names_its_runs() {
        let mut rest = 0;
        for (id, name) in workflow_jobs() {
            let job = JOBS.iter().find(|job| job.id == id).expect("checked above");
            match (job.api, name.as_deref()) {
                (ApiName::Id, None) => {}
                (ApiName::Prefix(prefix), Some(name)) => {
                    assert!(
                        name.starts_with(prefix),
                        "{id}: its name {name:?} does not start with {prefix:?}"
                    )
                }
                (ApiName::Rest, Some(name)) => {
                    rest += 1;
                    assert!(
                        name.starts_with("${{"),
                        "{id}: its name {name:?} is not the matrix alone"
                    );
                }
                (api, name) => panic!("{id}: named {name:?} in check.yml, {api:?} in JOBS"),
            }
        }
        assert!(
            rest <= 1,
            "two jobs would claim the runs no other job claims"
        );
    }

    #[test]
    fn a_run_goes_to_its_job_matrix_or_not() {
        assert_eq!(job_of("hub").map(|job| job.id), Some("hub"));
        assert_eq!(job_of("hub-admin").map(|job| job.id), Some("hub-admin"));
        assert_eq!(
            job_of("client-e2e (2)").map(|job| job.id),
            Some("client-e2e")
        );
        assert_eq!(
            job_of("just play (macos-latest)").map(|job| job.id),
            Some("install-play")
        );
        assert_eq!(job_of("debian:13").map(|job| job.id), Some("install-linux"));
    }

    #[test]
    fn a_part_is_red_first_then_running_then_green_or_skipped() {
        use State::*;
        assert_eq!(part_state(&[Success, Failure, Running]), Failure);
        assert_eq!(part_state(&[Success, Running]), Running);
        assert_eq!(part_state(&[Success, Skipped]), Success);
        assert_eq!(part_state(&[Skipped, Skipped]), Skipped);
        assert_eq!(part_state(&[]), Skipped);
        assert_eq!(state("in_progress", None), Some(Running));
        assert_eq!(state("completed", Some("timed_out")), Some(Failure));
        assert_eq!(state("completed", Some("skipped")), Some(Skipped));
    }
}
