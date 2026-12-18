//! A goal of a body: "have a diamond", "stand at y 12", "kill a gnawer". Claude gives it once
//! (`body_goal`), and the body plays the whole of it by itself: the planner unrolls it into steps
//! from the content (`super::planner`), each step is played by a skill (`super::skills`), the
//! needs of the body (`super::needs`) put detours in front of it (food, a shelter for the night,
//! a spare tool, torches), and the plan is made again from what the body holds whenever a step
//! ends or fails, so that a world that changed (a death, a lost tool, a chest found) is followed.
//!
//! The goal is one skill of the queue of the `Brain` (`Pursue`): the instincts put it on hold and
//! give it back as any other, a new order replaces it, and its end is the brain's `Done` or
//! `Failed`. What it does is kept on a board shared with the bridge (`Goals`), which `body_plan`
//! and the quest card read and which carries the events the goal raises to the brain.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use bevy::math::IVec3;
use std::sync::{Arc, Mutex, MutexGuard};

use serde::Deserialize;
use serde_json::{json, Value};
use shared::claude::{GhostCell, Quest, QuestState, GHOST_CELLS, QUEST_STEPS};
use shared::content::content;
use shared::messages::PlayerId;
use shared::players::game_mode::GameMode;
use shared::players::inventory::InventoryAction;
use shared::players::Player;
use shared::world::hostiles::is_night;
use shared::world::{BlockId, ChunkMap, ItemId};
use shared::DAY_DURATION_IN_TICKS;

use super::events::BodyEvent;
use super::instincts::{After, Posture};
use super::memory::MemoryKind;
use super::needs::{gives_light, Need, NeedKind, Needs, Snapshot, Thresholds};
use super::planner::{plan, Goal, PlanState, PlanStep};
use super::skill::{Skill, SkillCtx, Step};
use super::skills::craft::{Craft, Smelt};
use super::skills::gather::{Gather, REMEMBERED_REACH};
use super::skills::home::{kept_by_default, Loot, Shelter, Sleep, Store};
use super::skills::hunt::{Fight, Hunt};
use super::skills::stairs::Staircase;
use super::skills::{block_at, count, feet_cell, idle, is_exposed, is_solid};
use crate::agent::api::{error, ok};
use crate::agent::blackbox::Src;
use crate::agent::body::{Bodies, Body, DoctrineChange};
use crate::world::data::ServerWorldMap;

/// How many times in a row a step may fail before the body asks Claude what to do.
const MOST_TRIES: u32 = 3;
/// The ticks a need whose detour failed is left alone before it is tried again.
const NEED_COOLDOWN: u64 = 2400;
/// How high above the head a roof keeps a body sheltered.
const ROOF_REACH: i32 = 4;
/// How high above the head a body looks for the sky.
const SKY_REACH: i32 = 48;
/// The blocks a staircase breaks for each block it climbs, and the uses kept over them.
const CLIMB_BREAKS: i32 = 3;
const CLIMB_MARGIN: i32 = 12;
/// The most of a pickaxe's life a body keeps to climb back up: deeper, it wears it out.
const MOST_CLIMB_SHARE: f32 = 0.5;
/// The sticks a body takes down with it, for spare tools made from the rock and the ores.
const KEPT_STICKS: u32 = 8;
/// How far a body goes to sleep in a bed it knows of, in blocks.
const BED_REACH: f32 = 32.0;
/// How far a body goes for the chest of a village, in blocks.
const LOOT_REACH: f32 = 32.0;
/// How near a village a chest stands to be one of its chests, in blocks.
const VILLAGE_REACH: f32 = 48.0;
/// How far from a base a chest is the base's, never looted.
const BASE_KEPT: f32 = 12.0;
/// How far up a body begun underground looks for the ground over it, in blocks.
const GROUND_SEARCH: i32 = 256;
/// How far under the surface a body is underground, where it wants torches.
const UNDERGROUND: i32 = 4;
/// How far around the body the blocks it sees count as known to the plan.
const KNOWN_REACH: i32 = 12;
/// How much food a body goes for when it has none.
const FOOD_WANTED: u32 = 4;
/// The most of an item a goal may ask for: a full inventory of stacks.
const MOST_WANTED: u32 = shared::MAX_INVENTORY_SLOTS * 64;

/// When the goal of a body wakes Claude: always at its end (reached, impossible) and when it
/// needs a choice; with `replan`, also when its plan is made again; with `step`, also at each
/// step done.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WakeMe {
    #[default]
    End,
    Replan,
    Step,
}

/// Where a goal is.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum GoalState {
    #[default]
    Working,
    /// A step failed again and again: the body waits for Claude to choose.
    Choice(String),
    Reached,
    /// The goal cannot be reached, and why.
    Impossible(String),
    /// Another order replaced the goal, or the body was stopped.
    Stopped,
}

impl GoalState {
    fn name(&self) -> &'static str {
        match self {
            GoalState::Working => "working",
            GoalState::Choice(_) => "waiting for your choice",
            GoalState::Reached => "reached",
            GoalState::Impossible(_) => "impossible",
            GoalState::Stopped => "stopped",
        }
    }
}

/// What the goal of a body does, shared by its skill and the bridge.
#[derive(Debug, Clone, Default)]
pub struct Board {
    /// The goal, as a line ("have 1 diamond").
    pub goal: String,
    pub wake_me: WakeMe,
    pub state: GoalState,
    /// The steps done, in order.
    pub done: Vec<String>,
    /// The steps left, the one under way first.
    pub steps: Vec<String>,
    /// The progress of the step under way.
    pub current: Option<String>,
    /// The need the body sees to first, and how it goes.
    pub detour: Option<String>,
    /// How many times the plan was made again with other steps.
    pub replans: u32,
    /// The last step that failed, and why.
    pub failed: Option<String>,
    /// The tick of the day, told by the bridge: none in a world that keeps no time.
    pub day_tick: Option<u64>,
    /// The events raised for the brain of the body, until the bridge hands them over.
    events: Vec<BodyEvent>,
    /// Where the goal `finish` is on the route: none for another goal.
    pub route: Option<finish::Route>,
}

impl Board {
    /// What `body_plan` tells.
    pub fn view(&self) -> Value {
        let mut view = json!({
            "goal": self.goal,
            "state": self.state.name(),
            "done": self.done,
            "steps": self.steps,
            "replans": self.replans,
        });
        if let Some(current) = &self.current {
            view["step"] = json!(current);
        }
        if let Some(detour) = &self.detour {
            view["detour"] = json!(detour);
        }
        if let Some(failed) = &self.failed {
            view["last_failure"] = json!(failed);
        }
        match &self.state {
            GoalState::Choice(question) => view["question"] = json!(question),
            GoalState::Impossible(why) => view["why"] = json!(why),
            _ => {}
        }
        view
    }

    /// The events raised since they were last taken, as the bridge takes them.
    pub(crate) fn take_events(&mut self) -> Vec<BodyEvent> {
        std::mem::take(&mut self.events)
    }

    fn raise(&mut self, wake: WakeMe, event: BodyEvent) {
        if wake <= self.wake_me {
            self.events.push(event);
        }
    }
}

/// A board, shared by the skill of a goal and the bridge.
pub type SharedBoard = Arc<Mutex<Board>>;

pub(crate) fn lock(board: &SharedBoard) -> MutexGuard<'_, Board> {
    board
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The skill of a goal: it plans, plays each step with its skill, sees to the needs of the body
/// first and plans again as the world changes.
pub struct Pursue {
    goal: Goal,
    board: SharedBoard,
    /// The steps left, the one under way first.
    steps: Vec<PlanStep>,
    /// Whether `steps` follow what the body holds now; else the goal plans again first.
    planned: bool,
    /// Whether it planned once: a plan made again after is told.
    planned_once: bool,
    /// Why it plans again, told with the new plan.
    why: Option<String>,
    /// The skill of the step under way.
    step: Option<Box<dyn Skill>>,
    /// A need the body sees to before the step, and its skill.
    detour: Option<(NeedKind, String, Box<dyn Skill>)>,
    needs: Needs,
    thresholds: Thresholds,
    /// The needs whose detour failed, left alone until that tick.
    cooldowns: BTreeMap<NeedKind, u64>,
    /// Whether it sees to the needs of the body: not for a detour, which is itself a need.
    minds_needs: bool,
    /// The step that failed last, and how many times in a row.
    failed: Option<(String, u32)>,
    /// The height of the surface, last seen under the sky.
    surface_y: Option<i32>,
    was_dead: bool,
    /// Whether the mob of a `Kill` goal fell.
    killed: bool,
    /// The kinds of blocks the body saw during the goal, which its plans prefer.
    seen: BTreeSet<BlockId>,
    /// The blocks a step looked for and did not find, which its plans leave out.
    missing: BTreeSet<BlockId>,
    /// Whether it waits for Claude to choose.
    waiting: bool,
    /// The chests it looted, or tried to.
    looted: BTreeSet<[i32; 3]>,
    /// What the last check of the needs read, for the black box to tell why a need rose.
    check: Value,
}

impl Pursue {
    /// The goal `goal`, its doings kept on `board`.
    pub fn new(goal: Goal, board: SharedBoard) -> Self {
        lock(&board).goal = goal.to_string();
        Self {
            goal,
            board,
            steps: Vec::new(),
            planned: false,
            planned_once: false,
            why: None,
            step: None,
            detour: None,
            needs: Needs::default(),
            thresholds: Thresholds::default(),
            cooldowns: BTreeMap::new(),
            minds_needs: true,
            failed: None,
            surface_y: None,
            was_dead: false,
            killed: false,
            seen: BTreeSet::new(),
            missing: BTreeSet::new(),
            waiting: false,
            looted: BTreeSet::new(),
            check: Value::Null,
        }
    }

    /// A goal played as the detour of another: it leaves the needs to that one.
    fn errand(goal: Goal) -> Self {
        let mut errand = Self::new(goal, SharedBoard::default());
        errand.minds_needs = false;
        errand
    }

    fn reached(&self, player: &Player) -> bool {
        match self.goal {
            Goal::Have {
                item,
                count: wanted,
            }
            | Goal::Farm {
                item,
                count: wanted,
            } => count(player, item) >= wanted,
            Goal::ReachY(y) => feet_cell(player).y == y,
            Goal::Kill(_) => self.killed,
        }
    }

    /// Plans again from what the body holds now and where it stands; why not, if it cannot.
    fn replan(&mut self, ctx: &SkillCtx, player: &Player) -> Result<(), String> {
        let feet = feet_cell(player);
        let seen_here = blocks_seen(&ctx.world_map.chunks, feet);
        self.seen.extend(seen_here.iter().copied());
        let mut state = PlanState::new(&player.inventory, player.game_mode, feet.y)
            .with_memory(ctx.memory)
            .with_stations(ctx.memory, feet);
        state.underground = ctx.world_map.chunks.underground();
        state.known_blocks.extend(self.seen.iter().copied());
        // what a gathering finds from here: seen now, or remembered as near as it looks
        state.near_blocks = seen_here;
        state.near_blocks.extend(
            ctx.memory
                .near(Some(MemoryKind::Ore), feet, REMEMBERED_REACH)
                .into_iter()
                .filter_map(|thing| content().block_named(&thing.what)),
        );
        state.surface_y = self.surface_y.unwrap_or(feet.y);
        state.missing = self.missing.clone();
        state.roofed = under_a_roof(&ctx.world_map.chunks, feet);
        let plan = match plan(self.goal, &state) {
            Ok(plan) => plan,
            // what was not found may be elsewhere: plan again with it
            Err(_) if !self.missing.is_empty() => {
                self.missing.clear();
                state.missing.clear();
                plan(self.goal, &state).map_err(|why| why.to_string())?
            }
            Err(why) => return Err(why.to_string()),
        };
        let told = |steps: &[PlanStep]| -> Vec<String> {
            steps.iter().map(PlanStep::describe).collect::<Vec<_>>()
        };
        let changed = told(&plan.steps) != told(&self.steps);
        if !self.planned_once || changed {
            let ev = if self.planned_once {
                "replanned"
            } else {
                "goal_started"
            };
            let why = self.why.clone();
            let fields =
                json!({ "goal": self.goal.to_string(), "plan": told(&plan.steps), "why": why });
            ctx.note(Src::Brain, ev, fields);
        }
        if self.planned_once && changed {
            let why = self
                .why
                .take()
                .unwrap_or_else(|| "the world changed".to_string());
            let next = plan
                .steps
                .first()
                .map_or("nothing left".to_string(), PlanStep::describe);
            let mut board = lock(&self.board);
            board.replans += 1;
            board.raise(
                WakeMe::Replan,
                BodyEvent::Goal {
                    news: format!(
                        "{}: plan made again ({why}), {} steps, next: {next}",
                        self.goal,
                        plan.steps.len()
                    ),
                },
            );
        }
        self.why = None;
        self.steps = plan.steps;
        self.step = None;
        self.planned = true;
        self.planned_once = true;
        Ok(())
    }

    /// The need the body sees to now, if any, and the skill that does.
    fn detour_for(
        &mut self,
        ctx: &SkillCtx,
        player: &Player,
    ) -> Option<(NeedKind, String, Box<dyn Skill>)> {
        if !self.minds_needs || player.game_mode == GameMode::Creative {
            return None;
        }
        let feet = feet_cell(player);
        let chunks = &ctx.world_map.chunks;
        let day_tick = lock(&self.board).day_tick;
        let roofed = (2..2 + ROOF_REACH).any(|up| is_solid(chunks, feet + IVec3::Y * up));
        let underground = !sees_sky(chunks, feet)
            && self
                .surface_y
                .is_some_and(|surface| feet.y < surface - UNDERGROUND)
            || under_a_roof(chunks, feet) && self.surface_y.is_some_and(|surface| feet.y < surface);
        // with no time kept, the night never comes
        let sheltered = roofed || day_tick.is_none();
        let snapshot = Snapshot::of(player, day_tick.unwrap_or(0), sheltered, underground);
        // underground, a spare pickaxe is made while the worn one still has the uses to dig
        // back up to the wood; too deep for that, it is worn to the end
        let climb = self
            .surface_y
            .filter(|_| underground)
            .map(|surface| ((surface - feet.y).max(0) * CLIMB_BREAKS + CLIMB_MARGIN) as f32);
        let life = best_pickaxe_life(player);
        let climb_share = climb.zip(life).map(|(climb, life)| climb / life);
        let climbable = climb_share.is_none_or(|share| share <= MOST_CLIMB_SHARE);
        let mut thresholds = self.thresholds;
        if let Some(share) = climb_share.filter(|_| climbable) {
            thresholds.worn = thresholds.worn.max(share);
        }
        let mut needs = self.needs.check(&snapshot, &thresholds);
        let open_sky = sees_sky(chunks, feet);
        let roof = under_a_roof(chunks, feet);
        self.check = json!({
            "underground": underground,
            // the test that made it true, the deep one first
            "by": match underground {
                false => None,
                true if !open_sky && self.surface_y.is_some_and(|y| feet.y < y - UNDERGROUND) => {
                    Some("sees_sky")
                }
                true => Some("under_a_roof"),
            },
            "sees_sky": open_sky,
            "under_a_roof": roof,
            "roofed": roofed,
            "surface_y": self.surface_y,
            "feet_y": feet.y,
            "torches": snapshot.torches(),
            "health": player.health,
            "food": player.food,
            "thresholds": {
                "few_torches": thresholds.few_torches,
                "torches": thresholds.torches,
                "underground": UNDERGROUND,
                "hungry": thresholds.hungry,
                "hurt": thresholds.hurt,
                "worn": thresholds.worn,
            },
        });
        // before a way down, sticks for the spare tools: there is no wood in the rock
        let descends = match self.steps.first() {
            Some(PlanStep::Reach { y }) => *y < feet.y - UNDERGROUND,
            // an ore is mined in branches under the ground
            Some(PlanStep::Gather { block, .. }) => block
                .picked_item()
                .is_some_and(|item| item.category() == shared::world::items::ItemCategory::Ores),
            _ => false,
        };
        if descends
            && !underground
            && count(player, ItemId::Stick) < KEPT_STICKS
            && self
                .cooldowns
                .get(&NeedKind::Kit)
                .is_none_or(|until| ctx.now >= *until)
        {
            let errand = Pursue::errand(Goal::Have {
                item: ItemId::Stick,
                count: KEPT_STICKS,
            });
            self.cooldowns
                .insert(NeedKind::Kit, ctx.now + NEED_COOLDOWN);
            return Some((
                NeedKind::Kit,
                "take sticks down for the spare tools".to_string(),
                Box::new(errand),
            ));
        }
        // the last pickaxe worn out under the ground: a new one before anything else, or the
        // way on (and back up) is dug by hand
        let pickaxe_held = player
            .inventory
            .inner
            .values()
            .any(|stack| is_pickaxe(stack.item_id));
        if !pickaxe_held && (underground || descends) {
            if let Some(pickaxe) = ItemId::all().find(|item| is_pickaxe(*item)) {
                needs.insert(0, Need::SpareTool(pickaxe));
            }
        }
        for need in needs {
            let kind = need.kind();
            if self
                .cooldowns
                .get(&kind)
                .is_some_and(|until| ctx.now < *until)
            {
                continue;
            }
            // the instincts eat what is held, and the body heals once fed
            if matches!(need, Need::Eat(_) | Need::Heal) {
                continue;
            }
            let mut state = PlanState::new(&player.inventory, player.game_mode, feet.y)
                .with_memory(ctx.memory)
                .with_stations(ctx.memory, feet);
            state.underground = chunks.underground();
            self.seen.extend(blocks_seen(chunks, feet));
            state.known_blocks.extend(self.seen.iter().copied());
            state.missing = self.missing.clone();
            state.surface_y = self.surface_y.unwrap_or(feet.y);
            state.roofed = under_a_roof(chunks, feet);
            // an errand that wants the surface (logs for sticks) is not run from underground,
            // where the body would look for trees in the rock: the goal goes on without it
            let from_here = |goal: Goal| -> Option<Goal> {
                if !underground {
                    return Some(goal);
                }
                let plan = plan(goal, &state).ok()?;
                let up = plan
                    .steps
                    .iter()
                    .any(|step| matches!(step, PlanStep::Reach { y } if *y > feet.y));
                (!up).then_some(goal)
            };
            let skill: Box<dyn Skill> = match &need {
                Need::Eat(_) | Need::Heal => continue,
                Need::GetFood => {
                    let foods = ItemId::all().filter(|item| item.food_value().is_some());
                    // food is worth the climb back up, when the tools held can dig it
                    let goal = cheapest(foods.map(|food| (food, FOOD_WANTED)), &state)
                        .filter(|goal| climbable || from_here(*goal).is_some());
                    match goal {
                        Some(goal) => {
                            let mut errand = Pursue::errand(goal);
                            errand.surface_y = self.surface_y;
                            Box::new(errand)
                        }
                        None => {
                            self.give_up(kind, ctx.now);
                            continue;
                        }
                    }
                }
                Need::Shelter => {
                    let night = ticks_to_day(day_tick.unwrap_or(0));
                    // a bed known near, at the surface: slept in, the night skipped
                    let bed = ctx
                        .memory
                        .near(Some(MemoryKind::Bed), feet, BED_REACH)
                        .into_iter()
                        .map(|thing| thing.pos())
                        .next()
                        .filter(|_| !underground);
                    match bed {
                        Some(bed) => Box::new(Sleep::new(bed, night)),
                        None => Box::new(Shelter::new(night)),
                    }
                }
                Need::SpareTool(tool) => {
                    // made while the worn one still digs: from underground, back up first if
                    // it wants the surface, the errand knowing where the surface is
                    let held = state.count(*tool);
                    let mut goal = Goal::Have {
                        item: *tool,
                        count: held + 1,
                    };
                    if !pickaxe_held && is_pickaxe(*tool) {
                        // none left: the cheapest pickaxe made from where the body is, else
                        // the cheapest
                        let pickaxes: Vec<ItemId> =
                            ItemId::all().filter(|item| is_pickaxe(*item)).collect();
                        let made_here = cheapest(
                            pickaxes
                                .iter()
                                .filter(|item| {
                                    from_here(Goal::Have {
                                        item: **item,
                                        count: 1,
                                    })
                                    .is_some()
                                })
                                .map(|item| (*item, 1)),
                            &state,
                        );
                        match made_here
                            .or_else(|| cheapest(pickaxes.iter().map(|item| (*item, 1)), &state))
                        {
                            Some(found) => goal = found,
                            None => {
                                self.give_up(kind, ctx.now);
                                continue;
                            }
                        }
                    }
                    if !climbable && from_here(goal).is_none() {
                        self.give_up(kind, ctx.now);
                        continue;
                    }
                    let mut errand = Pursue::errand(goal);
                    errand.surface_y = self.surface_y;
                    Box::new(errand)
                }
                Need::Torches(wanted) => {
                    // a light made in the grid: a block that glows where it lies (the magma
                    // of the lava's shores) is no torch to make on the way
                    let lights = ItemId::all().filter(|item| {
                        gives_light(*item)
                            && shared::world::recipes().any(|recipe| recipe.output.item_id == *item)
                    });
                    match cheapest(lights.map(|light| (light, *wanted)), &state).and_then(from_here)
                    {
                        Some(goal) => Box::new(Pursue::errand(goal)),
                        None => {
                            self.give_up(kind, ctx.now);
                            continue;
                        }
                    }
                }
                Need::SortInventory => Box::new(Store::new(kept_by_default)),
            };
            return Some((kind, need.describe(), skill));
        }
        self.loot_for(ctx, feet)
    }

    /// A chest of a village near the body, not looted yet, to loot on the way: what it holds
    /// then counts in the plans as the body's. Never a chest of a base.
    fn loot_for(
        &mut self,
        ctx: &SkillCtx,
        feet: IVec3,
    ) -> Option<(NeedKind, String, Box<dyn Skill>)> {
        if self
            .cooldowns
            .get(&NeedKind::Loot)
            .is_some_and(|until| ctx.now < *until)
        {
            return None;
        }
        let chest = ctx
            .memory
            .near(Some(MemoryKind::Chest), feet, LOOT_REACH)
            .into_iter()
            .map(|thing| thing.pos())
            .filter(|at| !self.looted.contains(&at.to_array()))
            .find(|at| {
                !ctx.memory
                    .near(Some(MemoryKind::Village), *at, VILLAGE_REACH)
                    .is_empty()
                    && ctx
                        .memory
                        .near(Some(MemoryKind::Base), *at, BASE_KEPT)
                        .is_empty()
            })?;
        self.looted.insert(chest.to_array());
        let what = format!("loot the chest at {} {} {}", chest.x, chest.y, chest.z);
        Some((NeedKind::Loot, what, Box::new(Loot::new(chest))))
    }

    fn give_up(&mut self, kind: NeedKind, now: u64) {
        self.needs.settle(kind);
        self.cooldowns.insert(kind, now + NEED_COOLDOWN);
    }

    /// Writes on the board what the goal does now.
    fn publish(&self) {
        let mut board = lock(&self.board);
        board.steps = self.steps.iter().map(PlanStep::describe).collect();
        board.current = self.step.as_ref().map(|step| step.progress());
        board.detour = self
            .detour
            .as_ref()
            .map(|(_, need, skill)| format!("{need}: {}", skill.progress()));
    }

    fn end(&self, state: GoalState) {
        let mut board = lock(&self.board);
        board.state = state;
        board.current = None;
        board.detour = None;
    }

    /// Plays the step under way, planning first if it must.
    fn play_step(&mut self, ctx: &SkillCtx, player: &Player) -> Step {
        if !self.planned {
            if let Err(why) = self.replan(ctx, player) {
                self.end(GoalState::Impossible(why.clone()));
                return Step::Failed(why);
            }
        }
        let Some(next) = self.steps.first() else {
            // planned to nothing, and still not reached: the plan was wrong about the world
            let why = format!("its plan ended without reaching it ({})", self.goal);
            self.end(GoalState::Impossible(why.clone()));
            return Step::Failed(why);
        };
        let what = next.describe();
        let looked_for = match next {
            PlanStep::Gather { block, .. } => Some(*block),
            _ => None,
        };
        if self.step.is_none() {
            match skill_for(next, ctx) {
                Ok(skill) => {
                    ctx.note(Src::Brain, "step_started", json!({ "step": what }));
                    self.step = Some(skill)
                }
                Err(why) => return self.step_failed(what, why),
            }
        }
        let skill = self.step.as_mut().expect("set above");
        match skill.tick(ctx) {
            Step::Done => {
                let done = self.steps.remove(0);
                if matches!(done, PlanStep::Kill { .. }) {
                    self.killed = true;
                }
                self.step = None;
                self.failed = None;
                ctx.note(Src::Brain, "step_done", json!({ "step": what }));
                // the next step follows what the body holds now
                self.planned = false;
                let mut board = lock(&self.board);
                board.done.push(what.clone());
                let left = self.steps.len();
                board.raise(
                    WakeMe::Step,
                    BodyEvent::Goal {
                        news: format!("{}: done {what}, {left} steps left", self.goal),
                    },
                );
                idle()
            }
            Step::Failed(why) => {
                self.step = None;
                let fields = json!({ "step": what, "why": why });
                ctx.note(Src::Brain, "step_failed", fields);
                // a block not found: the next plan takes its item from another
                self.missing.extend(looked_for);
                self.step_failed(what, why)
            }
            step => step,
        }
    }

    /// The step `what` failed for `why`: planned again, or Claude asked once it failed too
    /// often.
    fn step_failed(&mut self, what: String, why: String) -> Step {
        let tries = match &self.failed {
            Some((last, tries)) if *last == what => tries + 1,
            _ => 1,
        };
        self.failed = Some((what.clone(), tries));
        lock(&self.board).failed = Some(format!("{what}: {why}"));
        if tries >= MOST_TRIES && !self.minds_needs {
            // a detour gives up: the goal it serves goes on without it
            return Step::Failed(format!("{what} failed {tries} times: {why}"));
        }
        if tries >= MOST_TRIES {
            let question = format!(
                "{} is stuck: {what} failed {tries} times ({why}). It waits: give the goal again \
                 to retry, give it another, or stop it",
                self.goal
            );
            self.waiting = true;
            let mut board = lock(&self.board);
            board.state = GoalState::Choice(question.clone());
            board.events.push(BodyEvent::NeedsChoice { question });
            return idle();
        }
        self.why = Some(format!("{what} failed: {why}"));
        self.planned = false;
        idle()
    }
}

impl Skill for Pursue {
    fn name(&self) -> String {
        "goal".to_string()
    }

    fn tick(&mut self, ctx: &SkillCtx) -> Step {
        let Some(player) = ctx.player() else {
            self.end(GoalState::Impossible("the body left the world".to_string()));
            return Step::Failed("the body is not in the world".to_string());
        };
        if player.is_dead() {
            // it respawns with nothing: the plan starts over then
            self.was_dead = true;
            self.step = None;
            self.detour = None;
            return idle();
        }
        if self.was_dead {
            self.was_dead = false;
            self.planned = false;
            self.why = Some("the body died".to_string());
        }
        let feet = feet_cell(player);
        if on_open_ground(&ctx.world_map.chunks, feet) {
            self.surface_y = Some(feet.y);
        } else if self.surface_y.is_none() {
            // begun underground: the ground over the head is the surface the steps go up to,
            // or the lie of the land where the column is not loaded that far up
            self.surface_y = ground_over(&ctx.world_map.chunks, feet).or_else(|| {
                ctx.horizon
                    .filter(|terrain| !terrain.is_void())
                    .map(|terrain| terrain.column_shape(feet.x, feet.z).height + 1)
                    .filter(|surface| *surface > feet.y)
            });
        }
        if self.reached(player) {
            // the station laid for the last craft is picked back up first, or it is left behind
            if let Some(skill) = self.step.as_mut().filter(|skill| skill.tidying()) {
                match skill.tick(ctx) {
                    Step::Done | Step::Failed(_) => self.step = None,
                    step => return step,
                }
            }
            self.end(GoalState::Reached);
            return Step::Done;
        }
        if self.waiting {
            return idle();
        }
        if self.detour.is_none() {
            self.detour = self.detour_for(ctx, player);
            if let Some((kind, need, _)) = &self.detour {
                let mut fields = json!({ "need": need_name(*kind), "what": need });
                if let (Value::Object(fields), Value::Object(check)) = (&mut fields, &self.check) {
                    fields.extend(check.clone());
                }
                ctx.note(Src::Brain, "need_raised", fields);
            }
        }
        if let Some((kind, need, mut skill)) = self.detour.take() {
            match skill.tick(ctx) {
                Step::Done => {
                    let fields = json!({ "need": need_name(kind), "what": need });
                    ctx.note(Src::Brain, "need_released", fields);
                    self.needs.settle(kind);
                    self.why = Some(format!("after: {need}"));
                    self.planned = false;
                }
                Step::Failed(why) => {
                    let fields = json!({ "need": need_name(kind), "what": need, "why": why });
                    ctx.note(Src::Brain, "give_up", fields);
                    self.give_up(kind, ctx.now);
                    self.planned = false;
                }
                step => {
                    self.detour = Some((kind, need, skill));
                    self.publish();
                    return step;
                }
            }
        }
        let step = self.play_step(ctx, player);
        if lock(&self.board).state == GoalState::Working {
            self.publish();
        }
        step
    }

    fn saved(&self) -> Option<super::saved::SavedTask> {
        Some(super::saved::SavedTask::of_goal(self.goal))
    }

    fn progress(&self) -> String {
        let board = lock(&self.board);
        match &board.state {
            GoalState::Reached => return format!("goal reached: {}", self.goal),
            GoalState::Impossible(_) => return format!("goal {}", self.goal),
            _ => {}
        }
        if let Some(detour) = &board.detour {
            return format!("goal {}: first {detour}", self.goal);
        }
        let at = board.done.len() + 1;
        let of = board.done.len() + board.steps.len();
        match (&board.current, board.steps.first()) {
            (Some(current), _) => format!("goal {}: step {at}/{of} {current}", self.goal),
            (None, Some(next)) => format!("goal {}: step {at}/{of} {next}", self.goal),
            (None, None) => format!("goal {}", self.goal),
        }
    }

    fn remaining_cells(&self) -> Vec<(IVec3, BlockId)> {
        self.step
            .as_ref()
            .map(|step| step.remaining_cells())
            .unwrap_or_default()
    }
}

/// The skill that plays `step`, or why none can now.
fn skill_for(step: &PlanStep, ctx: &SkillCtx) -> Result<Box<dyn Skill>, String> {
    Ok(match step {
        PlanStep::Gather {
            block, item, count, ..
        } => Box::new(Gather::new(*block, *item, *count)),
        PlanStep::Hunt { mob, item, count } => Box::new(Hunt::new(*mob, *item, *count)),
        PlanStep::Craft {
            recipe,
            times,
            table,
            ..
        } => Box::new(Craft::new(*recipe, *times, *table)),
        PlanStep::Smelt {
            input,
            output,
            count,
            fuel,
            fuel_count,
        } => Box::new(Smelt::new(*input, *output, *count, *fuel, *fuel_count)),
        PlanStep::Distil {
            vial,
            ingredient,
            output,
            count,
            fuel,
            fuel_count,
        } => Box::new(super::skills::brew::Distil::new(
            *vial,
            *ingredient,
            *output,
            *count,
            *fuel,
            *fuel_count,
        )),
        PlanStep::Fill { count } => Box::new(super::skills::brew::Fill::new(*count)),
        PlanStep::Reach { y } => Box::new(Staircase::new(*y)),
        PlanStep::Kill { mob } => match Fight::nearest(ctx, *mob) {
            Some(fight) => Box::new(fight),
            None => return Err(format!("no {} in sight", mob.name())),
        },
        PlanStep::Take { item, count } => Box::new(Take::new(*item, *count)),
        PlanStep::Farm {
            ripe,
            seed,
            item,
            count,
            cells,
        } => Box::new(super::skills::farm::Farm::new(
            *ripe, *seed, *item, *count, *cells,
        )),
    })
}

/// Whether `item` is a pickaxe, of any tier.
fn is_pickaxe(item: ItemId) -> bool {
    item.tool()
        .is_some_and(|tool| tool.kind == shared::world::ToolKind::Pickaxe)
}

/// The goal among `wanted` (items and counts) whose plan from `state` is the least work: its
/// steps and the blocks it breaks.
fn cheapest(wanted: impl Iterator<Item = (ItemId, u32)>, state: &PlanState) -> Option<Goal> {
    wanted
        .map(|(item, count)| Goal::Have {
            item,
            count: state.count(item) + count,
        })
        .filter_map(|goal| {
            let plan = plan(goal, state).ok()?;
            let breaks: u32 = plan
                .steps
                .iter()
                .map(|step| match step {
                    PlanStep::Gather { breaks, .. } => *breaks,
                    _ => 0,
                })
                .sum();
            Some((goal, plan.steps.len() as u32 + breaks))
        })
        .min_by_key(|(_, steps)| *steps)
        .map(|(goal, _)| goal)
}

/// The kinds of blocks the body sees around it: open to the air, within `KNOWN_REACH`.
fn blocks_seen(chunks: &ChunkMap, feet: IVec3) -> BTreeSet<BlockId> {
    let mut seen = BTreeSet::new();
    for dx in -KNOWN_REACH..=KNOWN_REACH {
        for dy in -KNOWN_REACH..=KNOWN_REACH {
            for dz in -KNOWN_REACH..=KNOWN_REACH {
                let cell = feet + IVec3::new(dx, dy, dz);
                if let Some(block) = block_at(chunks, cell) {
                    if !seen.contains(&block) && is_exposed(chunks, cell) {
                        seen.insert(block);
                    }
                }
            }
        }
    }
    seen
}

/// Whether nothing solid stands over the head of a body whose feet are in `feet`.
/// The name of the need `kind` in the black box.
fn need_name(kind: NeedKind) -> &'static str {
    match kind {
        NeedKind::Hunger => "hunger",
        NeedKind::Health => "health",
        NeedKind::Night => "night",
        NeedKind::Tool => "tool",
        NeedKind::Light => "torches",
        NeedKind::Room => "room",
        NeedKind::Loot => "loot",
        NeedKind::Kit => "kit",
    }
}

fn sees_sky(chunks: &ChunkMap, feet: IVec3) -> bool {
    (2..2 + SKY_REACH).all(|up| !is_solid(chunks, feet + IVec3::Y * up))
}

/// Whether something other than a tree stands over the head of a body whose feet are in
/// `feet`: in a grove, the leaves over it are no roof of rock, and it is not underground.
fn under_a_roof(chunks: &ChunkMap, feet: IVec3) -> bool {
    let trees = &content().trees;
    (2..2 + SKY_REACH).any(|up| {
        let cell = feet + IVec3::Y * up;
        is_solid(chunks, cell)
            && block_at(chunks, cell).is_none_or(|block| {
                !trees
                    .iter()
                    .any(|tree| tree.log == block || tree.leaves == block)
            })
    })
}

/// Whether a body whose feet are in `feet` stands on the open ground of the surface: the sky
/// over it, and most of the cells around its head open, not at the bottom of a shaft it dug.
/// The height of the feet of a body standing on the ground over `feet`, seen through the loaded
/// cells of its column: the cell over the topmost solid one that is not a tree, with the sky
/// over it (`feet` itself under trees only). None when the column is not loaded that far up.
fn ground_over(chunks: &ChunkMap, feet: IVec3) -> Option<i32> {
    let mut top = None;
    let mut open = 0;
    for up in 2..GROUND_SEARCH {
        let cell = feet + IVec3::Y * up;
        if !chunks.is_chunk_loaded(shared::world::global_block_to_chunk_pos(&cell)) {
            return None;
        }
        // the trees over a body are not the ground
        let tree = block_at(chunks, cell).is_some_and(|block| {
            content()
                .trees
                .iter()
                .any(|tree| tree.log == block || tree.leaves == block)
        });
        if is_solid(chunks, cell) && !tree {
            top = Some(cell.y);
            open = 0;
        } else {
            open += 1;
            if open >= SKY_REACH {
                break;
            }
        }
    }
    (open >= SKY_REACH).then_some(top.map_or(feet.y, |top| top + 1))
}

/// The most uses a pickaxe held can give, the best of them.
fn best_pickaxe_life(player: &Player) -> Option<f32> {
    player
        .inventory
        .inner
        .values()
        .filter(|stack| {
            stack
                .item_id
                .tool()
                .is_some_and(|tool| tool.kind == shared::world::ToolKind::Pickaxe)
        })
        .filter_map(|stack| stack.item_id.durability())
        .max()
        .map(|life| life as f32)
}

fn on_open_ground(chunks: &ChunkMap, feet: IVec3) -> bool {
    let head = feet + IVec3::Y;
    let open = (-1..=1)
        .flat_map(|x| (-1..=1).map(move |z| IVec3::new(x, 0, z)))
        .filter(|side| *side != IVec3::ZERO)
        .filter(|side| !is_solid(chunks, head + *side))
        .count();
    sees_sky(chunks, feet) && open >= 4
}

/// The ticks from `day_tick` to the next morning.
fn ticks_to_day(day_tick: u64) -> u32 {
    let at = day_tick % DAY_DURATION_IN_TICKS;
    let half = DAY_DURATION_IN_TICKS / 2;
    let left = if is_night(day_tick) {
        half - at
    } else {
        DAY_DURATION_IN_TICKS - at + half
    };
    left.min(u64::from(u32::MAX)) as u32
}

/// Takes items from the creative inventory, as a player does from the item browser.
pub struct Take {
    item: ItemId,
    count: u32,
    /// How many it holds once done, set at the first tick.
    target: Option<u32>,
    tries: u32,
}

/// The most times a take is sent before it gives up.
const MOST_TAKES: u32 = 64;

impl Take {
    pub fn new(item: ItemId, count: u32) -> Self {
        Self {
            item,
            count,
            target: None,
            tries: 0,
        }
    }
}

impl Skill for Take {
    fn name(&self) -> String {
        "take".to_string()
    }

    fn tick(&mut self, ctx: &SkillCtx) -> Step {
        let Some(player) = ctx.player() else {
            return Step::Failed("the body is not in the world".to_string());
        };
        if player.game_mode != GameMode::Creative {
            return Step::Failed("only a body in creative takes from the catalog".to_string());
        }
        let held = count(player, self.item);
        let target = *self.target.get_or_insert(held + self.count);
        if held >= target {
            return Step::Done;
        }
        if ctx.world_map.bots.has_actions(ctx.id) {
            return idle();
        }
        if self.tries >= MOST_TAKES {
            return Step::Failed("the inventory takes no more".to_string());
        }
        self.tries += 1;
        Step::Actions(vec![InventoryAction::TakeFromCatalog {
            item: self.item,
            count: (target - held).min(self.item.get_max_stack()),
            to_inventory: true,
        }])
    }

    fn progress(&self) -> String {
        format!("taking {} {}", self.count, self.item.name())
    }
}

/// How a goal changes the doctrine of its body: the fields of `body_doctrine`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoalDoctrine {
    #[serde(default)]
    pub posture: Option<Posture>,
    #[serde(default)]
    pub protect: Option<Vec<String>>,
    #[serde(default)]
    pub engage: Option<f32>,
    #[serde(default)]
    pub retreat: Option<u32>,
    #[serde(default)]
    pub eat: Option<u8>,
    #[serde(default)]
    pub weapon: Option<String>,
    #[serde(default)]
    pub never_hit: Option<Vec<String>>,
    #[serde(default)]
    pub after: Option<After>,
}

impl From<GoalDoctrine> for DoctrineChange {
    fn from(doctrine: GoalDoctrine) -> Self {
        DoctrineChange {
            posture: doctrine.posture,
            protect: doctrine.protect,
            engage: doctrine.engage,
            retreat: doctrine.retreat,
            eat: doctrine.eat,
            weapon: doctrine.weapon,
            never_hit: doctrine.never_hit,
            after: doctrine.after,
        }
    }
}

/// What `body_goal` asks: exactly one of `have`, `reach_y` and `kill`.
#[derive(Debug, Clone, Default)]
pub struct GoalOrder {
    pub have: Option<String>,
    pub count: Option<u32>,
    pub reach_y: Option<i32>,
    pub kill: Option<String>,
    /// Whether the item of `have` is grown in a field, rather than found.
    pub farm: Option<bool>,
    pub doctrine: Option<GoalDoctrine>,
    pub wake_me: Option<WakeMe>,
    /// The whole game, to the Ember Mother (`finish`), in place of the others.
    pub finish: Option<bool>,
}

impl GoalOrder {
    /// The goal it names, or why it names none.
    pub fn goal(&self) -> Result<Goal, String> {
        if self.finish == Some(true) {
            return Err("`finish` is the whole game, played by `Finish`".to_string());
        }
        match (&self.have, self.reach_y, &self.kill) {
            (Some(item), None, None) => {
                let item = crate::network::names::item(item)?;
                let count = self.count.unwrap_or(1);
                if !(1..=MOST_WANTED).contains(&count) {
                    return Err(format!("`count` is 1 to {MOST_WANTED}"));
                }
                Ok(match self.farm {
                    Some(true) => Goal::Farm { item, count },
                    _ => Goal::Have { item, count },
                })
            }
            (None, Some(y), None) => Ok(Goal::ReachY(y)),
            (None, None, Some(mob)) => Ok(Goal::Kill(crate::network::names::mob(mob)?)),
            _ => Err(
                "give one goal: `have` (with `count`), `reach_y`, `kill` or `finish`".to_string(),
            ),
        }
    }
}

/// The goals of the bodies, as the bridge keeps them: the board of each body's last goal.
#[derive(Default)]
pub struct Goals {
    boards: HashMap<Body, SharedBoard>,
}

impl Goals {
    fn board(&self, body: Body) -> Option<&SharedBoard> {
        self.boards.get(&body)
    }

    /// The board of the goal of `body`, a copy, if it was given one.
    pub fn board_copy(&self, body: Body) -> Option<Board> {
        self.board(body).map(|board| lock(board).clone())
    }

    /// Gives `body` the goal `order`, for the player `host`: its plan at once, or why not.
    pub fn start(
        &mut self,
        bodies: &mut Bodies,
        world_map: &ServerWorldMap,
        host: PlayerId,
        body: Body,
        order: GoalOrder,
    ) -> Value {
        let id = match bodies.player_of(body, host) {
            Ok(id) => id,
            Err(why) => return error(why),
        };
        let Some(player) = world_map.players.get(&id) else {
            return error("the body is not in the world");
        };
        if player.is_dead() {
            return error("the body is dead: it respawns first");
        }
        if order.finish == Some(true) {
            if order.have.is_some() || order.reach_y.is_some() || order.kill.is_some() {
                return error("`finish` is the whole game: give it alone");
            }
            return self.start_finish(bodies, host, body, order);
        }
        let goal = match order.goal() {
            Ok(goal) => goal,
            Err(why) => return error(why),
        };
        let feet = feet_cell(player);
        let mut state = PlanState::new(&player.inventory, player.game_mode, feet.y)
            .with_memory(&bodies.memory)
            .with_stations(&bodies.memory, feet);
        state.underground = world_map.chunks.underground();
        let plan = match plan(goal, &state) {
            Ok(plan) => plan,
            Err(why) => return error(format!("{goal} is impossible: {why}")),
        };
        if let Some(doctrine) = order.doctrine {
            let answer = bodies.doctrine(host, body, doctrine.into());
            if answer.get("error").is_some() {
                return answer;
            }
        }
        let wake_me = order.wake_me.unwrap_or_default();
        let board = SharedBoard::new(Mutex::new(Board {
            wake_me,
            ..Board::default()
        }));
        let steps: Vec<String> = plan.steps.iter().map(PlanStep::describe).collect();
        lock(&board).steps = steps.clone();
        bodies
            .brain_mut(body)
            .replace(Box::new(Pursue::new(goal, board.clone())));
        self.boards.insert(body, board);
        ok(json!({
            "goal": goal.to_string(),
            "state": "working",
            "steps": steps,
        }))
    }

    /// Gives `body` the goal `finish`: the stages of the route, played one after the other.
    fn start_finish(
        &mut self,
        bodies: &mut Bodies,
        host: PlayerId,
        body: Body,
        order: GoalOrder,
    ) -> Value {
        if let Some(doctrine) = order.doctrine {
            let answer = bodies.doctrine(host, body, doctrine.into());
            if answer.get("error").is_some() {
                return answer;
            }
        }
        let board = SharedBoard::new(Mutex::new(Board {
            wake_me: order.wake_me.unwrap_or_default(),
            ..Board::default()
        }));
        let finish = finish::Finish::new(board.clone());
        bodies.brain_mut(body).replace(Box::new(finish));
        self.boards.insert(body, board.clone());
        let board = lock(&board);
        ok(json!({
            "goal": board.goal,
            "state": "working",
            "stages": board.steps,
        }))
    }

    /// Takes up again the tasks saved with the world for the bodies that came back
    /// (`Bodies::take_restores`): the goals planned again from what the body holds now, the
    /// builds of the blocks they still lay. A task that cannot be taken up is told and dropped.
    pub fn restore(
        &mut self,
        bodies: &mut Bodies,
        world_map: &mut ServerWorldMap,
        host: Option<PlayerId>,
    ) {
        let Some(host) = host else {
            return;
        };
        for (body, tasks) in bodies.take_restores() {
            let mut taken = Vec::new();
            for (index, task) in tasks.iter().enumerate() {
                let answer = if let Some(order) = task.goal_order() {
                    if index == 0 {
                        self.start(bodies, world_map, host, body, order)
                    } else {
                        // a goal behind another task waits its turn
                        if order.finish == Some(true) {
                            let board = SharedBoard::new(Mutex::new(Board::default()));
                            bodies
                                .brain_mut(body)
                                .push_back(Box::new(finish::Finish::new(board.clone())));
                            self.boards.insert(body, board);
                            taken.push(task.describe());
                            continue;
                        }
                        match order.goal() {
                            Ok(goal) => {
                                let board = SharedBoard::new(Mutex::new(Board::default()));
                                bodies
                                    .brain_mut(body)
                                    .push_back(Box::new(Pursue::new(goal, board.clone())));
                                self.boards.insert(body, board);
                                ok(json!({}))
                            }
                            Err(why) => error(why),
                        }
                    }
                } else if let Some(shapes) = task.build_shapes() {
                    bodies.order(
                        world_map,
                        host,
                        body,
                        crate::agent::body::Order::Build { shapes },
                        index > 0,
                    )
                } else {
                    continue;
                };
                match answer.get("error") {
                    Some(why) => bodies.brain_mut(body).emit(BodyEvent::Goal {
                        news: format!(
                            "the saved task ({}) could not be taken up again: {why}",
                            task.describe()
                        ),
                    }),
                    None => taken.push(task.describe()),
                }
            }
            if !taken.is_empty() {
                bodies.brain_mut(body).emit(BodyEvent::Goal {
                    news: format!(
                        "taken up again where the world was left: {}",
                        taken.join(", ")
                    ),
                });
            }
        }
    }

    /// The quest card the game of `host` shows: the goal of the body whose hand Claude holds,
    /// else of the Claude player, else of an agent's body; none while no body plays one.
    pub fn quest(
        &self,
        bodies: &Bodies,
        world_map: &ServerWorldMap,
        host: PlayerId,
    ) -> Option<Quest> {
        let mut shown: Vec<Body> = vec![Body::Player, Body::Claude];
        shown.extend(
            self.boards
                .keys()
                .copied()
                .filter(|body| matches!(body, Body::Agent(_))),
        );
        let (body, board) = shown.into_iter().find_map(|body| {
            let board = lock(self.board(body)?).clone();
            (board.state != GoalState::Stopped).then_some((body, board))
        })?;
        let id = bodies.player_of(body, host).ok()?;
        let player = world_map.players.get(&id)?;
        let wear = player
            .inventory
            .inner
            .get(&player.hotbar_slot)
            .and_then(
                |stack| match (stack.item_type.wear(), stack.item_id.durability()) {
                    (Some(wear), Some(durability)) if durability > 0 => {
                        Some(1.0 - wear as f32 / durability as f32)
                    }
                    _ => None,
                },
            );
        let torches = (0..shared::MAX_INVENTORY_SLOTS)
            .filter_map(|slot| player.inventory.inner.get(&slot))
            .filter(|stack| gives_light(stack.item_id))
            .map(|stack| stack.nb)
            .sum();
        let last = |steps: &[String], from_end: bool| -> Vec<String> {
            let skip = steps.len().saturating_sub(QUEST_STEPS);
            if from_end {
                steps[skip..].to_vec()
            } else {
                steps[..steps.len() - skip].to_vec()
            }
        };
        Some(Quest {
            body: body.name(),
            goal: board.goal.clone(),
            state: match board.state {
                GoalState::Working => QuestState::Working,
                GoalState::Choice(_) => QuestState::Choice,
                GoalState::Reached => QuestState::Reached,
                GoalState::Impossible(_) => QuestState::Impossible,
                GoalState::Stopped => QuestState::Stopped,
            },
            done: last(&board.done, true),
            steps: last(&board.steps, false),
            current: board.current.clone(),
            detour: board.detour.clone(),
            health: player.health,
            food: player.food,
            wear,
            torches,
            route: board
                .route
                .as_ref()
                .map(|route| shared::claude::QuestRoute {
                    stages: route.stages.iter().map(|key| key.to_string()).collect(),
                    stage: route.stage as u32,
                    deaths: route.deaths,
                    seconds: route.seconds(),
                }),
        })
    }

    /// What `body_plan` tells of the goal of `body`.
    pub fn view(&self, body: Body) -> Value {
        match self.board(body) {
            Some(board) => ok(lock(board).view()),
            None => ok(json!({ "goal": null })),
        }
    }

    /// One tick: tells the boards the time, marks the goals another order replaced, and hands
    /// the events they raised to the brains of their bodies.
    pub fn tick(&mut self, bodies: &mut Bodies, day_tick: u64) {
        for (body, board) in &self.boards {
            let body = *body;
            // the bridge holds the last one: the skill of the goal is gone
            let alone = Arc::strong_count(board) == 1;
            let events = {
                let mut board = lock(board);
                board.day_tick = Some(day_tick);
                if alone && matches!(board.state, GoalState::Working | GoalState::Choice(_)) {
                    board.state = GoalState::Stopped;
                    board.current = None;
                    board.detour = None;
                }
                std::mem::take(&mut board.events)
            };
            for event in events {
                bodies.brain_mut(body).emit(event);
            }
        }
    }
}

/// The blocks the body the player sees still lays for its build: of the body whose hand Claude
/// holds, else of the Claude player.
pub fn ghost(bodies: &Bodies) -> Vec<GhostCell> {
    [Body::Player, Body::Claude]
        .into_iter()
        .filter_map(|body| bodies.brain(body).queue().next())
        .map(|skill| skill.remaining_cells())
        .find(|cells| !cells.is_empty())
        .unwrap_or_default()
        .into_iter()
        .take(GHOST_CELLS)
        .map(|(at, block)| GhostCell {
            at: at.to_array(),
            block,
        })
        .collect()
}

/// The tools of the goals of the bodies, beside those of the bodies: Claude names the player
/// or the Claude player, an agent its own body only (`self`), as in `super::super::body`.
pub fn tools(agent: bool) -> Vec<Value> {
    let body = if agent {
        json!({
            "enum": ["self"],
            "description": "Your own body: only when Claude started you with one.",
        })
    } else {
        json!({
            "enum": ["player", "claude"],
            "description": "The body: `player`, whose hand you took, or `claude`, the Claude \
                player.",
        })
    };
    vec![
        json!({
            "name": "body_goal",
            "description": "Gives a body a goal it plays to the end by itself: \"go mine a \
                diamond\" is `have: diamond`, one call, not gestures. From what it holds (in \
                survival, from nothing) it plans every step from the game's recipes and blocks \
                (wood, a crafting table, tools, stone, a furnace, iron, down a staircase...) and \
                plays them, eating, fighting, fleeing and sheltering for the night on its own; \
                it plans again when a step fails or the world changes. Answers at once with the \
                plan. You hear of it as `[Corps]` lines: the goal reached, impossible and why, \
                or a choice it needs; `wake_me` adds the plans made again (`replan`) and each \
                step done (`step`). It replaces the order of the body; `body_plan` shows how it \
                goes.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "body": body,
                    "have": { "type": "string", "description": "An item to hold, by name." },
                    "count": { "type": "integer", "minimum": 1, "description": "How many to hold (1 by default)." },
                    "farm": { "type": "boolean", "description": "With `have`: grow it in a field the body tills, plants, waits for and reaps (rye, carrots, potatoes), rather than find it." },
                    "reach_y": { "type": "integer", "description": "A height to stand at." },
                    "kill": { "type": "string", "description": "A kind of mob to kill." },
                    "finish": { "type": "boolean", "description": "The whole game, alone: the nine stages of the route of the Codex one after the other (wood, stone, bronze, iron and its gear, down to the Furnace, gold and a diamond, potions of fire resistance, the compass of the depths to the lair, the Ember Mother beaten), from what the body holds. You hear of each stage passed (`stage 4 of 9 passed: …`), of a choice it needs and of a stage it cannot play yet." },
                    "doctrine": {
                        "type": "object",
                        "description": "How it fights, flees and eats meanwhile: the fields of `body_doctrine`.",
                    },
                    "wake_me": {
                        "enum": ["end", "replan", "step"],
                        "description": "When it tells you: at its end only (default), also when it plans again, also at each step.",
                    },
                },
                "required": ["body"],
                "additionalProperties": false,
            },
        }),
        json!({
            "name": "body_plan",
            "description": "How the goal of a body goes: the goal, its state (working, \
                reached, impossible and why, waiting for your choice and the question, \
                stopped), the steps done, the steps left, the step under way with its \
                progress, and the need it sees to first (food, shelter, a spare tool...).",
            "inputSchema": {
                "type": "object",
                "properties": { "body": body },
                "required": ["body"],
                "additionalProperties": false,
            },
        }),
    ]
}

pub mod finish;
#[cfg(test)]
pub(crate) mod tests;
