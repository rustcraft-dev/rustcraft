//! Craft and smelt. A recipe larger than the grid of the inventory is crafted at a crafting
//! table: one within a few blocks, or one the body lays beside itself and picks up after. A
//! smelting goes in a furnace the body finds idle near it or lays down: it loads the count of
//! the input and of the fuel the plan chose (so that it never burns what the plan needs
//! later), waits for the furnace, takes out what it made, and picks the furnace up.

use bevy::math::{IVec3, Vec3};
use shared::players::inventory::{
    InventoryAction, FURNACE_FUEL_SLOT, FURNACE_INPUT_SLOT, FURNACE_OUTPUT_SLOT,
};
use shared::players::Player;
use shared::world::{furnace::COOK_TICKS, BlockId, ItemId, ItemType};
use shared::MAX_INVENTORY_SLOTS;

use super::{
    block_at, break_orders, centre, count, feet_cell, go_orders, hold, idle, in_reach, is_liquid,
    is_solid, niche_beside, overlaps, place_orders, slot_of, spot_beside, station_near,
    support_cells, tool_for, walk_near, ActionGate, Hold, Ticks, ACROSS,
};
use crate::agent::brain::memory::MemoryKind;
use crate::agent::brain::planner::recipe_view;
use crate::agent::brain::skill::{Skill, SkillCtx, Step};

/// How far around a body looks for a station it can use, in blocks.
const STATION_SIGHT: i32 = 5;
/// How long a body tries to lay a station, or to walk to it, in ticks.
pub(super) const STATION_TICKS: u32 = 20 * 10;
/// How long a body walks to the drops of a station it broke, in ticks.
const COLLECT_TICKS: u32 = 30;
/// How long it tries to break a station it laid, in ticks.
const PICK_UP_TICKS: u32 = 20 * 15;

/// A station a skill uses: found, or laid down by the body (which picks it up after).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Station {
    pub(super) at: IVec3,
    pub(super) laid: bool,
}

/// How long a body tries to lay a station in one cell before it tries another, in ticks.
const SPOT_TICKS: u32 = 20 * 3;

/// Where a body is in finding or laying a station.
#[derive(Debug, Clone, Default)]
pub(super) struct StationSearch {
    /// The cell it lays the station in, or digs a niche in for it.
    laying: Option<IVec3>,
    /// The ticks it has tried, in all and in this cell.
    ticks: Ticks,
    spot_ticks: Ticks,
    /// The cells it could not lay in.
    refused: Vec<IVec3>,
    /// A station the memory knows of that the body walks to, holding none to lay, and the
    /// ticks it has walked.
    walking_to: Option<IVec3>,
    walked: Ticks,
}

/// How far a body walks to a station it remembers rather than lay one, in blocks: the planner
/// counts on it when it is cheaper than making one (`planner::KNOWN_STATION_REACH`).
const KNOWN_STATION_REACH: f32 = super::super::planner::KNOWN_STATION_REACH as f32;
/// How long it walks to such a station, in ticks.
const KNOWN_STATION_TICKS: u32 = 20 * 60;
/// How far from a base a station is taken to be the base's: used there, never carried away.
const BASE_KEPT: f32 = 12.0;

/// Finds a station of `block` near the body, or lays one from the item `item`: the step to play
/// meanwhile, or the station once there. A cell the station will not go in after a while is
/// given up for another; with no room at all beside the body (a pit, a corridor of rock), it
/// digs a niche in the rock beside its feet and lays the station there.
pub(super) fn get_station(
    ctx: &SkillCtx,
    gate: &mut ActionGate,
    search: &mut StationSearch,
    usable: impl Fn(BlockId, IVec3) -> bool,
    item: ItemId,
) -> Result<Station, Step> {
    let Some(player) = ctx.player() else {
        return Err(Step::Failed("the body is not in the world".to_string()));
    };
    let chunks = &ctx.world_map.chunks;
    if let Some(cell) = search.laying {
        if block_at(chunks, cell).is_some_and(|block| usable(block, cell)) {
            search.laying = None;
            return Ok(Station {
                at: cell,
                laid: true,
            });
        }
    } else if let Some(at) = station_near(ctx, |block| block_is(item, block), STATION_SIGHT)
        .filter(|at| block_at(chunks, *at).is_some_and(|block| usable(block, *at)))
    {
        return Ok(Station { at, laid: false });
    }
    if search.walking_to.is_none() && search.ticks.tick() > STATION_TICKS {
        return Err(Step::Failed(format!(
            "no {} could be laid near the body (tried {:?})",
            item.name(),
            search.refused
        )));
    }
    let Some(slot) = slot_of(player, |held| held == item, |_| 0) else {
        return walk_to_known(ctx, player, search, &usable, item);
    };
    // a cell tried too long is given up
    if let Some(cell) = search.laying {
        if search.spot_ticks.tick() > SPOT_TICKS {
            search.refused.push(cell);
            search.laying = None;
        }
    }
    let cell = match search.laying {
        Some(cell) if block_at(chunks, cell).is_none() => cell,
        Some(cell) if !block_at(chunks, cell).is_some_and(|block| block_is(item, block)) => {
            // the niche under way
            let block = block_at(chunks, cell).unwrap_or(BlockId::Stone);
            let tool = tool_for(player, block).ok().flatten();
            return Err(Step::Orders(break_orders(player, cell, tool)));
        }
        _ => {
            search.spot_ticks.reset();
            match spot_beside(chunks, player, &search.refused)
                .or_else(|| niche_beside(chunks, player, &search.refused))
            {
                Some(cell) => {
                    search.laying = Some(cell);
                    return Err(idle());
                }
                None => {
                    // on a pillar or a ledge, with air all around: a floor laid beside the feet
                    // first, for the station to stand on
                    if let (Some(floor), Some(slot)) = (
                        floor_beside(chunks, player, &search.refused),
                        floor_block(player),
                    ) {
                        return Err(match hold(slot) {
                            Hold::Slot(slot) => Step::Orders(place_orders(player, floor, slot)),
                            Hold::Bring(action) => {
                                gate.sent();
                                Step::Actions(vec![action])
                            }
                        });
                    }
                    // hung on a vine or a thread over a drop: off it first, onto the ground
                    let feet = feet_cell(player);
                    let standing = support_cells(player)
                        .into_iter()
                        .any(|support| is_solid(chunks, support));
                    if !standing {
                        if let Some(open) =
                            ACROSS.into_iter().map(|step| feet + step).find(|cell| {
                                block_at(chunks, *cell).is_none()
                                    && block_at(chunks, *cell + IVec3::Y).is_none()
                            })
                        {
                            return Err(Step::Orders(go_orders(
                                centre(open) - Vec3::Y * 0.5,
                                None,
                            )));
                        }
                    }
                    return Err(Step::Failed(format!(
                        "no room beside the body for a {}",
                        item.name()
                    )));
                }
            }
        }
    };
    Err(match hold(slot) {
        Hold::Slot(slot) => Step::Orders(place_orders(player, cell, slot)),
        Hold::Bring(action) => {
            gate.sent();
            Step::Actions(vec![action])
        }
    })
}

/// A cell of air under a cell of air beside the feet of the body, against the block it stands
/// on: where a floor laid lets a station stand beside it on a pillar or a ledge.
fn floor_beside(
    chunks: &shared::world::ChunkMap,
    player: &Player,
    refused: &[IVec3],
) -> Option<IVec3> {
    let feet = feet_cell(player);
    support_cells(player)
        .into_iter()
        .filter(|support| is_solid(chunks, *support))
        .flat_map(|support| ACROSS.into_iter().map(move |step| support + step))
        .find(|floor| {
            let cell = *floor + IVec3::Y;
            cell.y == feet.y
                && !refused.contains(&cell)
                && block_at(chunks, cell).is_none()
                && block_at(chunks, *floor).is_none()
                && !is_liquid(chunks, *floor)
                && !overlaps(player, cell)
                && in_reach(player, *floor)
        })
}

/// A block held to lay as a floor: any full block of no use but to build with (the cobblestone
/// a pickaxe gives), the commonest first.
fn floor_block(player: &Player) -> Option<u32> {
    use shared::world::BlockHitbox;
    slot_of(
        player,
        |item| match item.get_default_type() {
            ItemType::Block(block) => {
                matches!(block.get_hitbox(), BlockHitbox::FullBlock)
                    && !block.is_usable()
                    && !block.is_watery()
                    && block != BlockId::Lava
                    && block.light_emission() == 0
            }
            _ => false,
        },
        |item| count(player, item) as i32,
    )
}

/// With no station of `item` held nor near, walks to the nearest one the memory knows of: the
/// station once in reach, carried away after (broken and picked up) unless it is a base's.
fn walk_to_known(
    ctx: &SkillCtx,
    player: &Player,
    search: &mut StationSearch,
    usable: &impl Fn(BlockId, IVec3) -> bool,
    item: ItemId,
) -> Result<Station, Step> {
    let chunks = &ctx.world_map.chunks;
    let feet = feet_cell(player);
    let fits = |at: IVec3| {
        block_at(chunks, at).is_some_and(|block| block_is(item, block) && usable(block, at))
    };
    if search.walking_to.is_none_or(|at| !fits(at)) {
        search.walked.reset();
        search.walking_to = ctx
            .memory
            .near(Some(MemoryKind::Station), feet, KNOWN_STATION_REACH)
            .into_iter()
            .map(|thing| thing.pos())
            .find(|at| fits(*at));
    }
    let Some(at) = search.walking_to else {
        return Err(Step::Failed(format!("no {} held to lay", item.name())));
    };
    if in_reach(player, at) {
        return Ok(Station {
            at,
            laid: !based(ctx, at),
        });
    }
    if search.walked.tick() > KNOWN_STATION_TICKS {
        return Err(Step::Failed(format!(
            "the {} remembered at {at} is out of reach",
            item.name()
        )));
    }
    Err(Step::Orders(go_orders(
        walk_near(player, at).unwrap_or(player.position),
        None,
    )))
}

/// Whether the station at `at` is a base's: used there, never carried away.
fn based(ctx: &SkillCtx, at: IVec3) -> bool {
    !ctx.memory
        .near(Some(MemoryKind::Base), at, BASE_KEPT)
        .is_empty()
}

/// Whether `block` is the block the item `item` lays, or a block of its kind (a lit furnace for
/// a furnace).
fn block_is(item: ItemId, block: BlockId) -> bool {
    match item.get_default_type() {
        ItemType::Block(laid) if laid == block => true,
        ItemType::Block(laid) if laid.is_furnace() => block.is_furnace(),
        _ => false,
    }
}

/// Breaks the station `station` laid by the body and walks to its drop: `None` once done.
pub(super) fn pick_up(ctx: &SkillCtx, station: Station, ticks: &mut Ticks) -> Option<Step> {
    if !station.laid {
        return None;
    }
    let player = ctx.player()?;
    let block = block_at(&ctx.world_map.chunks, station.at);
    let elapsed = ticks.tick();
    match block {
        Some(block) if elapsed <= PICK_UP_TICKS => {
            // a station no tool held breaks stays where it is
            let slot = tool_for(player, block).ok()?;
            // a full inventory would leave its drop on the ground for good: rock dug out is
            // thrown first, just before the blow, so that the station's drop comes back first
            let full =
                (0..MAX_INVENTORY_SLOTS).all(|slot| player.inventory.inner.contains_key(&slot));
            if full {
                if let Some(junk) = super::home::junk_slots(player, &|_| false).first() {
                    return Some(Step::Actions(vec![InventoryAction::DropSlot {
                        slot: *junk,
                        all: true,
                    }]));
                }
            }
            Some(Step::Orders(break_orders(player, station.at, slot)))
        }
        Some(_) => None,
        None if elapsed <= PICK_UP_TICKS + COLLECT_TICKS => Some(Step::Orders(go_orders(
            centre(station.at) - Vec3::Y * 0.5,
            None,
        ))),
        None => None,
    }
}

/// Where a craft is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CraftPhase {
    Station,
    Craft,
    Check,
    PickUp,
}

/// Crafts `recipe` `times` times, at a crafting table if `table`.
pub struct Craft {
    recipe: u16,
    times: u32,
    table: bool,
    phase: CraftPhase,
    station: Option<Station>,
    search: StationSearch,
    before: Option<u32>,
    ticks: Ticks,
    gate: ActionGate,
}

impl Craft {
    pub fn new(recipe: u16, times: u32, table: bool) -> Self {
        Self {
            recipe,
            times: times.max(1),
            table,
            phase: CraftPhase::Station,
            station: None,
            search: StationSearch::default(),
            before: None,
            ticks: Ticks::default(),
            gate: ActionGate::default(),
        }
    }

    fn output(&self) -> Option<ItemId> {
        recipe_view(self.recipe).map(|recipe| recipe.output.item_id)
    }
}

impl Skill for Craft {
    fn name(&self) -> String {
        "craft".to_string()
    }

    fn tick(&mut self, ctx: &SkillCtx) -> Step {
        let Some(player) = ctx.player() else {
            return Step::Failed("the body is not in the world".to_string());
        };
        if player.is_dead() {
            return Step::Failed("the body died".to_string());
        }
        let Some(output) = self.output() else {
            return Step::Failed("the recipe is no longer in the content".to_string());
        };
        if !self.gate.ready(ctx) {
            return idle();
        }
        let before = *self.before.get_or_insert(count(player, output));
        match self.phase {
            CraftPhase::Station => {
                if !self.table {
                    self.phase = CraftPhase::Craft;
                    return idle();
                }
                match get_station(
                    ctx,
                    &mut self.gate,
                    &mut self.search,
                    |block, _| block == BlockId::CraftingTable,
                    ItemId::CraftingTable,
                ) {
                    Ok(station) => {
                        self.station = Some(station);
                        self.phase = CraftPhase::Craft;
                        self.ticks.reset();
                        idle()
                    }
                    Err(step) => step,
                }
            }
            CraftPhase::Craft => {
                let mut actions = Vec::new();
                if let Some(station) = self.station {
                    if !in_reach(player, station.at) {
                        if self.ticks.tick() > STATION_TICKS {
                            return Step::Failed("the crafting table is out of reach".to_string());
                        }
                        return Step::Orders(go_orders(
                            walk_near(player, station.at).unwrap_or(player.position),
                            None,
                        ));
                    }
                    actions.push(InventoryAction::OpenCraftingTable(station.at));
                }
                actions.extend([
                    InventoryAction::FillCraftingGrid {
                        recipe: self.recipe,
                        times: self.times,
                    },
                    InventoryAction::CraftAll,
                    InventoryAction::Close,
                ]);
                self.phase = CraftPhase::Check;
                self.gate.sent();
                Step::Actions(actions)
            }
            CraftPhase::Check => {
                if count(player, output) <= before {
                    return Step::Failed(format!(
                        "crafting {} gave nothing: an ingredient is missing",
                        output.name()
                    ));
                }
                self.phase = CraftPhase::PickUp;
                self.ticks.reset();
                idle()
            }
            CraftPhase::PickUp => match self
                .station
                .and_then(|station| pick_up(ctx, station, &mut self.ticks))
            {
                Some(step) => step,
                None => Step::Done,
            },
        }
    }

    fn progress(&self) -> String {
        let name = self
            .output()
            .map_or_else(|| "?".to_string(), |item| item.name());
        match self.phase {
            CraftPhase::Station => format!("crafting {name}: a crafting table"),
            CraftPhase::Craft | CraftPhase::Check => format!("crafting {name} x{}", self.times),
            CraftPhase::PickUp => format!("crafted {name}: picking up the table"),
        }
    }

    fn tidying(&self) -> bool {
        // the craft made, the table it laid still to pick back up
        matches!(
            self.phase,
            CraftPhase::Craft | CraftPhase::Check | CraftPhase::PickUp
        ) && self.station.is_some_and(|station| station.laid)
    }
}

/// Where a smelting is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SmeltPhase {
    Station,
    Load,
    Cook,
    Unload,
    Check,
    PickUp,
}

/// Smelts `count` of `input` into `output` in a furnace, burning `fuel_count` of `fuel`.
pub struct Smelt {
    input: ItemId,
    output: ItemId,
    count: u32,
    fuel: ItemId,
    fuel_count: u32,
    phase: SmeltPhase,
    station: Option<Station>,
    search: StationSearch,
    before: Option<u32>,
    ticks: Ticks,
    gate: ActionGate,
    /// What the furnace has made, for the progress.
    made: u32,
}

impl Smelt {
    pub fn new(input: ItemId, output: ItemId, count: u32, fuel: ItemId, fuel_count: u32) -> Self {
        Self {
            input,
            output,
            count,
            fuel,
            fuel_count,
            phase: SmeltPhase::Station,
            station: None,
            search: StationSearch::default(),
            before: None,
            ticks: Ticks::default(),
            gate: ActionGate::default(),
            made: 0,
        }
    }
}

/// The actions that put `count` of `item` from the slots of the inventory into the slot `into`
/// of an open block: each stack taken on the cursor, laid one by one, the rest put back.
pub(super) fn load(
    player: &shared::players::Player,
    item: ItemId,
    mut count: u32,
    into: u32,
) -> Vec<InventoryAction> {
    let mut actions = Vec::new();
    for slot in 0..MAX_INVENTORY_SLOTS {
        if count == 0 {
            break;
        }
        let Some(stack) = player.inventory.inner.get(&slot) else {
            continue;
        };
        if stack.item_id != item {
            continue;
        }
        let laid = stack.nb.min(count);
        actions.push(InventoryAction::LeftClickSlot(slot));
        actions.extend(std::iter::repeat_n(
            InventoryAction::RightClickSlot(into),
            laid as usize,
        ));
        actions.push(InventoryAction::LeftClickSlot(slot));
        count -= laid;
    }
    actions
}

impl Skill for Smelt {
    fn name(&self) -> String {
        "smelt".to_string()
    }

    fn tick(&mut self, ctx: &SkillCtx) -> Step {
        let Some(player) = ctx.player() else {
            return Step::Failed("the body is not in the world".to_string());
        };
        if player.is_dead() {
            return Step::Failed("the body died".to_string());
        }
        if !self.gate.ready(ctx) {
            return idle();
        }
        let before = *self.before.get_or_insert(count(player, self.output));
        let chunks = &ctx.world_map.chunks;
        match self.phase {
            SmeltPhase::Station => {
                let output = self.output;
                match get_station(
                    ctx,
                    &mut self.gate,
                    &mut self.search,
                    // an idle furnace, or one whose output is what is made here
                    |block, at| {
                        block.is_furnace()
                            && chunks.furnace(at).is_none_or(|furnace| {
                                furnace.input.is_none()
                                    && furnace.output.is_none_or(|out| out.item_id == output)
                            })
                    },
                    ItemId::Furnace,
                ) {
                    Ok(station) => {
                        self.station = Some(station);
                        self.phase = SmeltPhase::Load;
                        self.ticks.reset();
                        idle()
                    }
                    Err(step) => step,
                }
            }
            SmeltPhase::Load => {
                let Some(station) = self.station else {
                    return Step::Failed("no furnace".to_string());
                };
                if !in_reach(player, station.at) {
                    if self.ticks.tick() > STATION_TICKS {
                        return Step::Failed("the furnace is out of reach".to_string());
                    }
                    return Step::Orders(go_orders(
                        walk_near(player, station.at).unwrap_or(player.position),
                        None,
                    ));
                }
                if super::count(player, self.input) < self.count {
                    return Step::Failed(format!(
                        "fewer than {} {} held",
                        self.count,
                        self.input.name()
                    ));
                }
                if super::count(player, self.fuel) < self.fuel_count {
                    return Step::Failed(format!(
                        "fewer than {} {} held",
                        self.fuel_count,
                        self.fuel.name()
                    ));
                }
                let mut actions = vec![InventoryAction::OpenFurnace(station.at)];
                actions.extend(load(player, self.input, self.count, FURNACE_INPUT_SLOT));
                actions.extend(load(player, self.fuel, self.fuel_count, FURNACE_FUEL_SLOT));
                actions.push(InventoryAction::Close);
                self.phase = SmeltPhase::Cook;
                self.ticks.reset();
                self.gate.sent();
                Step::Actions(actions)
            }
            SmeltPhase::Cook => {
                let Some(station) = self.station else {
                    return Step::Failed("no furnace".to_string());
                };
                let furnace = chunks.furnace(station.at);
                self.made = furnace
                    .and_then(|furnace| furnace.output)
                    .filter(|out| out.item_id == self.output)
                    .map_or(0, |out| out.nb);
                let out_of_work = furnace.is_none_or(|furnace| {
                    furnace.input.is_none() || (!furnace.is_lit() && furnace.fuel.is_none())
                });
                let late = self.ticks.tick() > u32::from(COOK_TICKS) * (self.count + 2);
                if self.made >= self.count || out_of_work || late {
                    self.phase = SmeltPhase::Unload;
                    self.ticks.reset();
                }
                // the body waits by the furnace
                idle()
            }
            SmeltPhase::Unload => {
                let Some(station) = self.station else {
                    return Step::Failed("no furnace".to_string());
                };
                if !in_reach(player, station.at) {
                    if self.ticks.tick() > STATION_TICKS {
                        return Step::Failed("the furnace is out of reach".to_string());
                    }
                    return Step::Orders(go_orders(
                        walk_near(player, station.at).unwrap_or(player.position),
                        None,
                    ));
                }
                self.phase = SmeltPhase::Check;
                self.gate.sent();
                Step::Actions(vec![
                    InventoryAction::OpenFurnace(station.at),
                    InventoryAction::QuickMoveSlot(FURNACE_OUTPUT_SLOT),
                    InventoryAction::QuickMoveSlot(FURNACE_INPUT_SLOT),
                    InventoryAction::QuickMoveSlot(FURNACE_FUEL_SLOT),
                    InventoryAction::Close,
                ])
            }
            SmeltPhase::Check => {
                if count(player, self.output) <= before {
                    return Step::Failed(format!(
                        "the furnace made no {}: out of fuel, or the input does not smelt",
                        self.output.name()
                    ));
                }
                self.phase = SmeltPhase::PickUp;
                self.ticks.reset();
                idle()
            }
            SmeltPhase::PickUp => match self
                .station
                .and_then(|station| pick_up(ctx, station, &mut self.ticks))
            {
                Some(step) => step,
                None => Step::Done,
            },
        }
    }

    fn progress(&self) -> String {
        match self.phase {
            SmeltPhase::Station => format!("smelting {}: a furnace", self.output.name()),
            SmeltPhase::Cook => format!(
                "smelting {} {}/{}",
                self.output.name(),
                self.made,
                self.count
            ),
            _ => format!("smelting {} x{}", self.output.name(), self.count),
        }
    }

    fn tidying(&self) -> bool {
        // what was smelt taken out, the furnace it laid still to pick back up
        matches!(
            self.phase,
            SmeltPhase::Unload | SmeltPhase::Check | SmeltPhase::PickUp
        ) && self.station.is_some_and(|station| station.laid)
    }
}
