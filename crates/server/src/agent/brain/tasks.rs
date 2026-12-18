//! The brain of one body: its queue of skills, played one after the other, the first one at each
//! tick; what the last one ended as; whether the body is stuck. The needs and the sub-goals put a
//! skill in front of the queue (`push_front`), the planner puts its steps behind
//! (`push_back`); a skill put on hold keeps where it was, and picks up from there once it is the
//! first again.

use std::collections::{BTreeMap, VecDeque};

use serde_json::{json, Value};
use shared::players::inventory::InventoryAction;
use shared::TICKS_PER_SECOND;

use super::super::blackbox::{Note, Src};
use super::events::BodyEvent;
use super::instincts::{After, Doctrine, Instincts, Reaction};
use super::skill::{Skill, SkillCtx, Step};
use crate::bots::BotOrders;

/// How long a body that wants to move may stay stuck before it says so, in ticks.
pub const STUCK_TICKS: u32 = TICKS_PER_SECOND as u32 * 3;
/// The most skills a brain goes through in one tick (each done at once, as a skill already
/// done when it starts): past them it goes on at the next tick.
const MOST_SKILLS_A_TICK: usize = 8;
/// The most events a brain keeps until they are taken: past them, the oldest go.
const MOST_EVENTS: usize = 64;

/// How a skill ended.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Done,
    Failed(String),
}

/// The last skill that ended, and how.
#[derive(Debug, Clone, PartialEq)]
pub struct Ended {
    /// What it was (its progress when it ended).
    pub told: String,
    pub outcome: Outcome,
    /// The ticks it played.
    pub ticks: u32,
}

/// What a brain does at a tick.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Played {
    /// The orders of the pilot this tick.
    pub orders: BotOrders,
    /// The inventory actions to queue with the pilot.
    pub actions: Vec<InventoryAction>,
    /// The offers of villagers taken this tick (`Step::Trade`).
    pub trades: Vec<(shared::world::MobId, u8)>,
}

/// The brain of one body.
#[derive(Default)]
pub struct Brain {
    queue: VecDeque<Box<dyn Skill>>,
    /// The ticks the first skill of the queue played.
    ticks: u32,
    /// How the last skill ended, since the queue was last empty.
    last: Option<Ended>,
    /// The ticks the body wanted to move and did not.
    stuck: u32,
    /// The slot of the hotbar the body held last: it keeps it when it stands still.
    slot: Option<u32>,
    /// What happened to the body, until it is taken (`take_events`).
    events: VecDeque<BodyEvent>,
    /// Whether the body was dead at the last tick: its queue waits for it to come back.
    dead: bool,
    /// How it fights, flees and eats.
    pub doctrine: Doctrine,
    /// Its instincts, which put the queue on hold.
    pub instincts: Instincts,
    /// What it noted for the black box, until it is taken (`take_notes`).
    notes: Vec<Note>,
    /// The cells it was stuck at, and how many times, for the black box to tell a body stuck
    /// again and again at the same place.
    stuck_points: BTreeMap<[i32; 3], u32>,
    /// Whether its instincts acted at the last tick, the queue on hold.
    instinct_acts: bool,
}

/// The most notes a brain keeps for the black box, when nothing takes them.
const MOST_NOTES: usize = 256;

impl Brain {
    /// Puts `skill` in front of the queue: it plays at once, the one it puts on hold after.
    pub fn push_front(&mut self, skill: Box<dyn Skill>) {
        self.queue.push_front(skill);
        self.ticks = 0;
        self.last = None;
    }

    /// Puts `skill` at the end of the queue.
    pub fn push_back(&mut self, skill: Box<dyn Skill>) {
        self.instincts.release();
        if self.queue.is_empty() {
            self.ticks = 0;
            self.last = None;
        }
        self.queue.push_back(skill);
    }

    /// Drops every skill of the queue: the body stands still.
    pub fn clear(&mut self) {
        self.forget_way();
        self.queue.clear();
        self.ticks = 0;
        self.stuck = 0;
    }

    /// Replaces the queue with `skill`.
    pub fn replace(&mut self, skill: Box<dyn Skill>) {
        self.clear();
        self.instincts.release();
        self.last = None;
        self.queue.push_back(skill);
    }

    /// Stops the queue: it is dropped, and the skill that played ends as failed, for `why`.
    pub fn stop(&mut self, why: &str) {
        if let Some(skill) = self.queue.front() {
            self.last = Some(Ended {
                told: skill.progress(),
                outcome: Outcome::Failed(why.to_string()),
                ticks: self.ticks,
            });
        }
        self.clear();
    }

    /// Whether a skill is under way.
    pub fn is_busy(&self) -> bool {
        !self.queue.is_empty()
    }

    /// The progress of the skill under way, if any.
    pub fn current_progress(&self) -> Option<String> {
        self.queue.front().map(|skill| skill.progress())
    }

    /// The skills of the queue, the first one first.
    pub fn queue(&self) -> impl Iterator<Item = &dyn Skill> {
        self.queue.iter().map(|skill| skill.as_ref())
    }

    /// How the last skill ended, if the queue ran dry since.
    pub fn last(&self) -> Option<&Ended> {
        self.last.as_ref()
    }

    /// Whether the body wants to move and has not, for a while.
    pub fn is_stuck(&self) -> bool {
        self.stuck >= STUCK_TICKS
    }

    /// Keeps `event` until it is taken.
    pub fn emit(&mut self, event: BodyEvent) {
        let line = serde_json::json!({ "line": event.line() });
        self.note((Src::Body, event.kind(), line));
        if self.events.len() >= MOST_EVENTS {
            self.events.pop_front();
        }
        self.events.push_back(event);
    }

    /// Notes `note` for the black box.
    pub fn note(&mut self, note: Note) {
        if self.notes.len() >= MOST_NOTES {
            self.notes.remove(0);
        }
        self.notes.push(note);
    }

    /// What it noted for the black box since the last call.
    pub fn take_notes(&mut self) -> Vec<Note> {
        std::mem::take(&mut self.notes)
    }

    /// Whether events wait to be taken.
    pub fn has_events(&self) -> bool {
        !self.events.is_empty()
    }

    /// The events since they were last taken.
    pub fn take_events(&mut self) -> Vec<BodyEvent> {
        self.events.drain(..).collect()
    }

    /// The orders of a body that stands still, its slot in hand.
    pub fn rest(&self) -> BotOrders {
        BotOrders {
            slot: self.slot,
            ..Default::default()
        }
    }

    /// One tick of the body: its instincts first, which may put the queue on hold; then the
    /// queue.
    pub fn play(&mut self, ctx: &SkillCtx) -> Played {
        // a dead body plays nothing; its queue waits for it to come back, and then plays on, or
        // waits for Claude (`After::Ask`)
        let dead = ctx.player().is_some_and(|player| player.is_dead());
        if dead {
            if !self.dead && self.is_busy() && self.doctrine.after == After::Ask {
                self.instincts.held = true;
                self.emit(BodyEvent::NeedsChoice {
                    question: "the body died: its task waits; give an order, or \
                               `body_control` `resume`"
                        .to_string(),
                });
            }
            self.dead = true;
            self.stuck = 0;
            return Played::default();
        }
        if std::mem::take(&mut self.dead) {
            if let Some(skill) = self.queue.front_mut() {
                skill.resumed();
            }
        }
        let mut events = Vec::new();
        let progress = self.current_progress();
        let leads = self
            .queue
            .front()
            .is_some_and(|skill| skill.leads_the_fight());
        let reaction = if leads {
            Reaction::Nothing
        } else {
            self.instincts
                .react(ctx, &self.doctrine, progress, &mut events)
        };
        for event in events {
            self.emit(event);
        }
        let acts = matches!(reaction, Reaction::Act(_));
        if acts && !self.instinct_acts {
            let instinct = match self.instincts.fighting() {
                true => "fight",
                false => "survive",
            };
            let task = self.current_progress();
            self.note((
                Src::Brain,
                "instinct_took_over",
                json!({ "instinct": instinct, "task": task }),
            ));
        }
        self.instinct_acts = acts;
        let mut played = match reaction {
            Reaction::Act(mut played) => {
                played.orders.slot = played.orders.slot.or(self.slot);
                if let Some(slot) = played.orders.slot {
                    self.slot = Some(slot);
                }
                self.stuck = 0;
                played
            }
            Reaction::Glance(at) => {
                let mut played = self.play_queue(ctx);
                let orders = &mut played.orders;
                let busy = orders.mine.is_some()
                    || orders.place.is_some()
                    || orders.strike
                    || orders.attack.is_some()
                    || orders.use_item
                    || orders.look_at.is_some();
                if !busy {
                    orders.look_at = Some(at);
                }
                self.instincts.way = played.orders.goal.or(self.instincts.way);
                played
            }
            Reaction::Nothing => {
                let played = self.play_queue(ctx);
                self.instincts.way = played.orders.goal.or(self.instincts.way);
                played
            }
        };
        swim(ctx, &mut played.orders);
        played
    }

    /// One tick of the queue: the first skill plays; one done gives the turn to the next, one
    /// failed drops the queue (its steps after it counted on it).
    fn play_queue(&mut self, ctx: &SkillCtx) -> Played {
        let mut played = Played {
            orders: self.rest(),
            ..Default::default()
        };
        for _ in 0..MOST_SKILLS_A_TICK {
            let Some(skill) = self.queue.front_mut() else {
                break;
            };
            self.ticks += 1;
            match skill.tick(ctx) {
                Step::Orders(orders) => {
                    if orders.slot.is_some() {
                        self.slot = orders.slot;
                    }
                    played.orders = orders;
                    played.orders.slot = played.orders.slot.or(self.slot);
                    break;
                }
                Step::Actions(actions) => {
                    played.actions.extend(actions);
                    break;
                }
                Step::Trade { mob, offer } => {
                    played.trades.push((mob, offer));
                    break;
                }
                Step::Done => {
                    let skill = self.queue.pop_front().expect("first");
                    let ended = Ended {
                        told: skill.progress(),
                        outcome: Outcome::Done,
                        ticks: self.ticks,
                    };
                    self.ticks = 0;
                    self.stuck = 0;
                    if self.queue.is_empty() {
                        self.emit(BodyEvent::Done {
                            what: ended.told.clone(),
                        });
                    }
                    self.last = Some(ended);
                }
                Step::Failed(why) => {
                    let skill = self.queue.pop_front().expect("first");
                    let dropped = self.queue.len();
                    let ended = Ended {
                        told: skill.progress(),
                        outcome: Outcome::Failed(why.clone()),
                        ticks: self.ticks,
                    };
                    self.emit(BodyEvent::Failed {
                        what: ended.told.clone(),
                        why,
                        dropped,
                    });
                    self.last = Some(ended);
                    self.clear();
                    break;
                }
            }
        }
        self.follow_stuck(ctx);
        played
    }

    /// Counts the ticks the body wants to move and does not; says so once it is stuck.
    fn follow_stuck(&mut self, ctx: &SkillCtx) {
        let status = ctx
            .world_map
            .bots
            .driver(ctx.id)
            .map(|bot| bot.status)
            .unwrap_or_default();
        if self.is_busy() && status.stuck && !status.arrived {
            self.stuck += 1;
            if self.stuck == STUCK_TICKS {
                let task = self.current_progress().unwrap_or_default();
                let mut what = task.clone();
                // the legs of a body of Claude say where, having tried all they know, toward
                // what and why
                let mut times = 1;
                if let Some(at) = status.stuck_at {
                    let toward = match status.stuck_goal {
                        Some(goal) => format!(" toward [{}, {}, {}]", goal.x, goal.y, goal.z),
                        None => String::new(),
                    };
                    let why = match status.refused {
                        Some(rule) => format!(", the way refused: {}", rule.replace('_', " ")),
                        None => String::new(),
                    };
                    let count = self.stuck_points.entry(at.to_array()).or_default();
                    *count += 1;
                    times = *count;
                    let again = match times {
                        1 => String::new(),
                        n => format!(", stuck here {n} times"),
                    };
                    what = format!(
                        "{what}: no way on at [{}, {}, {}]{toward}{why}{again} (searched again, \
                         stepped aside, broke the block ahead, laid one under its feet)",
                        at.x, at.y, at.z
                    );
                }
                let seconds = STUCK_TICKS / TICKS_PER_SECOND as u32;
                self.note((
                    Src::Body,
                    "stuck",
                    json!({
                        "task": task,
                        "at": status.stuck_at.map(|at| at.to_array()),
                        "goal": status.stuck_goal.map(|at| at.to_array()),
                        "rule": status.refused,
                        "seconds": seconds,
                        "times": times,
                    }),
                ));
                self.emit(BodyEvent::Stuck { what });
            }
        } else {
            self.stuck = 0;
        }
    }

    /// Forgets where the task walked to: a new task goes its own way.
    fn forget_way(&mut self) {
        self.instincts.way = None;
    }

    /// What `body_state` tells of the queue: the skill under way, or how the last one ended.
    pub fn view(&self) -> Value {
        let seconds = |ticks: u32| ticks as f32 / TICKS_PER_SECOND as f32;
        if let Some(skill) = self.queue.front() {
            let state = if self.is_stuck() { "stuck" } else { "working" };
            let mut view = json!({
                "order": skill.progress(),
                "state": state,
                "seconds": seconds(self.ticks),
            });
            if self.queue.len() > 1 {
                let next: Vec<String> = self.queue.iter().skip(1).map(|s| s.progress()).collect();
                view["queued"] = json!(next);
            }
            return view;
        }
        match &self.last {
            Some(ended) => {
                let mut view = json!({
                    "order": ended.told,
                    "state": match ended.outcome { Outcome::Done => "done", Outcome::Failed(_) => "failed" },
                    "seconds": seconds(ended.ticks),
                });
                if let Outcome::Failed(why) = &ended.outcome {
                    view["why"] = json!(why);
                }
                view
            }
            None => Value::Null,
        }
    }
}

/// A body in the water swims at the surface, its head out: its pilot holds the key to swim up
/// (never down, but when it sneaks to dive), and sprints along its way when it only walks, so
/// that it swims rather than wades (a swimmer outpaces what hunts it there; one that wades on
/// the bottom runs out of air).
fn swim(ctx: &SkillCtx, orders: &mut BotOrders) {
    let Some(player) = ctx.player() else {
        return;
    };
    if orders.sneak || !super::instincts::swims(&ctx.world_map.chunks, player) {
        return;
    }
    orders.jump = true;
    let looks = orders.mine.is_some()
        || orders.place.is_some()
        || orders.look_at.is_some()
        || orders.strike
        || orders.attack.is_some()
        || orders.use_item;
    if orders.goal.is_some() && !looks {
        orders.sprint = true;
    }
}
