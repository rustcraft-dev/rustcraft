//! The threads of `/claude` (`docs/rfcs/agent-bridge.md`): the conversation of the player of a
//! solo world with Claude, and the agents Claude starts to do the work. What the server tells
//! their player of them, line by line as Claude Code writes it, and what the player orders back.
//! Feature messages (`FeatureCodec`): the core enums stay as they are.

use serde::{Deserialize, Serialize};

use crate::features::FeatureCodec;
use crate::messages::LangText;

/// The id of the feature of the threads.
pub const CLAUDE_FEATURE: &str = "rustcraft:claude";

/// A thread of the world: `MAIN_THREAD`, then its agents, numbered as they start.
pub type ThreadId = u32;

/// The thread of the conversation of the player with Claude, who directs the agents.
pub const MAIN_THREAD: ThreadId = 0;

/// The longest message a thread takes from its player, in characters.
pub const MESSAGE_CHARS: usize = 1000;

/// The most bytes of a picture an agent asked for.
pub const PICTURE_BYTES: usize = 512 * 1024;

/// What the server tells the player of a solo world of the work of Claude.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum ClaudeNews {
    /// A thread that starts, or whose state changed.
    Thread(ThreadHead),
    /// The next line of a thread.
    Line { thread: ThreadId, line: ThreadLine },
    /// The player typed `/claude` alone: the threads open.
    Show,
    /// An agent asks the game for a picture of the world, seen from `from` toward `at`, answered
    /// by `ClaudeOrder::Picture` with the same `ticket`: what the player sees when it names no
    /// place.
    Look {
        ticket: u32,
        from: Option<[f32; 3]>,
        at: Option<[f32; 3]>,
        /// The thread that asked, whose transcript shows the picture; none for an agent the
        /// player runs itself (`/agent on`).
        thread: Option<ThreadId>,
        /// Drawn without perspective, `ortho` blocks from the middle of the picture to its top
        /// and bottom edges: a plan, an elevation; none for a picture as an eye sees.
        ortho: Option<f32>,
    },
    /// A thread works at a place of the world: the game shows it there (Claude's spark, the
    /// builder of an agent), told as it calls a tool that names a place, and at each layer of a
    /// build it lays.
    Activity(Activity),
    /// Claude's plan for what the player asked, told whole each time Claude writes it: the steps
    /// in their order.
    Plan { steps: Vec<PlanStep> },
    /// Claude takes the hand of the player, who asked it to (`Piloting(true)`), or gives it back
    /// (`Piloting(false)`): its work done, stopped, or taken back by the player
    /// (`ClaudeOrder::TakeBack`). While it holds it, the game plays the inputs of `Pilot` in place
    /// of the player's keys and mouse, and says so on the screen.
    Piloting(bool),
    /// What Claude does with the hand of the player at this tick, as a client would make it of
    /// its keys and mouse: the moves and actions held, where the camera looks, the hotbar slot,
    /// the clicks in the inventory. The game takes it as the input of its next step, with its own
    /// numbers and times (`seq`, `time_ms`, `sim_tick`...), and sends it to the server as its own.
    Pilot(Box<crate::messages::PlayerFrameInput>),
    /// The goal a body of Claude plays by itself (`body_goal`), told whole each time it changes;
    /// none once no body plays one. The game shows it as a quest card.
    Quest(Option<Box<Quest>>),
    /// An edit Claude proposes and the player accepts or refuses (`propose`), told when it is
    /// proposed; none once decided. The game draws each variant as a hologram, side by side,
    /// and sends the choice back (`ClaudeOrder::Choose`).
    Proposal(Option<Box<Proposal>>),
    /// The blocks a body of Claude still lays for its build (`body_build`), told when it starts
    /// one; none once it ended. The game draws them as ghosts, and hides each one laid.
    Ghost(Vec<GhostCell>),
    /// What the work of a thread has cost so far (`ThreadTrace`), told as it changes: at the end
    /// of each answer, and at each answer of a tool.
    Trace {
        thread: ThreadId,
        trace: ThreadTrace,
    },
    /// The pictures of the blocks and the items of the world's own pack (the content Claude
    /// invents, `<world>/claude/pack/`), sent to every player after a reload that changed one and
    /// to each player who joins: the game adds them to its textures under their names, as if they
    /// were files of its texture pack.
    Textures(Vec<PackTexture>),
    /// The suggestions Claude ends its last answer of `thread` with, at most `CHIPS` of at most
    /// `CHIP_CHARS` characters each, shown as buttons under it; a click sends one as the player's
    /// message. None clears those shown.
    Chips {
        thread: ThreadId,
        chips: Vec<String>,
    },
    /// What each friend of the host of a world opened to friends may have Claude do, told whole
    /// to the host alone: as they open their drawer of friends (`ClaudeOrder::ShowFriends`),
    /// after each change of a right (`ClaudeOrder::Friend`), and as a friend joins or leaves.
    Friends(Vec<FriendAccess>),
}

/// The most suggestions under an answer.
pub const CHIPS: usize = 3;
/// The longest suggestion, in characters.
pub const CHIP_CHARS: usize = 40;

/// The side of a picture of the world's own pack, in pixels: it is square.
pub const PACK_TEXTURE_SIDE: u32 = 16;
/// The most bytes of the PNG of a picture of the world's own pack.
pub const PACK_TEXTURE_BYTES: usize = 16 * 1024;

/// A picture of a block or an item of the world's own pack.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct PackTexture {
    pub kind: PackTextureKind,
    /// The name the content gives the texture (`faces: (all: "Name")`), that of its file
    /// without `.png`: in PascalCase.
    pub name: String,
    /// The picture, a PNG of `PACK_TEXTURE_SIDE` pixels a side and at most `PACK_TEXTURE_BYTES`.
    pub png: Vec<u8>,
}

/// Whether a picture of a pack is that of a block (`blocks/`) or an item (`items/`).
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum PackTextureKind {
    Block,
    Item,
}

impl PackTextureKind {
    /// The folder of its pictures in the textures of a pack.
    pub fn folder(self) -> &'static str {
        match self {
            Self::Block => "blocks",
            Self::Item => "items",
        }
    }
}

/// What a friend of the host may have Claude do on a world opened to friends, each right
/// allowing what the one below it does and more: the order of the variants is that of the
/// rights.
#[derive(
    Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default,
)]
pub enum FriendRight {
    /// Claude does not answer them: they are told to ask the host.
    #[default]
    None,
    /// Claude answers them and reads the world for them, but changes nothing.
    Read,
    /// `Read`, and Claude may propose an edit for them, which the host alone accepts.
    Propose,
    /// `Propose`, and Claude may build for them, and start agents that build.
    Build,
}

/// How much a friend may have Claude work for them: the host has no quota.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct FriendQuota {
    /// The most messages to Claude in an hour.
    pub messages_per_hour: u32,
    /// The most Claude's work for them may cost in a day, in US dollars, as the traces price it.
    pub usd_per_day: f64,
}

impl Default for FriendQuota {
    fn default() -> Self {
        Self {
            messages_per_hour: 10,
            usd_per_day: 1.0,
        }
    }
}

/// A friend of the host, as the host's drawer of friends shows them: their right, their quota,
/// and what they used of it.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct FriendAccess {
    /// Their name in the world: a solo world opened to friends knows its players by name.
    pub name: String,
    pub right: FriendRight,
    pub quota: FriendQuota,
    /// The messages they sent Claude in the last hour.
    pub messages_this_hour: u32,
    /// What Claude's work for them cost today, in US dollars.
    pub usd_today: f64,
    /// Whether they are in the world now.
    pub here: bool,
}

/// The most tools a trace tells, the longest in time first.
pub const TRACE_TOOLS: usize = 16;

/// What the work of a thread has cost since it started: the tokens and the money of its
/// answers, as Claude Code counted them, and the time spent in each tool of the bridge.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct ThreadTrace {
    /// The answers it ended, and their turns.
    pub answers: u32,
    pub turns: u32,
    /// The time its answers took, as Claude Code measured them, in milliseconds.
    pub ms: u64,
    /// The tokens it read anew, read from the cache, wrote to the cache, and wrote.
    pub input_tokens: u64,
    pub cache_read_tokens: u64,
    pub cache_write_tokens: u64,
    pub output_tokens: u64,
    /// What its answers cost, in US dollars, as Claude Code priced them.
    pub cost_usd: f64,
    /// The times it could not answer.
    pub failures: u32,
    /// The tools it called, `TRACE_TOOLS` at most, the longest in time first.
    pub tools: Vec<ToolTrace>,
}

impl ThreadTrace {
    /// The tokens of every kind.
    pub fn tokens(&self) -> u64 {
        self.input_tokens + self.cache_read_tokens + self.cache_write_tokens + self.output_tokens
    }

    /// The calls of tools, and how many were refused.
    pub fn calls(&self) -> (u32, u32) {
        let calls = self.tools.iter().map(|tool| tool.calls).sum();
        (calls, self.tools.iter().map(|tool| tool.refused).sum())
    }
}

/// The calls of one tool of a thread.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct ToolTrace {
    pub tool: String,
    pub calls: u32,
    /// The calls answered with an error.
    pub refused: u32,
    /// The time from the calls to their answers, in milliseconds: all of them, and the longest.
    pub ms: u64,
    pub longest_ms: u64,
}

/// The most steps of a quest told, done or left.
pub const QUEST_STEPS: usize = 24;
/// The most cells of a ghost told.
pub const GHOST_CELLS: usize = 4096;

/// The goal a body plays, as its quest card shows it.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct Quest {
    /// The body that plays it ("claude", "player").
    pub body: String,
    /// The goal, in a few words ("have 1 diamond").
    pub goal: String,
    pub state: QuestState,
    /// The last steps done, in order.
    pub done: Vec<String>,
    /// The steps left, the one under way first.
    pub steps: Vec<String>,
    /// How the step under way goes ("gathering oak_log 2/3").
    pub current: Option<String>,
    /// The need the body sees to first ("shelter for the night: ...").
    pub detour: Option<String>,
    /// The health and the food of the body, of `MAX_HEALTH` and `MAX_FOOD`.
    pub health: u32,
    pub food: u8,
    /// The share of its life the tool in hand has left, for one that wears.
    pub wear: Option<f32>,
    /// The torches held.
    pub torches: u32,
    /// Where the whole game is, for the goal `finish`: none for another goal.
    #[serde(default)]
    pub route: Option<QuestRoute>,
}

/// Where the whole game played for the player is (`body_goal finish`): the stages of the route
/// to the Ember Mother, the one under way, the deaths and the time.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct QuestRoute {
    /// The keys of the stages, in order: each reads `claude.route.<key>` in the lang files.
    pub stages: Vec<String>,
    /// The stage under way, from 0; as many as the stages once the game is finished.
    pub stage: u32,
    pub deaths: u32,
    /// The seconds of the world since the game began.
    pub seconds: u64,
}

/// Where a quest is.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QuestState {
    #[default]
    Working,
    /// The body waits for Claude to choose.
    Choice,
    Reached,
    Impossible,
    Stopped,
}

/// A block a build still lays.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct GhostCell {
    pub at: [i32; 3],
    pub block: crate::world::BlockId,
}

/// The most steps of a plan.
pub const PLAN_STEPS: usize = 12;
/// The longest step of a plan, in characters.
pub const STEP_CHARS: usize = 80;

/// A step of Claude's plan.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct PlanStep {
    /// What it is, in a few words.
    pub text: String,
    /// The agent that does it, if one does: its state is that of the step, unless `state` says.
    pub agent: Option<ThreadId>,
    /// Where it is, as Claude told it; none to follow its agent, or to be done later.
    pub state: Option<StepState>,
}

/// Where a step of the plan is.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepState {
    Todo,
    Doing,
    Done,
    Failed,
}

/// What a thread does at a place of the world.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Activity {
    pub thread: ThreadId,
    pub kind: ActivityKind,
    /// The point it works at: what it looks at or reads, the layer it lays.
    pub at: [f32; 3],
    /// The box it works on, both corners included, when it has one: the build, the box read.
    pub area: Option<([i32; 3], [i32; 3])>,
}

/// The kind of work a thread does at a place.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivityKind {
    /// It takes a picture (`look`) toward `at`.
    Look,
    /// It reads the world there: blocks, terrain, a search, a chest, mobs.
    Read,
    /// It lays blocks: a build, or one of its layers as it goes up.
    Build,
    /// It fills a chest or a furnace, writes a sign, switches a lever.
    Furnish,
    /// It uses the hands of the player on a block or a mob.
    Hands,
}

/// What a thread is.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct ThreadHead {
    pub id: ThreadId,
    /// The task of an agent in a few words, as Claude named it; `Claude` for `MAIN_THREAD`.
    pub title: String,
    pub state: ThreadState,
}

/// Where a thread is.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThreadState {
    /// It answers a message, or does its task.
    Working,
    /// It ended, and takes another message.
    Done,
    /// It could not go on: its last line tells why.
    Failed,
    /// It was stopped where it was.
    Stopped,
}

/// A line of a thread, as Claude Code's own transcript shows it.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum ThreadLine {
    /// The message of the player, or the task Claude gave an agent.
    Asked(String),
    /// Text the thread wrote.
    Said(String),
    /// The thread called a tool of the bridge: its name, and what it asked, made short.
    Called { tool: String, detail: String },
    /// The answer of the tool called last: whether it did it, and what it said, made short.
    Answered { ok: bool, detail: String },
    /// The thread ended its answer, after `ms` milliseconds and `turns` turns.
    Ended { ms: u64, turns: u32 },
    /// The thread could not answer: why, in the language files.
    Failed(LangText),
    /// The thread was stopped.
    Stopped,
    /// In the thread of Claude: an agent ended, and Claude is told its report.
    AgentEnded { title: String, state: ThreadState },
    /// The message of a friend of the host (`FriendRight`), with their name.
    FriendAsked { by: String, text: String },
}

/// A box of the world, both corners included: the one the player drew with Claude's wand.
pub type Selection = ([i32; 3], [i32; 3]);

/// What the player orders from the threads.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum ClaudeOrder {
    /// Stops a thread where it is; it goes on with its next message.
    Stop(ThreadId),
    /// Writes to a thread: at work, it reads the message on its way.
    Tell { thread: ThreadId, message: String },
    /// The picture asked by `ClaudeNews::Look`, a JPEG of at most `PICTURE_BYTES`; none when the
    /// game could not draw it.
    Picture { ticket: u32, jpeg: Option<Vec<u8>> },
    /// The player takes its hand back from Claude (a key or a click of its own while Claude held
    /// it, `ClaudeNews::Piloting`): Claude stops playing it at once, and is told.
    TakeBack,
    /// The player's answer to the proposal `proposal` (`ClaudeNews::Proposal`): the index of the
    /// variant accepted, or none when refused.
    Choose { proposal: u32, variant: Option<u8> },
    /// Writes to Claude (`MAIN_THREAD`) as `Tell` does, with the box the player drew with Claude's
    /// wand, which "this" and "here" of the message name; none for a message without one.
    Ask {
        message: String,
        selection: Option<Selection>,
    },
    /// The host gives the friend `name` a right and a quota (`ClaudeNews::Friends`): refused from
    /// anyone but the host, and never asked by Claude.
    Friend {
        name: String,
        right: FriendRight,
        quota: FriendQuota,
    },
    /// The host opened their drawer of friends: the server answers with `ClaudeNews::Friends`.
    ShowFriends,
}

/// The most variants of a proposal.
pub const PROPOSAL_VARIANTS: usize = 3;
/// The most cells of a variant told.
pub const PROPOSAL_CELLS: usize = 4096;

/// An edit Claude proposes, in one to `PROPOSAL_VARIANTS` variants.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct Proposal {
    pub id: u32,
    /// What it is, in a few words.
    pub about: String,
    pub variants: Vec<ProposalVariant>,
}

/// A variant of a proposal: where it is drawn, and the cells it changes.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct ProposalVariant {
    pub label: String,
    /// How far from its place its hologram is drawn, beside the others: accepted, it is built
    /// at its place.
    pub offset: [i32; 3],
    pub cells: Vec<ProposedCell>,
}

/// A cell a variant changes, at its place.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProposedCell {
    pub at: [i32; 3],
    /// The block it puts there; none takes the block away.
    pub block: Option<crate::world::BlockId>,
    pub change: CellChange,
}

/// What a variant does to a cell, beside what the world holds there.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellChange {
    /// A block where there is none.
    Added,
    /// The block there taken away.
    Removed,
    /// Another block in place of the one there.
    Replaced,
}

impl FeatureCodec for ClaudeNews {
    const FEATURE: &'static str = CLAUDE_FEATURE;
}

impl FeatureCodec for ClaudeOrder {
    const FEATURE: &'static str = CLAUDE_FEATURE;
}
