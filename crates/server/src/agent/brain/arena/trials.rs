//! The trials: moments of real games replayed in the arena. Each is a folder of `trials/` with a
//! `trial.ron` (what `just claude-run <N> --trial` writes from an incident of the black box of
//! /claude): the world (a seed, or a region a game saved, beside the file), where the feet of the
//! body stood, what it held, its health and food, the difficulty, the tick of the world, the goal
//! it played and, for the goal `finish`, the stage under way; and what is expected of it: the
//! stage under way passes in less than `times` times `ticks`, its time in the arena.
//!
//! A trial replays a defect seen in a game: it stays ignored, since the arena varies with the
//! load of the machine, and tells by its line `ARENA trial <name>: …` whether the defect is
//! still there.

use std::path::{Path, PathBuf};

use bevy::math::IVec3;
use serde::Deserialize;
use shared::world::hostiles::Difficulty;
use shared::world::ItemId;
use shared::DAY_DURATION_IN_TICKS;

use super::super::goal::finish::Finish;
use super::super::planner::Goal;
use super::super::skills::tests::play_brain_watched;
use super::{
    arena, lock, run, BodyEvent, Brain, GoalState, Height, Saved, SharedBoard, Spot, World,
    MOST_ANSWERS,
};

/// A trial, as `trial.ron` writes it.
#[derive(Debug, Clone, Deserialize)]
pub(super) struct Trial {
    pub name: String,
    /// Where it comes from: the game, the request, what went wrong.
    #[serde(default)]
    pub from: String,
    pub world: TrialWorld,
    /// The cell of the feet of the body.
    pub feet: (i32, i32, i32),
    /// The items held, by their names, and their counts.
    #[serde(default)]
    pub inventory: Vec<(String, u32)>,
    #[serde(default)]
    pub health: Option<u32>,
    #[serde(default)]
    pub food: Option<u8>,
    #[serde(default)]
    pub difficulty: Difficulty,
    /// The tick of the world.
    pub time: u64,
    pub goal: TrialGoal,
    /// For the goal `finish`: the stage under way, from 1 ("stage 2 of 9"), played after those
    /// before it, which a body with an empty inventory plays again first.
    #[serde(default)]
    pub stage: Option<usize>,
    pub expect: Expect,
}

/// The world of a trial.
#[derive(Debug, Clone, Deserialize)]
pub(super) enum TrialWorld {
    /// Generated from a seed: the world as it was at its start, nothing built in it.
    Seed(u32),
    /// The chunks a game saved (a `chunks/` folder, beside `trial.ron`), those it did not save
    /// generated from `seed`.
    Region {
        chunks: String,
        #[serde(default)]
        seed: Option<u32>,
    },
}

/// The goal of a trial, as `body_goal` gives it.
#[derive(Debug, Clone, Deserialize)]
pub(super) enum TrialGoal {
    /// The whole game, stage after stage (`goal::finish`).
    Finish,
    Have {
        item: String,
        count: u32,
    },
    ReachY(i32),
}

/// What a trial expects: its stage (or its goal) passes in less than `times` × `ticks`, `ticks`
/// being its time in the arena.
#[derive(Debug, Clone, Deserialize)]
pub(super) struct Expect {
    pub ticks: u64,
    #[serde(default = "three")]
    pub times: f32,
}

fn three() -> f32 {
    3.0
}

/// How a trial went.
#[derive(Debug, Clone, Default)]
pub(super) struct Played {
    pub passed: bool,
    /// The ticks of the stage (or the goal) under way, until it passed or the trial stopped.
    pub ticks: u64,
    pub limit: u64,
    /// The times the body got stuck, where, and what it did.
    pub stuck: Vec<(IVec3, String)>,
    /// The questions the body asked Claude, which the arena answered by giving the goal again.
    pub asked: Vec<String>,
    pub last: String,
}

/// The folder of the trials.
pub(super) fn trials_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src/agent/brain/arena/trials")
}

/// The trial of the folder `dir`.
pub(super) fn read(dir: &Path) -> Result<Trial, String> {
    let file = dir.join("trial.ron");
    let text =
        std::fs::read_to_string(&file).map_err(|err| format!("{}: {err}", file.display()))?;
    // `health: 20` for `Some(20)`, as the cases of the bench write it
    let text = format!("#![enable(implicit_some)]\n{text}");
    ron::de::from_str(&text).map_err(|err| format!("{}: {err}", file.display()))
}

/// Every trial of `trials/`, with its folder.
pub(super) fn all() -> Vec<(PathBuf, Result<Trial, String>)> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(trials_dir())
        .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
        .unwrap_or_default();
    dirs.retain(|dir| dir.join("trial.ron").is_file());
    dirs.sort();
    dirs.into_iter()
        .map(|dir| {
            let trial = read(&dir);
            (dir, trial)
        })
        .collect()
}

impl Trial {
    fn item(name: &str) -> Result<ItemId, String> {
        ItemId::from_name(name).ok_or_else(|| format!("no item {name:?}"))
    }

    /// The state the trial starts from; `dir` is its folder, where a region is.
    pub fn saved(&self, dir: &Path) -> Result<Saved, String> {
        let (x, y, z) = self.feet;
        let world = match &self.world {
            TrialWorld::Seed(seed) => World::Seed {
                spot: Spot::At {
                    seed: *seed,
                    column: (x, z),
                },
                build: None,
            },
            TrialWorld::Region { chunks, seed } => World::Region {
                chunks: dir.join(chunks),
                seed: *seed,
                feet: IVec3::new(x, y, z),
            },
        };
        let inventory = (self.inventory.iter())
            .map(|(name, count)| Ok((Self::item(name)?, *count)))
            .collect::<Result<Vec<_>, String>>()?;
        Ok(Saved {
            world,
            height: Height::Feet(y),
            inventory,
            difficulty: self.difficulty,
            time: self.time,
            health: self.health,
            food: self.food,
        })
    }

    /// The most ticks the stage (or the goal) under way is given.
    pub fn limit(&self) -> u64 {
        (self.expect.ticks as f32 * self.expect.times) as u64
    }
}

/// Plays `trial` from its folder `dir`, prints how it went (`ARENA trial <name>: …`).
pub(super) fn play(trial: &Trial, dir: &Path) -> Played {
    let saved = trial.saved(dir).expect("the trial reads");
    let limit = trial.limit();
    let played = match &trial.goal {
        TrialGoal::Finish => play_finish(trial, &saved, limit),
        TrialGoal::Have { item, count } => {
            let goal = Goal::Have {
                item: Trial::item(item).expect("the item of the trial"),
                count: *count,
            };
            play_goal(trial, &saved, goal, limit)
        }
        TrialGoal::ReachY(y) => play_goal(trial, &saved, Goal::ReachY(*y), limit),
    };
    let stuck = played
        .stuck
        .last()
        .map(|(at, what)| format!(", last stuck at {} {} {} ({what})", at.x, at.y, at.z))
        .unwrap_or_default();
    println!(
        "ARENA trial {}: {} in {} ticks of at most {}, {} stuck{stuck}, {} asked, last: {}",
        trial.name,
        if played.passed { "passed" } else { "FAILED" },
        played.ticks,
        played.limit,
        played.stuck.len(),
        played.asked.len(),
        played.last,
    );
    println!("ARENA trial {}: from {}", trial.name, trial.from);
    for question in played.asked.iter().rev().take(3).rev() {
        println!("ARENA trial {}: asked: {question}", trial.name);
    }
    played
}

fn play_goal(trial: &Trial, saved: &Saved, goal: Goal, limit: u64) -> Played {
    let (outcome, ..) = run(&trial.name, saved, &[goal], limit);
    Played {
        passed: outcome.reached,
        ticks: outcome.ticks,
        limit,
        stuck: outcome.stuck,
        asked: outcome.failed,
        last: outcome.last,
    }
}

/// The goal `finish` from `saved`: the stages before that of the trial played first (each in at
/// most half a day, the cap of the stages of the arena), then its own in at most `limit` ticks.
/// A question of the body is answered as Claude did in the game: the goal given again, at most
/// `MOST_ANSWERS` times.
fn play_finish(trial: &Trial, saved: &Saved, limit: u64) -> Played {
    // from 0, as the route counts
    let stage = trial.stage.unwrap_or(1).saturating_sub(1);
    let before = DAY_DURATION_IN_TICKS / 2 * stage as u64;
    let (mut app, id) = arena(saved);
    let board = SharedBoard::default();
    let mut brain = Brain::default();
    brain.push_back(Box::new(Finish::new(board.clone())));
    let mut played = Played {
        limit,
        ..Default::default()
    };
    let mut tick = 0u64;
    let mut began: Option<u64> = None;
    let mut answers = 0;
    play_brain_watched(
        &mut app,
        id,
        &mut brain,
        (before + limit) as u32,
        |world_map, brain| {
            tick += 1;
            let mut asked = None;
            for event in lock(&board).take_events() {
                if let BodyEvent::NeedsChoice { question } = &event {
                    asked = Some(question.clone());
                }
                brain.emit(event);
            }
            if let Some(question) = asked {
                brain.stop(&question);
                played.asked.push(question);
                if answers < MOST_ANSWERS {
                    answers += 1;
                    lock(&board).state = GoalState::Working;
                    brain.push_back(Box::new(Finish::new(board.clone())));
                }
            }
            let feet = world_map
                .players
                .get(&id)
                .map(super::super::skills::feet_cell)
                .unwrap_or_default();
            for event in brain.take_events() {
                if let BodyEvent::Stuck { what } = &event {
                    played.stuck.push((feet, what.clone()));
                }
            }
            let now = lock(&board).route.as_ref().map_or(0, |route| route.stage);
            if now == stage && began.is_none() {
                began = Some(tick);
            }
            if now > stage {
                played.passed = true;
                brain.stop("passed");
            }
            if began.is_some_and(|began| tick - began >= limit) {
                brain.stop("over time");
            }
        },
    );
    played.ticks = began.map_or(0, |began| tick - began);
    played.last = brain
        .current_progress()
        .or_else(|| brain.last().map(|ended| ended.told.clone()))
        .unwrap_or_default();
    played
}

/// The bug caught: a `trial.ron` the arena cannot play (a field it does not know, an item that
/// is no item, a stage past the route), which the trial would only tell after minutes of
/// generation, ignored as it is.
#[test]
fn every_trial_reads_and_starts_from_what_it_says() {
    let trials = all();
    assert!(!trials.is_empty(), "no trial in {}", trials_dir().display());
    let stages = super::super::goal::finish::route().len();
    for (dir, trial) in trials {
        let trial = trial.unwrap_or_else(|why| panic!("{why}"));
        assert_eq!(
            dir.file_name().and_then(|name| name.to_str()),
            Some(trial.name.as_str()),
            "a trial is named as its folder"
        );
        let saved = trial
            .saved(&dir)
            .unwrap_or_else(|why| panic!("{}: {why}", trial.name));
        assert_eq!(saved.inventory.len(), trial.inventory.len());
        if let TrialWorld::Region { chunks, .. } = &trial.world {
            assert!(
                dir.join(chunks).is_dir(),
                "{}: no region {chunks}",
                trial.name
            );
        }
        match trial.goal {
            TrialGoal::Finish => {
                let stage = trial.stage.expect("the stage of a goal finish");
                assert!(
                    (1..=stages).contains(&stage),
                    "{}: no stage {stage}",
                    trial.name
                );
            }
            TrialGoal::Have { .. } | TrialGoal::ReachY(_) => {}
        }
        assert!(trial.limit() > 0, "{}: no time given", trial.name);
    }
}

/// The bug caught: a region saved by a game that the arena reads elsewhere than where the game
/// wrote it (another chunk, another cell), or not at all, so that a trial plays another world.
#[test]
fn a_region_saved_by_a_game_is_read_where_it_was() {
    let folder = tempfile::tempdir().unwrap();
    let (built, _) = super::quarry();
    let marked = IVec3::new(3, 0, -5);
    let mut built = built;
    built.fill_box(marked, marked, shared::world::BlockId::Furnace);
    let corner = -32_i32.div_euclid(shared::CHUNK_SIZE);
    let chunks = corner..-corner;
    for x in chunks.clone() {
        for y in chunks.clone() {
            for z in chunks.clone() {
                let at = IVec3::new(x, y, z);
                if let Some(chunk) = built.chunk(at) {
                    crate::world::chunk_files::write_chunk_in_region(folder.path(), at, chunk)
                        .unwrap();
                }
            }
        }
    }
    let read = super::region(folder.path(), None, IVec3::new(0, 1, 0));
    for cell in [
        marked,
        IVec3::new(0, 0, 0),
        IVec3::new(0, 1, 0),
        IVec3::new(-20, -20, 20),
    ] {
        assert_eq!(
            super::super::skills::block_at(&read, cell),
            super::super::skills::block_at(&built, cell),
            "at {cell}"
        );
    }
}

/// The game of the 17/12 (`trials/stuck-coal-under-feet`): from nothing, at the edge of a forest,
/// the body made its wooden pickaxe in 30 seconds, then went for stone. In the game, it went for
/// coal under its feet, for torches, and never gave the detour up: "no way on" three times.
/// Intended: the stone tools and the furnace in less than three times their time in the arena.
/// On 2026-12-18 (three runs, the same each time) the body was stuck once at the very place of
/// the game, "no way on at [385, 79, 263] toward [385, 64, 263]", then found another way and
/// passed the stage in 2329 ticks of 9000: the arena alone does not stay stuck there.
#[test]
#[ignore = "arena: the game of 17/12 replayed from its seed, run by `just arena arena_trial_`; it varies with the load of the machine"]
fn arena_trial_stuck_coal_under_feet() {
    let dir = trials_dir().join("stuck-coal-under-feet");
    let trial = read(&dir).unwrap();
    let played = play(&trial, &dir);
    assert!(
        played.passed,
        "stage {:?} not passed in {} ticks: {} stuck, last {}",
        trial.stage,
        played.limit,
        played.stuck.len(),
        played.last
    );
}
