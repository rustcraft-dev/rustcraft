//! The bodies Claude plays with: the player, whose hand it takes when they ask it to play for
//! them, and the Claude player, a player of its own that it spawns beside them. Both are driven
//! by the pilot of the bots (`crate::bots`): Claude gives a body an order (go somewhere, break a
//! block, strike a mob...), which runs over the ticks as orders of a bot, made each tick into
//! the input a client would send, under the rules of every player (reach, break time, damage,
//! hunger). The Claude player is a bot: its input is simulated as a client's. The player keeps
//! its own client: while Claude holds its hand, the input of each tick goes to its game
//! (`ClaudeNews::Pilot`), which plays it as its own, and Claude lets go the moment the player
//! takes it back (`ClaudeOrder::TakeBack`), leaves, or Claude gives it back.
//!
//! Each body has a brain (`super::brain`): a queue of skills it plays one after the other, an
//! order of Claude being one of them. A new order replaces the queue, or goes at its end
//! (`queue`). The tools answer at once, and Claude follows the queue with `body_state`, which
//! can wait for it to end. What the bodies see of the world goes to a memory they share, saved
//! with the world, that Claude reads with `body_memory`.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

use bevy::math::{IVec3, Vec3};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use shared::claude::{ThreadId, MAIN_THREAD};
use shared::messages::PlayerId;
use shared::players::inventory::{grid_size, InventoryAction};
use shared::players::{Player, PLAYER_HEIGHT};
use shared::world::{recipes_for, BlockHitbox, ChunkMap, ItemId, MobId};
use shared::{HOTBAR_SLOTS, TICKS_PER_SECOND};

use super::api::{self, error, ok};
use super::blackbox::{Note, Src};
use super::brain::build::{self, BuildSkill};
use super::brain::instincts::{After, Doctrine, Posture};
use super::brain::memory::{MemoryKind, WorldMemory};
use super::brain::saved::{SavedQueues, SavedTask};
use super::brain::skill::{Skill, SkillCtx, Step};
use super::brain::{BodyEvent, Brain};
use super::http::Reply;
use super::shapes::ShapeOrder;
use super::threads::MAX_AGENTS;
use crate::bots::{self, BotOrders, BotStyle, BLOCK_REACH, STRIKE_REACH};
use crate::world::data::ServerWorldMap;

/// The longest `body_state` waits, in seconds.
pub const LONGEST_WAIT: f32 = 30.0;
/// How long an order may take before it fails, in seconds, by kind.
const GO_SECONDS: u64 = 120;
const BREAK_SECONDS: u64 = 60;
const PLACE_SECONDS: u64 = 30;
const STRIKE_SECONDS: u64 = 60;
const LOOK_SECONDS: u64 = 2;
/// The longest a body holds the button of its item, in seconds.
const MOST_USE_SECONDS: f32 = 10.0;
/// How often a body looks around for what it remembers, in ticks.
pub(crate) const LOOK_TICKS: u64 = TICKS_PER_SECOND / 2;
/// The ticks between two samples of a body in the black box: where, its health, its food.
const SAMPLE_TICKS: u64 = TICKS_PER_SECOND * 5;
/// How often the memory of the bodies is saved, if it changed, in ticks.
const SAVE_TICKS: u64 = TICKS_PER_SECOND * 30;
/// How long after a hurt another one is the same attack, untold, in ticks.
const ATTACKED_AGAIN_TICKS: u64 = TICKS_PER_SECOND * 10;
/// The health under which a body is told low (of 20), and from which it is healed.
const LOW_HEALTH: u32 = 6;
const HEALED: u32 = 12;
/// How near a hostile mob is the one that hurt a body, in blocks.
const HOSTILE_NEAR: f32 = 6.0;
/// How far `body_memory` looks by default, in blocks.
const MEMORY_REACH: f32 = 64.0;
/// The most things `body_memory` lists.
const MEMORY_LISTED: usize = 40;
/// How near to the eyes of a body a block must be for it to stop walking and work, in blocks:
/// a little within its reach.
const WORK_REACH: f32 = BLOCK_REACH - 0.5;
/// The most inventory actions an order sends.
const MOST_ACTIONS: usize = 64;
/// How near the camera must turn to what it looks at for a `look` to be done, in radians.
const LOOKED: f32 = 0.1;
/// How often the legs of the bodies are told the zones they keep, in ticks.
pub const PROTECT_TICKS: u64 = TICKS_PER_SECOND * 5;
/// How far around a base the legs break nothing, in blocks.
const BASE_KEPT: i32 = 12;
/// The skin of the Claude player, among those of the game.
const SKIN: &str = "Scholar";

/// Which body an order is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Body {
    /// The player who talks with Claude: only while Claude holds its hand.
    Player,
    /// The Claude player, once spawned.
    Claude,
    /// The body of the agent that asks: `self` in its tools, made `Agent` once its thread is
    /// known (`resolve`).
    #[serde(rename = "self")]
    Own,
    /// The body of an agent, by its thread.
    #[serde(skip)]
    Agent(ThreadId),
}

impl Body {
    pub fn name(self) -> String {
        match self {
            Self::Player => "player".to_string(),
            Self::Claude => "claude".to_string(),
            Self::Own => "self".to_string(),
            Self::Agent(thread) => format!("agent {thread}"),
        }
    }

    /// The body `self` names for the thread `thread`, which may play it: Claude plays the
    /// player and the Claude player, an agent its own body.
    pub fn resolve(self, thread: Option<ThreadId>) -> Result<Body, String> {
        match (self, thread) {
            (_, None) => Err("only Claude and its agents, in /claude, play bodies".to_string()),
            (Self::Own, Some(MAIN_THREAD)) => Err(
                "you have no body of your own: play `claude` (spawn it) or `player` (take their \
                 hand)"
                    .to_string(),
            ),
            (Self::Own, Some(thread)) => Ok(Self::Agent(thread)),
            (Self::Agent(_), _) => Err("no such body".to_string()),
            (body, Some(MAIN_THREAD)) => Ok(body),
            (_, Some(_)) => Err("an agent plays its own body only: body `self`".to_string()),
        }
    }
}

/// The roles of the body of an agent: what it is for, which sets its doctrine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BodyRole {
    Miner,
    Lumberjack,
    Farmer,
    Guard,
    Builder,
}

impl BodyRole {
    pub fn name(self) -> &'static str {
        match self {
            Self::Miner => "miner",
            Self::Lumberjack => "lumberjack",
            Self::Farmer => "farmer",
            Self::Guard => "guard",
            Self::Builder => "builder",
        }
    }

    /// The doctrine a body of this role starts with.
    fn doctrine(self) -> Doctrine {
        let base = Doctrine::default();
        match self {
            // it fights further, and stands its ground longer
            Self::Guard => Doctrine {
                engage: base.engage * 2.0,
                retreat: base.retreat / 2,
                ..base
            },
            // deep in the caves, it retreats sooner
            Self::Miner => Doctrine {
                retreat: base.retreat + 2,
                ..base
            },
            _ => base,
        }
    }
}

/// The body of an agent: its player and what it is for.
#[derive(Debug, Clone)]
struct AgentBody {
    id: PlayerId,
    role: Option<BodyRole>,
    title: String,
}

/// What `body_control` does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Control {
    /// Takes the hand of the player: Claude plays it.
    TakeHand,
    /// Gives the hand back to the player.
    GiveBack,
    /// Spawns the Claude player beside the player.
    Spawn,
    /// Takes the Claude player away.
    Dismiss,
    /// Stops the order of the body: it stands still.
    Stop,
    /// Lets the body go on with its task after a fight it asked about.
    Resume,
}

/// What `body_doctrine` changes of the doctrine of a body: the fields given.
#[derive(Debug, Clone, Default)]
pub struct DoctrineChange {
    pub posture: Option<Posture>,
    pub protect: Option<Vec<String>>,
    pub engage: Option<f32>,
    pub retreat: Option<u32>,
    pub eat: Option<u8>,
    pub weapon: Option<String>,
    pub never_hit: Option<Vec<String>>,
    pub after: Option<After>,
}

/// An order of a body, as the tools give it (`api::Request::body_order`).
#[derive(Debug, Clone, PartialEq)]
pub enum Order {
    /// Walks to `to` (the feet), along a way it finds.
    Go {
        to: [f32; 3],
        sprint: bool,
        sneak: bool,
        jump: bool,
        direct: bool,
    },
    /// Turns to look at a point.
    Look { at: [f32; 3] },
    /// Breaks a block, walking in reach first.
    Break { at: [i32; 3], slot: Option<u32> },
    /// Lays the block of a slot in an empty cell, walking in reach first.
    Place { at: [i32; 3], slot: Option<u32> },
    /// Strikes a mob, by its id, or a player, by its name, until it dies.
    Strike {
        mob: Option<String>,
        player: Option<String>,
        slot: Option<u32>,
    },
    /// Holds the button of the item in hand (eat, drink, draw a bow, use), looking at `at`.
    Use {
        at: Option<[f32; 3]>,
        slot: Option<u32>,
        seconds: f32,
    },
    /// Actions of the inventory as a client sends them, the recipe of an item crafted, a slot
    /// of the hotbar taken in hand.
    Inventory {
        actions: Vec<InventoryAction>,
        craft: Option<String>,
        times: u32,
        slot: Option<u32>,
    },
    /// Plays a plan of construction, in the shapes of `build`.
    Build { shapes: Vec<ShapeOrder> },
}

/// What an order is about, once checked.
#[derive(Debug, Clone, PartialEq)]
enum Doing {
    Go {
        to: Vec3,
        sprint: bool,
        sneak: bool,
        jump: bool,
        direct: bool,
    },
    Look(Vec3),
    Break(IVec3),
    Place(IVec3),
    StrikeMob(MobId),
    StrikePlayer(PlayerId),
    Use {
        at: Option<Vec3>,
        ticks: u32,
    },
    Inventory,
}

/// An order of Claude, played as a skill of the brain of the body: one gesture (walk, break,
/// lay, strike, use, inventory), over the ticks, until it is done or fails.
#[derive(Debug, Clone)]
struct OrderSkill {
    doing: Doing,
    /// What the order is, told back.
    told: String,
    /// The ticks it played.
    ticks: u32,
    /// The slot of the hotbar it holds.
    slot: Option<u32>,
    /// The inventory actions it sends as it starts.
    actions: Option<Vec<InventoryAction>>,
    /// What it met on the way.
    notes: Vec<String>,
}

impl OrderSkill {
    fn new(doing: Doing, told: String, slot: Option<u32>) -> Self {
        Self {
            doing,
            told,
            ticks: 0,
            slot,
            actions: None,
            notes: Vec::new(),
        }
    }

    /// How the order ended this tick, if it did.
    fn ended(&mut self, ctx: &SkillCtx, player: &Player) -> Option<Step> {
        let world_map = ctx.world_map;
        let status = world_map
            .bots
            .driver(ctx.id)
            .map(|bot| bot.status)
            .unwrap_or_default();
        let seconds = u64::from(self.ticks) / TICKS_PER_SECOND;
        let late = |most: u64| seconds >= most;
        let failed = |why: &str| Some(Step::Failed(why.to_string()));
        let eyes = player.standing_eyes();
        match &self.doing {
            Doing::Go { to, .. } => {
                let feet = player.position - Vec3::Y * player.height / 2.0;
                let across = (*to - feet).truncate_y().length();
                if status.no_path && !self.notes.iter().any(|note| note.starts_with("no way")) {
                    self.notes
                        .push("no way found: it walks to the nearest place it can".to_string());
                }
                if self.ticks > 1 && status.arrived && across < 1.0 && (to.y - feet.y).abs() < 1.5 {
                    return Some(Step::Done);
                } else if late(GO_SECONDS) {
                    return failed("it did not get there in time");
                }
            }
            Doing::Look(at) => {
                let look = player.camera_transform.forward().as_vec3();
                let angle = look.angle_between(*at - eyes);
                // a hand that never settles on it has looked enough after a while
                if (self.ticks > 1 && angle <= LOOKED) || late(LOOK_SECONDS) {
                    return Some(Step::Done);
                }
            }
            Doing::Break(cell) => {
                if !is_solid(&world_map.chunks, *cell) {
                    return Some(Step::Done);
                } else if late(BREAK_SECONDS) {
                    return failed("the block did not break: out of reach, or not by that hand");
                }
            }
            Doing::Place(cell) => {
                if world_map.chunks.get_block(*cell).is_some() {
                    return Some(Step::Done);
                } else if late(PLACE_SECONDS) {
                    return failed(
                        "nothing was laid: no block in hand, no face to lay it against, or out \
                         of reach",
                    );
                }
            }
            Doing::StrikeMob(mob) => {
                if !world_map.mobs.contains_key(mob) {
                    return Some(Step::Done);
                } else if late(STRIKE_SECONDS) {
                    return failed("the mob is still alive");
                }
            }
            Doing::StrikePlayer(other) => {
                if world_map
                    .players
                    .get(other)
                    .is_none_or(|other| other.is_dead())
                {
                    return Some(Step::Done);
                } else if late(STRIKE_SECONDS) {
                    return failed("the player is still alive");
                }
            }
            Doing::Use { ticks, .. } => {
                if self.ticks >= *ticks {
                    return Some(Step::Done);
                }
            }
            Doing::Inventory => {
                if self.ticks > 1 && !world_map.bots.has_actions(ctx.id) {
                    return Some(Step::Done);
                }
            }
        }
        None
    }

    /// The orders of the pilot of `player` for the order, this tick.
    fn orders(&self, player: &Player, world_map: &ServerWorldMap) -> BotOrders {
        let mut orders = BotOrders {
            slot: self.slot,
            ..Default::default()
        };
        let eyes = player.standing_eyes();
        // where to walk for a cell out of reach: next to it
        let near = |cell: IVec3| {
            let at = centre(cell);
            (eyes.distance(at) > WORK_REACH).then(|| at - Vec3::Y * 0.5)
        };
        match &self.doing {
            Doing::Go {
                to,
                sprint,
                sneak,
                jump,
                direct,
            } => {
                orders.goal = Some(*to);
                orders.sprint = *sprint;
                orders.sneak = *sneak;
                orders.jump = *jump;
                orders.direct = *direct;
            }
            Doing::Look(at) => orders.look_at = Some(*at),
            Doing::Break(cell) => {
                orders.mine = Some(*cell);
                orders.goal = near(*cell);
            }
            Doing::Place(cell) => {
                orders.place = Some(*cell);
                orders.goal = near(*cell);
            }
            Doing::StrikeMob(mob) => {
                if let Some(mob) = world_map.mobs.get(mob) {
                    orders.look_at = Some(mob.position);
                    orders.strike = true;
                    let feet = mob.position - Vec3::Y * mob.height / 2.0;
                    orders.goal =
                        (eyes.distance(mob.position) > STRIKE_REACH - 0.5).then_some(feet);
                }
            }
            Doing::StrikePlayer(other) => orders.attack = Some(*other),
            Doing::Use { at, .. } => {
                orders.use_item = true;
                orders.look_at = *at;
            }
            Doing::Inventory => {}
        }
        orders
    }
}

impl Skill for OrderSkill {
    fn name(&self) -> String {
        match self.doing {
            Doing::Go { .. } => "go",
            Doing::Look(_) => "look",
            Doing::Break(_) => "break",
            Doing::Place(_) => "place",
            Doing::StrikeMob(_) | Doing::StrikePlayer(_) => "strike",
            Doing::Use { .. } => "use",
            Doing::Inventory => "inventory",
        }
        .to_string()
    }

    fn tick(&mut self, ctx: &SkillCtx) -> Step {
        if let Some(actions) = self.actions.take().filter(|actions| !actions.is_empty()) {
            return Step::Actions(actions);
        }
        let Some(player) = ctx.player() else {
            return Step::Failed("the body left the world".to_string());
        };
        if player.is_dead() {
            return Step::Failed("the body died".to_string());
        }
        self.ticks += 1;
        if let Some(end) = self.ended(ctx, player) {
            return end;
        }
        Step::Orders(self.orders(player, ctx.world_map))
    }

    fn progress(&self) -> String {
        match self.notes.as_slice() {
            [] => self.told.clone(),
            notes => format!("{} ({})", self.told, notes.join("; ")),
        }
    }
}

/// An agent started with a body, which appears at the next tick.
struct PendingAgent {
    thread: ThreadId,
    role: Option<BodyRole>,
    title: String,
    /// Its place of work, which it appears near.
    at: Option<IVec3>,
}

/// How far from the player the body of an agent may appear, in survival, in blocks: further,
/// it appears beside the player, as a player joins near the others.
pub const WORK_NEAR: f32 = 48.0;
/// The file the board of the team is saved in, beside the memory of the bodies.
pub const TEAM_BOARD_FILE: &str = "team_board.json";

/// The brain of a body and what is watched of it from a tick to the next.
#[derive(Default)]
pub struct BodyMind {
    pub brain: Brain,
    /// Whether the body was dead at the last tick.
    dead: bool,
    /// What its inventory held at the last tick it lived: what it drops as it dies.
    held: Vec<String>,
    /// Its health at the last tick, once watched.
    health: Option<u32>,
    /// The tick it was last told attacked.
    attacked_at: Option<u64>,
    /// Whether it was told its health is low, until it heals.
    low: bool,
    /// The item it held in hand at the last tick, that stacks by one (a tool), and its slot.
    in_hand: Option<(u32, ItemId)>,
}

/// The bodies of Claude, kept by the bridge.
pub struct Bodies {
    /// The Claude player, once spawned.
    claude: Option<PlayerId>,
    /// Whether Claude holds the hand of the player.
    piloting: bool,
    /// The brain of each body.
    minds: HashMap<Body, BodyMind>,
    /// The bodies of the agents, by thread.
    agents: BTreeMap<ThreadId, AgentBody>,
    /// The agents started with a body, theirs to spawn at the next tick.
    pending_agents: Vec<PendingAgent>,
    /// The board the team of bodies shares (`team_board`).
    pub(crate) board: TeamBoard,
    /// The `body_state` that wait for an order to end: the body, and the ticks they still wait.
    waits: Vec<(Reply, Body, u32)>,
    /// How the bodies play: as a good player by default, exactly in the tests.
    pub(crate) style: BotStyle,
    /// Whether the player took the hand back since it was last asked (`take_taken_back`).
    taken_back: bool,
    /// What the bodies have seen of the world, shared by all of them.
    pub(crate) memory: WorldMemory,
    /// The folder the memory is saved in, once the bridge knows the world.
    memory_dir: Option<PathBuf>,
    /// Whether the memory changed since it was saved.
    memory_changed: bool,
    /// The board as it was last saved or loaded.
    board_saved: TeamBoard,
    /// The ticks the bodies played.
    now: u64,
    /// What happened to the bodies, not yet told to Claude.
    events: Vec<(Body, BodyEvent)>,
    /// The long tasks of the queues of the bodies, saved with the world.
    queues: SavedQueues,
    /// The queues as they were last saved or loaded.
    queues_saved: SavedQueues,
    /// The saved tasks of the bodies that came back, to take up again (`Goals::restore`).
    restores: Vec<(Body, Vec<SavedTask>)>,
    /// The lie of the land of the world, for the bodies to see the land far off.
    pub(crate) horizon: Option<std::sync::Arc<shared::world::TerrainNoises>>,
    /// The boxes of the builds of the memory, which the legs never break into
    /// (`kept_zones`), told by the bridge.
    pub(crate) build_zones: Vec<bots::legs::Zone>,
}

impl Default for Bodies {
    fn default() -> Self {
        Self {
            claude: None,
            piloting: false,
            minds: HashMap::new(),
            agents: BTreeMap::new(),
            pending_agents: Vec::new(),
            board: TeamBoard::default(),
            waits: Vec::new(),
            style: BotStyle::of_skill(0.9).steady(),
            taken_back: false,
            memory: WorldMemory::default(),
            memory_dir: None,
            memory_changed: false,
            board_saved: TeamBoard::default(),
            now: 0,
            events: Vec::new(),
            queues: SavedQueues::default(),
            queues_saved: SavedQueues::default(),
            restores: Vec::new(),
            horizon: None,
            build_zones: Vec::new(),
        }
    }
}

/// What the bodies tell the player's game, once a request or a tick changed it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Told {
    /// Claude takes, or gives back, the hand of the player (`ClaudeNews::Piloting`).
    Piloting(bool),
}

impl Bodies {
    /// Whether Claude holds the hand of the player.
    pub fn piloting(&self) -> bool {
        self.piloting
    }

    /// The Claude player, if spawned.
    pub fn claude(&self) -> Option<PlayerId> {
        self.claude
    }

    /// The brain of `body`.
    pub fn brain(&self, body: Body) -> &Brain {
        static EMPTY: std::sync::LazyLock<Brain> = std::sync::LazyLock::new(Brain::default);
        self.minds.get(&body).map_or(&EMPTY, |mind| &mind.brain)
    }

    /// The brain of `body`, to change its queue.
    pub fn brain_mut(&mut self, body: Body) -> &mut Brain {
        &mut self.minds.entry(body).or_default().brain
    }

    /// Forgets the brain of `body`: it starts afresh.
    fn forget(&mut self, body: Body) {
        self.minds.remove(&body);
    }

    /// The bodies of the agents: their threads and players.
    pub fn agent_bodies(&self) -> impl Iterator<Item = (ThreadId, PlayerId)> + '_ {
        self.agents.iter().map(|(thread, body)| (*thread, body.id))
    }

    /// Whether the agent `thread` has a body, or will at the next tick.
    pub fn has_body(&self, thread: ThreadId) -> bool {
        self.agents.contains_key(&thread)
            || self
                .pending_agents
                .iter()
                .any(|agent| agent.thread == thread)
    }

    /// Asks a body for the agent `thread`, of `role`, spawned at the next tick near `at`, its
    /// place of work (beside the player without): or why not.
    pub fn ask_body(
        &mut self,
        thread: ThreadId,
        role: Option<BodyRole>,
        title: &str,
        at: Option<IVec3>,
    ) -> Result<String, String> {
        let bodies = self.agents.len() + self.pending_agents.len();
        if bodies >= MAX_AGENTS {
            return Err(format!(
                "{bodies} agents have a body already, the most at once"
            ));
        }
        self.pending_agents.push(PendingAgent {
            thread,
            role,
            title: title.to_string(),
            at,
        });
        Ok(agent_body_name(thread))
    }

    /// Reads the memory of the bodies saved in `dir` (the folder of what Claude remembers of
    /// the world), and saves it there from now on; nothing if it is that folder already.
    pub fn attach_memory(&mut self, dir: Option<PathBuf>) {
        if self.memory_dir == dir {
            return;
        }
        self.save_memory();
        self.memory = dir.as_deref().map(WorldMemory::load).unwrap_or_default();
        self.board = dir.as_deref().map(TeamBoard::load).unwrap_or_default();
        self.board_saved = self.board.clone();
        self.queues = dir.as_deref().map(SavedQueues::load).unwrap_or_default();
        self.queues_saved = self.queues.clone();
        self.memory_dir = dir;
        self.memory_changed = false;
    }

    /// Keeps the long tasks of the queue of `body` (the Claude player, the player whose hand
    /// Claude holds) for the next save: what it is still doing when the world closes.
    fn snapshot_queue(&mut self, body: Body) {
        let present = match body {
            Body::Claude => self.claude.is_some(),
            Body::Player => self.piloting,
            Body::Agent(_) | Body::Own => false,
        };
        if !present {
            return;
        }
        let tasks: Vec<SavedTask> = self
            .brain(body)
            .queue()
            .filter_map(|skill| skill.saved())
            .collect();
        self.queues.set(&body.name(), tasks);
    }

    /// The saved tasks of the bodies that came back, to take up again.
    pub fn take_restores(&mut self) -> Vec<(Body, Vec<SavedTask>)> {
        std::mem::take(&mut self.restores)
    }

    /// The tasks saved for `body` when the world closed, to take up now it is back.
    fn restore_queue(&mut self, body: Body) {
        let tasks = self.queues.take(&body.name());
        if !tasks.is_empty() {
            self.restores.push((body, tasks));
        }
    }

    /// Saves the memory of the bodies and the board of the team, those that changed.
    pub fn save_memory(&mut self) {
        self.snapshot_queue(Body::Claude);
        self.snapshot_queue(Body::Player);
        let Some(dir) = &self.memory_dir else {
            return;
        };
        if self.queues != self.queues_saved {
            if let Err(err) = self.queues.save(dir) {
                bevy::log::warn!("The queues of Claude's bodies could not be saved: {err}");
            }
            self.queues_saved = self.queues.clone();
        }
        if self.memory_changed {
            if let Err(err) = self.memory.save(dir) {
                bevy::log::warn!("The memory of Claude's bodies could not be saved: {err}");
            }
            self.memory_changed = false;
        }
        if self.board != self.board_saved {
            if let Err(err) = self.board.save(dir) {
                bevy::log::warn!("The board of Claude's team could not be saved: {err}");
            }
            self.board_saved = self.board.clone();
        }
    }

    /// The player of `body`, if Claude may play it now; else why not.
    pub(crate) fn player_of(&self, body: Body, host: PlayerId) -> Result<PlayerId, String> {
        match body {
            Body::Player if self.piloting => Ok(host),
            Body::Player => Err("you do not hold the hand of the player: take it with \
                `body_control` `take_hand`, and only when they asked you to play for them"
                .to_string()),
            Body::Claude => self.claude.ok_or_else(|| {
                "there is no Claude player: spawn it first with `body_control` `spawn`".to_string()
            }),
            Body::Agent(thread) => self.agents.get(&thread).map(|body| body.id).ok_or_else(|| {
                "you have no body: Claude starts an agent with one (`start_agent` `body`)"
                    .to_string()
            }),
            Body::Own => Err("no such body".to_string()),
        }
    }

    /// Does what `body_control` asks, for the player `host`: the answer, and what to tell its
    /// game.
    pub fn control(
        &mut self,
        world_map: &mut ServerWorldMap,
        host: PlayerId,
        body: Body,
        control: Control,
    ) -> (Value, Option<Told>) {
        match (body, control) {
            (Body::Player, Control::TakeHand) => {
                if self.piloting {
                    return (error("you hold the hand of the player already"), None);
                }
                let Some(player) = world_map.players.get(&host) else {
                    return (error("the player is not in the world"), None);
                };
                let position = player.position;
                if !world_map.bots.pilot(host, position, self.style) {
                    return (error("the player cannot be played"), None);
                }
                world_map.bots.give_legs(host);
                self.piloting = true;
                self.taken_back = false;
                self.forget(Body::Player);
                self.restore_queue(Body::Player);
                (ok(json!({})), Some(Told::Piloting(true)))
            }
            (Body::Player, Control::GiveBack) => match self.let_go(world_map, host) {
                true => {
                    // given back on purpose: nothing waits for the next time
                    self.queues.set(&Body::Player.name(), Vec::new());
                    (ok(json!({})), Some(Told::Piloting(false)))
                }
                false => (error("you do not hold the hand of the player"), None),
            },
            (Body::Claude, Control::Spawn) => (self.spawn(world_map, host), None),
            (Body::Claude, Control::Dismiss) => {
                // dismissed on purpose: nothing waits for the next time
                self.queues.set(&Body::Claude.name(), Vec::new());
                match self.dismiss(world_map) {
                    true => (ok(json!({})), None),
                    false => (error("there is no Claude player"), None),
                }
            }
            (body, Control::Stop) => match self.player_of(body, host) {
                Ok(id) => {
                    let brain = self.brain_mut(body);
                    brain.stop("stopped");
                    let rest = brain.rest();
                    world_map.bots.drive(id, rest);
                    (ok(json!({})), None)
                }
                Err(why) => (error(why), None),
            },
            (body, Control::Resume) => match self.player_of(body, host) {
                Ok(_) => {
                    self.brain_mut(body).instincts.release();
                    (ok(json!({})), None)
                }
                Err(why) => (error(why), None),
            },
            (Body::Claude, _) => (
                error("the Claude player is spawned and dismissed: its hand is yours"),
                None,
            ),
            (Body::Player, _) => (
                error("the player is neither spawned nor dismissed: take or give back its hand"),
                None,
            ),
            (_, _) => (
                error("the body of an agent comes and goes with it: only `stop` and `resume`"),
                None,
            ),
        }
    }

    /// Lets go the hand of the player `host`: whether Claude held it.
    fn let_go(&mut self, world_map: &mut ServerWorldMap, host: PlayerId) -> bool {
        if !self.piloting {
            return false;
        }
        self.piloting = false;
        world_map.bots.unpilot(host);
        self.brain_mut(Body::Player).stop("the hand was given back");
        true
    }

    /// The player `host` took its hand back (`ClaudeOrder::TakeBack`): whether Claude held it.
    pub fn take_back(&mut self, world_map: &mut ServerWorldMap, host: PlayerId) -> bool {
        // what it was doing waits for the hand to be taken again (Claude told to go on)
        self.snapshot_queue(Body::Player);
        let held = self.let_go(world_map, host);
        if held {
            self.brain_mut(Body::Player)
                .stop("the player took their hand back");
        }
        self.taken_back |= held;
        held
    }

    /// Whether the player took the hand back since the last call.
    pub fn take_taken_back(&mut self) -> bool {
        std::mem::take(&mut self.taken_back)
    }

    /// Spawns the Claude player beside `host`.
    fn spawn(&mut self, world_map: &mut ServerWorldMap, host: PlayerId) -> Value {
        if self.claude.is_some() {
            return error("the Claude player is in the world already");
        }
        let Some(player) = world_map.players.get(&host) else {
            return error("the player is not in the world");
        };
        let Some(feet) = spot_beside(&world_map.chunks, player) else {
            return error("there is no room beside the player to spawn the Claude player");
        };
        let look = bots::HabitantLook {
            skin: shared::players::skin::BUILT_IN_SKINS
                .iter()
                .position(|skin| *skin == SKIN)
                .unwrap_or(1),
            level: 0,
            title: None,
        };
        match bots::spawn_habitant(world_map, super::claude::NAME, feet, look, false) {
            Ok(id) => {
                world_map.bots.set_style(id, self.style);
                world_map.bots.give_legs(id);
                self.claude = Some(id);
                self.forget(Body::Claude);
                self.restore_queue(Body::Claude);
                if self
                    .memory
                    .nearest(MemoryKind::Base, feet.as_ivec3())
                    .is_none()
                {
                    self.memory.remember(
                        MemoryKind::Base,
                        feet.floor().as_ivec3(),
                        "spawn",
                        self.now,
                    );
                    self.memory_changed = true;
                }
                ok(json!({ "feet": api::vec3(feet), "mode": world_map.game_mode.name() }))
            }
            Err(refusal) => error(format!(
                "the Claude player could not be spawned: {}",
                refusal.reason()
            )),
        }
    }

    /// Takes the Claude player away: whether there was one.
    pub fn dismiss(&mut self, world_map: &mut ServerWorldMap) -> bool {
        self.forget(Body::Claude);
        match self.claude.take() {
            Some(id) => {
                bots::remove(world_map, id);
                true
            }
            None => false,
        }
    }

    /// Lets go of everything as the bridge closes: the hand of `host`, the Claude player, the
    /// waits; the memory is saved.
    pub fn close(&mut self, world_map: &mut ServerWorldMap, host: Option<PlayerId>) {
        // what the bodies were doing is kept for when they come back
        self.snapshot_queue(Body::Claude);
        self.snapshot_queue(Body::Player);
        let queues = self.queues.clone();
        if let Some(host) = host {
            self.let_go(world_map, host);
        }
        self.dismiss(world_map);
        self.queues = queues;
        for (reply, _, _) in self.waits.drain(..) {
            reply.send(error("the bridge closed"));
        }
        self.forget(Body::Player);
        for (thread, agent) in std::mem::take(&mut self.agents) {
            bots::remove(world_map, agent.id);
            self.forget(Body::Agent(thread));
        }
        self.pending_agents.clear();
        self.save_memory();
    }

    /// Gives `body` the order `order`, for the player `host`: answered at once, it runs over the
    /// ticks. It replaces the queue of the body, or goes at its end with `queue`.
    pub fn order(
        &mut self,
        world_map: &mut ServerWorldMap,
        host: PlayerId,
        body: Body,
        order: Order,
        queue: bool,
    ) -> Value {
        let id = match self.player_of(body, host) {
            Ok(id) => id,
            Err(why) => return error(why),
        };
        let Some(player) = world_map.players.get(&id) else {
            return error(format!("the {} body is not in the world", body.name()));
        };
        if player.is_dead() {
            return error(format!(
                "the {} body is dead: it respawns first",
                body.name()
            ));
        }
        let mut answer = json!({ "state": "working" });
        let skill: Box<dyn Skill> = match order {
            Order::Build { shapes } => match build_skill(world_map, player, &shapes) {
                Ok((skill, told)) => {
                    answer = told;
                    Box::new(skill)
                }
                Err(why) => return error(why),
            },
            order => match checked(world_map, id, player, order) {
                Ok(skill) => Box::new(skill),
                Err(why) => return error(why),
            },
        };
        answer["order"] = json!(skill.progress());
        let brain = self.brain_mut(body);
        if queue {
            brain.push_back(skill);
        } else {
            brain.replace(skill);
        }
        answer["queued"] = json!(brain.queue().count());
        // at once, for the next input
        self.drive(world_map, body, id);
        ok(answer)
    }

    /// The state of `body`, now or once its queue is done or `seconds` went by.
    pub fn state(
        &mut self,
        world_map: &ServerWorldMap,
        host: PlayerId,
        body: Body,
        seconds: Option<f32>,
        reply: Reply,
    ) {
        if let Err(why) = self.player_of(body, host) {
            reply.send(error(why));
            return;
        }
        match seconds {
            Some(seconds) if !(0.0..=LONGEST_WAIT).contains(&seconds) => {
                reply.send(error(format!("a wait lasts 0 to {LONGEST_WAIT} seconds")));
            }
            Some(seconds) if self.brain(body).is_busy() => {
                let ticks = (seconds * TICKS_PER_SECOND as f32).ceil() as u32;
                self.waits.push((reply, body, ticks));
            }
            _ => reply.send(self.view(world_map, host, body)),
        }
    }

    /// What `body_state` tells of `body`.
    fn view(&self, world_map: &ServerWorldMap, host: PlayerId, body: Body) -> Value {
        let Ok(id) = self.player_of(body, host) else {
            return error(format!("the {} body is not yours to play", body.name()));
        };
        let Some(player) = world_map.players.get(&id) else {
            return error(format!("the {} body is not in the world", body.name()));
        };
        let mut view = api::player_view(&world_map.chunks, player);
        let inventory = api::inventory_view(player);
        let others: Vec<Value> = world_map
            .players
            .iter()
            .filter(|(other, _)| **other != id)
            .map(|(_, other)| api::other_player(other))
            .collect();
        if let Some(map) = view.as_object_mut() {
            map.insert("body".into(), json!(body.name()));
            map.insert("health".into(), json!(player.health));
            map.insert("food".into(), json!(player.food));
            map.insert("dead".into(), json!(player.is_dead()));
            for field in ["selected", "in_hand", "cursor", "open", "slots"] {
                map.insert(field.into(), inventory[field].clone());
            }
            map.insert("players".into(), Value::Array(others));
            map.insert("mobs".into(), api::mobs_near(player, &world_map.mobs));
            map.insert("order".into(), self.brain(body).view());
            if let Some(agent) = match body {
                Body::Agent(thread) => self.agents.get(&thread),
                _ => None,
            } {
                map.insert("task".into(), json!(agent.title));
                map.insert("role".into(), json!(agent.role.map(BodyRole::name)));
            }
        }
        ok(view)
    }

    /// What `body_memory` tells: the things of `kind` (all if none) the bodies remember within
    /// `within` blocks of `body` (or of the player `host` if it plays no body).
    pub fn memory_view(
        &self,
        world_map: &ServerWorldMap,
        host: PlayerId,
        body: Option<Body>,
        kind: Option<MemoryKind>,
        within: Option<f32>,
    ) -> Value {
        let from = body
            .and_then(|body| self.player_of(body, host).ok())
            .unwrap_or(host);
        let Some(player) = world_map.players.get(&from) else {
            return error("the body is not in the world");
        };
        let within = within.unwrap_or(MEMORY_REACH).clamp(0.0, 100_000.0);
        let near = self
            .memory
            .near(kind, player.position.floor().as_ivec3(), within);
        let things: Vec<Value> = near
            .iter()
            .take(MEMORY_LISTED)
            .map(|thing| {
                json!({
                    "kind": thing.kind.name(),
                    "at": thing.pos,
                    "what": thing.what,
                    "distance": (thing.pos().as_vec3().distance(player.position) * 10.0).round() / 10.0,
                })
            })
            .collect();
        ok(json!({ "things": things, "more": near.len().saturating_sub(MEMORY_LISTED) }))
    }

    /// Changes the doctrine of `body` as `change` says: the doctrine then, or why not.
    pub fn doctrine(&mut self, host: PlayerId, body: Body, change: DoctrineChange) -> Value {
        if let Err(why) = self.player_of(body, host) {
            return error(why);
        }
        let weapon = match change.weapon.as_deref() {
            None | Some("") => None,
            Some(name) => match crate::network::names::item(name) {
                Ok(item) => Some(item),
                Err(why) => return error(why),
            },
        };
        if change
            .engage
            .is_some_and(|engage| !(0.0..=32.0).contains(&engage))
        {
            return error("`engage` is 0 to 32 blocks");
        }
        if change.retreat.is_some_and(|retreat| retreat > 20)
            || change.eat.is_some_and(|eat| eat > 20)
        {
            return error("`retreat` and `eat` are 0 to 20");
        }
        let doctrine = &mut self.brain_mut(body).doctrine;
        if let Some(posture) = change.posture {
            doctrine.posture = posture;
        }
        if let Some(protect) = change.protect {
            doctrine.protect = protect;
        }
        if let Some(engage) = change.engage {
            doctrine.engage = engage;
        }
        if let Some(retreat) = change.retreat {
            doctrine.retreat = retreat;
        }
        if let Some(eat) = change.eat {
            doctrine.eat = eat;
        }
        if change.weapon.is_some() {
            doctrine.weapon = weapon;
        }
        if let Some(never_hit) = change.never_hit {
            doctrine.never_hit = never_hit;
        }
        if let Some(after) = change.after {
            doctrine.after = after;
        }
        ok(json!({ "doctrine": doctrine.view() }))
    }

    /// Whether the zones the legs keep are told at the next tick: the bridge reads the builds
    /// of the memory for them then.
    pub(crate) fn zones_due(&self) -> bool {
        (self.piloting || self.claude.is_some() || !self.agents.is_empty())
            && (self.now + 1).is_multiple_of(PROTECT_TICKS)
    }

    /// The zones the legs of the bodies never break a block in to pass: around each base they
    /// remember, and the builds of the memory (`build_zones`).
    fn kept_zones(&self) -> Vec<bots::legs::Zone> {
        self.memory
            .iter()
            .filter(|thing| thing.kind == MemoryKind::Base)
            .map(|thing| {
                let at = thing.pos();
                (at - IVec3::splat(BASE_KEPT), at + IVec3::splat(BASE_KEPT))
            })
            .chain(self.build_zones.iter().copied())
            .collect()
    }

    /// Remembers the base of the bodies at `at`, in place of the last one.
    pub fn set_base(&mut self, at: IVec3) {
        let old: Vec<IVec3> = self
            .memory
            .iter()
            .filter(|thing| thing.kind == MemoryKind::Base)
            .map(|thing| thing.pos())
            .collect();
        for pos in old {
            self.memory.forget(MemoryKind::Base, pos);
        }
        self.memory.remember(MemoryKind::Base, at, "base", self.now);
        self.memory_changed = true;
    }

    /// One world tick of the bodies, for the player `host`: their brains played and turned into
    /// the orders of their pilots, what they see remembered, the waits answered.
    pub fn tick(&mut self, world_map: &mut ServerWorldMap, host: Option<PlayerId>) {
        self.now += 1;
        // the player left: its hand was let go with it
        if self.piloting && host.is_none_or(|host| !world_map.bots.is_piloted(host)) {
            // what it was doing waits for the hand to be taken again
            self.snapshot_queue(Body::Player);
            self.piloting = false;
            self.brain_mut(Body::Player).stop("the player left");
        }
        if self
            .claude
            .is_some_and(|id| !world_map.players.contains_key(&id))
        {
            self.claude = None;
            self.forget(Body::Claude);
        }
        self.spawn_agents(world_map, host);
        // the bodies of agents gone from the world
        let gone: Vec<ThreadId> = self
            .agents
            .iter()
            .filter(|(_, agent)| !world_map.players.contains_key(&agent.id))
            .map(|(thread, _)| *thread)
            .collect();
        for thread in gone {
            self.agents.remove(&thread);
            self.forget(Body::Agent(thread));
        }
        for (body, id) in self.played(host) {
            self.watch(world_map, body, id);
            if self.now.is_multiple_of(PROTECT_TICKS) {
                world_map.bots.protect(id, self.kept_zones());
            }
            self.drive(world_map, body, id);
        }
        if self.now.is_multiple_of(SAVE_TICKS) {
            self.save_memory();
        }
        for (body, _) in self.played(host) {
            let events = self.brain_mut(body).take_events();
            self.events
                .extend(events.into_iter().map(|event| (body, event)));
        }
        // a wait ends with the queue, or as soon as something happens to its body
        let waits = std::mem::take(&mut self.waits);
        for (reply, body, ticks) in waits {
            let happened = self.events.iter().any(|(of, _)| *of == body);
            let over = !self.brain(body).is_busy() || happened;
            match (over, ticks.checked_sub(1), host) {
                (false, Some(left), Some(_)) => self.waits.push((reply, body, left)),
                (_, _, Some(host)) => {
                    let mut view = self.view(world_map, host, body);
                    let (told, kept): (Vec<_>, Vec<_>) =
                        self.events.drain(..).partition(|(of, _)| *of == body);
                    self.events = kept;
                    if !told.is_empty() {
                        let lines: Vec<String> =
                            told.iter().map(|(_, event)| event.line()).collect();
                        view["events"] = json!(lines);
                    }
                    reply.send(view);
                }
                (_, _, None) => reply.send(error("the player is not in the world")),
            }
        }
    }

    /// What happened to the bodies since the last call, that no wait told: the lines to tell,
    /// by body ("claude: done: building 23/23"), with the agent that plays it (none for
    /// Claude's own).
    pub fn take_events(&mut self) -> Vec<(Option<ThreadId>, String, bool)> {
        let waiting: Vec<Body> = self.waits.iter().map(|(_, body, _)| *body).collect();
        let (kept, told): (Vec<_>, Vec<_>) = self
            .events
            .drain(..)
            // a wait under way tells them itself, at the next tick
            .partition(|(body, _)| waiting.contains(body));
        self.events = kept;
        told.into_iter()
            .filter(|(_, event)| event.wakes())
            .map(|(body, event)| {
                let agent = match body {
                    Body::Agent(thread) => Some(thread),
                    _ => None,
                };
                let name = match body {
                    Body::Agent(thread) => agent_body_name(thread),
                    body => body.name(),
                };
                (agent, format!("{name}: {}", event.line()), event.answers())
            })
            .collect()
    }

    /// The bodies played this tick, and their players.
    fn played(&self, host: Option<PlayerId>) -> Vec<(Body, PlayerId)> {
        let mut played = Vec::new();
        if let (true, Some(host)) = (self.piloting, host) {
            played.push((Body::Player, host));
        }
        if let Some(id) = self.claude {
            played.push((Body::Claude, id));
        }
        played.extend(
            self.agents
                .iter()
                .map(|(thread, agent)| (Body::Agent(*thread), agent.id)),
        );
        played
    }

    /// Spawns the bodies the agents were started with, beside `host`.
    fn spawn_agents(&mut self, world_map: &mut ServerWorldMap, host: Option<PlayerId>) {
        let Some(host) = host else {
            return;
        };
        for pending in std::mem::take(&mut self.pending_agents) {
            let PendingAgent {
                thread,
                role,
                title,
                at,
            } = pending;
            let Some(player) = world_map.players.get(&host) else {
                continue;
            };
            // near its place of work, if a player may be there: anywhere loaded in creative,
            // within `WORK_NEAR` of the player in survival, on ground with room; else beside
            // the player
            let creative = player.game_mode.is_creative();
            let near_work = at
                .filter(|at| creative || at.as_vec3().distance(player.position) <= WORK_NEAR)
                .and_then(|at| spot_near(&world_map.chunks, at));
            let Some(feet) = near_work.or_else(|| spot_beside(&world_map.chunks, player)) else {
                continue;
            };
            let look = bots::HabitantLook {
                skin: shared::players::skin::BUILT_IN_SKINS
                    .iter()
                    .position(|skin| *skin == SKIN)
                    .unwrap_or(1),
                level: 0,
                title: role.map(|role| role.name().to_string()),
            };
            let name = agent_body_name(thread);
            match bots::spawn_habitant(world_map, &name, feet, look, false) {
                Ok(id) => {
                    world_map.bots.set_style(id, self.style);
                    world_map.bots.give_legs(id);
                    self.agents.insert(
                        thread,
                        AgentBody {
                            id,
                            role,
                            title: title.clone(),
                        },
                    );
                    let brain = self.brain_mut(Body::Agent(thread));
                    if let Some(role) = role {
                        brain.doctrine = role.doctrine();
                    }
                    let doing = match role {
                        Some(role) => format!("{} ({})", title, role.name()),
                        None => title,
                    };
                    self.board.doing.insert(name, doing);
                }
                Err(refusal) => bevy::log::warn!(
                    "The body of agent {thread} could not be spawned: {}",
                    refusal.reason()
                ),
            }
        }
    }

    /// Takes away the bodies of the agents that no longer work (`working` tells).
    pub fn retire_agents(
        &mut self,
        world_map: &mut ServerWorldMap,
        working: impl Fn(ThreadId) -> bool,
    ) {
        let done: Vec<ThreadId> = self
            .agents
            .keys()
            .copied()
            .filter(|thread| !working(*thread))
            .collect();
        for thread in done {
            if let Some(agent) = self.agents.remove(&thread) {
                bots::remove(world_map, agent.id);
            }
            self.forget(Body::Agent(thread));
            self.board.doing.remove(&agent_body_name(thread));
        }
        self.pending_agents.retain(|agent| working(agent.thread));
    }

    /// Watches the body `body`, played as `id`: what it sees goes to the memory, where it died
    /// and what it held too.
    fn watch(&mut self, world_map: &ServerWorldMap, body: Body, id: PlayerId) {
        let Some(player) = world_map.players.get(&id) else {
            return;
        };
        let now = self.now;
        let dead = player.is_dead();
        let mind = self.minds.entry(body).or_default();
        if dead && !mind.dead {
            let at = player.position.floor().as_ivec3();
            let held = match mind.held.as_slice() {
                [] => "nothing".to_string(),
                held => held.join(", "),
            };
            self.memory
                .remember(MemoryKind::Death, at, held.clone(), now);
            self.memory_changed = true;
            mind.brain.emit(BodyEvent::Died {
                at: at.to_array(),
                held,
            });
        }
        mind.dead = dead;
        if dead {
            mind.health = None;
            mind.in_hand = None;
            return;
        }
        // its health: hurt, and low
        let health = player.health;
        if let Some(before) = mind.health.filter(|before| health < *before) {
            let lately = mind
                .attacked_at
                .is_some_and(|at| now.saturating_sub(at) < ATTACKED_AGAIN_TICKS);
            if !lately {
                let by = nearest_hostile(world_map, player).map_or(
                    "something (a fall, fire, hunger...)".to_string(),
                    |(_, kind)| kind,
                );
                mind.brain.emit(BodyEvent::Attacked { by, health });
            }
            mind.attacked_at = Some(now);
            if health <= LOW_HEALTH && before > LOW_HEALTH && !mind.low {
                mind.low = true;
                mind.brain.emit(BodyEvent::LowHealth { health });
            }
        }
        if health >= HEALED {
            mind.low = false;
        }
        mind.health = Some(health);
        // the tool in hand, gone from its slot
        let in_hand = player
            .inventory
            .inner
            .get(&player.hotbar_slot)
            .filter(|stack| stack.item_id.get_max_stack() == 1)
            .map(|stack| (player.hotbar_slot, stack.item_id));
        if let Some((slot, item)) = mind.in_hand {
            let gone = !player
                .inventory
                .inner
                .get(&slot)
                .is_some_and(|stack| stack.item_id == item);
            if gone
                && player.hotbar_slot == slot
                && !player
                    .inventory
                    .inner
                    .values()
                    .any(|stack| stack.item_id == item)
            {
                mind.brain.emit(BodyEvent::ItemLost {
                    item: api::item_name(item),
                });
            }
        }
        if in_hand.map(|(_, item)| item) != mind.in_hand.map(|(_, item)| item) {
            let item = in_hand.map(|(_, item)| api::item_name(item));
            mind.brain
                .note((Src::Body, "held", json!({ "item": item })));
        }
        mind.in_hand = in_hand;
        if now.is_multiple_of(SAMPLE_TICKS) {
            let fields = json!({
                "pos": player.position.floor().as_ivec3().to_array(),
                "health": player.health,
                "food": player.food,
                "held": in_hand.map(|(_, item)| api::item_name(item)),
                "on_ground": player.on_ground,
            });
            mind.brain.note((Src::Body, "sample", fields));
        }
        if now.is_multiple_of(LOOK_TICKS) {
            mind.held = held_items(player);
            let honest = !player.game_mode.is_creative();
            let eyes = player.standing_eyes();
            if self
                .memory
                .look_around(&world_map.chunks, eyes, honest, now)
            {
                self.memory_changed = true;
            }
        }
    }

    /// Plays the brain of `body`, played as `id`, this tick, and gives its pilot the orders.
    fn drive(&mut self, world_map: &mut ServerWorldMap, body: Body, id: PlayerId) {
        if !world_map.players.contains_key(&id) {
            return;
        }
        let noted = std::cell::RefCell::new(Vec::new());
        let ctx = SkillCtx {
            world_map,
            id,
            memory: &self.memory,
            now: self.now,
            horizon: self.horizon.as_deref(),
            notes: Some(&noted),
        };
        let brain = &mut self.minds.entry(body).or_default().brain;
        let played = brain.play(&ctx);
        for note in noted.into_inner() {
            brain.note(note);
        }
        if !played.actions.is_empty() {
            world_map.bots.queue_actions(id, played.actions);
        }
        take_offers(world_map, id, &played.trades);
        world_map.bots.drive(id, played.orders);
        for note in world_map.bots.take_leg_notes(id) {
            brain.note(note);
        }
    }

    /// What the bodies noted for the black box since the last call (`crate::agent::blackbox`),
    /// by body: the brain, its skills and its legs.
    pub fn take_notes(&mut self) -> Vec<(Body, Note)> {
        let mut notes = Vec::new();
        for (body, mind) in &mut self.minds {
            notes.extend(
                mind.brain
                    .take_notes()
                    .into_iter()
                    .map(|note| (*body, note)),
            );
        }
        notes
    }
}

/// Takes the offers of villagers a body asked for, as its screen of a trade would: the trade
/// opened with the villager, the offer asked (`mob::villager`, which checks the reach, the stock
/// and the payment at its tick).
pub(crate) fn take_offers(world_map: &mut ServerWorldMap, id: PlayerId, offers: &[(MobId, u8)]) {
    for &(mob, offer) in offers {
        if world_map.trades.open.get(&id) != Some(&mob) {
            world_map.trades.end(id);
            world_map.trades.open.insert(id, mob);
        }
        world_map.trades.ask(id, mob, offer);
    }
}

/// The name of the body of the agent `thread`, an account's name: "Claude_3".
fn agent_body_name(thread: ThreadId) -> String {
    format!("{}_{thread}", super::claude::NAME)
}

/// What the bodies of a team share: who does what, their common chest, what they lack.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TeamBoard {
    /// What each one does, by name.
    pub doing: BTreeMap<String, String>,
    /// Where the common chest is.
    pub chest: Option<IVec3>,
    /// What the team lacks.
    pub missing: Vec<String>,
    /// Notes, the last ones.
    pub notes: Vec<String>,
}

/// The most notes the board keeps.
const MOST_NOTES: usize = 20;

impl TeamBoard {
    /// The board saved in the folder `dir`, or an empty one.
    pub fn load(dir: &std::path::Path) -> Self {
        std::fs::read_to_string(dir.join(TEAM_BOARD_FILE))
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Saves the board in the folder `dir`, through a file renamed over the last one.
    pub fn save(&self, dir: &std::path::Path) -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        let text = serde_json::to_string(self).map_err(std::io::Error::other)?;
        let file = dir.join(TEAM_BOARD_FILE);
        let partial = file.with_extension("partial");
        std::fs::write(&partial, text)?;
        std::fs::rename(partial, file)
    }

    /// The board, the contents of the chest read from the world.
    pub fn view(&self, world_map: &ServerWorldMap) -> Value {
        let contents = self
            .chest
            .and_then(|at| world_map.chunks.container(at))
            .map(|chest| {
                let mut held: BTreeMap<String, u32> = BTreeMap::new();
                for stack in chest.slots.iter().flatten() {
                    *held.entry(api::item_name(stack.item_id)).or_default() += stack.nb;
                }
                held
            });
        json!({
            "doing": self.doing,
            "chest": self.chest.map(|at| at.to_array()),
            "chest_holds": contents,
            "missing": self.missing,
            "notes": self.notes,
        })
    }

    /// Writes what `who` does, the chest, what is missing, a note: the fields given.
    pub fn write(
        &mut self,
        who: &str,
        doing: Option<String>,
        chest: Option<[i32; 3]>,
        missing: Option<Vec<String>>,
        note: Option<String>,
    ) {
        if let Some(doing) = doing {
            match doing.trim() {
                "" => self.doing.remove(who),
                doing => self.doing.insert(who.to_string(), doing.to_string()),
            };
        }
        if let Some(chest) = chest {
            self.chest = Some(IVec3::from_array(chest));
        }
        if let Some(missing) = missing {
            self.missing = missing;
        }
        if let Some(note) = note.filter(|note| !note.trim().is_empty()) {
            self.notes.push(format!("{who}: {}", note.trim()));
            if self.notes.len() > MOST_NOTES {
                self.notes.remove(0);
            }
        }
    }
}

/// The nearest hostile mob within `HOSTILE_NEAR` blocks of `player`: its id and kind.
fn nearest_hostile(world_map: &ServerWorldMap, player: &Player) -> Option<(MobId, String)> {
    world_map
        .mobs
        .iter()
        .filter(|(_, mob)| mob.kind.is_hostile())
        .map(|(id, mob)| (*id, mob, mob.position.distance(player.position)))
        .filter(|(_, _, distance)| *distance <= HOSTILE_NEAR)
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(id, mob, _)| (id, mob.kind.name().to_string()))
}

/// What the inventory of `player` holds, for the memory of where it died: "3 cobblestone".
fn held_items(player: &Player) -> Vec<String> {
    let mut slots: Vec<_> = player.inventory.inner.iter().collect();
    slots.sort_by_key(|(slot, _)| **slot);
    slots
        .into_iter()
        .map(|(_, stack)| format!("{} {}", stack.nb, api::item_name(stack.item_id)))
        .collect()
}

/// The skill that builds `shapes` with the body `player`, once checked against the world and
/// its inventory, and what the answer tells of it; or why it cannot be built.
fn build_skill(
    world_map: &ServerWorldMap,
    player: &Player,
    shapes: &[ShapeOrder],
) -> Result<(BuildSkill, Value), String> {
    if shapes.is_empty() {
        return Err("give the `shapes` of the plan".to_string());
    }
    let turned = build::turned_cells_of(&world_map.chunks, shapes)?;
    let turns = build::turns_of(&turned);
    let cells: Vec<_> = turned
        .iter()
        .map(|(cell, block)| (*cell, block.map(|block| block.id)))
        .collect();
    let feet = (player.position - Vec3::Y * player.height / 2.0 + Vec3::Y * 0.01)
        .floor()
        .as_ivec3();
    let mut moves = build::compile_turned(&world_map.chunks, &cells, feet, &turns)?;
    let creative = player.game_mode.is_creative();
    // in survival, the scaffolding is of a cheap block of the inventory, not of the plan's
    if let Some(block) = (!creative)
        .then(|| build::scaffold_block(player, &moves))
        .flatten()
    {
        moves = build::with_scaffold(moves, block);
    }
    let needs = build::needs(&moves);
    if !creative {
        let missing = build::missing(player, &needs);
        if !missing.is_empty() {
            return Err(format!(
                "the inventory lacks, to build it (with its scaffolding): {}; nothing was \
                 started",
                missing.join(", ")
            ));
        }
    }
    let skill = BuildSkill::new(moves, creative).turned(turns);
    let (_, blocks) = skill.counts();
    let mut uses: Vec<(String, u32)> = needs
        .iter()
        .map(|(item, count)| (item.name(), *count))
        .collect();
    uses.sort();
    let told = json!({ "blocks": blocks, "uses": uses
            .into_iter()
            .map(|(item, count)| (item, json!(count)))
            .collect::<serde_json::Map<String, Value>>() });
    Ok((skill, told))
}

/// The skill of `order` for the player `id` (`player`), once checked against the world.
fn checked(
    world_map: &ServerWorldMap,
    id: PlayerId,
    player: &Player,
    order: Order,
) -> Result<OrderSkill, String> {
    let mut queued = Vec::new();
    let check_slot = |slot: Option<u32>| match slot {
        Some(slot) if slot >= HOTBAR_SLOTS => Err(format!(
            "the hotbar has the slots 0 to {}",
            HOTBAR_SLOTS - 1
        )),
        _ => Ok(slot),
    };
    let point = |at: [f32; 3]| {
        let at = Vec3::from_array(at);
        at.is_finite()
            .then_some(at)
            .ok_or_else(|| "not a point".to_string())
    };
    let task = match order {
        Order::Go {
            to,
            sprint,
            sneak,
            jump,
            direct,
        } => {
            let to = point(to)?;
            let feet = player.position - Vec3::Y * PLAYER_HEIGHT / 2.0;
            if to.distance(feet) > 256.0 {
                return Err("too far to walk at once: 256 blocks at most, go in steps".to_string());
            }
            OrderSkill::new(
                Doing::Go {
                    to,
                    sprint,
                    sneak,
                    jump,
                    direct,
                },
                format!("go to {}", api::vec3(to)),
                None,
            )
        }
        Order::Look { at } => {
            let at = point(at)?;
            OrderSkill::new(Doing::Look(at), format!("look at {}", api::vec3(at)), None)
        }
        Order::Break { at, slot } => {
            let cell = IVec3::from_array(at);
            if !is_solid(&world_map.chunks, cell) {
                return Err(format!("nothing to break at {at:?}"));
            }
            OrderSkill::new(
                Doing::Break(cell),
                format!("break {at:?}"),
                check_slot(slot)?,
            )
        }
        Order::Place { at, slot } => {
            let cell = IVec3::from_array(at);
            if world_map.chunks.get_block(cell).is_some() {
                return Err(format!("the cell {at:?} is not empty"));
            }
            let slot = check_slot(slot)?;
            let held = slot.unwrap_or(player.hotbar_slot);
            if !player.inventory.inner.contains_key(&held) {
                return Err(format!(
                    "the hotbar slot {held} is empty: give `slot` of a block"
                ));
            }
            OrderSkill::new(Doing::Place(cell), format!("place in {at:?}"), Some(held))
        }
        Order::Strike { mob, player, slot } => {
            let slot = check_slot(slot)?;
            match (mob, player) {
                (Some(mob), None) => {
                    let found = mob
                        .parse::<MobId>()
                        .ok()
                        .filter(|id| world_map.mobs.contains_key(id));
                    let Some(found) = found else {
                        return Err(format!("no mob {mob}: `body_state` lists those near"));
                    };
                    OrderSkill::new(Doing::StrikeMob(found), format!("strike mob {mob}"), slot)
                }
                (None, Some(name)) => {
                    let found = world_map.players.iter().find(|(other, them)| {
                        **other != id && them.name.eq_ignore_ascii_case(&name)
                    });
                    let Some((&other, _)) = found else {
                        return Err(format!("no player {name} in the world"));
                    };
                    OrderSkill::new(Doing::StrikePlayer(other), format!("strike {name}"), slot)
                }
                _ => return Err("strike one `mob` or one `player`".to_string()),
            }
        }
        Order::Use { at, slot, seconds } => {
            if !(0.0..=MOST_USE_SECONDS).contains(&seconds) {
                return Err(format!(
                    "the button is held 0 to {MOST_USE_SECONDS} seconds"
                ));
            }
            let at = at.map(point).transpose()?;
            let ticks = ((seconds * TICKS_PER_SECOND as f32).round() as u32).max(1);
            OrderSkill::new(
                Doing::Use { at, ticks },
                "use the item in hand".to_string(),
                check_slot(slot)?,
            )
        }
        Order::Inventory {
            mut actions,
            craft,
            times,
            slot,
        } => {
            if let Some(item) = craft {
                let item = crate::network::names::item(&item)?;
                let size = grid_size(&player.inventory, |_, _| true);
                let recipe = recipes_for(item)
                    .find(|recipe| {
                        shared::players::inventory::plan_grid_fill(
                            &player.inventory,
                            recipe.index,
                            1,
                            size,
                        )
                        .is_ok_and(|fill| fill.plan.is_some())
                    })
                    .ok_or_else(|| {
                        format!(
                            "{} cannot be crafted now: its ingredients are missing, or it needs \
                             a crafting table opened (`OpenCraftingTable`)",
                            api::item_name(item)
                        )
                    })?;
                actions.push(InventoryAction::FillCraftingGrid {
                    recipe: recipe.index,
                    times: times.max(1),
                });
                actions.push(InventoryAction::CraftAll);
            }
            if actions.len() > MOST_ACTIONS {
                return Err(format!("{MOST_ACTIONS} inventory actions at most"));
            }
            let slot = check_slot(slot)?;
            if actions.is_empty() && slot.is_none() {
                return Err("give `actions`, `craft` or `slot`".to_string());
            }
            let told = format!("{} inventory actions", actions.len());
            queued = actions;
            OrderSkill::new(Doing::Inventory, told, slot.or(Some(player.hotbar_slot)))
        }
        Order::Build { .. } => return Err("a build is no gesture".to_string()),
    };
    let mut skill = task;
    skill.actions = Some(queued);
    Ok(skill)
}

fn centre(cell: IVec3) -> Vec3 {
    cell.as_vec3() + Vec3::splat(0.5)
}

/// Whether `cell` holds a block one stands on, or breaks.
fn is_solid(chunks: &ChunkMap, cell: IVec3) -> bool {
    chunks
        .get_block(cell)
        .is_some_and(|block| !matches!(block.id.get_hitbox(), BlockHitbox::None))
}

/// Where the feet of a player spawned beside `player` go: a cell near it with room for a player
/// and ground under it, beside it first, then around.
fn spot_beside(chunks: &ChunkMap, player: &Player) -> Option<Vec3> {
    let feet = (player.position - Vec3::Y * player.height / 2.0 + Vec3::Y * 0.01)
        .floor()
        .as_ivec3();
    let right = player.camera_transform.right().as_vec3();
    let aside = if right.x.abs() > right.z.abs() {
        IVec3::new(right.x.signum() as i32, 0, 0)
    } else {
        IVec3::new(0, 0, right.z.signum() as i32)
    };
    let mut tries = vec![feet + aside * 2, feet - aside * 2];
    for radius in 1..=4i32 {
        for dx in -radius..=radius {
            for dz in -radius..=radius {
                if dx.abs().max(dz.abs()) == radius {
                    for dy in [0, 1, -1] {
                        tries.push(feet + IVec3::new(dx, dy, dz));
                    }
                }
            }
        }
    }
    first_fit(chunks, tries)
}

/// The feet of a body in the first of `tries` it fits in: room for it over solid ground, in
/// chunks loaded.
fn first_fit(chunks: &ChunkMap, tries: Vec<IVec3>) -> Option<Vec3> {
    let room = |cell: IVec3| {
        chunks.is_chunk_loaded(shared::world::global_block_to_chunk_pos(&cell))
            && chunks.get_block(cell).is_none()
    };
    tries
        .into_iter()
        .find(|&cell| room(cell) && room(cell + IVec3::Y) && is_solid(chunks, cell - IVec3::Y))
        .map(|cell| Vec3::new(cell.x as f32 + 0.5, cell.y as f32, cell.z as f32 + 0.5))
}

/// A cell to stand in near `at`, the nearest first.
fn spot_near(chunks: &ChunkMap, at: IVec3) -> Option<Vec3> {
    let mut tries = Vec::new();
    for radius in 0..=4i32 {
        for dy in [0, 1, -1, 2, -2, 3, -3] {
            for dx in -radius..=radius {
                for dz in -radius..=radius {
                    if dx.abs().max(dz.abs()) == radius {
                        tries.push(at + IVec3::new(dx, dy, dz));
                    }
                }
            }
        }
    }
    first_fit(chunks, tries)
}

trait Flat {
    fn truncate_y(self) -> bevy::math::Vec2;
}

impl Flat for Vec3 {
    fn truncate_y(self) -> bevy::math::Vec2 {
        bevy::math::Vec2::new(self.x, self.z)
    }
}

/// The `body` argument of the tools.
fn body_property(what: &str) -> Value {
    json!({
        "enum": ["player", "claude"],
        "description": format!("The body {what}: `player`, the player whose hand you took, or \
            `claude`, the Claude player you spawned."),
    })
}

fn cell() -> Value {
    json!({ "type": "array", "items": { "type": "integer" }, "minItems": 3, "maxItems": 3 })
}

fn point() -> Value {
    json!({ "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3 })
}

fn slot() -> Value {
    json!({
        "type": "integer",
        "description": format!("The hotbar slot (0 to {}) to hold for it; the one in hand by \
            default.", HOTBAR_SLOTS - 1),
    })
}

/// A tool of the bodies: `name`, `description`, and its `properties` beside `body`, those of
/// `required` with it.
fn body_tool(name: &str, description: &str, properties: Value, required: &[&str]) -> Value {
    let mut all = json!({ "body": body_property("that does it") });
    if let (Some(all), Value::Object(properties)) = (all.as_object_mut(), properties) {
        all.extend(properties);
    }
    let mut required: Vec<&str> = required.to_vec();
    required.insert(0, "body");
    json!({
        "name": name,
        "description": description,
        "inputSchema": {
            "type": "object",
            "properties": all,
            "required": required,
            "additionalProperties": false,
        },
    })
}

/// The tools that play the bodies, Claude's (`super::mcp::tools`).
pub fn tools() -> Vec<Value> {
    let order = "It answers at once and goes on over the ticks. A new order replaces the \
        queue of the body, or goes at its end with `queue`: give several at once.";
    let mut tools = vec![
        body_tool(
            "body_control",
            "Takes control of a body or lets it go. `take_hand` (body `player`): you play the \
             player, in their place, until you `give_back` or they press a key of their own, \
             which takes it back at once (you are told). Only when the player asked you to \
             play or act for them. `spawn` (body `claude`): a player named Claude appears \
             beside the player, a real player of the world under its rules (in survival: its \
             own inventory, empty at first, health, hunger, death and respawn), that you play \
             with the other tools; `dismiss` takes it away. `stop`: the body drops its order \
             and stands still. `resume`: the body goes on with its task after a fight it \
             asked you about (doctrine `after: ask`).",
            json!({ "action": { "enum": ["take_hand", "give_back", "spawn", "dismiss", "stop", "resume"] } }),
            &["action"],
        ),
        body_tool(
            "body_go",
            &format!(
                "The body walks to `to`, where its feet go (x, y, z: y the top of the \
                block it stands on, plus one), along a way it finds around walls and up steps \
                of one block; `sprint` runs, `sneak` creeps (and never falls off an edge), \
                `jump` jumps all the way, `direct` runs straight at it without a way, jumping \
                gaps. 256 blocks at most. Done once there; `stuck` while it cannot move. \
                {order}"
            ),
            json!({
                "to": point(),
                "sprint": { "type": "boolean" },
                "sneak": { "type": "boolean" },
                "jump": { "type": "boolean" },
                "direct": { "type": "boolean" },
            }),
            &["to"],
        ),
        body_tool(
            "body_look",
            &format!("The body turns to look at the point `at`. {order}"),
            json!({ "at": point() }),
            &["at"],
        ),
        body_tool(
            "body_break",
            &format!(
                "The body breaks the block `at` with the item in hand (a pickaxe for \
                stone, an axe for wood: by hand, hard blocks take long and some drop \
                nothing), walking within reach first. It takes the time the rules give, and \
                the block drops what it drops: walk over it to pick it up. {order}"
            ),
            json!({ "at": cell(), "slot": slot() }),
            &["at"],
        ),
        body_tool(
            "body_place",
            &format!(
                "The body lays the block of its hotbar slot in the empty cell `at`, \
                against a block next to it, walking within reach first. In survival it uses \
                one from its inventory. {order}"
            ),
            json!({ "at": cell(), "slot": slot() }),
            &["at"],
        ),
        body_tool(
            "body_strike",
            &format!(
                "The body strikes a `mob` (its id in `body_state` or `mobs`) or a \
                `player` (by name) with the item in hand, following it, until it dies. \
                {order}"
            ),
            json!({
                "mob": { "type": "string" },
                "player": { "type": "string" },
                "slot": slot(),
            }),
            &[],
        ),
        body_tool(
            "body_use",
            &format!(
                "The body holds the right button with the item in hand for `seconds` \
                (0: a click; 10 at most), looking at `at` if given: eats or drinks (hold 2), \
                draws and shoots a bow, uses an item, opens a door, a chest or a crafting \
                table aimed at. {order}"
            ),
            json!({ "at": point(), "slot": slot(), "seconds": { "type": "number" } }),
            &[],
        ),
        body_tool(
            "body_inventory",
            &format!(
                "Does in the inventory of the body what a player's clicks do, in order: \
                 `slot` takes that hotbar slot in hand; `actions` as the game sends them \
                 (\"Close\", {{\"LeftClickSlot\": 9}}, {{\"QuickMoveSlot\": 9}} to shift-click \
                 (puts armour on), {{\"SwapWithHotbar\": {{\"slot\": 12, \"hotbar\": 0}}}}, \
                 {{\"DropSlot\": {{\"slot\": 3, \"all\": true}}}}, {{\"OpenCraftingTable\": [x, y, \
                 z]}}, {{\"OpenChest\": [x, y, z]}}, \"TakeCraftResult\"...); `craft` crafts an \
                 item by its name, `times` rounds of its recipe (1 by default), from what the \
                 inventory holds: 2 by 2 recipes anywhere, 3 by 3 once a crafting table within \
                 reach is opened. Slots: {}. {order}",
                api::slot_layout()
            ),
            json!({
                "actions": { "type": "array" },
                "craft": { "type": "string" },
                "times": { "type": "integer" },
                "slot": { "type": "integer" },
            }),
            &[],
        ),
        body_tool(
            "body_say",
            "The Claude player writes `text` in the chat, as a player does (body `claude`).",
            json!({ "text": { "type": "string" } }),
            &["text"],
        ),
        body_tool(
            "body_state",
            &format!(
                "What the body is: `feet`, `eyes`, `look`, `target` (the block it aims \
                at), its game mode, health and food (of 20), whether it is dead, the slot \
                `selected`, what is `in_hand`, its inventory `slots`, the `players` and \
                `mobs` near, and its `order`: the task under way and those `queued` after it, \
                `working`, `stuck` (it cannot move and keeps trying), or how the last one \
                ended, `done` or `failed` (and `why`). With `wait` (seconds, {LONGEST_WAIT} at \
                most), answers once the queue is done, or when the time is up."
            ),
            json!({ "wait": { "type": "number" } }),
            &[],
        ),
        body_tool(
            "body_doctrine",
            "How the body fights, flees and eats by itself, at every tick, its task on hold \
             meanwhile and picked up after: it saves its life first (low on health, up a \
             pillar or away, then it eats), then fights what hunts it or those it protects, \
             gets ready when a hostile is seen, plays its task, and eats when hungry. Only the \
             fields given change; the answer is the doctrine. `posture`: `defend` (default), \
             `flee`, `ignore` (its task first, its life still saved). `protect`: names of \
             players whose hunters it fights. `engage`: how near a hostile hunting it comes \
             before it fights (blocks, 8). `retreat`: the health it retreats under (of 20, 6). \
             `eat`: the food it eats under when idle (of 20, 14; at half, at once). `weapon`: \
             the item it fights with (the best it holds by default). `never_hit`: kinds of \
             mobs it leaves alone; it never strikes a player, a tamed animal nor a peaceful \
             one. `after`: `resume` its task after a fight, or once it came back after it died \
             (default), or `ask` you first.",
            json!({
                "posture": { "enum": ["defend", "flee", "ignore"] },
                "protect": { "type": "array", "items": { "type": "string" } },
                "engage": { "type": "number" },
                "retreat": { "type": "integer" },
                "eat": { "type": "integer" },
                "weapon": { "type": "string" },
                "never_hit": { "type": "array", "items": { "type": "string" } },
                "after": { "enum": ["resume", "ask"] },
            }),
            &[],
        ),
        body_tool(
            "body_build",
            &format!(
                "The body builds a plan block by block, as a player: `shapes` as `build` takes \
                 them (boxes, cylinders, lines, roofs... `air` digs). Checked before the first \
                 block: the blocks are known, their cells free, each one has something to be \
                 laid against, and in survival the inventory holds them all (else the answer \
                 lists what is missing, and nothing starts). The body breaks what is in the \
                 way, lays from the bottom up, each block against one already there, walks \
                 little between its places of work, keeps the blocks in hand, and raises a \
                 pillar of scaffolding under itself for what is too high, then takes it down. \
                 In creative it has every block. {order} A build put on hold picks up at the \
                 block it was at."
            ),
            json!({ "shapes": { "type": "array", "items": { "type": "object" } } }),
            &["shapes"],
        ),
        json!({
            "name": "body_memory",
            "description": "What your bodies have seen of the world, shared by all of them and \
                kept with the world: `ore` (the block in `what`), `chest`, `lava`, `water`, \
                `cave` (a mouth of a cave), `base`, `death` (where a body died, and what it \
                held). Only what a body saw: in survival, never through walls. The nearest to \
                `body` first (to the player if none), within `within` blocks (64 by default), \
                of one `kind` if given. `base` sets the base of the bodies there.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "body": body_property("to measure from"),
                    "kind": { "enum": ["ore", "chest", "lava", "water", "cave", "base", "death", "station", "bed", "village"] },
                    "within": { "type": "number" },
                    "base": cell(),
                },
                "additionalProperties": false,
            },
        }),
    ];
    for tool in &mut tools {
        let queued = ORDER_TOOLS.contains(&tool["name"].as_str().unwrap_or_default());
        if let (true, Some(properties)) =
            (queued, tool["inputSchema"]["properties"].as_object_mut())
        {
            properties.insert(
                "queue".into(),
                json!({
                    "type": "boolean",
                    "description": "Puts the order at the end of the queue of the body \
                        rather than in place of it.",
                }),
            );
        }
    }
    tools
}

/// The tools of the bodies for an agent, which plays its own body only (`self`).
pub fn agent_tools() -> Vec<Value> {
    let mut tools = tools();
    for tool in &mut tools {
        let control = tool["name"] == "body_control";
        let properties = &mut tool["inputSchema"]["properties"];
        if properties.get("body").is_some() {
            properties["body"] = json!({
                "enum": ["self"],
                "description": "Your own body: only when Claude started you with one.",
            });
        }
        if control {
            properties["action"] = json!({ "enum": ["stop", "resume"] });
            tool["description"] = json!(
                "`stop`: your body drops its tasks and stands still. `resume`: it goes on with \
                 its task after a fight it asked you about."
            );
        }
    }
    tools
}

/// The tool of the board the team of bodies shares.
pub fn team_board_tool() -> Value {
    json!({
        "name": "team_board",
        "description": "The board the bodies of the team share with Claude: who does what \
            (`doing`), the common chest (`chest`, and what it holds, read from the world) and \
            what the team lacks (`missing`), and the last notes. It answers the board; the \
            fields given are written first: `doing` what you do now (empty: nothing), `chest` \
            the common chest, `missing` the list of what is missing, `note` a line for all.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "doing": { "type": "string" },
                "chest": cell(),
                "missing": { "type": "array", "items": { "type": "string" } },
                "note": { "type": "string" },
            },
            "additionalProperties": false,
        },
    })
}

/// The tools that give a body an order, which may go at the end of its queue.
const ORDER_TOOLS: [&str; 8] = [
    "body_build",
    "body_go",
    "body_look",
    "body_break",
    "body_place",
    "body_strike",
    "body_use",
    "body_inventory",
];
