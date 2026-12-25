//! The parts the threads of `/claude` play (`Role`), and the settings the player gives them
//! without building the game again: `<game folder>/agent/claude.json`, written with its defaults
//! the first time the bridge opens for Claude and read again as each thread starts.
//!
//! ```json
//! {
//!   "models": { "claude": null, "agents": "sonnet", "inspector": "haiku" },
//!   "inspection": true,
//!   "inspect_from": 500,
//!   "direct_cells": 256,
//!   "initiative": true,
//!   "routines": true,
//!   "watch_minutes": 30
//! }
//! ```
//!
//! A model is what `claude --model` takes (an alias such as `opus`, `sonnet`, `haiku`, or a full
//! name); `null` leaves the default of the CLI. `inspection` sends an inspector after each agent
//! that changed at least `inspect_from` blocks. `direct_cells` is the largest build Claude lays
//! itself, without an agent, for a small request (a torch, a bench, a door): 0 hands every build
//! to an agent. `initiative` lets the game tell Claude what happens (night, the player hurt, a mob
//! near the base, a rare ore, a visitor), for it to tell the player in a sentence, once every 5
//! minutes at most, never acting (`super::watch`): the night and the player hurt are told by the
//! game itself, the rest wakes Claude, once every `watch_minutes` at most; `routines` runs the routines the player asked
//! Claude for. A field left out keeps its default.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The file of the settings, in the folder of the bridge (`super::AGENT_DIR`).
pub const SETTINGS_FILE: &str = "claude.json";
/// The longest name of a model.
const MODEL_CHARS: usize = 100;

/// The part a thread plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Claude, who talks with the player and directs the others.
    Claude,
    /// An agent that does a task in the world.
    Agent,
    /// An inspector that looks at what an agent built, and has it corrected.
    Inspector,
}

/// The model of each part: none for the default of the CLI.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Models {
    pub claude: Option<String>,
    pub agents: Option<String>,
    pub inspector: Option<String>,
}

/// What the player set for the threads of `/claude`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub models: Models,
    /// Whether an inspector looks at the work of each agent that built...
    pub inspection: bool,
    /// ...at least this many blocks.
    pub inspect_from: u64,
    /// The most cells a build of Claude itself may lay (twice that from one message of the
    /// player); 0 for none, every build going to an agent.
    pub direct_cells: u64,
    /// Whether the game tells Claude what happens in the world, for it to tell the player.
    pub initiative: bool,
    /// Whether the routines the player asked for run.
    pub routines: bool,
    /// The fewest minutes of the world between two messages of the watch to Claude.
    pub watch_minutes: u64,
}

/// The minutes between two messages of the watch to Claude, by default: a wake costs a turn of
/// Claude, the cache of its conversation often gone by then.
pub const WATCH_MINUTES: u64 = 30;

/// The fewest blocks an agent changes for an inspector to look at its work, by default: a small
/// house or a tower; a path, a bench or a few torches are not inspected.
pub const INSPECT_FROM: u64 = 500;
/// The largest build of Claude itself, by default: a retouch, a door, a bench, a small pond.
pub const DIRECT_CELLS: u64 = 256;

impl Default for Settings {
    fn default() -> Self {
        Self {
            models: Models::default(),
            inspection: true,
            inspect_from: INSPECT_FROM,
            direct_cells: DIRECT_CELLS,
            initiative: true,
            routines: true,
            watch_minutes: WATCH_MINUTES,
        }
    }
}

/// The settings file in the folder `dir` of the bridge.
pub fn settings_file(dir: &Path) -> PathBuf {
    dir.join(SETTINGS_FILE)
}

/// Whether `model` may be handed to `--model`: a name of letters, digits and `-._:[]@/`.
fn is_model(model: &str) -> bool {
    let allowed = |c: char| c.is_ascii_alphanumeric() || "-._:[]@/".contains(c);
    (1..=MODEL_CHARS).contains(&model.len()) && model.chars().all(allowed)
}

impl Settings {
    /// The settings in the folder `dir` of the bridge: the defaults when there are none, or when
    /// the file cannot be read (told in the log).
    pub fn load(dir: &Path) -> Self {
        let file = settings_file(dir);
        let Ok(text) = std::fs::read_to_string(&file) else {
            return Self::default();
        };
        serde_json::from_str(&text).unwrap_or_else(|err| {
            bevy::log::warn!("{}: {err}; the defaults are used", file.display());
            Self::default()
        })
    }

    /// Writes the default settings in the folder `dir`, for the player to find and change,
    /// unless there are some.
    pub fn write_default(dir: &Path) -> std::io::Result<()> {
        let file = settings_file(dir);
        if file.exists() {
            return Ok(());
        }
        let text = serde_json::to_string_pretty(&Self::default()).unwrap_or_default();
        super::write_whole(&file, &text, true)
    }

    /// The model of the part `role`, if one was set and is a name the CLI may take.
    pub fn model(&self, role: Role) -> Option<String> {
        let model = match role {
            Role::Claude => &self.models.claude,
            Role::Agent => &self.models.agents,
            Role::Inspector => &self.models.inspector,
        };
        let model = model.as_deref()?.trim();
        if !is_model(model) {
            bevy::log::warn!("{SETTINGS_FILE}: {model:?} is no name of a model; left out");
            return None;
        }
        Some(model.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bug caught: without a file, or with a broken one, a model was passed that the player
    /// never chose, or the inspection was off.
    #[test]
    fn without_settings_the_cli_chooses_and_inspection_is_on() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::load(dir.path());
        for role in [Role::Claude, Role::Agent, Role::Inspector] {
            assert_eq!(settings.model(role), None);
        }
        assert!(settings.inspection);
        assert!(settings.initiative && settings.routines, "on by default");
        std::fs::write(settings_file(dir.path()), "{ not json").unwrap();
        assert_eq!(Settings::load(dir.path()), Settings::default());
    }

    /// The bug caught: the model of a part went to another, or a value that is no name went to
    /// the command line.
    #[test]
    fn each_part_gets_its_own_model_and_a_wrong_name_none() {
        let dir = tempfile::tempdir().unwrap();
        Settings::write_default(dir.path()).unwrap();
        assert_eq!(Settings::load(dir.path()), Settings::default());
        let text = r#"{ "models": { "agents": "sonnet", "inspector": "a b --x" } }"#;
        std::fs::write(settings_file(dir.path()), text).unwrap();
        let settings = Settings::load(dir.path());
        assert_eq!(settings.model(Role::Agent).as_deref(), Some("sonnet"));
        assert_eq!(settings.model(Role::Claude), None);
        assert_eq!(settings.model(Role::Inspector), None);
        // a file that names only some fields keeps the defaults of the others
        assert!(settings.inspection);
        let defaults = Settings::default();
        assert_eq!(settings.inspect_from, defaults.inspect_from);
        assert_eq!(settings.direct_cells, defaults.direct_cells);
        // and the default file is never written over the player's
        Settings::write_default(dir.path()).unwrap();
        assert_eq!(Settings::load(dir.path()), settings);
    }
}
