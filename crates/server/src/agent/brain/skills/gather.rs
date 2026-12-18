//! Gather: break blocks of one kind until the body holds enough of what they drop. A tree is
//! felled log after log, up its trunk, and a sapling it dropped planted again at its foot; dirt
//! and sand are dug, stone and ore mined, each with the tool its block asks. A block is found
//! among those the body sees (open to the air, `SIGHT` around) and those the memory knows; with
//! none in sight the body walks about to look, then, for a block of the depths, mines in
//! branches. A tree none of which is in sight is looked for on the horizon first: the body goes
//! for the wooded land the cheapest to reach (`horizon::nearest`), the near coast before the far
//! forest.

use std::collections::HashSet;

use bevy::math::{IVec3, Vec3};
use shared::content::content;
use shared::world::{ores::ORES, BlockId, ItemId, ItemType};

use super::cave::ExploreCave;
use super::stairs::BranchMine;
use super::{
    block_at, break_orders, centre, count, feet, feet_cell, go_orders, hold, idle, is_solid,
    opens_onto_danger, place_orders, seen_blocks, slot_of, support_cells, tool_for, ActionGate,
    Hold, Ticks, ACROSS, SIGHT,
};
use serde_json::json;

use crate::agent::blackbox::Src;
use crate::agent::brain::horizon;
use crate::agent::brain::memory::MemoryKind;
use crate::agent::brain::skill::{Skill, SkillCtx, Step};

/// How long a body walks to the drops of a block it broke, in ticks.
const COLLECT_TICKS: u32 = 30;
/// How long a body works on one block before it gives it up for another, in ticks.
const GIVE_UP_TICKS: u32 = 20 * 20;
/// How long a body walks to look for a block, in ticks, and how far.
const SEARCH_TICKS: u32 = 20 * 15;
const SEARCH_STEP: i32 = 16;
/// How far from the body the ores it remembers are gathered, in blocks.
pub const REMEMBERED_REACH: f32 = SIGHT as f32 * 2.0;

/// The speed a body is counted to go at toward land far off, in blocks a second: slower than
/// a walk, for the water and the detours.
const FAR_SPEED: f32 = 1.5;

/// How many times it walks to look before it gives up.
const SEARCHES: usize = 4;
/// How long a body tries to plant a sapling, in ticks.
const PLANT_TICKS: u32 = 20 * 5;
/// How deep under the feet a body looks for the stone it mines in branches through, in blocks.
const MINING_DEPTH: i32 = 16;
/// How far a body goes for a cave it remembers, to look for an ore in it, in blocks; how near
/// its mouth it comes, and for how long it walks there, in ticks.
const CAVE_REACH: f32 = 48.0;
const CAVE_NEAR: f32 = 3.0;
const CAVE_WALK_TICKS: u32 = 20 * 40;
/// The walks of an exploration, the health it turns back at, the caves tried at most, and how
/// often it looks for the ore on the way, in ticks.
const CAVE_LEGS: usize = 16;
const CAVE_RETREAT: u32 = 8;
const MOST_CAVES: usize = 3;
const CAVE_LOOK: u64 = 20;

/// Breaks blocks of `block` until `count` more of `item` are held.
pub struct Gather {
    block: BlockId,
    item: ItemId,
    count: u32,
    /// What the inventory must hold to be done, set at the first tick.
    target: Option<u32>,
    /// The block being broken.
    cell: Option<IVec3>,
    /// The ticks spent on it.
    working: Ticks,
    /// The cell broken last, and the ticks spent walking to its drops.
    collecting: Option<(IVec3, Ticks, u32)>,
    /// Blocks given up: out of reach, or opening onto a liquid.
    refused: HashSet<IVec3>,
    /// The walks made to look for a block, and the ticks of the one under way.
    searches: usize,
    searching: Option<(IVec3, Ticks, u32)>,
    /// Whether it looked for its tree on the horizon: once, before it walks about.
    looked_far: bool,
    /// Mining in branches, for a block of the depths none of which is in sight.
    mining: Option<BranchMine>,
    /// A cave the body remembers, walked to (the mouth and the ticks walked), then explored
    /// for an ore none of which is in sight: its walls show more of the rock than a branch.
    cave: Option<(IVec3, Ticks)>,
    exploring: Option<ExploreCave>,
    caves: usize,
    /// The foot of the trunk felled, where a sapling goes back, and the ticks spent planting.
    trunk_foot: Option<IVec3>,
    planting: Ticks,
    gate: ActionGate,
    /// What the inventory held at the last tick, for the progress.
    held: u32,
}

impl Gather {
    pub fn new(block: BlockId, item: ItemId, count: u32) -> Self {
        Self {
            block,
            item,
            count,
            target: None,
            cell: None,
            working: Ticks::default(),
            collecting: None,
            refused: HashSet::new(),
            searches: 0,
            searching: None,
            looked_far: false,
            mining: None,
            cave: None,
            exploring: None,
            caves: 0,
            trunk_foot: None,
            planting: Ticks::default(),
            gate: ActionGate::default(),
            held: 0,
        }
    }

    /// The sapling a tree of this log grows from, if the block is the log of a tree.
    fn sapling(&self) -> Option<ItemId> {
        content()
            .trees
            .iter()
            .find(|tree| tree.log == self.block)
            .and_then(|tree| tree.leaves.sapling())
    }

    /// Whether the block lies in the depths: an ore, or the rock under the ground.
    fn is_deep(&self) -> bool {
        self.block == BlockId::Stone || ORES.iter().any(|ore| ore.block == self.block)
    }

    /// Whether the block is an ore: buried in the rock, seen only by digging to it.
    fn is_ore(&self) -> bool {
        ORES.iter().any(|ore| ore.block == self.block)
    }

    /// The height to mine in branches at for the block: the feet's, but for stone under the
    /// ground the body stands on (sand, dirt), the height of its top, where the corridor goes
    /// through it.
    fn mining_height(&self, chunks: &shared::world::ChunkMap, from: IVec3) -> i32 {
        if self.block != BlockId::Stone {
            return from.y;
        }
        (1..=MINING_DEPTH)
            .map(|down| from - IVec3::Y * down)
            .take_while(|cell| is_solid(chunks, *cell))
            .find(|cell| block_at(chunks, *cell) == Some(BlockId::Stone))
            .map_or(from.y, |stone| stone.y)
    }

    /// The nearest block of its kind the body sees or remembers, not given up.
    fn find(&self, ctx: &SkillCtx, from: IVec3) -> Option<IVec3> {
        let chunks = &ctx.world_map.chunks;
        let name = self.block.name().unwrap_or_default();
        let remembered = ctx
            .memory
            .near(Some(MemoryKind::Ore), from, REMEMBERED_REACH)
            .into_iter()
            .filter(|thing| thing.what == name)
            .map(|thing| thing.pos())
            .filter(|cell| block_at(chunks, *cell) == Some(self.block));
        let seen = seen_blocks(chunks, from, SIGHT, |block| block == self.block);
        let underfoot = ctx.player().map(support_cells).unwrap_or_default();
        // a block open to the water only (the sea floor, its banks) is out of reach of a body
        // afloat: one face at least onto the air
        let drowned = |cell: &IVec3| {
            !super::FACES
                .iter()
                .any(|face| block_at(chunks, *cell + *face).is_none())
        };
        let mut found: Vec<IVec3> = remembered
            .chain(seen)
            .filter(|cell| {
                !underfoot.contains(cell) && !self.refused.contains(cell) && !drowned(cell)
            })
            .collect();
        // the ground of the sea: a dry block first, as one on the bank, broken, lets the water in
        // on the body
        let shore = horizon::of_shore(self.block);
        found.sort_by_key(|cell| {
            (
                shore && opens_onto_danger(chunks, *cell),
                (*cell - from).length_squared(),
            )
        });
        found.into_iter().next()
    }

    /// Where the block at `cell` was known from: the memory of the body, or its sight.
    fn origin(&self, ctx: &SkillCtx, from: IVec3, cell: IVec3) -> &'static str {
        let name = self.block.name().unwrap_or_default();
        let remembered = ctx
            .memory
            .near(Some(MemoryKind::Ore), from, REMEMBERED_REACH)
            .into_iter()
            .any(|thing| thing.what == name && thing.pos() == cell);
        if remembered {
            "memory"
        } else {
            "seen"
        }
    }

    /// Notes for the black box that the block at `cell` is left, for `why`.
    fn note_give_up(&self, ctx: &SkillCtx, cell: IVec3, why: &str) {
        let fields = json!({
            "target": self.block.name().unwrap_or_default(),
            "at": cell.to_array(),
            "why": why,
        });
        ctx.note(Src::Brain, "give_up", fields);
    }

    /// Plants the sapling at the foot of the trunk felled, if one is held: `None` once done.
    fn plant(&mut self, ctx: &SkillCtx) -> Option<Step> {
        let foot = self.trunk_foot?;
        let player = ctx.player()?;
        let sapling = self.sapling()?;
        let chunks = &ctx.world_map.chunks;
        let soil = block_at(chunks, foot - IVec3::Y);
        let takes = match sapling.get_default_type() {
            ItemType::Block(block) => block
                .soil()
                .is_none_or(|soils| soil.is_some_and(|soil| soils.contains(&soil))),
            _ => false,
        };
        if block_at(chunks, foot).is_some() || !takes || self.planting.tick() > PLANT_TICKS {
            return None;
        }
        let slot = slot_of(player, |item| item == sapling, |_| 0)?;
        match hold(slot) {
            Hold::Slot(slot) => Some(Step::Orders(place_orders(player, foot, slot))),
            Hold::Bring(action) => {
                self.gate.sent();
                Some(Step::Actions(vec![action]))
            }
        }
    }
}

impl Skill for Gather {
    fn name(&self) -> String {
        "gather".to_string()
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
        let held = count(player, self.item);
        let target = *self.target.get_or_insert(held + self.count);
        self.held = held;
        if held >= target {
            return match self.plant(ctx) {
                Some(step) => step,
                None => Step::Done,
            };
        }
        let from = feet_cell(player);

        // the drops of the block broken last
        if let Some((cell, ticks, before)) = &mut self.collecting {
            if ticks.tick() <= COLLECT_TICKS && held <= *before {
                return Step::Orders(go_orders(centre(*cell) - Vec3::Y * 0.5, None));
            }
            self.collecting = None;
        }

        // a cave walked to, then explored, until an ore of the block shows
        if let Some((mouth, walked)) = &mut self.cave {
            let near = feet(player).distance(centre(*mouth)) <= CAVE_NEAR;
            if near || walked.tick() > CAVE_WALK_TICKS {
                self.cave = None;
                self.exploring = Some(ExploreCave::new(CAVE_LEGS, CAVE_RETREAT));
            } else {
                return Step::Orders(go_orders(centre(*mouth) - Vec3::Y * 0.5, None));
            }
        }
        let seen = self.exploring.is_some()
            && ctx.now.is_multiple_of(CAVE_LOOK)
            && self.find(ctx, from).is_some();
        if let Some(exploring) = &mut self.exploring {
            match exploring.tick(ctx) {
                _ if seen => self.exploring = None,
                Step::Done | Step::Failed(_) => self.exploring = None,
                step => return step,
            }
        }

        // mining in branches, for a block of the depths
        if let Some(mining) = &mut self.mining {
            match mining.tick(ctx) {
                Step::Done => self.mining = None,
                step => return step,
            }
        }

        let slot = match tool_for(player, self.block) {
            Ok(Some(slot)) => match hold(slot) {
                Hold::Slot(slot) => Some(slot),
                Hold::Bring(action) => {
                    self.gate.sent();
                    return Step::Actions(vec![action]);
                }
            },
            Ok(None) => None,
            Err(why) => return Step::Failed(why),
        };

        let chunks = &ctx.world_map.chunks;
        // the block worked on, gone: broken
        if let Some(cell) = self.cell {
            if block_at(chunks, cell) != Some(self.block) {
                self.cell = None;
                self.working.reset();
                self.searches = 0;
                if self.sapling().is_some() {
                    let foot = self.trunk_foot.get_or_insert(cell);
                    if cell.y < foot.y {
                        *foot = cell;
                    }
                }
                self.collecting = Some((cell, Ticks::default(), held));
                return idle();
            }
            if self.working.tick() > GIVE_UP_TICKS {
                self.note_give_up(ctx, cell, "unreachable");
                self.refused.insert(cell);
                self.cell = None;
                self.working.reset();
                // a block of the depths seen down below, no way walked to it: dug down to
                if self.is_deep() && cell.y < from.y - 2 {
                    let side = self.searches % ACROSS.len();
                    self.searches += 1;
                    let wanted = Some((self.item, target));
                    self.mining = Some(BranchMine::new(cell.y, ACROSS[side], wanted));
                    return idle();
                }
            }
        }
        if self.cell.is_none() {
            self.cell = self.find(ctx, from);
            self.working.reset();
            if let Some(cell) = self.cell {
                self.searching = None;
                let fields = json!({
                    "target": self.block.name().unwrap_or_default(),
                    "at": cell.to_array(),
                    "origin": self.origin(ctx, from, cell),
                    "from": from.to_array(),
                });
                ctx.note(Src::Brain, "target_chosen", fields);
            }
        }
        let Some(cell) = self.cell else {
            // none in sight: walk about to look, then mine for it in the depths
            if let Some((to, ticks, most)) = &mut self.searching {
                let at = feet_cell(player);
                let arrived = at.x == to.x && at.z == to.z;
                if ticks.tick() <= *most && !arrived {
                    return Step::Orders(go_orders(centre(*to) - Vec3::Y * 0.5, slot));
                }
                self.searching = None;
            }
            // a tree: the wooded land it sees the cheapest to reach, before walking about; the
            // ground of the sea: the nearest shore
            let shore = horizon::of_shore(self.block);
            if !self.looked_far && (horizon::of_tree(self.block) || shore) {
                self.looked_far = true;
                let land = horizon::nearest(chunks, ctx.horizon, from, SIGHT, |column| {
                    if shore {
                        column.water
                    } else {
                        column.wooded
                    }
                });
                if let Some(to) = land {
                    let blocks = (to - from).with_y(0).as_vec3().length();
                    let most = (blocks / FAR_SPEED * 20.0) as u32 + SEARCH_TICKS;
                    self.searching = Some((to, Ticks::default(), most));
                    return idle();
                }
            }
            // an ore is buried: walking about shows none, a branch through the rock does
            let walks = if self.is_ore() { 0 } else { SEARCHES };
            if self.searches < walks && !(self.is_deep() && self.searches > 0) {
                let to = from + ACROSS[self.searches % ACROSS.len()] * SEARCH_STEP;
                self.searches += 1;
                self.searching = Some((to, Ticks::default(), SEARCH_TICKS));
                return idle();
            }
            // a cave remembered near: its walls first
            if self.is_ore() && self.caves < MOST_CAVES {
                let cave = ctx
                    .memory
                    .near(Some(MemoryKind::Cave), from, CAVE_REACH)
                    .into_iter()
                    .map(|thing| thing.pos())
                    .nth(self.caves);
                if let Some(mouth) = cave {
                    self.caves += 1;
                    self.cave = Some((mouth, Ticks::default()));
                    return idle();
                }
            }
            if self.is_deep() {
                let wanted = Some((self.item, target));
                let side = self.searches % ACROSS.len();
                self.searches += 1;
                let y = self.mining_height(chunks, from);
                self.mining = Some(BranchMine::new(y, ACROSS[side], wanted));
                return idle();
            }
            return Step::Failed(format!(
                "no {} in sight around {} {} {}",
                self.block.name().unwrap_or("?"),
                from.x,
                from.y,
                from.z
            ));
        };
        if support_cells(player).contains(&cell) {
            // the body walked onto it: another one
            self.cell = None;
            return idle();
        }
        if opens_onto_danger(chunks, cell) {
            self.note_give_up(ctx, cell, "opens_onto_danger");
            self.refused.insert(cell);
            self.cell = None;
            return idle();
        }
        Step::Orders(break_orders(player, cell, slot))
    }

    fn progress(&self) -> String {
        let name = self.item.name();
        match self.target {
            Some(target) => {
                let got = (self.held + self.count)
                    .saturating_sub(target)
                    .min(self.count);
                let doing = match (&self.mining, &self.searching, self.cell) {
                    (Some(mining), _, _) => format!(", {}", mining.progress()),
                    (None, Some((to, _, _)), _) => {
                        format!(", looking about toward {} {} {}", to.x, to.y, to.z)
                    }
                    (None, None, Some(cell)) => format!(", at {} {} {}", cell.x, cell.y, cell.z),
                    (None, None, None) => String::new(),
                };
                format!("gathering {name} {got}/{}{doing}", self.count)
            }
            None => format!("gather {} {name}", self.count),
        }
    }
}
