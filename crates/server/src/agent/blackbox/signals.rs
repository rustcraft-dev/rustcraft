//! The signals of a request (`request.json`): what tells, from its lines alone, that it went
//! wrong for the player. They are read from each line written under the request
//! (`Signs::observe`), and named when `request.json` is written (`Signs::names`). The names and
//! the kinds are those of the reports (`docs/reference/architecture/telemetry.md`) and of the
//! reader (`tools/dev/claude_run.py`), which derives the same ones for older sessions.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::request::{fingerprint, Origin};
use super::Src;

/// The tools that change the world, by their edit (as the reader counts them).
const WORLD_TOOLS: [&str; 9] = [
    "build",
    "furnish",
    "terraform",
    "path",
    "scatter",
    "copy_style",
    "undo",
    "undo_build",
    "redo",
];

/// The words by which Claude says it did something: a simple heuristic, as the reader's.
const SAID_DONE: [&str; 14] = [
    "built",
    "placed",
    "laid",
    "added",
    "made",
    "finished",
    "done",
    "construit",
    "posé",
    "pose",
    "ajouté",
    "ajoute",
    "fini",
    "fait",
];

/// How many times the same failure makes an error repeated.
const REPEATED: u32 = 2;
/// How far over the median of its kind a time or a cost is an outlier, and how many requests
/// of the kind the median needs.
const OUTLIER_TIMES: f64 = 3.0;
const MEDIAN_OF: usize = 3;

/// What the lines of a request showed so far, for its signals.
#[derive(Debug, Clone, Default)]
pub struct Signs {
    undone: bool,
    proposal_refused: bool,
    hand_taken: bool,
    body_stuck: bool,
    /// The failures of its calls, by the fingerprint of the tool, its arguments and its answer.
    failures: BTreeMap<String, u32>,
    said_done: bool,
    /// The tools called, by their short name, and whether one plays the body.
    tools: BTreeSet<String>,
    play: bool,
    /// Whether a line told the world changed.
    changed: bool,
    /// The incidents written for it.
    pub incidents: u32,
}

/// The name of a tool without the prefix of its server (`mcp__rustcraft__build`: `build`).
fn short(tool: &str) -> &str {
    match tool.strip_prefix("mcp__") {
        Some(_) => tool.rsplit("__").next().unwrap_or(tool),
        None => tool,
    }
}

impl Signs {
    /// Reads the line `line` of `src`, written under the request.
    pub fn observe(&mut self, src: Src, line: &Value) {
        let ev = line["ev"].as_str().unwrap_or_default();
        match src {
            Src::World if ev == "edit_undone" => self.undone = true,
            // a picture is no change; any other line of the world is
            Src::World => self.changed = true,
            Src::Player => {
                if ev.contains("undo") {
                    self.undone = true;
                }
                if ev == "proposal_refused" {
                    self.proposal_refused = true;
                }
                if ev == "hand_taken" || ev == "stop" {
                    self.hand_taken = true;
                }
            }
            Src::Tool if ev == "effect" => {
                let tool = short(line["tool"].as_str().unwrap_or_default());
                if tool == "propose"
                    && (line["refused"] == Value::Bool(true)
                        || line["chosen"] == Value::Bool(false))
                {
                    self.proposal_refused = true;
                }
                if line["laid"].as_u64().is_some_and(|laid| laid > 0) {
                    self.changed = true;
                }
            }
            Src::Claude if ev == "called" => {
                let tool = short(line["tool"].as_str().unwrap_or_default()).to_string();
                let input = &line["input"];
                self.play |= tool == "take_hand"
                    || tool == "body_goal"
                    || input["op"] == "body_goal"
                    || input["action"] == "take_hand";
                self.tools.insert(tool);
            }
            Src::Claude if ev == "text" => {
                let text = line["text"].as_str().unwrap_or_default().to_lowercase();
                self.said_done |= text
                    .split(|c: char| !c.is_alphanumeric())
                    .any(|word| SAID_DONE.contains(&word));
            }
            Src::Body if ev == "stuck" => self.body_stuck = true,
            _ => {}
        }
    }

    /// The call of `tool` with `input` failed, answered `text`.
    pub fn failed(&mut self, tool: &str, input: &Value, text: &str) {
        let key = format!("{}\n{input}\n{text}", short(tool));
        *self.failures.entry(fingerprint(&key)).or_default() += 1;
    }

    /// The kind of the request, as the reports name it: play, script, propose, build, routine,
    /// question, the first that fits.
    pub fn kind(&self, origin: &Origin) -> &'static str {
        let world = WORLD_TOOLS.iter().any(|tool| self.tools.contains(*tool));
        if self.play {
            "play"
        } else if self.tools.contains("run_script") {
            "script"
        } else if self.tools.contains("propose") {
            "propose"
        } else if self.changed || world {
            "build"
        } else if matches!(origin, Origin::Routine(_) | Origin::Watch) {
            "routine"
        } else {
            "question"
        }
    }

    /// The names of its signals: `rephrased` whether a later request corrected it, `stopped`
    /// whether the player stopped it, `ended` whether its threads ended their answers, and
    /// `outlier` whether its time or its cost is far over those of its kind.
    pub fn names(
        &self,
        origin: &Origin,
        rephrased: bool,
        stopped: bool,
        ended: bool,
        outlier: bool,
    ) -> Vec<&'static str> {
        let world = WORLD_TOOLS.iter().any(|tool| self.tools.contains(*tool));
        let kind = self.kind(origin);
        let signals = [
            ("undone", self.undone),
            ("rephrased", rephrased),
            ("proposal_refused", self.proposal_refused),
            ("hand_taken", self.hand_taken || stopped),
            (
                "repeated_error",
                self.failures.values().any(|count| *count >= REPEATED),
            ),
            // Claude says it built while what it called laid nothing
            ("said_not_done", self.said_done && world && !self.changed),
            ("body_stuck", self.body_stuck),
            ("outlier", outlier),
            // a request to build that ended without any effect on the world
            ("no_effect", kind == "build" && !self.changed && ended),
        ];
        signals
            .into_iter()
            .filter(|(_, on)| *on)
            .map(|(name, _)| name)
            .collect()
    }
}

/// Whether `value` is more than `OUTLIER_TIMES` the median of `others`, which need
/// `MEDIAN_OF` values at least.
pub fn over_median(value: f64, mut others: Vec<f64>) -> bool {
    if others.len() < MEDIAN_OF {
        return false;
    }
    others.sort_by(f64::total_cmp);
    let half = others.len() / 2;
    let median = match others.len() % 2 {
        0 => (others[half - 1] + others[half]) / 2.0,
        _ => others[half],
    };
    median > 0.0 && value > OUTLIER_TIMES * median
}
