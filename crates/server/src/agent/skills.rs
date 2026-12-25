//! The library of skills of `/claude`: the scripts (`super::script`) that did their work well,
//! each kept with its name, its description and the parameters it ran with, so that an agent
//! finds one before it writes a new one (`skill_search`, `skill_read`, then `run_script` with
//! `skill`).
//!
//! - A script run with a `name` and a `description` that ends well is a candidate of its agent.
//!   It is kept once its work is checked: the inspector's verdict passes it (`PASS`), or the
//!   bench reaches its request. A candidate whose work is never checked is not kept.
//! - Kept, it goes to the library of the world (`saves/<world>/claude/skills/<name>.json`).
//!   Checked a second time (another world, another inspection, the bench), it goes to the global
//!   library too (`<game folder>/agent/skills/`), which every world reads after its own.
//! - Each is a JSON file the player may read, edit or remove: `name`, `description`, `source`,
//!   `params` (those of its last good run), `checks` (how many times its work was checked, and
//!   by what), `runs`, `failures`.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// The folder of the skills, in that of the memory of a world and in that of the bridge.
pub const SKILLS_DIR: &str = "skills";
/// The longest name of a skill.
const NAME_CHARS: usize = 60;
/// The longest description of a skill.
const DESCRIPTION_CHARS: usize = 400;
/// The most skills a search answers.
const FOUND: usize = 8;
/// The checks after which a skill goes to the global library.
const GLOBAL_CHECKS: u32 = 2;

/// A skill of the library.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Skill {
    pub name: String,
    pub description: String,
    pub source: String,
    /// The parameters of its last good run: an example for the next.
    pub params: Value,
    /// How many times its work was checked, and by what (`inspector`, `bench`).
    pub checks: u32,
    pub checked_by: Vec<String>,
    /// The runs of it from the library, and those that failed.
    pub runs: u32,
    pub failures: u32,
}

/// Where a skill was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    World,
    Global,
}

impl Scope {
    pub fn name(self) -> &'static str {
        match self {
            Self::World => "world",
            Self::Global => "global",
        }
    }
}

/// The name of a skill as a file: lower case, letters, digits and `-`.
pub fn slug(name: &str) -> String {
    let slug: String = name
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect();
    let slug: Vec<&str> = slug.split('-').filter(|part| !part.is_empty()).collect();
    slug.join("-").chars().take(NAME_CHARS).collect()
}

/// The two libraries a world reads: its own, then the global one.
#[derive(Debug, Clone, Default)]
pub struct Library {
    pub world: Option<PathBuf>,
    pub global: Option<PathBuf>,
}

impl Library {
    /// The library of the world whose memory is in `memory_dir` (`super::memory::dir_of`), and
    /// the global one of the bridge's folder `agent_dir`.
    pub fn new(memory_dir: Option<&Path>, agent_dir: Option<&Path>) -> Self {
        Self {
            world: memory_dir.map(|dir| dir.join(SKILLS_DIR)),
            global: agent_dir.map(|dir| dir.join(SKILLS_DIR)),
        }
    }

    fn dirs(&self) -> impl Iterator<Item = (Scope, &PathBuf)> {
        let world = self.world.iter().map(|dir| (Scope::World, dir));
        world.chain(self.global.iter().map(|dir| (Scope::Global, dir)))
    }

    fn read(file: &Path) -> Option<Skill> {
        serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()
    }

    /// Every skill, those of the world first: one by name.
    pub fn all(&self) -> Vec<(Scope, Skill)> {
        let mut skills: Vec<(Scope, Skill)> = Vec::new();
        for (scope, dir) in self.dirs() {
            let Ok(entries) = std::fs::read_dir(dir) else {
                continue;
            };
            let mut files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
            files.sort();
            for file in files
                .iter()
                .filter(|f| f.extension().is_some_and(|e| e == "json"))
            {
                if let Some(skill) = Self::read(file) {
                    if !skills
                        .iter()
                        .any(|(_, s)| slug(&s.name) == slug(&skill.name))
                    {
                        skills.push((scope, skill));
                    }
                }
            }
        }
        skills
    }

    /// The skill named `name`, from the world's library first.
    pub fn get(&self, name: &str) -> Option<(Scope, Skill)> {
        let slug = slug(name);
        self.dirs()
            .find_map(|(scope, dir)| Some((scope, Self::read(&dir.join(format!("{slug}.json")))?)))
    }

    /// The skills whose name or description hold the most words of `text`, the best first:
    /// their names, descriptions, parameters and scopes, not their sources.
    pub fn search(&self, text: &str) -> Value {
        let words: Vec<String> = text
            .split(|c: char| !c.is_alphanumeric())
            .filter(|word| word.chars().count() > 2)
            .map(str::to_lowercase)
            .collect();
        let mut found: Vec<(usize, Scope, Skill)> = self
            .all()
            .into_iter()
            .filter_map(|(scope, skill)| {
                let haystack = format!("{} {}", skill.name, skill.description).to_lowercase();
                let hits = words
                    .iter()
                    .filter(|word| haystack.contains(word.as_str()))
                    .count();
                (hits > 0 || words.is_empty()).then_some((hits, scope, skill))
            })
            .collect();
        found.sort_by(|a, b| b.0.cmp(&a.0).then(b.2.checks.cmp(&a.2.checks)));
        let skills: Vec<Value> = found
            .into_iter()
            .take(FOUND)
            .map(|(_, scope, skill)| {
                json!({
                    "name": skill.name,
                    "description": skill.description,
                    "params": skill.params,
                    "scope": scope.name(),
                    "checks": skill.checks,
                    "runs": skill.runs,
                })
            })
            .collect();
        json!({ "skills": skills })
    }

    /// Writes `skill` in the library of `scope`.
    fn write(&self, scope: Scope, skill: &Skill) -> std::io::Result<()> {
        let dir = match scope {
            Scope::World => self.world.as_ref(),
            Scope::Global => self.global.as_ref(),
        };
        let Some(dir) = dir else {
            return Ok(());
        };
        let file = dir.join(format!("{}.json", slug(&skill.name)));
        let text = serde_json::to_string_pretty(skill).unwrap_or_default();
        super::write_whole(&file, text, false)
    }

    /// Keeps `candidate`, whose work `by` checked: in the world's library, and in the global
    /// one once it was checked `GLOBAL_CHECKS` times (the bench's world is thrown away: its
    /// checks go to the global library at once). The skill kept.
    pub fn keep(&self, candidate: &Candidate, by: &str) -> std::io::Result<Skill> {
        let name: String = candidate.name.trim().chars().take(NAME_CHARS).collect();
        let description: String = candidate
            .description
            .trim()
            .chars()
            .take(DESCRIPTION_CHARS)
            .collect();
        let checked = |mut skill: Skill| {
            skill.name = name.clone();
            skill.description = description.clone();
            skill.source = candidate.source.clone();
            skill.params = candidate.params.clone();
            skill.checks += 1;
            if !skill.checked_by.iter().any(|b| b == by) {
                skill.checked_by.push(by.to_string());
            }
            skill
        };
        let skill = checked(self.get(&name).map(|(_, skill)| skill).unwrap_or_default());
        self.write(Scope::World, &skill)?;
        if skill.checks >= GLOBAL_CHECKS || self.world.is_none() || by == "bench" {
            // the counts of the global copy are its own: other worlds checked and ran it too
            let global = (self.global.as_ref())
                .and_then(|dir| Self::read(&dir.join(format!("{}.json", slug(&name)))))
                .map_or_else(|| skill.clone(), checked);
            self.write(Scope::Global, &global)?;
        }
        Ok(skill)
    }

    /// Counts a run of the skill `name` from the library, and whether it failed, where it was
    /// found.
    pub fn ran(&self, name: &str, failed: bool) {
        if let Some((scope, mut skill)) = self.get(name) {
            skill.runs += 1;
            if failed {
                skill.failures += 1;
            }
            if let Err(err) = self.write(scope, &skill) {
                bevy::log::warn!("the skill {name} is not written: {err}");
            }
        }
    }
}

/// A script that did its work, waiting for a check of it to be kept.
#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    pub name: String,
    pub description: String,
    pub source: String,
    pub params: Value,
}

/// Whether the verdict of an inspector passes the work: it ends with `PASS`, as its guide asks,
/// and not with `FAIL`.
pub fn passes(verdict: &str) -> bool {
    let last = verdict
        .split(|c: char| !c.is_alphanumeric())
        .rfind(|word| *word == "PASS" || *word == "FAIL");
    last == Some("PASS")
}

/// The tools of the library, for an agent.
pub fn tools() -> Vec<Value> {
    vec![
        json!({
            "name": "skill_search",
            "description": "Searches the library of skills: the scripts that did their work well \
                before, in this world, then in every world. Search it before you write a \
                script; run one with `run_script` and `skill`, with your own `params`. Answers \
                their names, descriptions, the parameters of their last good run, and how many \
                times their work was checked.",
            "inputSchema": {
                "type": "object",
                "properties": { "text": { "type": "string" } },
                "required": ["text"],
                "additionalProperties": false,
            },
        }),
        json!({
            "name": "skill_read",
            "description": "Reads a skill of the library whole: its source, to run it as it is \
                with your `params`, or to start a script of your own from it.",
            "inputSchema": {
                "type": "object",
                "properties": { "name": { "type": "string" } },
                "required": ["name"],
                "additionalProperties": false,
            },
        }),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(name: &str) -> Candidate {
        Candidate {
            name: name.into(),
            description: "a row of small houses, each its own colours".into(),
            source: "build([])".into(),
            params: json!({ "count": 6 }),
        }
    }

    /// The bugs caught: a skill checked once went to every world; one checked twice stayed in
    /// its world; the world's own did not come first.
    #[test]
    fn a_skill_is_kept_in_its_world_then_in_every_world_once_checked_again() {
        let dir = tempfile::tempdir().unwrap();
        let global = dir.path().join("agent");
        let one = Library::new(Some(&dir.path().join("one")), Some(&global));
        let two = Library::new(Some(&dir.path().join("two")), Some(&global));
        one.keep(&candidate("House row"), "inspector").unwrap();
        assert!(one.get("house row").is_some());
        assert!(
            two.get("house row").is_none(),
            "another world does not see it yet"
        );
        one.keep(&candidate("House row"), "inspector").unwrap();
        let (scope, skill) = two.get("House Row").expect("in every world");
        assert_eq!((scope, skill.checks), (Scope::Global, 2));
        // the world's own first
        assert_eq!(one.get("house row").unwrap().0, Scope::World);
        let found = two.search("a row of houses");
        assert_eq!(found["skills"][0]["name"], "House row");
        assert!(found["skills"][0].get("source").is_none());
        assert!(two.search("bridge over a river")["skills"]
            .as_array()
            .unwrap()
            .is_empty());
    }

    /// The bug caught: a skill checked again in one world lost the checks and the runs that the
    /// copy of every world had from another.
    #[test]
    fn a_skill_checked_again_in_a_world_keeps_the_counts_of_the_other_worlds() {
        let dir = tempfile::tempdir().unwrap();
        let global = dir.path().join("agent");
        let [one, two, three] = ["one", "two", "three"]
            .map(|world| Library::new(Some(&dir.path().join(world)), Some(&global)));
        one.keep(&candidate("House row"), "inspector").unwrap();
        for _ in 0..3 {
            two.keep(&candidate("House row"), "the player").unwrap();
        }
        three.ran("house row", true);
        one.keep(&candidate("House row"), "inspector").unwrap();
        let (scope, skill) = three.get("house row").unwrap();
        assert_eq!(scope, Scope::Global);
        assert_eq!((skill.checks, skill.runs, skill.failures), (4, 1, 1));
        assert_eq!(skill.checked_by, ["the player", "inspector"]);
    }

    #[test]
    fn the_bench_keeps_a_skill_for_every_world_at_once() {
        let dir = tempfile::tempdir().unwrap();
        let global = dir.path().join("agent");
        let bench = Library::new(Some(&dir.path().join("bench")), Some(&global));
        bench.keep(&candidate("Tower"), "bench").unwrap();
        let other = Library::new(Some(&dir.path().join("other")), Some(&global));
        assert!(other.get("tower").is_some());
    }

    #[test]
    fn the_verdict_of_an_inspector_passes_on_its_last_word() {
        assert!(passes("Walls fine, roof fine. PASS"));
        assert!(!passes("The roof floats. FAIL"));
        assert!(!passes("PASS would need a door. FAIL."));
        assert!(!passes("Looks good."));
    }

    #[test]
    fn a_name_is_a_safe_file_name() {
        assert_eq!(
            slug("  Rue de 6 maisons / variées! "),
            "rue-de-6-maisons-variées"
        );
        assert!(!slug("../../etc").contains('/'));
    }
}
