//! The skills of survival: gather (fell a tree, dig, mine), craft and smelt, hunt and eat, go
//! down a staircase and back up, mine in branches, explore a cave, shelter for the night, go
//! home and store. Each one implements [`Skill`](super::skill::Skill): it reads the world again
//! at every tick, keeps only where it is in its task, and so picks up where it was after an
//! interruption. Each one drives the pilot of the bots (`BotOrders`) under the rules of every
//! player: reach, break time, a tool its block asks.
//!
//! The rules of safety live here, shared by all: a body never breaks the block under its feet,
//! never opens a cell onto lava or water, and sees only the blocks open to the air (no sight
//! through walls).

pub mod boss;
pub mod breed;
pub mod brew;
pub mod cave;
pub mod craft;
pub mod farm;
pub mod gather;
pub mod home;
pub mod hunt;
pub mod lair;
pub mod stairs;
pub mod trade;

#[cfg(test)]
pub(crate) mod tests;
#[cfg(test)]
mod trials;

use bevy::math::{IVec3, Vec3};
use shared::players::inventory::InventoryAction;
use shared::players::Player;
use shared::world::{BlockHitbox, BlockId, BlockTransparency, ChunkMap, ItemId, ItemType};
use shared::HOTBAR_SLOTS;

use super::skill::{SkillCtx, Step};
pub(crate) use crate::bots::{centre, is_solid};
use crate::bots::{BotOrders, BLOCK_REACH};

/// How near to the eyes a block must be for a body to stop walking and work on it: a little
/// within its reach.
pub const WORK_REACH: f32 = BLOCK_REACH - 0.5;
/// How far a body looks around for a block or a mob, in blocks.
pub const SIGHT: i32 = 24;
/// The six faces of a cell.
pub use shared::world::SIX_OFFSETS as FACES;
/// The four directions along the ground.
pub const ACROSS: [IVec3; 4] = [IVec3::X, IVec3::Z, IVec3::NEG_X, IVec3::NEG_Z];

/// The feet of a player.
pub fn feet(player: &Player) -> Vec3 {
    player.position - Vec3::Y * player.height / 2.0
}

/// The cell a player stands in.
pub fn feet_cell(player: &Player) -> IVec3 {
    (feet(player) + Vec3::Y * 0.01).floor().as_ivec3()
}

/// The cells under the box of a player: those it may stand on, at an edge on two or four of
/// them. A body never breaks one.
pub fn support_cells(player: &Player) -> Vec<IVec3> {
    let feet = feet(player);
    // a box touching a cell without overlapping it does not stand on it
    let half = player.width / 2.0 - 0.02;
    let mut cells: Vec<IVec3> = [(-half, -half), (-half, half), (half, -half), (half, half)]
        .into_iter()
        .map(|(dx, dz)| (feet + Vec3::new(dx, -0.05, dz)).floor().as_ivec3())
        .collect();
    cells.sort_by_key(|cell| (cell.x, cell.y, cell.z));
    cells.dedup();
    cells
}

/// The block in `cell`, if any.
pub fn block_at(chunks: &ChunkMap, cell: IVec3) -> Option<BlockId> {
    chunks.get_block(cell).map(|block| block.id)
}

/// Whether `cell` holds a liquid: water, lava, any block the content draws as one.
pub fn is_liquid(chunks: &ChunkMap, cell: IVec3) -> bool {
    block_at(chunks, cell).is_some_and(|block| block.get_visibility() == BlockTransparency::Liquid)
}

/// Whether a body may walk through `cell`: nothing to bump into, and no liquid.
pub fn is_open(chunks: &ChunkMap, cell: IVec3) -> bool {
    !is_solid(chunks, cell) && !is_liquid(chunks, cell)
}

/// Whether breaking `cell` would open it onto a liquid: a face of it touches water or lava.
pub fn opens_onto_danger(chunks: &ChunkMap, cell: IVec3) -> bool {
    FACES.iter().any(|face| is_liquid(chunks, cell + *face))
}

/// Whether a block may be seen by a body: one of its faces is open to the air (the honest rule:
/// no sight through walls).
pub fn is_exposed(chunks: &ChunkMap, cell: IVec3) -> bool {
    FACES.iter().any(|face| !is_solid(chunks, cell + *face))
}

/// The cells within `radius` of `from` (a cube, the nearest first) whose block `wanted` takes
/// and that are open to the air.
pub fn seen_blocks(
    chunks: &ChunkMap,
    from: IVec3,
    radius: i32,
    wanted: impl Fn(BlockId) -> bool,
) -> Vec<IVec3> {
    let mut found = Vec::new();
    for dx in -radius..=radius {
        for dy in -radius..=radius {
            for dz in -radius..=radius {
                let cell = from + IVec3::new(dx, dy, dz);
                if block_at(chunks, cell).is_some_and(&wanted) && is_exposed(chunks, cell) {
                    found.push(cell);
                }
            }
        }
    }
    found.sort_by_key(|cell| (*cell - from).length_squared());
    found
}

/// How many of `item` the slots of the inventory hold.
pub fn count(player: &Player, item: ItemId) -> u32 {
    shared::world::trade::held_count(&player.inventory, item)
}

/// The slot of the inventory holding the item `wanted` takes, the hotbar first; the best by
/// `rank` (the highest) among them.
pub fn slot_of(
    player: &Player,
    wanted: impl Fn(ItemId) -> bool,
    rank: impl Fn(ItemId) -> i32,
) -> Option<u32> {
    (0..shared::MAX_INVENTORY_SLOTS)
        .filter_map(|slot| player.inventory.inner.get(&slot).map(|stack| (slot, stack)))
        .filter(|(_, stack)| wanted(stack.item_id))
        .max_by_key(|(slot, stack)| (rank(stack.item_id), *slot < HOTBAR_SLOTS, -(*slot as i32)))
        .map(|(slot, _)| slot)
}

/// What a body does to hold the item of slot `slot`: the hotbar slot to hold, or the action that
/// brings it from the backpack into the hotbar first (into the hotbar slot it holds, or the last
/// one).
pub enum Hold {
    Slot(u32),
    Bring(InventoryAction),
}

/// How a body holds the item of `slot`.
pub fn hold(slot: u32) -> Hold {
    if slot < HOTBAR_SLOTS {
        Hold::Slot(slot)
    } else {
        Hold::Bring(InventoryAction::SwapWithHotbar {
            slot,
            hotbar: HOTBAR_SLOTS - 1,
        })
    }
}

/// The hotbar slot of the item of `slot`, or the step that brings it to the hotbar.
pub fn in_hand(gate: &mut ActionGate, slot: u32) -> Result<u32, Step> {
    match hold(slot) {
        Hold::Slot(slot) => Ok(slot),
        Hold::Bring(action) => {
            gate.sent();
            Err(Step::Actions(vec![action]))
        }
    }
}

/// The best tool held to break `block`: one that harvests it if it asks for one (`None` if no
/// tool held does), the fastest of its kind otherwise, or an empty hand.
pub fn tool_for(player: &Player, block: BlockId) -> Result<Option<u32>, String> {
    let speed = |item: ItemId| {
        item.tool()
            .filter(|tool| block.is_mined_faster_by(tool.kind))
            .map_or(0, |tool| i32::from(tool.speed))
    };
    match block.get_required_tool() {
        Some(required) => slot_of(
            player,
            |item| super::planner::tool_reaches(item, required),
            speed,
        )
        .map(Some)
        .ok_or_else(|| {
            format!(
                "no tool held harvests {}: it asks a {:?} of level {}",
                block.name().unwrap_or("?"),
                required.kind,
                required.level
            )
        }),
        None => Ok(slot_of(player, |item| speed(item) > 0, speed)),
    }
}

/// The damage a body deals in a second striking with `item`, a full blow each time its weapon
/// is recharged (a bot holds the button: a held button swings at each full recharge). A heavy
/// axe that strikes hard but slowly may deal less than a quick sword.
pub fn damage_per_second(item: ItemId) -> f32 {
    use shared::players::melee::WeaponClass;
    let recharge = WeaponClass::of(Some(item)).recharge_ms() as f32;
    item.attack_damage() as f32 * 1000.0 / recharge
}

/// What a bare hand deals in a second: an item that does no better is no weapon.
pub fn hand_per_second() -> f32 {
    // a block in hand strikes as the hand does
    damage_per_second(ItemId::Dirt)
}

/// The best weapon held: the item that deals the most damage in a second.
pub fn weapon(player: &Player) -> Option<u32> {
    let hand = hand_per_second();
    slot_of(
        player,
        |item| damage_per_second(item) > hand,
        // in hundredths, to rank them
        |item| (damage_per_second(item) * 100.0) as i32,
    )
}

/// A block held that a body can lay to fill a hole or close a wall: a plain solid block of the
/// rock or the ground, the commonest first.
pub fn filler(player: &Player) -> Option<u32> {
    slot_of(
        player,
        |item| match item.get_default_type() {
            ItemType::Block(block) => {
                matches!(block.get_hitbox(), BlockHitbox::FullBlock)
                    && block.get_required_tool().is_none_or(|tool| tool.level == 0)
                    && !block.is_usable()
                    && block
                        .get_drop_table()
                        .iter()
                        .all(|(_, drop, _)| *drop == item)
                    && block.get_hardness().is_some_and(|hardness| hardness > 0.0)
            }
            _ => false,
        },
        |item| count(player, item) as i32,
    )
}

/// The orders that break `cell` holding `slot`: the body walks next to it if it is out of reach.
pub fn break_orders(player: &Player, cell: IVec3, slot: Option<u32>) -> BotOrders {
    BotOrders {
        mine: Some(cell),
        goal: walk_near(player, cell),
        slot,
        ..Default::default()
    }
}

/// The orders that lay the block of `slot` in `cell`.
pub fn place_orders(player: &Player, cell: IVec3, slot: u32) -> BotOrders {
    BotOrders {
        place: Some(cell),
        goal: walk_near(player, cell),
        slot: Some(slot),
        ..Default::default()
    }
}

/// The step that lays the block of `slot` in `cell`, brought to the hotbar first.
pub fn place_held(player: &Player, gate: &mut ActionGate, cell: IVec3, slot: u32) -> Step {
    match in_hand(gate, slot) {
        Ok(slot) => Step::Orders(place_orders(player, cell, slot)),
        Err(step) => step,
    }
}

/// Where to walk to work on `cell`: beside it when it is out of reach, nowhere otherwise.
pub fn walk_near(player: &Player, cell: IVec3) -> Option<Vec3> {
    let at = centre(cell);
    (player.standing_eyes().distance(at) > WORK_REACH).then(|| at - Vec3::Y * 0.5)
}

/// Whether the body stands in reach of `cell`.
pub fn in_reach(player: &Player, cell: IVec3) -> bool {
    player.standing_eyes().distance(centre(cell)) <= WORK_REACH
}

/// The orders of a body that walks to `to`.
pub fn go_orders(to: Vec3, slot: Option<u32>) -> BotOrders {
    BotOrders {
        goal: Some(to),
        slot,
        ..Default::default()
    }
}

/// The cells around the feet of a body a station may go in, the nearest after those two steps
/// away (out of the way of its feet).
const AROUND: [IVec3; 12] = [
    IVec3::new(2, 0, 0),
    IVec3::new(-2, 0, 0),
    IVec3::new(0, 0, 2),
    IVec3::new(0, 0, -2),
    IVec3::new(1, 0, 1),
    IVec3::new(-1, 0, 1),
    IVec3::new(1, 0, -1),
    IVec3::new(-1, 0, -1),
    IVec3::new(1, 0, 0),
    IVec3::new(-1, 0, 0),
    IVec3::new(0, 0, 1),
    IVec3::new(0, 0, -1),
];

/// Whether the box of `player` overlaps `cell`: a block cannot be laid there.
pub fn overlaps(player: &Player, cell: IVec3) -> bool {
    let feet = feet(player);
    let half = player.width / 2.0;
    let low = cell.as_vec3();
    feet.x + half > low.x
        && feet.x - half < low.x + 1.0
        && feet.z + half > low.z
        && feet.z - half < low.z + 1.0
        && feet.y < low.y + 1.0
        && feet.y + player.height > low.y
}

/// An empty cell beside the body, on solid ground, clear of its box, in its reach, with a face
/// its eyes see to lay a block against, and not in `refused`: to lay a station in.
pub fn spot_beside(chunks: &ChunkMap, player: &Player, refused: &[IVec3]) -> Option<IVec3> {
    let at = feet_cell(player);
    let eyes = player.standing_eyes();
    AROUND.into_iter().map(|step| at + step).find(|cell| {
        !refused.contains(cell)
            && block_at(chunks, *cell).is_none()
            && is_solid(chunks, *cell - IVec3::Y)
            && !is_liquid(chunks, *cell - IVec3::Y)
            && !overlaps(player, *cell)
            && in_reach(player, *cell)
            && crate::bots::sees_a_face_to_lay(chunks, *cell, eyes, None)
    })
}

/// A cell of rock beside the feet of the body to dig a niche in for a station, when no cell
/// beside it is empty: solid, on solid ground, not opening onto a liquid, and not in `refused`.
pub fn niche_beside(chunks: &ChunkMap, player: &Player, refused: &[IVec3]) -> Option<IVec3> {
    let at = feet_cell(player);
    let support = support_cells(player);
    ACROSS
        .into_iter()
        .chain(ACROSS.into_iter().map(|step| step + IVec3::Y))
        .map(|step| at + step)
        .find(|cell| {
            !refused.contains(cell)
                && is_solid(chunks, *cell)
                && !support.contains(cell)
                && is_solid(chunks, *cell - IVec3::Y)
                && !opens_onto_danger(chunks, *cell)
                && block_at(chunks, *cell).is_some_and(|block| {
                    block.get_hardness().is_some_and(|hardness| hardness >= 0.0)
                        && !block.is_usable()
                })
        })
}

/// The nearest block of `block` within `radius` of the body, open to the air: a station laid by
/// a body.
pub fn station_near(ctx: &SkillCtx, block: impl Fn(BlockId) -> bool, radius: i32) -> Option<IVec3> {
    let player = ctx.player();
    let from = feet_cell(player);
    seen_blocks(&ctx.world_map.chunks, from, radius, block)
        .into_iter()
        .next()
}

/// A counter of ticks for the timeouts of a skill, which counts the ticks it played.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ticks(pub u32);

impl Ticks {
    pub fn tick(&mut self) -> u32 {
        self.0 += 1;
        self.0
    }

    pub fn reset(&mut self) {
        self.0 = 0;
    }

    /// The step that brings `player` in reach of `at`, none once there; a failure that names
    /// `what` past `most` ticks.
    pub fn approach(&mut self, player: &Player, at: IVec3, most: u32, what: &str) -> Option<Step> {
        if in_reach(player, at) {
            return None;
        }
        if self.tick() > most {
            return Some(Step::Failed(format!("{what} is out of reach")));
        }
        let to = walk_near(player, at).unwrap_or(player.position);
        Some(Step::Orders(go_orders(to, None)))
    }
}

/// Waits for the inventory actions a skill sent to be played before it reads the inventory
/// again: they go with the next inputs of the pilot, a few each, and the server plays them
/// a tick later.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ActionGate {
    settle: u8,
    /// The ticks it has waited for the pilot to send the actions.
    waited: u16,
}

/// The ticks a body waits once its actions are all sent.
const SETTLE_TICKS: u8 = 2;
/// The most ticks a body waits for its pilot to send its actions: past them it goes on, and the
/// skill finds out from the inventory what was done, rather than waiting for good.
const MOST_WAITED: u16 = 200;

impl ActionGate {
    /// The actions were just handed to the brain.
    pub fn sent(&mut self) {
        self.settle = SETTLE_TICKS;
        self.waited = 0;
    }

    /// Whether the actions sent are played, and the inventory can be read again.
    pub fn ready(&mut self, ctx: &SkillCtx) -> bool {
        if ctx.world_map.bots.has_actions(ctx.id) && self.waited < MOST_WAITED {
            self.waited += 1;
            self.settle = SETTLE_TICKS;
            return false;
        }
        if self.settle > 0 {
            self.settle -= 1;
            return false;
        }
        true
    }
}

/// The orders of a body that stands still.
pub fn idle() -> super::skill::Step {
    super::skill::Step::Orders(BotOrders::default())
}
