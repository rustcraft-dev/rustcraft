//! `body_build`: a body plays a plan of construction, block after block, under the rules of a
//! player. The plan is written in the language of shapes of `build` (`super::super::shapes`);
//! a foreman compiles its cells into moves: the blocks in the way broken first, from the top
//! down, then each block laid against one already there (from the bottom up, the nearest to the
//! last one first, so that the body walks little between its places of work), and a pillar of
//! scaffolding raised under the body for what is too high to reach from the ground, then taken
//! down. Everything is checked before the first move: the blocks are known and can be laid by
//! hand, their cells are free, every block has something to be laid against, and, in survival,
//! the inventory holds what it takes (else the answer lists what is missing).

use std::collections::{HashMap, HashSet};

use bevy::math::{IVec3, Vec3};
use shared::players::blocks::{lays_turned_as, side_placed_from};
use shared::players::inventory::InventoryAction;
use shared::players::Player;
use shared::world::{BlockData, BlockHitbox, BlockId, ChunkMap, ItemId};
use shared::{HOTBAR_SLOTS, TICKS_PER_SECOND};

use super::skill::{Skill, SkillCtx, Step};
use crate::agent::shapes::{self, ShapeOrder};
use crate::bots::{BotOrders, BLOCK_REACH};
use crate::world_edit::CellEdit;

/// The most cells a plan of a body holds.
pub const MOST_BUILD_CELLS: usize = 4096;
/// How high above the ground under it a block is laid without scaffolding, in blocks.
const REACH_UP: i32 = 3;
/// How near to the eyes a cell must be to be laid or broken without walking, in blocks.
const WORK_REACH: f32 = BLOCK_REACH - 0.5;
/// How long one move may take before the build fails, in seconds.
const MOVE_SECONDS: u32 = 30;
/// The slot of the hotbar the body takes the blocks of the plan in, when none holds them.
const BUILD_SLOT: u32 = HOTBAR_SLOTS - 1;
/// The most cells an answer lists.
const LISTED: usize = 8;

/// A move of the body in a build.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Move {
    /// Lays `block` in `cell`; a block of scaffolding is laid under the body as it jumps.
    Lay {
        cell: IVec3,
        block: BlockId,
        scaffold: bool,
    },
    /// Breaks the block of `cell`; a block of scaffolding is the one under the body.
    Remove { cell: IVec3, scaffold: bool },
}

impl Move {
    pub fn cell(&self) -> IVec3 {
        match *self {
            Self::Lay { cell, .. } | Self::Remove { cell, .. } => cell,
        }
    }

    fn is_scaffold(&self) -> bool {
        match *self {
            Self::Lay { scaffold, .. } | Self::Remove { scaffold, .. } => scaffold,
        }
    }
}

/// The cells of the plan `shapes` in the world `chunks`: what each holds once built, none for
/// air.
pub fn cells_of(
    chunks: &ChunkMap,
    shapes: &[ShapeOrder],
) -> Result<Vec<(IVec3, Option<BlockId>)>, String> {
    Ok(turned_cells_of(chunks, shapes)?
        .into_iter()
        .map(|(cell, block)| (cell, block.map(|block| block.id)))
        .collect())
}

/// The cells of the plan `shapes` in the world `chunks`: what each holds once built, turned as
/// the plan turns it (`name@side`), none for air.
pub fn turned_cells_of(
    chunks: &ChunkMap,
    shapes: &[ShapeOrder],
) -> Result<Vec<(IVec3, Option<BlockData>)>, String> {
    let mut edit = CellEdit::default();
    shapes::draw(&mut edit, chunks, shapes)?;
    let cells: Vec<_> = edit.cells().collect();
    if cells.len() > MOST_BUILD_CELLS {
        return Err(format!(
            "the plan holds {} cells: a body builds {MOST_BUILD_CELLS} at most at once, \
             build it in parts",
            cells.len()
        ));
    }
    Ok(cells)
}

fn is_solid(chunks: &ChunkMap, cell: IVec3) -> bool {
    chunks
        .get_block(cell)
        .is_some_and(|block| !matches!(block.id.get_hitbox(), BlockHitbox::None))
}

/// Whether a block may be laid in `cell`: it is empty, or holds what gives way to a block.
fn is_free(chunks: &ChunkMap, cell: IVec3) -> bool {
    chunks
        .get_block(cell)
        .is_none_or(|block| block.id.is_replaceable())
}

/// The item a body holds to lay `block`.
pub fn item_of(block: BlockId) -> Option<ItemId> {
    block.picked_item()
}

fn list(cells: &[IVec3]) -> String {
    let shown: Vec<String> = cells
        .iter()
        .take(LISTED)
        .map(|cell| format!("[{}, {}, {}]", cell.x, cell.y, cell.z))
        .collect();
    let more = cells.len().saturating_sub(LISTED);
    match more {
        0 => shown.join(", "),
        more => format!("{} and {more} more", shown.join(", ")),
    }
}

/// The world top under `cell` (the highest solid block of its column at or under it), if any
/// within `depth` blocks.
fn ground_under(chunks: &ChunkMap, cell: IVec3, depth: i32) -> Option<i32> {
    (1..=depth)
        .map(|down| cell.y - down)
        .find(|&y| is_solid(chunks, IVec3::new(cell.x, y, cell.z)))
}

/// The blocks of a plan whose turn matters (a stair, a door, a furnace, a ladder...), by cell:
/// those a player turns by where it stands as it lays them (`side_placed_from`).
pub fn turns_of(cells: &[(IVec3, Option<BlockData>)]) -> HashMap<IVec3, BlockData> {
    cells
        .iter()
        .filter_map(|(cell, block)| Some((*cell, (*block)?)))
        .filter(|(_, block)| side_placed_from(block).is_some())
        .collect()
}

/// Whether `there` is the block a plan wants in its cell, `turn` being how it must be turned
/// (none: any way).
fn lies_as_planned(there: &BlockData, block: BlockId, turn: Option<&BlockData>) -> bool {
    there.id == block && turn.is_none_or(|turn| turn.direction == there.direction)
}

/// Whether a body standing on the side of `cell` that turns `turn` (`side_placed_from`), looking
/// at the face of the block at `cell + step`, lays it turned so: what a turned block may be laid
/// against.
fn may_turn_against(cell: IVec3, step: IVec3, turn: &BlockData) -> bool {
    let Some(side) = side_placed_from(turn) else {
        return true;
    };
    let centre = cell.as_vec3() + Vec3::splat(0.5);
    let eyes = centre + side.as_vec3() * 2.0 + Vec3::Y;
    let face = centre + step.as_vec3() * 0.5;
    lays_turned_as(turn, -step, (face - eyes).normalize_or_zero())
}

/// Compiles the cells of a plan into the moves of a body that starts with its feet at `feet`:
/// or why it cannot be built.
pub fn compile(
    chunks: &ChunkMap,
    cells: &[(IVec3, Option<BlockId>)],
    feet: IVec3,
) -> Result<Vec<Move>, String> {
    compile_turned(chunks, cells, feet, &HashMap::new())
}

/// Compiles the cells of a plan into the moves of a body, as `compile`, the blocks of `turns`
/// laid turned as they are there: one of them already in its cell but turned otherwise is
/// broken and laid again, and each is laid against a block that lets it be turned so.
pub fn compile_turned(
    chunks: &ChunkMap,
    cells: &[(IVec3, Option<BlockId>)],
    feet: IVec3,
    turns: &HashMap<IVec3, BlockData>,
) -> Result<Vec<Move>, String> {
    let mut moves = Vec::new();
    // what is in the way goes first, from the top down: a block of the plan turned otherwise too
    let mut removed: Vec<IVec3> = cells
        .iter()
        .filter(|(cell, block)| match block {
            None => is_solid(chunks, *cell),
            Some(block) => chunks.get_block(*cell).is_some_and(|there| {
                there.id == *block && !lies_as_planned(there, *block, turns.get(cell))
            }),
        })
        .map(|(cell, _)| *cell)
        .collect();
    removed.sort_by_key(|cell| (-cell.y, cell.x, cell.z));
    let removed_set: HashSet<IVec3> = removed.iter().copied().collect();
    moves.extend(removed.iter().map(|&cell| Move::Remove {
        cell,
        scaffold: false,
    }));

    let mut to_lay: HashMap<IVec3, BlockId> = HashMap::new();
    let mut taken = Vec::new();
    for &(cell, block) in cells {
        let Some(block) = block else { continue };
        if chunks
            .get_block(cell)
            .is_some_and(|there| lies_as_planned(there, block, turns.get(&cell)))
        {
            continue;
        }
        if item_of(block).is_none() {
            return Err(format!("{block:?} cannot be laid by hand"));
        }
        if !is_free(chunks, cell) && !removed_set.contains(&cell) {
            taken.push(cell);
            continue;
        }
        to_lay.insert(cell, block);
    }
    if !taken.is_empty() {
        taken.sort_by_key(|cell| (cell.y, cell.x, cell.z));
        return Err(format!(
            "these cells of the plan hold another block: {}; clear them first (`air` in a \
             shape), or move the plan",
            list(&taken)
        ));
    }
    let plan_cells: HashSet<IVec3> = cells.iter().map(|(cell, _)| *cell).collect();

    // each block laid against one already there: the lowest first, then the nearest
    let mut laid: HashSet<IVec3> = HashSet::new();
    let solid = |cell: IVec3, laid: &HashSet<IVec3>| {
        laid.contains(&cell) || (is_solid(chunks, cell) && !removed_set.contains(&cell))
    };
    let mut last = feet;
    let mut order = Vec::with_capacity(to_lay.len());
    let mut left: Vec<IVec3> = to_lay.keys().copied().collect();
    left.sort_by_key(|cell| (cell.y, cell.x, cell.z));
    while !left.is_empty() {
        let next = left
            .iter()
            .enumerate()
            .filter(|(_, cell)| {
                NEIGHBOURS.iter().any(|step| {
                    solid(**cell + *step, &laid)
                        && turns
                            .get(*cell)
                            .is_none_or(|turn| may_turn_against(**cell, *step, turn))
                })
            })
            .min_by_key(|(_, cell)| (cell.y, cell.distance_squared(last)))
            .map(|(index, _)| index);
        let Some(index) = next else {
            left.sort_by_key(|cell| (cell.y, cell.x, cell.z));
            return Err(format!(
                "these blocks would hang in the air, with nothing to be laid against (or, \
                 turned, nothing that lets them be turned so): {}",
                list(&left)
            ));
        };
        let cell = left.swap_remove(index);
        laid.insert(cell);
        order.push(cell);
        last = cell;
    }

    // the moves, with a pillar of scaffolding under what is too high: from the ground, a body
    // sees the top of the block under a cell only up to its feet and one; higher, it lays a
    // block only against the side of another, up to `REACH_UP`
    let mut pillar: Option<Pillar> = None;
    let mut done: HashSet<IVec3> = HashSet::new();
    for cell in order {
        let block = to_lay[&cell];
        let beside = SIDES.iter().any(|side| solid(cell + *side, &done));
        if let Some(standing) = pillar.as_mut() {
            if !standing.reaches(cell) {
                match standing.raised(chunks, cell, &plan_cells) {
                    Some(higher) => {
                        moves.extend(higher.iter().map(|&at| Move::Lay {
                            cell: at,
                            block: standing.block,
                            scaffold: true,
                        }));
                    }
                    None => {
                        moves.extend(standing.down());
                        pillar = None;
                    }
                }
            }
        }
        let ground = ground_under(chunks, cell, 64).unwrap_or(cell.y - 1);
        let above = cell.y - (ground + 1);
        let too_high = above > REACH_UP || (above > 1 && !beside);
        if pillar.is_none() && too_high {
            let raised = Pillar::beside(chunks, cell, &plan_cells, block).ok_or_else(|| {
                format!(
                    "no room beside [{}, {}, {}] for a pillar of scaffolding to reach it",
                    cell.x, cell.y, cell.z
                )
            })?;
            moves.extend(raised.up());
            pillar = Some(raised);
        }
        moves.push(Move::Lay {
            cell,
            block,
            scaffold: false,
        });
        done.insert(cell);
    }
    if let Some(standing) = pillar {
        moves.extend(standing.down());
    }
    Ok(moves)
}

/// The sides of a cell, and above it: what a block laid from beside is laid against.
const SIDES: [IVec3; 5] = [IVec3::X, IVec3::NEG_X, IVec3::Y, IVec3::Z, IVec3::NEG_Z];

const NEIGHBOURS: [IVec3; 6] = [
    IVec3::X,
    IVec3::NEG_X,
    IVec3::Y,
    IVec3::NEG_Y,
    IVec3::Z,
    IVec3::NEG_Z,
];

/// A pillar of scaffolding: its column, the first cell of it (on the ground) and the cell the
/// feet stand in on top of it.
#[derive(Debug, Clone, Copy)]
struct Pillar {
    base: IVec3,
    feet: IVec3,
    /// What it is made of.
    block: BlockId,
}

impl Pillar {
    /// A pillar beside `cell` whose top lets the body reach it: on the ground, in a column free
    /// of the world's blocks and of the plan's.
    fn beside(
        chunks: &ChunkMap,
        cell: IVec3,
        plan: &HashSet<IVec3>,
        block: BlockId,
    ) -> Option<Self> {
        let feet_y = cell.y - 1;
        let mut columns = Vec::new();
        for radius in 1..=2i32 {
            for dx in -radius..=radius {
                for dz in -radius..=radius {
                    if dx.abs().max(dz.abs()) == radius {
                        columns.push(IVec3::new(cell.x + dx, 0, cell.z + dz));
                    }
                }
            }
        }
        columns.into_iter().find_map(|column| {
            let top = IVec3::new(column.x, feet_y + 1, column.z);
            let ground = ground_under(chunks, top, 64)?;
            let base = IVec3::new(column.x, ground + 1, column.z);
            let feet = IVec3::new(column.x, feet_y, column.z);
            if base.y > feet.y {
                return None;
            }
            let free = (base.y..=feet.y + 1).all(|y| {
                let at = IVec3::new(column.x, y, column.z);
                chunks.get_block(at).is_none() && !plan.contains(&at)
            });
            free.then_some(Self { base, feet, block })
        })
    }

    /// The cells of the pillar, from the ground up.
    fn cells(&self) -> impl DoubleEndedIterator<Item = IVec3> + '_ {
        (self.base.y..self.feet.y).map(|y| IVec3::new(self.base.x, y, self.base.z))
    }

    fn up(&self) -> Vec<Move> {
        self.cells()
            .map(|cell| Move::Lay {
                cell,
                block: self.block,
                scaffold: true,
            })
            .collect()
    }

    /// Raises the pillar for its top to reach `cell`, if it can: the cells of scaffolding
    /// added.
    fn raised(
        &mut self,
        chunks: &ChunkMap,
        cell: IVec3,
        plan: &HashSet<IVec3>,
    ) -> Option<Vec<IVec3>> {
        let feet = IVec3::new(self.feet.x, cell.y - 1, self.feet.z);
        if feet.y <= self.feet.y {
            return None;
        }
        let higher = Self { feet, ..*self };
        if !higher.reaches(cell) {
            return None;
        }
        let free = (self.feet.y + 1..=feet.y + 1).all(|y| {
            let at = IVec3::new(feet.x, y, feet.z);
            chunks.get_block(at).is_none() && !plan.contains(&at)
        });
        if !free {
            return None;
        }
        let added = (self.feet.y..feet.y)
            .map(|y| IVec3::new(feet.x, y, feet.z))
            .collect();
        self.feet = feet;
        Some(added)
    }

    fn down(&self) -> Vec<Move> {
        self.cells()
            .rev()
            .map(|cell| Move::Remove {
                cell,
                scaffold: true,
            })
            .collect()
    }

    /// Whether the body on top reaches `cell`, seeing the top of the block under it.
    fn reaches(&self, cell: IVec3) -> bool {
        let eyes = self.feet.as_vec3() + Vec3::new(0.5, 1.62, 0.5);
        cell.y <= self.feet.y + 1
            && eyes.distance(cell.as_vec3() + Vec3::splat(0.5)) <= WORK_REACH - 0.5
    }

    /// The highest of the pillars of `moves` (blocks of scaffolding raised at once).
    fn highest(moves: &[Move]) -> u32 {
        let mut most = 0;
        let mut now = 0u32;
        for step in moves {
            match step {
                Move::Lay { scaffold: true, .. } => {
                    now += 1;
                    most = most.max(now);
                }
                Move::Remove { scaffold: true, .. } => now = now.saturating_sub(1),
                _ => {}
            }
        }
        most
    }
}

/// The items laying `moves` takes from an inventory (the scaffolding counted at its highest:
/// its blocks come back as it is taken down).
pub fn needs(moves: &[Move]) -> HashMap<ItemId, u32> {
    let mut needs: HashMap<ItemId, u32> = HashMap::new();
    let mut scaffold = None;
    for step in moves {
        if let Move::Lay {
            block, scaffold: s, ..
        } = step
        {
            let Some(item) = item_of(*block) else {
                continue;
            };
            if *s {
                scaffold = Some(item);
            } else {
                *needs.entry(item).or_default() += 1;
            }
        }
    }
    if let Some(item) = scaffold {
        *needs.entry(item).or_default() += Pillar::highest(moves);
    }
    needs
}

/// The block a body in survival raises its scaffolding with, if it holds one fit for it: a
/// plain full block, no container, that comes back whole once broken by what it holds (a hand,
/// or a tool of its inventory), of which it holds more than the plan lays, the one it has the
/// most to spare of (the dirt or the cobblestone of a pocket) first. None: the plan's own
/// blocks.
pub fn scaffold_block(player: &Player, moves: &[Move]) -> Option<BlockId> {
    let high = Pillar::highest(moves);
    if high == 0 {
        return None;
    }
    let mut plan: HashMap<ItemId, u32> = HashMap::new();
    for step in moves {
        if let Move::Lay {
            block,
            scaffold: false,
            ..
        } = step
        {
            if let Some(item) = item_of(*block) {
                *plan.entry(item).or_default() += 1;
            }
        }
    }
    let mut held: HashMap<ItemId, u32> = HashMap::new();
    for stack in player.inventory.inner.values() {
        *held.entry(stack.item_id).or_default() += stack.nb;
    }
    let tools: Vec<_> = player
        .inventory
        .inner
        .values()
        .filter_map(|stack| stack.item_id.tool())
        .collect();
    held.iter()
        .filter_map(|(item, count)| {
            let shared::world::ItemType::Block(block) = item.get_default_type() else {
                return None;
            };
            let spare = count.checked_sub(plan.get(item).copied().unwrap_or(0))?;
            let fit = spare >= high
                && matches!(block.get_hitbox(), BlockHitbox::FullBlock)
                && !block.is_container()
                && block.get_hardness().is_some()
                && item_of(block) == Some(*item)
                && matches!(block.get_drop_table().as_slice(), [(_, dropped, 1)] if dropped == item)
                && (block.is_harvested_by(None)
                    || tools.iter().any(|tool| block.is_harvested_by(Some(*tool))));
            fit.then_some((block, spare))
        })
        .max_by(|(a, spare_a), (b, spare_b)| {
            spare_a.cmp(spare_b).then_with(|| {
                let hardness = |block: &BlockId| block.get_hardness().unwrap_or(f32::MAX);
                hardness(b).total_cmp(&hardness(a))
            })
        })
        .map(|(block, _)| block)
}

/// `moves`, their scaffolding made of `block`.
pub fn with_scaffold(moves: Vec<Move>, block: BlockId) -> Vec<Move> {
    moves
        .into_iter()
        .map(|step| match step {
            Move::Lay {
                cell,
                scaffold: true,
                ..
            } => Move::Lay {
                cell,
                block,
                scaffold: true,
            },
            step => step,
        })
        .collect()
}

/// The slot of the hotbar of the tool `player` best breaks `block` with: one it drops its
/// items broken with, the fastest first; none for a hand (or when no tool of the hotbar does
/// better).
fn tool_slot(player: &Player, block: BlockId) -> Option<u32> {
    (0..HOTBAR_SLOTS)
        .filter_map(|slot| {
            let tool = player.inventory.inner.get(&slot)?.item_id.tool()?;
            let harvests = block.is_harvested_by(Some(tool));
            let faster = block.is_mined_faster_by(tool.kind);
            (harvests && (faster || !block.is_harvested_by(None)))
                .then_some((slot, faster, tool.speed))
        })
        .max_by_key(|(slot, faster, speed)| (*faster, *speed, std::cmp::Reverse(*slot)))
        .map(|(slot, _, _)| slot)
}

/// Whether the box of `player` reaches into the cell `cell`: the server lays no block there.
fn stands_in(player: &Player, cell: IVec3) -> bool {
    let centre = cell.as_vec3() + Vec3::splat(0.5);
    let half = Vec3::new(player.width, player.height, player.width) / 2.0;
    let apart = (player.position - centre).abs();
    apart.x < 0.5 + half.x && apart.y < 0.5 + half.y && apart.z < 0.5 + half.z
}

/// What `player` lacks of `needs`, by item: "12 oak_planks".
pub fn missing(player: &Player, needs: &HashMap<ItemId, u32>) -> Vec<String> {
    let mut held: HashMap<ItemId, u32> = HashMap::new();
    for stack in player.inventory.inner.values() {
        *held.entry(stack.item_id).or_default() += stack.nb;
    }
    let mut missing: Vec<String> = needs
        .iter()
        .filter_map(|(item, &need)| {
            let have = held.get(item).copied().unwrap_or(0);
            (have < need).then(|| format!("{} {}", need - have, item.name()))
        })
        .collect();
    missing.sort();
    missing
}

/// A body playing a plan: its moves, and the one it is at.
#[derive(Debug, Clone)]
pub struct BuildSkill {
    moves: Vec<Move>,
    /// The move under way.
    next: usize,
    /// The ticks the move under way played.
    ticks: u32,
    /// Whether the body lays from the catalog (creative), not from its inventory.
    creative: bool,
    /// How the blocks whose turn matters are turned, by cell (`turns_of`): one is laid only
    /// looking so, and the plan is built once each lies so.
    turns: HashMap<IVec3, BlockData>,
}

impl BuildSkill {
    pub fn new(moves: Vec<Move>, creative: bool) -> Self {
        Self {
            moves,
            next: 0,
            ticks: 0,
            creative,
            turns: HashMap::new(),
        }
    }

    /// The skill, laying the blocks of `turns` turned as they are there.
    pub fn turned(mut self, turns: HashMap<IVec3, BlockData>) -> Self {
        self.turns = turns;
        self
    }

    /// The blocks of the plan still to lay, in the order they will be: the ghost of the plan.
    pub fn remaining(&self) -> Vec<(IVec3, BlockId)> {
        self.moves[self.next.min(self.moves.len())..]
            .iter()
            .filter_map(|step| match *step {
                Move::Lay {
                    cell,
                    block,
                    scaffold: false,
                } => Some((cell, block)),
                _ => None,
            })
            .collect()
    }

    /// The blocks of the plan laid, and all of them.
    pub fn counts(&self) -> (usize, usize) {
        let plan = |step: &Move| !step.is_scaffold();
        let all = self.moves.iter().filter(|step| plan(step)).count();
        let done = self.moves[..self.next.min(self.moves.len())]
            .iter()
            .filter(|step| plan(step))
            .count();
        (done, all)
    }

    /// The inventory actions that put the item of `block` in hand, or the slot that holds it.
    fn hold(&self, player: &Player, block: BlockId) -> Result<u32, Vec<InventoryAction>> {
        let Some(item) = item_of(block) else {
            return Ok(player.hotbar_slot);
        };
        let holds = |slot: &u32| {
            player
                .inventory
                .inner
                .get(slot)
                .is_some_and(|stack| stack.item_id == item && stack.nb > 0)
        };
        if let Some(slot) = (0..HOTBAR_SLOTS).find(holds) {
            return Ok(slot);
        }
        // from the backpack, in creative too: a stack picked from the catalog for an earlier
        // block is used again, rather than one more picked
        let mut slots: Vec<u32> = player.inventory.inner.keys().copied().collect();
        slots.sort();
        match slots
            .into_iter()
            .find(|slot| *slot >= HOTBAR_SLOTS && holds(slot))
        {
            Some(slot) => Err(vec![InventoryAction::SwapWithHotbar {
                slot,
                hotbar: BUILD_SLOT,
            }]),
            None if self.creative => Err(vec![InventoryAction::PickFromCatalog {
                item,
                hotbar: BUILD_SLOT,
            }]),
            // none left: the move fails once its time is up
            None => Ok(player.hotbar_slot),
        }
    }
}

impl BuildSkill {
    /// Where the feet of a body go to see a face to lay a block in `cell` against: a cell to
    /// stand in near it, out of the plan still to build, the nearest to the body first.
    fn stand_for(&self, chunks: &ChunkMap, cell: IVec3, player: &Player) -> Option<Vec3> {
        let turn = self.turns.get(&cell);
        let ahead: HashSet<IVec3> = self.moves[self.next..].iter().map(Move::cell).collect();
        let body = player.position - Vec3::Y * player.height / 2.0;
        let eye_height = player.standing_eyes().y - body.y;
        // the cell it stands in sees no face: elsewhere
        let here = (body + Vec3::Y * 0.01).floor().as_ivec3();
        let mut stands = Vec::new();
        for dy in -2..=1 {
            for dx in -3..=3i32 {
                for dz in -3..=3i32 {
                    let feet = cell + IVec3::new(dx, dy, dz);
                    let room = |at: IVec3| chunks.get_block(at).is_none() && !ahead.contains(&at);
                    if feet == cell || feet == here || !room(feet) || !room(feet + IVec3::Y) {
                        continue;
                    }
                    if !is_solid(chunks, feet - IVec3::Y) {
                        continue;
                    }
                    let eyes = feet.as_vec3() + Vec3::new(0.5, eye_height, 0.5);
                    let near = eyes.distance(cell.as_vec3() + Vec3::splat(0.5)) <= WORK_REACH;
                    if near && crate::bots::sees_a_face_to_lay(chunks, cell, eyes, turn) {
                        stands.push(Vec3::new(
                            feet.x as f32 + 0.5,
                            feet.y as f32,
                            feet.z as f32 + 0.5,
                        ));
                    }
                }
            }
        }
        stands
            .into_iter()
            .min_by(|a, b| a.distance(body).total_cmp(&b.distance(body)))
    }
}

impl Skill for BuildSkill {
    fn name(&self) -> String {
        "build".to_string()
    }

    fn tick(&mut self, ctx: &SkillCtx) -> Step {
        let Some(player) = ctx.player() else {
            return Step::Failed("the body left the world".to_string());
        };
        if player.is_dead() {
            return Step::Failed("the body died".to_string());
        }
        let chunks = &ctx.world_map.chunks;
        // the moves already done (by the body, or by someone else meanwhile)
        while let Some(step) = self.moves.get(self.next) {
            let done = match *step {
                // a block of the plan turned otherwise is not done: it is broken and laid again
                Move::Lay {
                    cell,
                    block,
                    scaffold,
                } => chunks.get_block(cell).is_some_and(|there| {
                    !there.id.is_replaceable()
                        && (scaffold
                            || there.id != block
                            || lies_as_planned(there, block, self.turns.get(&cell)))
                }),
                Move::Remove { cell, .. } => is_free(chunks, cell),
            };
            if !done {
                break;
            }
            self.next += 1;
            self.ticks = 0;
        }
        let Some(step) = self.moves.get(self.next).copied() else {
            return Step::Done;
        };
        self.ticks += 1;
        if self.ticks > MOVE_SECONDS * TICKS_PER_SECOND as u32 {
            let cell = step.cell();
            return Step::Failed(format!(
                "stuck at [{}, {}, {}] ({} of the plan laid): out of reach, or no block to lay",
                cell.x,
                cell.y,
                cell.z,
                self.counts().0
            ));
        }
        if ctx.world_map.bots.has_actions(ctx.id) {
            return Step::Orders(BotOrders::default());
        }
        let eyes = player.standing_eyes();
        let centre = |cell: IVec3| cell.as_vec3() + Vec3::splat(0.5);
        let mut orders = BotOrders::default();
        match step {
            Move::Lay { cell, .. } if !is_free(chunks, cell) => {
                // its block, turned otherwise: broken first
                orders.mine = Some(cell);
                if let Some(block) = chunks.get_block(cell) {
                    orders.slot = tool_slot(player, block.id);
                }
                if eyes.distance(centre(cell)) > WORK_REACH {
                    orders.goal = Some(centre(cell) - Vec3::Y * 0.5);
                }
            }
            Move::Lay {
                cell,
                block,
                scaffold,
            } => {
                let turn = (!scaffold)
                    .then(|| self.turns.get(&cell).copied())
                    .flatten();
                orders.place_turned = turn;
                match self.hold(player, block) {
                    Ok(slot) => orders.slot = Some(slot),
                    Err(actions) => return Step::Actions(actions),
                }
                orders.place = Some(cell);
                if scaffold {
                    // stand on the column and jump: the block goes under the feet
                    let feet = cell + IVec3::Y;
                    let at = Vec3::new(cell.x as f32 + 0.5, feet.y as f32, cell.z as f32 + 0.5);
                    let body = player.position - Vec3::Y * player.height / 2.0;
                    let across = Vec3::new(body.x - at.x, 0.0, body.z - at.z).length();
                    if across > 0.3 || body.y < cell.y as f32 - 0.1 {
                        orders.goal = Some(Vec3::new(at.x, cell.y as f32, at.z));
                        orders.place = None;
                    } else {
                        orders.jump = true;
                    }
                } else if stands_in(player, cell) {
                    // a block is not laid where the body stands: a step back first
                    let feet = player.position - Vec3::Y * player.height / 2.0;
                    let away = (feet - centre(cell)).with_y(0.0).normalize_or(Vec3::X);
                    orders.goal = Some(feet + away);
                    orders.place = None;
                } else if eyes.distance(centre(cell)) > WORK_REACH {
                    orders.goal = Some(centre(cell) - Vec3::Y * 0.5);
                } else if !crate::bots::sees_a_face_to_lay(chunks, cell, eyes, turn.as_ref()) {
                    // in reach, but every face to lay it against is hidden, or none turns it
                    // as the plan does from there: a better place
                    orders.goal = self.stand_for(chunks, cell, player);
                }
            }
            Move::Remove { cell, scaffold } => {
                orders.mine = Some(cell);
                // with the tool that breaks it so that it drops its item, if the hotbar has one
                if let Some(block) = chunks.get_block(cell) {
                    orders.slot = tool_slot(player, block.id);
                }
                if !scaffold && eyes.distance(centre(cell)) > WORK_REACH {
                    orders.goal = Some(centre(cell) - Vec3::Y * 0.5);
                }
            }
        }
        Step::Orders(orders)
    }

    fn progress(&self) -> String {
        let (done, all) = self.counts();
        format!("building {done}/{all}")
    }

    fn resumed(&mut self) {
        self.ticks = 0;
    }

    fn remaining_cells(&self) -> Vec<(IVec3, BlockId)> {
        self.remaining()
    }

    fn saved(&self) -> Option<super::saved::SavedTask> {
        let cells: Vec<super::saved::SavedCell> = self
            .remaining()
            .into_iter()
            .filter_map(|(at, block)| {
                Some(super::saved::SavedCell {
                    at: at.to_array(),
                    block: block.name()?.to_string(),
                })
            })
            .collect();
        (!cells.is_empty()).then_some(super::saved::SavedTask::Build { cells })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn floor() -> ChunkMap {
        let mut chunks =
            ChunkMap::with_loaded_region(IVec3::new(-16, -16, -16), IVec3::new(15, 31, 15));
        chunks.fill_box(
            IVec3::new(-16, -16, -16),
            IVec3::new(15, 0, 15),
            BlockId::Stone,
        );
        chunks
    }

    fn plan(chunks: &ChunkMap, json: serde_json::Value) -> Vec<(IVec3, Option<BlockId>)> {
        let shapes: Vec<ShapeOrder> = serde_json::from_value(json).unwrap();
        cells_of(chunks, &shapes).unwrap()
    }

    /// The bug caught: the foreman laid a block with nothing beside it (the server refuses it,
    /// and the body waits forever), laid one twice, or left one out. Every block of a hollow
    /// box and of a tall column is laid once, each against one already there, and the
    /// scaffolding raised is taken down.
    #[test]
    fn every_block_is_laid_once_against_one_already_there() {
        let chunks = floor();
        let cells = plan(
            &chunks,
            serde_json::json!([
                { "shape": "box", "from": [2, 1, 2], "to": [5, 3, 5], "block": "oak_planks", "fill": "walls" },
                { "shape": "line", "from": [8, 1, 8], "to": [8, 9, 8], "block": "cobblestone" },
            ]),
        );
        let moves = compile(&chunks, &cells, IVec3::new(0, 1, 0)).unwrap();
        let mut solid: HashSet<IVec3> = HashSet::new();
        let mut laid_plan = Vec::new();
        for step in &moves {
            match *step {
                Move::Lay { cell, scaffold, .. } => {
                    let held = NEIGHBOURS.iter().any(|side| {
                        solid.contains(&(cell + *side)) || is_solid(&chunks, cell + *side)
                    });
                    assert!(held, "laid in the air at {cell}");
                    assert!(solid.insert(cell), "laid twice at {cell}");
                    if !scaffold {
                        laid_plan.push(cell);
                    }
                }
                Move::Remove { cell, .. } => {
                    assert!(solid.remove(&cell), "removed what was not laid at {cell}");
                }
            }
        }
        let wanted: HashSet<IVec3> = cells.iter().map(|(cell, _)| *cell).collect();
        let laid: HashSet<IVec3> = laid_plan.iter().copied().collect();
        assert_eq!(laid, wanted);
        assert_eq!(solid, wanted, "the scaffolding was taken down");
        assert!(
            moves.iter().any(|step| step.is_scaffold()),
            "the top of the column needed scaffolding"
        );
    }

    /// The bug caught: a plan over another block, or floating, was started and failed half
    /// way. It is refused before the first move.
    #[test]
    fn a_plan_over_a_block_or_hanging_in_the_air_is_refused() {
        let chunks = floor();
        let over = plan(
            &chunks,
            serde_json::json!([{ "shape": "box", "from": [0, 0, 0], "to": [1, 1, 0], "block": "oak_planks" }]),
        );
        assert!(compile(&chunks, &over, IVec3::new(4, 1, 4)).is_err());
        let hanging = plan(
            &chunks,
            serde_json::json!([{ "shape": "box", "from": [0, 5, 0], "to": [1, 5, 0], "block": "oak_planks" }]),
        );
        assert!(compile(&chunks, &hanging, IVec3::new(4, 1, 4)).is_err());
    }
}
