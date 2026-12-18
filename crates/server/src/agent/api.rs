//! The requests of the agent bridge and their answers, as JSON (`docs/rfcs/agent-bridge.md`):
//! what each request asks, and the pure functions that read the world for them.

use std::collections::BTreeMap;

use bevy::math::{IVec3, Vec3};
use bevy::platform::collections::HashMap;
use serde::Deserialize;
use serde_json::{json, Value};
use shared::claude::ThreadId;
use shared::players::accessories::{passive_slots, ACTIVE_SLOT, BACK_SLOT};
use shared::players::armour::ArmourPiece;
use shared::players::inventory::{
    anvil_slots, chest_slots, furnace_slots, second_half_slots, InventoryAction, ENGRAVING_SLOT,
    OFFHAND_SLOT,
};
use shared::players::Player;
use shared::world::raycast::raycast_colliding_face;
use shared::world::world_edit::{may_put, EditBox, EditNews, MAX_EDIT_CELLS};
use shared::world::{global_block_to_chunk_pos, ChunkMap, FaceDirectionExt};
use shared::world::{
    grid_slot, ItemId, ItemStack, MobId, ServerMob, CRAFTING_GRID_SIZE, CRAFTING_GRID_START,
};
use shared::{HOTBAR_SLOTS, MAX_INVENTORY_SLOTS};

use super::body::{Body, Control, Order};
use super::furnish::Furnishing;
use super::hands::Step;
use super::roads::PathOrder;
use super::scatter::ScatterOrder;
use super::shapes::{self, ShapeOrder};
use super::survey::{mobs_around, Catalogue};
use super::terraform::Terraform;
use crate::network::names;
use crate::world_edit::{chat_answer, CellEdit};

/// The most cells `blocks` reads at once.
pub const READ_CELLS: u64 = 1 << 18;
/// How far `here` looks for the block the player aims at, in blocks.
pub const TARGET_REACH: f32 = 96.0;
/// How far from the player `here` lists the mobs, in blocks.
pub const MOBS_REACH: f32 = 24.0;
/// The most mobs `here` lists, the nearest.
pub const MOBS_LISTED: usize = 12;
/// The longest name `say` writes under.
pub const SAY_NAME_CHARS: usize = 16;
/// The name `say` writes under when the request names none.
pub const DEFAULT_SAY_NAME: &str = "Claude";

/// Two corners of a box, both included.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Corners {
    pub min: [i32; 3],
    pub max: [i32; 3],
}

/// A request of the agent: the JSON body of a POST, its kind in `op`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Request {
    /// The bridge answers: the world and the player it acts for.
    Ping,
    /// Where the player is and looks, what it aims at, its game mode, the time, the players.
    Here,
    /// The blocks of the box between two corners, both included.
    Blocks { min: [i32; 3], max: [i32; 3] },
    /// The palette of the building in a box, by use (`super::style`).
    CopyStyle { min: [i32; 3], max: [i32; 3] },
    /// Puts blocks, as one edit of the player: `cells` holds `x, y, z, p` for each cell, `p`
    /// the index of its block in `palette` (`"air"`, or a name as the vehicles' blueprints
    /// name blocks, `oak_stairs@east`). A cell given twice takes its last block.
    ///
    /// `shapes` are drawn first, one over the other (`super::shapes`). The other half of a door,
    /// a bed or a wide canvas comes with the first.
    Build {
        #[serde(default)]
        palette: Vec<String>,
        #[serde(default)]
        cells: Vec<i32>,
        #[serde(default)]
        shapes: Vec<ShapeOrder>,
    },
    /// Shows the player an edit as a hologram, in 1 to 3 variants, for them to accept one,
    /// built then as one edit, or refuse them (`super::propose`).
    Propose {
        #[serde(default)]
        about: Option<String>,
        variants: Vec<super::propose::VariantOrder>,
    },
    /// Reshapes the ground of a zone, as one edit (`super::terraform`).
    Terraform(Terraform),
    /// Lays a road, a bridge or a tunnel between points, as one edit (`super::roads`).
    Path(PathOrder),
    /// Grows trees, rocks and plants over a zone, as one edit (`super::scatter`).
    Scatter(ScatterOrder),
    /// Takes back the player's last edit, the agent's or its own.
    Undo,
    /// Does again the last edit the player took back.
    Redo,
    /// Runs a chat command as the player typed it, `/` or not before it, or the commands of
    /// `lines`, one after the other. A thread of `/claude` has `/tp` refused: it has
    /// `Teleport`.
    Command {
        #[serde(default)]
        line: Option<String>,
        #[serde(default)]
        lines: Vec<String>,
    },
    /// Runs `/tp` with `to`, for a thread of `/claude` whose player asked for it: `asked` quotes
    /// the player's own words.
    Teleport { to: String, asked: String },
    /// The lie of the land (`super::survey::terrain`).
    Terrain {
        min: [i32; 2],
        max: [i32; 2],
        #[serde(default)]
        step: Option<i32>,
        #[serde(default)]
        top: Option<i32>,
        /// Also a picture of it: a map of the heights (`super::heightmap`).
        #[serde(default)]
        picture: bool,
    },
    /// Three pictures of a box without perspective: front, side and plan, with those of before
    /// if it was looked at already (`super::views`).
    LookBox { min: [i32; 3], max: [i32; 3] },
    /// The nearest blocks of a name, around the player or `near`.
    Find {
        block: String,
        #[serde(default)]
        near: Option<[i32; 3]>,
        #[serde(default)]
        radius: Option<u32>,
        #[serde(default)]
        count: Option<usize>,
    },
    /// The mobs around the player or `near`.
    Mobs {
        #[serde(default)]
        kind: Option<String>,
        #[serde(default)]
        near: Option<[i32; 3]>,
        #[serde(default)]
        radius: Option<f32>,
    },
    /// A block, and what it holds, says or shows.
    Inspect { at: [i32; 3] },
    /// The names of the game that hold the words of `text`.
    Search {
        what: Catalogue,
        #[serde(default)]
        text: String,
    },
    /// How an item is made, and what it makes.
    Recipe { item: String },
    /// A picture of the world, drawn by the game of the player from `from` toward `at`: what the
    /// player sees by default.
    Look {
        #[serde(default)]
        from: Option<[f32; 3]>,
        #[serde(default)]
        at: Option<[f32; 3]>,
        /// Without perspective: the half height of what the picture shows, in blocks.
        #[serde(default)]
        ortho: Option<f32>,
    },
    /// Fills a chest, writes a sign, shows an item in a frame, opens a door, at a distance.
    Furnish(Furnishing),
    /// Answers once `seconds` went by in the world.
    Wait { seconds: f32 },
    /// Writes a line in the chat of every player, under `name` (`DEFAULT_SAY_NAME` by default).
    Say {
        text: String,
        #[serde(default)]
        name: Option<String>,
    },
    /// The inventory of the player: what each slot holds, the slot in hand, the cursor.
    Inventory,
    /// Does with the hands of the player what it does with its inputs, step by step
    /// (`super::hands`): its inventory, its buttons aimed at a block or a mob, its keys.
    Act { steps: Vec<Step> },
    /// Starts an agent on a task (`super::threads`): Claude's alone, as the two below.
    StartAgent {
        title: String,
        task: String,
        /// Whether the agent plays a body of its own in the world.
        #[serde(default)]
        body: bool,
        #[serde(default)]
        role: Option<super::body::BodyRole>,
        /// Where its work is: its body appears near there.
        #[serde(default)]
        at: Option<[i32; 3]>,
        /// Whether it takes up the agent of the same title that the closing of the world
        /// interrupted, in its conversation.
        #[serde(default)]
        resume: bool,
        /// The place it builds in, which no other agent builds in while it works: without it,
        /// that of its first edit (`super::builds`).
        #[serde(default)]
        zone: Option<Corners>,
    },
    /// Undoes a build of the memory by its name, whatever was built since: Claude's.
    UndoBuild { name: String },
    /// Invents blocks, items and recipes in the world's pack, with their pictures
    /// (`super::invent`).
    Invent {
        name: String,
        ron: String,
        #[serde(default)]
        textures: Vec<super::invent::Grid>,
    },
    /// Takes an invention out of the world's pack.
    Uninvent { name: String },
    /// Keeps a routine the player asked for (`super::watch`), or forgets it: Claude's.
    Routine {
        name: String,
        #[serde(default)]
        when: Option<super::watch::Kind>,
        #[serde(default, rename = "do")]
        act: Option<String>,
        /// The player's words that ask for it.
        #[serde(default)]
        asked: Option<String>,
        #[serde(default)]
        forget: bool,
    },
    /// Turns watches on or off, and tells them with the routines: Claude's.
    Watch {
        #[serde(default)]
        on: Vec<super::watch::Kind>,
        #[serde(default)]
        off: Vec<super::watch::Kind>,
    },
    /// The board the team of bodies shares: read it, and write the fields given.
    TeamBoard {
        #[serde(default)]
        doing: Option<String>,
        #[serde(default)]
        chest: Option<[i32; 3]>,
        #[serde(default)]
        missing: Option<Vec<String>>,
        #[serde(default)]
        note: Option<String>,
    },
    /// Writes to an agent, at work or done.
    TellAgent { agent: ThreadId, message: String },
    /// Stops an agent where it is.
    StopAgent { agent: ThreadId },
    /// Remembers an entry of a section of the memory of the world, or forgets it: Claude's.
    Remember {
        section: super::memory::Section,
        key: String,
        #[serde(default)]
        text: Option<String>,
        #[serde(default)]
        at: Option<[i32; 3]>,
        #[serde(default)]
        forget: bool,
    },
    /// Shows the player Claude's plan (`super::plan`): Claude's alone.
    Plan { steps: Vec<super::plan::Step> },
    /// Runs a script of Rhai that calls the tools (`super::script`), or the skill `skill` of the
    /// library: answered once it ended.
    RunScript {
        source: Option<String>,
        params: Option<Value>,
        name: Option<String>,
        description: Option<String>,
        skill: Option<String>,
    },
    /// Stops a script of the thread under way.
    StopScript { script: u32 },
    /// The skills of the library (`super::skills`) whose name or description hold `text`.
    SkillSearch { text: String },
    /// A skill of the library whole, its source with it.
    SkillRead { name: String },
    /// Takes or gives back the hand of the player, spawns or dismisses the Claude player, or
    /// stops the order of a body (`super::body`): Claude's, as the body requests below.
    BodyControl { body: Body, action: Control },
    /// A body walks to `to`, its feet there.
    BodyGo {
        body: Body,
        #[serde(default)]
        queue: bool,
        to: [f32; 3],
        #[serde(default)]
        sprint: bool,
        #[serde(default)]
        sneak: bool,
        #[serde(default)]
        jump: bool,
        #[serde(default)]
        direct: bool,
    },
    /// A body turns to look at a point.
    BodyLook {
        body: Body,
        at: [f32; 3],
        #[serde(default)]
        queue: bool,
    },
    /// A body breaks a block.
    BodyBreak {
        body: Body,
        #[serde(default)]
        queue: bool,
        at: [i32; 3],
        #[serde(default)]
        slot: Option<u32>,
    },
    /// A body lays the block of a slot in an empty cell.
    BodyPlace {
        body: Body,
        #[serde(default)]
        queue: bool,
        at: [i32; 3],
        #[serde(default)]
        slot: Option<u32>,
    },
    /// A body strikes a mob or a player until it dies.
    BodyStrike {
        body: Body,
        #[serde(default)]
        queue: bool,
        #[serde(default)]
        mob: Option<String>,
        #[serde(default)]
        player: Option<String>,
        #[serde(default)]
        slot: Option<u32>,
    },
    /// A body holds the button of the item in hand.
    BodyUse {
        body: Body,
        #[serde(default)]
        queue: bool,
        #[serde(default)]
        at: Option<[f32; 3]>,
        #[serde(default)]
        slot: Option<u32>,
        #[serde(default)]
        seconds: f32,
    },
    /// A body sends inventory actions, crafts, or takes a slot in hand.
    BodyInventory {
        body: Body,
        #[serde(default)]
        queue: bool,
        #[serde(default)]
        actions: Vec<InventoryAction>,
        #[serde(default)]
        craft: Option<String>,
        #[serde(default)]
        times: u32,
        #[serde(default)]
        slot: Option<u32>,
    },
    /// A body plays a plan of construction, in the shapes of `build`.
    BodyBuild {
        body: Body,
        #[serde(default)]
        queue: bool,
        shapes: Vec<ShapeOrder>,
    },
    /// How a body fights, flees and eats: the fields given change, the others stay.
    BodyDoctrine {
        body: Body,
        #[serde(default)]
        posture: Option<super::brain::instincts::Posture>,
        #[serde(default)]
        protect: Option<Vec<String>>,
        #[serde(default)]
        engage: Option<f32>,
        #[serde(default)]
        retreat: Option<u32>,
        #[serde(default)]
        eat: Option<u8>,
        #[serde(default)]
        weapon: Option<String>,
        #[serde(default)]
        never_hit: Option<Vec<String>>,
        #[serde(default)]
        after: Option<super::brain::instincts::After>,
    },
    /// The Claude player writes in the chat.
    BodySay { body: Body, text: String },
    /// What the bodies remember of the world, near a body; or sets their base.
    BodyMemory {
        #[serde(default)]
        body: Option<Body>,
        #[serde(default)]
        kind: Option<super::brain::memory::MemoryKind>,
        #[serde(default)]
        within: Option<f32>,
        #[serde(default)]
        base: Option<[i32; 3]>,
    },
    /// Gives a body a goal it plays to the end by itself (`super::brain::goal`).
    BodyGoal {
        body: Body,
        #[serde(default)]
        have: Option<String>,
        #[serde(default)]
        count: Option<u32>,
        #[serde(default)]
        reach_y: Option<i32>,
        #[serde(default)]
        kill: Option<String>,
        #[serde(default)]
        farm: Option<bool>,
        #[serde(default)]
        doctrine: Option<super::brain::goal::GoalDoctrine>,
        #[serde(default)]
        wake_me: Option<super::brain::goal::WakeMe>,
        #[serde(default)]
        finish: Option<bool>,
    },
    /// How the goal of a body goes.
    BodyPlan { body: Body },
    /// Where a body is and how its order goes, at once or once the order ended (`wait`).
    BodyState {
        body: Body,
        #[serde(default)]
        wait: Option<f32>,
    },
}

impl Request {
    /// The body and the order of a request that gives a body an order, and whether it goes at
    /// the end of the queue of the body rather than in place of it.
    pub fn body_order(&self) -> Option<(Body, Order, bool)> {
        let order = match self.clone() {
            Self::BodyGo {
                body,
                queue,
                to,
                sprint,
                sneak,
                jump,
                direct,
            } => (
                body,
                Order::Go {
                    to,
                    sprint,
                    sneak,
                    jump,
                    direct,
                },
                queue,
            ),
            Self::BodyLook { body, at, queue } => (body, Order::Look { at }, queue),
            Self::BodyBreak {
                body,
                queue,
                at,
                slot,
            } => (body, Order::Break { at, slot }, queue),
            Self::BodyPlace {
                body,
                queue,
                at,
                slot,
            } => (body, Order::Place { at, slot }, queue),
            Self::BodyStrike {
                body,
                queue,
                mob,
                player,
                slot,
            } => (body, Order::Strike { mob, player, slot }, queue),
            Self::BodyUse {
                body,
                queue,
                at,
                slot,
                seconds,
            } => (body, Order::Use { at, slot, seconds }, queue),
            Self::BodyInventory {
                body,
                queue,
                actions,
                craft,
                times,
                slot,
            } => (
                body,
                Order::Inventory {
                    actions,
                    craft,
                    times,
                    slot,
                },
                queue,
            ),
            Self::BodyBuild {
                body,
                queue,
                shapes,
            } => (body, Order::Build { shapes }, queue),
            _ => return None,
        };
        Some(order)
    }

    /// Whether it is about the bodies Claude plays (`super::body`).
    pub fn is_body(&self) -> bool {
        matches!(
            self,
            Self::BodyControl { .. }
                | Self::BodySay { .. }
                | Self::BodyState { .. }
                | Self::BodyMemory { .. }
                | Self::BodyDoctrine { .. }
                | Self::TeamBoard { .. }
                | Self::BodyGoal { .. }
                | Self::BodyPlan { .. }
        ) || self.body_order().is_some()
    }

    /// Whether it cheats when Claude plays the hand of the player in survival: it builds,
    /// moves the player or edits the world from nothing, which a player cannot. The bodies, the
    /// hands of the player (`act`), the commands (refused one by one when they are an
    /// operator's), what reads or tells, the agents told or stopped and the scripts (whose calls
    /// are each checked) are fair; anything new is not, until it is said fair here.
    pub fn cheats_in_survival(&self) -> bool {
        let fair = self.only_tells()
            || self.is_body()
            || matches!(
                self,
                Self::Command { .. }
                    | Self::Act { .. }
                    | Self::Inventory
                    | Self::Plan { .. }
                    | Self::TellAgent { .. }
                    | Self::StopAgent { .. }
                    | Self::RunScript { .. }
                    | Self::StopScript { .. }
            );
        !fair
    }

    /// Whether Claude may ask it when woken by the watch: it reads, or tells the player, or
    /// keeps something in its memory, its routines and its watches; nothing that acts.
    pub fn only_tells(&self) -> bool {
        self.only_reads()
            || matches!(
                self,
                Self::Say { .. }
                    | Self::Remember { .. }
                    | Self::Routine { .. }
                    | Self::Watch { .. }
                    | Self::BodyState { .. }
                    | Self::BodyMemory { .. }
            )
    }

    /// Its kind, as `op` names it: the tool called.
    pub fn op(&self) -> &'static str {
        match self {
            Self::Ping { .. } => "ping",
            Self::Here { .. } => "here",
            Self::Blocks { .. } => "blocks",
            Self::CopyStyle { .. } => "copy_style",
            Self::Build { .. } => "build",
            Self::Propose { .. } => "propose",
            Self::Terraform { .. } => "terraform",
            Self::Path { .. } => "path",
            Self::Scatter { .. } => "scatter",
            Self::Undo { .. } => "undo",
            Self::Redo { .. } => "redo",
            Self::Command { .. } => "command",
            Self::Teleport { .. } => "teleport",
            Self::Terrain { .. } => "terrain",
            Self::LookBox { .. } => "look_box",
            Self::Find { .. } => "find",
            Self::Mobs { .. } => "mobs",
            Self::Inspect { .. } => "inspect",
            Self::Search { .. } => "search",
            Self::Recipe { .. } => "recipe",
            Self::Look { .. } => "look",
            Self::Furnish { .. } => "furnish",
            Self::Wait { .. } => "wait",
            Self::Say { .. } => "say",
            Self::Inventory { .. } => "inventory",
            Self::Act { .. } => "act",
            Self::StartAgent { .. } => "start_agent",
            Self::UndoBuild { .. } => "undo_build",
            Self::Invent { .. } => "invent",
            Self::Uninvent { .. } => "uninvent",
            Self::Routine { .. } => "routine",
            Self::Watch { .. } => "watch",
            Self::TeamBoard { .. } => "team_board",
            Self::TellAgent { .. } => "tell_agent",
            Self::StopAgent { .. } => "stop_agent",
            Self::Remember { .. } => "remember",
            Self::Plan { .. } => "plan",
            Self::RunScript { .. } => "run_script",
            Self::StopScript { .. } => "stop_script",
            Self::SkillSearch { .. } => "skill_search",
            Self::SkillRead { .. } => "skill_read",
            Self::BodyControl { .. } => "body_control",
            Self::BodyGo { .. } => "body_go",
            Self::BodyLook { .. } => "body_look",
            Self::BodyBreak { .. } => "body_break",
            Self::BodyPlace { .. } => "body_place",
            Self::BodyStrike { .. } => "body_strike",
            Self::BodyUse { .. } => "body_use",
            Self::BodyInventory { .. } => "body_inventory",
            Self::BodyBuild { .. } => "body_build",
            Self::BodyDoctrine { .. } => "body_doctrine",
            Self::BodySay { .. } => "body_say",
            Self::BodyMemory { .. } => "body_memory",
            Self::BodyGoal { .. } => "body_goal",
            Self::BodyPlan { .. } => "body_plan",
            Self::BodyState { .. } => "body_state",
        }
    }

    /// Whether it only reads the world or the game, and changes nothing: what an inspector may
    /// ask.
    pub fn only_reads(&self) -> bool {
        matches!(
            self,
            Self::Ping
                | Self::Here
                | Self::Blocks { .. }
                | Self::CopyStyle { .. }
                | Self::Terrain { .. }
                | Self::Find { .. }
                | Self::Mobs { .. }
                | Self::Inspect { .. }
                | Self::Search { .. }
                | Self::Recipe { .. }
                | Self::Look { .. }
                | Self::LookBox { .. }
                | Self::Wait { .. }
                | Self::SkillSearch { .. }
                | Self::SkillRead { .. }
        )
    }
}

/// A successful answer: `fields` and `"ok": true`.
pub fn ok(mut fields: Value) -> Value {
    if let Some(map) = fields.as_object_mut() {
        map.insert("ok".into(), Value::Bool(true));
    }
    fields
}

/// A refused request, and why.
pub fn error(why: impl Into<String>) -> Value {
    json!({ "ok": false, "error": why.into() })
}

pub fn vec3(v: Vec3) -> Value {
    json!([v.x, v.y, v.z])
}

pub fn ivec3(v: IVec3) -> Value {
    json!([v.x, v.y, v.z])
}

/// The way of the four that `look` goes most along, on the ground: north is -z, east +x.
pub fn cardinal(look: Vec3) -> &'static str {
    if look.x.abs() > look.z.abs() {
        if look.x > 0.0 {
            "east"
        } else {
            "west"
        }
    } else if look.z > 0.0 {
        "south"
    } else {
        "north"
    }
}

/// What `here` tells of `player`: its feet, eyes and look, the block it aims at within
/// `TARGET_REACH` (the first one it cannot walk through) with the face hit and the empty cell
/// before that face, its game mode and whether it flies.
pub fn player_view(chunks: &ChunkMap, player: &Player) -> Value {
    let feet = player.position - Vec3::Y * player.height / 2.0;
    let eyes = player.camera_transform.translation;
    let look = player.camera_transform.forward().as_vec3();
    let target = raycast_colliding_face(chunks, eyes, look, TARGET_REACH).map(|(at, _, face)| {
        let normal = face.to_ivec3();
        json!({
            "at": ivec3(at),
            "block": chunks.get_block(at).map(crate::network::names::agent_name),
            "face": ivec3(normal),
            "place": ivec3(at + normal),
        })
    });
    json!({
        "name": player.name,
        "feet": vec3(feet),
        "block": ivec3(feet.floor().as_ivec3()),
        "eyes": vec3(eyes),
        "look": vec3(look),
        "facing": cardinal(look),
        "target": target,
        "mode": player.game_mode.name(),
        "flying": player.is_flying,
    })
}

/// The mobs within `MOBS_REACH` of `player`, the nearest first, `MOBS_LISTED` at most.
pub fn mobs_near(player: &Player, mobs: &HashMap<MobId, ServerMob>) -> Value {
    mobs_around(mobs, player.position, MOBS_REACH, None, MOBS_LISTED)
}

/// Another player, for `here`: its name and where its feet are.
pub fn other_player(player: &Player) -> Value {
    let feet = player.position - Vec3::Y * player.height / 2.0;
    json!({ "name": player.name, "feet": vec3(feet) })
}

/// The answer to `blocks`: the box from `min` to `max`, the names of its blocks in `palette`
/// (air first), and `cells`, the index of each cell's block, -1 where the world is not loaded,
/// in the order of x, then z, then y (layer by layer from the bottom, as the saved maps).
pub fn read_blocks(chunks: &ChunkMap, a: [i32; 3], b: [i32; 3]) -> Value {
    let (a, b) = (IVec3::from_array(a), IVec3::from_array(b));
    let (min, max) = (a.min(b), a.max(b));
    let area = EditBox::new(min, max);
    let (size, volume) = (area.size(), area.volume());
    if volume > READ_CELLS {
        return error(format!("{volume} cells: read at most {READ_CELLS} at once"));
    }
    let mut palette = vec!["air".to_string()];
    let mut cells = Vec::with_capacity(volume as usize);
    for y in min.y..=max.y {
        for z in min.z..=max.z {
            for x in min.x..=max.x {
                let at = IVec3::new(x, y, z);
                if !chunks.is_chunk_loaded(global_block_to_chunk_pos(&at)) {
                    cells.push(-1);
                    continue;
                }
                let index = match chunks.get_block(at) {
                    None => 0,
                    Some(block) => {
                        let name = crate::network::names::agent_name(block);
                        match palette.iter().position(|known| *known == name) {
                            Some(index) => index,
                            None => {
                                palette.push(name);
                                palette.len() - 1
                            }
                        }
                    }
                };
                cells.push(index as i64);
            }
        }
    }
    ok(json!({
        "min": ivec3(min),
        "size": [size.x, size.y, size.z],
        "palette": palette,
        "cells": cells,
    }))
}

/// The edit of `build` in the world `chunks`: its `shapes`, then the cells of `cells` (`x, y, z,
/// p` each), with the blocks of `palette`; or why it is wrong.
pub fn cell_edit(
    chunks: &ChunkMap,
    palette: &[String],
    cells: &[i32],
    shapes: &[ShapeOrder],
) -> Result<CellEdit, String> {
    if !cells.len().is_multiple_of(4) {
        return Err("cells holds x, y, z and the index of a block for each cell".to_string());
    }
    if cells.len() / 4 > MAX_EDIT_CELLS as usize {
        return Err(format!(
            "{} cells: an edit puts at most {MAX_EDIT_CELLS}",
            cells.len() / 4
        ));
    }
    let blocks = palette
        .iter()
        .map(|name| match name.as_str() {
            "air" => Ok(None),
            name => {
                let block =
                    names::agent_block(name).map_err(|err| format!("palette {name}: {err}"))?;
                if may_put(&block) {
                    Ok(Some(block))
                } else {
                    Err(format!("palette {name}: an edit cannot lay this block"))
                }
            }
        })
        .collect::<Result<Vec<_>, String>>()?;
    let mut edit = CellEdit::default();
    shapes::draw(&mut edit, chunks, shapes)?;
    for cell in cells.as_chunks::<4>().0 {
        let block = usize::try_from(cell[3])
            .ok()
            .and_then(|index| blocks.get(index))
            .ok_or_else(|| format!("no block {} in a palette of {}", cell[3], blocks.len()))?;
        edit.put(IVec3::new(cell[0], cell[1], cell[2]), *block);
    }
    edit.complete();
    Ok(edit)
}

/// The answer to a build, an undo or a redo, from the last news of its edit, with `told`, what
/// the request tells of it besides.
pub fn edit_answer(news: &EditNews, told: Value) -> Value {
    match news {
        EditNews::Done {
            changed,
            undo,
            redo,
            ..
        } => {
            let mut answer = json!({ "changed": changed, "undo": undo, "redo": redo });
            if let (Some(answer), Value::Object(told)) = (answer.as_object_mut(), told) {
                answer.extend(told);
            }
            ok(answer)
        }
        news => error(chat_answer(news).unwrap_or_else(|| "the edit did not end".to_string())),
    }
}

/// Whether `say` may write under `name`: 1 to `SAY_NAME_CHARS` letters, digits, spaces, `_` or
/// `-`, and none of `taken` (the players', the server's), whatever the case: the agent never
/// speaks as someone else.
pub fn say_name_allowed<'a>(name: &str, mut taken: impl Iterator<Item = &'a str>) -> bool {
    let count = name.chars().count();
    (1..=SAY_NAME_CHARS).contains(&count)
        && name.trim() == name
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '_' | '-'))
        && !taken.any(|other| other.eq_ignore_ascii_case(name))
}

/// The name of an item as `/give` takes it.
pub fn item_name(id: ItemId) -> String {
    id.content_name()
        .map_or_else(|| format!("{id:?}"), str::to_string)
}

/// A stack as the answers write it: its item, and its count past one (`bread x12`).
pub fn stack_name(stack: &ItemStack) -> String {
    match stack.nb {
        1 => item_name(stack.item_id),
        nb => format!("{} x{nb}", item_name(stack.item_id)),
    }
}

/// What each slot of `player`'s inventory holds, by slot.
pub fn slots_of(player: &Player) -> BTreeMap<u32, String> {
    player
        .inventory
        .inner
        .iter()
        .map(|(slot, stack)| (*slot, stack_name(stack)))
        .collect()
}

/// The slots of the inventory, in the numbering of the inventory actions, told for the agent.
pub fn slot_layout() -> String {
    let range = |range: std::ops::Range<u32>| format!("{}-{}", range.start, range.end - 1);
    let small_grid: Vec<String> = (0..2)
        .flat_map(|row| (0..2).map(move |col| grid_slot(row, col).to_string()))
        .collect();
    let armour: Vec<String> = ArmourPiece::ALL
        .iter()
        .map(|piece| format!("{} {}", piece.slot(), piece.name().to_lowercase()))
        .collect();
    format!(
        "{} hotbar, {} backpack; {} crafting grid, {CRAFTING_GRID_SIZE} by {CRAFTING_GRID_SIZE} \
         row by row (the inventory's own 2 by 2 uses {}; 3 by 3 once a crafting table is opened); \
         {} an open chest, {} its second half when large; {} an open furnace (input, fuel, \
         output); armour {}; {ENGRAVING_SLOT} engraving table; {} anvil; {OFFHAND_SLOT} off \
         hand; accessories {BACK_SLOT} back, {ACTIVE_SLOT} active, {} passive",
        range(0..HOTBAR_SLOTS),
        range(HOTBAR_SLOTS..MAX_INVENTORY_SLOTS),
        range(CRAFTING_GRID_START..CRAFTING_GRID_START + CRAFTING_GRID_SIZE * CRAFTING_GRID_SIZE),
        small_grid.join(", "),
        range(chest_slots()),
        range(second_half_slots()),
        range(furnace_slots()),
        armour.join(", "),
        range(anvil_slots()),
        range(passive_slots()),
    )
}

/// The answer to `inventory`: the slot in hand and what it holds, the stack on the cursor, what
/// is open, and the slots that hold something, as `[slot, stack]`.
pub fn inventory_view(player: &Player) -> Value {
    let inventory = &player.inventory;
    let open = [
        ("crafting_table", inventory.open_table),
        ("chest", inventory.open_chest),
        ("furnace", inventory.open_furnace),
        ("engraving_table", inventory.open_engraver),
        ("anvil", inventory.open_anvil),
    ]
    .into_iter()
    .find_map(|(what, at)| at.map(|at| json!({ "what": what, "at": ivec3(at) })));
    let slots: Vec<Value> = slots_of(player)
        .into_iter()
        .map(|(slot, stack)| json!([slot, stack]))
        .collect();
    ok(json!({
        "selected": player.hotbar_slot,
        "in_hand": inventory.inner.get(&player.hotbar_slot).map(stack_name),
        "cursor": inventory.floating.as_ref().map(stack_name),
        "open": open,
        "mode": player.game_mode.name(),
        "slots": slots,
    }))
}

/// The answer to an `act`: the slots it changed (`[slot, before, after]`, null for empty), the
/// slot in hand, the stack left on the cursor, and what its steps met on the way.
pub fn act_answer(player: &Player, before: &BTreeMap<u32, String>, notes: Vec<String>) -> Value {
    let after = slots_of(player);
    let changed: Vec<Value> = before
        .keys()
        .chain(after.keys())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .filter(|slot| before.get(slot) != after.get(slot))
        .map(|slot| json!([slot, before.get(slot), after.get(slot)]))
        .collect();
    let inventory = &player.inventory;
    ok(json!({
        "changed": changed,
        "selected": player.hotbar_slot,
        "in_hand": inventory.inner.get(&player.hotbar_slot).map(stack_name),
        "cursor": inventory.floating.as_ref().map(stack_name),
        "notes": notes,
    }))
}
