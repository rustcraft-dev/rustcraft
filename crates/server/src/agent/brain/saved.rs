//! The queues of tasks of the bodies, saved with the world: a goal or a build under way when the
//! world closed is taken up again when the body comes back (the Claude player spawned again, the
//! hand of the player taken again). Only the long tasks are saved, as what they still have to
//! do: a goal as its goal (planned again from what the body holds then), a build as the blocks
//! it still lays. A gesture (a walk, a blow) is not worth keeping.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::goal::GoalOrder;
use super::planner::Goal;
use crate::agent::shapes::ShapeOrder;

/// The file the queues are saved in, beside the memory of the bodies.
pub const SAVED_QUEUES_FILE: &str = "body_queues.json";

/// A task of a queue, as it is saved.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "task", rename_all = "snake_case")]
pub enum SavedTask {
    /// A goal (`body_goal`), by the names of what it asks.
    Goal {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        have: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        count: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reach_y: Option<i32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        kill: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        farm: Option<bool>,
        /// The whole game (`finish`), in place of the others.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        finish: Option<bool>,
    },
    /// A build (`body_build`): the blocks it still lays, in order.
    Build { cells: Vec<SavedCell> },
}

/// A block a build still lays.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedCell {
    pub at: [i32; 3],
    pub block: String,
}

impl SavedTask {
    /// The task of a goal.
    pub fn of_goal(goal: Goal) -> Self {
        match goal {
            Goal::Have { item, count } => Self::Goal {
                have: Some(item.name()),
                count: Some(count),
                reach_y: None,
                kill: None,
                farm: None,
                finish: None,
            },
            Goal::Farm { item, count } => Self::Goal {
                have: Some(item.name()),
                count: Some(count),
                reach_y: None,
                kill: None,
                farm: Some(true),
                finish: None,
            },
            Goal::ReachY(y) => Self::Goal {
                have: None,
                count: None,
                reach_y: Some(y),
                kill: None,
                farm: None,
                finish: None,
            },
            Goal::Kill(mob) => Self::Goal {
                have: None,
                count: None,
                reach_y: None,
                kill: Some(mob.name().to_string()),
                farm: None,
                finish: None,
            },
        }
    }

    /// The task of the goal `finish`.
    pub fn finish() -> Self {
        Self::Goal {
            have: None,
            count: None,
            reach_y: None,
            kill: None,
            farm: None,
            finish: Some(true),
        }
    }

    /// What `body_goal` would have asked, for a saved goal.
    pub fn goal_order(&self) -> Option<GoalOrder> {
        match self {
            Self::Goal {
                have,
                count,
                reach_y,
                kill,
                farm,
                finish,
            } => Some(GoalOrder {
                have: have.clone(),
                count: *count,
                reach_y: *reach_y,
                kill: kill.clone(),
                farm: *farm,
                finish: *finish,
                ..Default::default()
            }),
            Self::Build { .. } => None,
        }
    }

    /// The shapes of `body_build` that lay what a saved build still lays: a cell each.
    pub fn build_shapes(&self) -> Option<Vec<ShapeOrder>> {
        let Self::Build { cells } = self else {
            return None;
        };
        cells
            .iter()
            .map(|cell| {
                serde_json::from_value(serde_json::json!({
                    "shape": "box",
                    "from": cell.at,
                    "to": cell.at,
                    "block": cell.block,
                }))
                .ok()
            })
            .collect()
    }

    /// A short line for the events: "goal have 1 diamond", "build of 12 blocks".
    pub fn describe(&self) -> String {
        match self {
            Self::Goal {
                finish: Some(true), ..
            } => format!("goal: {}", super::goal::finish::NAME),
            Self::Goal { .. } => match self.goal_order().map(|order| order.goal()) {
                Some(Ok(goal)) => format!("goal: {goal}"),
                _ => "goal".to_string(),
            },
            Self::Build { cells } => format!("build of {} blocks", cells.len()),
        }
    }
}

/// The saved queues of the bodies, by the name of the body (`claude`, `player`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SavedQueues {
    pub bodies: BTreeMap<String, Vec<SavedTask>>,
}

impl SavedQueues {
    /// The queues saved in the folder `dir`, or none.
    pub fn load(dir: &Path) -> Self {
        std::fs::read_to_string(dir.join(SAVED_QUEUES_FILE))
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Saves the queues in the folder `dir`, through a file renamed over the last one.
    pub fn save(&self, dir: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        let text = serde_json::to_string(self).map_err(std::io::Error::other)?;
        let file = dir.join(SAVED_QUEUES_FILE);
        let partial = file.with_extension("partial");
        std::fs::write(&partial, text)?;
        std::fs::rename(partial, file)
    }

    /// Sets the queue of `body`: an empty one is forgotten.
    pub fn set(&mut self, body: &str, tasks: Vec<SavedTask>) {
        if tasks.is_empty() {
            self.bodies.remove(body);
        } else {
            self.bodies.insert(body.to_string(), tasks);
        }
    }

    /// Takes the queue of `body`, if one was saved.
    pub fn take(&mut self, body: &str) -> Vec<SavedTask> {
        self.bodies.remove(body).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::world::ItemId;

    #[test]
    fn saved_queues_are_loaded_back_as_they_were_saved() {
        let dir = tempfile::tempdir().unwrap();
        let mut queues = SavedQueues::default();
        let item = ItemId::all().next().expect("an item");
        queues.set(
            "claude",
            vec![
                SavedTask::of_goal(Goal::Have { item, count: 3 }),
                SavedTask::Build {
                    cells: vec![SavedCell {
                        at: [1, 2, 3],
                        block: "stone".to_string(),
                    }],
                },
            ],
        );
        queues.save(dir.path()).unwrap();
        assert_eq!(SavedQueues::load(dir.path()), queues);
        assert!(SavedQueues::load(&dir.path().join("none"))
            .bodies
            .is_empty());
    }

    /// A saved goal names the same goal once read back: what the body is asked again is what it
    /// was asked.
    #[test]
    fn a_saved_goal_asks_the_same_goal_again() {
        let item = ItemId::all().next().expect("an item");
        for goal in [Goal::Have { item, count: 2 }, Goal::ReachY(-12)] {
            let saved = SavedTask::of_goal(goal);
            let order = saved.goal_order().expect("a goal");
            assert_eq!(order.goal(), Ok(goal));
        }
    }
}
