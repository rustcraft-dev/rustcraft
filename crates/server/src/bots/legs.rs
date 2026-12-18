//! The legs of the bodies of Claude (`crate::agent::body`): a walker of their own, which neither
//! the mobs nor the bots of the games share. Where the walker of a bot (`mob::path`) stops at a
//! closed door, a pool or a step of two blocks, the legs open the door and shut it behind them,
//! swim, climb a ladder, break the rock in the way with the best tool they hold and at the time
//! a player takes, lay a block under their feet to rise out of a hole, or one ahead to cross a
//! gap. Each of these steps has a cost, and the search (an A* over the cells the feet go through)
//! weighs them against the walk round.
//!
//! The search goes farther than a bot's (`RANGE`, `NODES`) and is spread over the ticks
//! (`TICK_NODES`), all the legs of a tick sharing `ALL_TICK_NODES`: the body walks on the way it
//! had meanwhile. A goal beyond the range is reached by stretches: the search heads for the
//! column `SPAN` blocks toward it, at any height, then for the next.
//!
//! The legs never break what someone built: only natural blocks (the ground, the rock, its ores,
//! the leaves), never in a zone they are told to keep (`Legs::protected`: the base, the builds),
//! never one that would let a liquid in, and only where the player may build.
//!
//! When the body does not get on, the legs try harder, a tier at a time (`Tier`): a new search,
//! a step aside, the block ahead broken, a pillar. Past the last, they say where and why
//! (`Legs::stuck_at`), for Claude to hear of it, and go on trying.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use bevy::math::{IVec3, Vec2, Vec3};
use shared::players::Player;
use shared::world::{
    global_block_to_chunk_pos, BlockHitbox, BlockId, BlockTransparency, ChunkMap, Form, ItemType,
    Tool,
};
use shared::HOTBAR_SLOTS;

use serde_json::json;

use crate::agent::blackbox::{Note, Src};

/// The most nodes one search expands.
pub const NODES: usize = 4000;
/// The most nodes one search expands in a tick.
pub const TICK_NODES: usize = 1000;
/// The most nodes the searches of all the legs expand in a tick.
pub const ALL_TICK_NODES: usize = 2000;
/// How far from its start a search goes, along each axis, in blocks.
pub const RANGE: i32 = 64;
/// How far toward a goal beyond the range a stretch goes, across, in blocks.
const SPAN: i32 = 48;
/// The deepest drop the legs take, in blocks: a fall that hurts not.
const MAX_DROP: i32 = 3;
/// The ticks between two searches toward the same goal: the world changes.
const REPATH_TICKS: u32 = 60;
/// The ticks the body may stay in place, wanting to move, before it tries harder.
const STILL_TICKS: u32 = 20;
/// The ticks one step of the way may take, doors and breaks included, before it tries harder.
const LEG_TICKS: u32 = 20 * 30;
/// How far the body moves, in blocks, for it to be getting on again.
const MOVED: f32 = 0.7;
/// The ticks a step aside lasts.
const ASIDE_TICKS: u32 = 10;
/// The ticks between two clicks on the same door, the time for the first to show.
const CLICK_TICKS: u32 = 12;
/// The ticks the legs try to shut a door behind them.
const SHUT_TICKS: u32 = 60;
/// How near the eyes must be to a door to click on it, in blocks: a little within the reach.
const DOOR_REACH: f32 = super::BLOCK_REACH - 0.7;

/// The longest the legs break a block for, in ticks: the ground by hand, the rock with a pickaxe,
/// never the rock by hand.
const MOST_BREAK_TICKS: u32 = 60;

/// The costs of the moves, in tenths of a block walked.
const FLAT: u32 = 10;
const DIAGONAL: u32 = 14;
const STEP_UP: u32 = 20;
const DROP_PER_BLOCK: u32 = 5;
const DOOR: u32 = 20;
const CLIMB: u32 = 15;
const SWIM: u32 = 25;
/// What a swim with the head under water adds.
const UNDER: u32 = 20;
const PILLAR: u32 = 40;
const BRIDGE: u32 = 40;
/// A block broken: what it costs at least, and per tick of its breaking (a walk is about 5
/// ticks a block).
const BREAK: u32 = 20;
const BREAK_PER_TICK: u32 = 2;

/// The six faces of a cell.
const FACES: [IVec3; 6] = [
    IVec3::X,
    IVec3::NEG_X,
    IVec3::Y,
    IVec3::NEG_Y,
    IVec3::Z,
    IVec3::NEG_Z,
];

/// A box, both corners included.
pub type Zone = (IVec3, IVec3);

/// How a step of the way is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    /// A walk to a cell beside, on the ground or swimming.
    Walk,
    /// A jump onto a step of one block.
    Up,
    /// A walk off a ledge, down to the ground.
    Drop,
    /// Up or down a ladder.
    Climb,
    /// Up or down in water.
    Swim,
    /// A jump, laying a block where the feet were.
    Pillar,
    /// A block laid ahead, under the cell the feet go to.
    Bridge,
}

/// A step of the way: the cell the feet go to, how, the blocks broken first (from the top),
/// and the closed door or gate opened on the way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leg {
    pub to: IVec3,
    pub how: Move,
    pub breaks: Vec<IVec3>,
    pub door: Option<IVec3>,
}

impl Leg {
    fn new(to: IVec3, how: Move) -> Self {
        Self {
            to,
            how,
            breaks: Vec::new(),
            door: None,
        }
    }
}

/// What a cell is to the legs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cell {
    /// Nothing in the way: air, or a block without a box.
    Open,
    /// A block to stand on, and the ticks breaking it takes if the legs may.
    Solid { breaks: Option<u32> },
    /// Too tall to stand on or to jump over, and not to break: a fence, a low wall.
    Tall,
    /// A half of a door, or a gate.
    Door { open: bool },
    /// A ladder, or any block climbed.
    Ladder,
    /// Water, or a liquid to swim in.
    Water,
    /// Lava or fire: never.
    Hazard,
    /// Not loaded: never.
    Unknown,
}

/// Grounds the world lays: its rocks, its soils and beds; with the ores and the leaves, the only
/// blocks the legs break.
const NATURAL: [&str; 22] = [
    "stone",
    "dirt",
    "grass",
    "sand",
    "red_sand",
    "gravel",
    "clay",
    "snow",
    "ice",
    "podzol",
    "coarse_dirt",
    "mud",
    "moss_block",
    "deepslate",
    "granite",
    "diorite",
    "andesite",
    "sandstone",
    "red_sandstone",
    "limestone",
    "slate",
    "gloomrock",
];

/// Whether the legs may break `id` for their way: a block of the land, not of a builder.
pub fn is_natural(id: BlockId) -> bool {
    if id.is_usable() || id.door().is_some() || id.is_climbable() || id.is_container() {
        return false;
    }
    let Some(name) = id.name() else {
        return false;
    };
    NATURAL.contains(&name)
        || name.ends_with("_ore")
        || name.ends_with("_leaves")
        || id.roots_plants()
}

/// Whether `pos` lies in `zone`.
fn inside(zone: &Zone, pos: IVec3) -> bool {
    pos.cmpge(zone.0).all() && pos.cmple(zone.1).all()
}

/// The fastest the tools of the hotbar of `player` (or a bare hand) break `id`, in ticks.
pub fn break_ticks(player: &Player, id: BlockId) -> Option<u32> {
    let hand = id.break_hits(None, 1)?;
    let best = hotbar_tools(player)
        .filter_map(|(_, tool)| id.break_hits(Some(tool), tool.speed))
        .min();
    Some(best.map_or(hand, |best| best.min(hand)))
}

/// The tools of the hotbar of `player`, by slot.
fn hotbar_tools(player: &Player) -> impl Iterator<Item = (u32, Tool)> + '_ {
    (0..HOTBAR_SLOTS).filter_map(|slot| {
        let stack = player.inventory.inner.get(&slot)?;
        Some((slot, stack.item_id.tool()?))
    })
}

/// The slot of the hotbar that breaks `id` the fastest, if a tool does better than a hand.
pub fn tool_slot(player: &Player, id: BlockId) -> Option<u32> {
    let hand = id.break_hits(None, 1)?;
    hotbar_tools(player)
        .filter_map(|(slot, tool)| Some((id.break_hits(Some(tool), tool.speed)?, slot)))
        .filter(|(ticks, _)| *ticks < hand)
        .min()
        .map(|(_, slot)| slot)
}

/// The slot of the hotbar holding a block to lay under the feet or ahead: a plain whole block
/// of the ground or the rock, the commonest first.
pub fn filler_slot(player: &Player) -> Option<u32> {
    (0..HOTBAR_SLOTS)
        .filter_map(|slot| {
            let stack = player.inventory.inner.get(&slot)?;
            let ItemType::Block(block) = stack.item_id.get_default_type() else {
                return None;
            };
            let plain = matches!(block.get_hitbox(), BlockHitbox::FullBlock)
                && !block.is_usable()
                && block.get_hardness().is_some_and(|hardness| hardness > 0.0)
                && block.get_visibility() != BlockTransparency::Liquid
                && !block.is_tall();
            plain.then_some((stack.nb, slot))
        })
        .max()
        .map(|(_, slot)| slot)
}

/// What the legs read of the world for a search: the blocks, the body, and the zones kept.
struct Reader<'a> {
    chunks: &'a ChunkMap,
    player: &'a Player,
    protected: &'a [Zone],
}

impl Reader<'_> {
    fn cell(&self, pos: IVec3) -> Cell {
        if !self.chunks.is_chunk_loaded(global_block_to_chunk_pos(&pos)) {
            return Cell::Unknown;
        }
        let Some(block) = self.chunks.get_block(pos) else {
            return Cell::Open;
        };
        let id = block.id;
        if id.door().is_some() {
            return Cell::Door {
                open: matches!(id, BlockId::OpenDoor | BlockId::OpenDoorTop)
                    || matches!(id.form(), Some(Form::Door { open: true, .. })),
            };
        }
        match id.form() {
            Some(Form::FenceGate { open }) => return Cell::Door { open },
            Some(Form::LowWall) => return Cell::Tall,
            _ => {}
        }
        if id.is_climbable() {
            return Cell::Ladder;
        }
        if matches!(id, BlockId::Fire | BlockId::Lava) {
            return Cell::Hazard;
        }
        if id.get_visibility() == BlockTransparency::Liquid {
            return if id.is_watery() || id == BlockId::Water {
                Cell::Water
            } else {
                Cell::Hazard
            };
        }
        if matches!(id.get_hitbox(), BlockHitbox::None) {
            return Cell::Open;
        }
        if id == BlockId::Fence || id.is_tall() {
            return Cell::Tall;
        }
        Cell::Solid {
            breaks: self.breaks(pos, id),
        }
    }

    /// The ticks breaking the block `id` at `pos` takes, if the legs may break it.
    fn breaks(&self, pos: IVec3, id: BlockId) -> Option<u32> {
        if !is_natural(id)
            || !self.player.may_build_at(pos)
            || self.protected.iter().any(|zone| inside(zone, pos))
        {
            return None;
        }
        // never a cell that would let a liquid in, nor one under a liquid
        let wet = FACES.iter().any(|face| {
            self.chunks
                .get_block(pos + *face)
                .is_some_and(|block| block.id.get_visibility() == BlockTransparency::Liquid)
        });
        if wet {
            return None;
        }
        if self.player.game_mode.is_creative() {
            return Some(1);
        }
        // never the rock by hand: a way dug so takes for ever
        break_ticks(self.player, id).filter(|ticks| *ticks <= MOST_BREAK_TICKS)
    }
}

/// Where a search goes: a cell, or a column at any height (a stretch toward a far goal).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Cell(IVec3),
    Column(i32, i32),
}

impl Target {
    fn reached(self, node: IVec3) -> bool {
        match self {
            Self::Cell(goal) => {
                node.x == goal.x && node.z == goal.z && (node.y - goal.y).abs() <= 1
            }
            Self::Column(x, z) => node.x == x && node.z == z,
        }
    }

    fn estimate(self, from: IVec3) -> u32 {
        let (to, dy) = match self {
            Self::Cell(goal) => (goal, (from.y - goal.y).unsigned_abs()),
            Self::Column(x, z) => (IVec3::new(x, from.y, z), 0),
        };
        let (dx, dz) = (
            (from.x - to.x).unsigned_abs(),
            (from.z - to.z).unsigned_abs(),
        );
        let (long, short) = (dx.max(dz), dx.min(dz));
        FLAT * (long - short) + DIAGONAL * short + DROP_PER_BLOCK * dy
    }
}

/// A node of a search: its cell, the cost to it, the node it came from, and the step to it.
#[derive(Clone, Debug)]
struct Node {
    cost: u32,
    from: usize,
    leg: Leg,
}

/// The 8 steps across, the 4 straight ones first.
const STEPS: [IVec3; 8] = [
    IVec3::new(1, 0, 0),
    IVec3::new(-1, 0, 0),
    IVec3::new(0, 0, 1),
    IVec3::new(0, 0, -1),
    IVec3::new(1, 0, 1),
    IVec3::new(1, 0, -1),
    IVec3::new(-1, 0, 1),
    IVec3::new(-1, 0, -1),
];

/// A search under way, spread over the ticks.
#[derive(Clone, Debug)]
pub struct Search {
    start: IVec3,
    target: Target,
    nodes: Vec<Node>,
    index: HashMap<IVec3, usize>,
    open: BinaryHeap<Reverse<(u32, u32, usize)>>,
    best: (u32, usize),
    expanded: usize,
    cache: HashMap<IVec3, Cell>,
    /// Whether the body holds a block to lay.
    fillers: bool,
    /// Whether the way may break and lay blocks: only once a way without did not reach, so
    /// that a body walks round what it can rather than dig through it.
    works: bool,
}

/// The way a search found: its steps, and whether the last is at the target (else it is the
/// nearest to it the search met).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub legs: Vec<Leg>,
    pub reaches: bool,
}

impl Search {
    fn new(start: IVec3, target: Target, fillers: bool, works: bool) -> Self {
        let estimate = target.estimate(start);
        Self {
            start,
            target,
            nodes: vec![Node {
                cost: 0,
                from: usize::MAX,
                leg: Leg::new(start, Move::Walk),
            }],
            index: HashMap::from([(start, 0)]),
            open: BinaryHeap::from([Reverse((estimate, 0, 0))]),
            best: (estimate, 0),
            expanded: 0,
            cache: HashMap::new(),
            fillers: fillers && works,
            works,
        }
    }

    fn get(&mut self, reader: &Reader, pos: IVec3) -> Cell {
        *self.cache.entry(pos).or_insert_with(|| reader.cell(pos))
    }

    fn pass(&mut self, reader: &Reader, pos: IVec3) -> bool {
        matches!(
            self.get(reader, pos),
            Cell::Open | Cell::Ladder | Cell::Water | Cell::Door { open: true }
        )
    }

    fn fits(&mut self, reader: &Reader, feet: IVec3) -> bool {
        self.pass(reader, feet) && self.pass(reader, feet + IVec3::Y)
    }

    fn solid(&mut self, reader: &Reader, pos: IVec3) -> bool {
        matches!(self.get(reader, pos), Cell::Solid { .. })
    }

    /// Whether the feet hold in `feet`: on a block, on a ladder, or swimming.
    fn holds(&mut self, reader: &Reader, feet: IVec3) -> bool {
        self.solid(reader, feet - IVec3::Y)
            || matches!(self.get(reader, feet), Cell::Ladder | Cell::Water)
    }

    /// The ticks breaking the cells of `cells` that are in the way takes, if all of them may be.
    fn clear(&mut self, reader: &Reader, cells: &[IVec3], breaks: &mut Vec<IVec3>) -> Option<u32> {
        let mut ticks = 0;
        for &cell in cells {
            match self.get(reader, cell) {
                Cell::Open | Cell::Ladder | Cell::Door { open: true } => {}
                Cell::Solid { breaks: Some(t) } if self.works => {
                    ticks += t;
                    breaks.push(cell);
                }
                _ => return None,
            }
        }
        Some(ticks)
    }

    fn break_cost(ticks: u32, count: usize) -> u32 {
        BREAK * count as u32 + BREAK_PER_TICK * ticks
    }

    /// The steps from node `i`, with their cost.
    fn moves(&mut self, reader: &Reader, i: usize, out: &mut Vec<(Leg, u32)>) {
        out.clear();
        let node = self.nodes[i].leg.to;
        let came = self.nodes[i].leg.how;
        // a block laid under the feet holds them, though the world has none there yet
        let on_ground =
            self.solid(reader, node - IVec3::Y) || matches!(came, Move::Pillar | Move::Bridge);
        let here = self.get(reader, node);
        let swimming = here == Cell::Water;
        for step in STEPS {
            let next = node + step;
            if step.x != 0 && step.z != 0 {
                let sx = node + IVec3::new(step.x, 0, 0);
                let sz = node + IVec3::new(0, 0, step.z);
                if self.fits(reader, sx)
                    && self.fits(reader, sz)
                    && self.fits(reader, next)
                    && self.holds(reader, next)
                {
                    let wet = self.get(reader, next) == Cell::Water;
                    out.push((
                        Leg::new(next, Move::Walk),
                        if wet { SWIM + 10 } else { DIAGONAL },
                    ));
                }
                continue;
            }
            let (feet, head) = (self.get(reader, next), self.get(reader, next + IVec3::Y));
            let through = |cell: Cell| {
                matches!(
                    cell,
                    Cell::Open | Cell::Ladder | Cell::Water | Cell::Door { .. }
                )
            };
            if through(feet) && through(head) {
                let door = match (feet, head) {
                    (Cell::Door { open: false }, _) => Some(next),
                    (_, Cell::Door { open: false }) => Some(next + IVec3::Y),
                    _ => None,
                };
                if self.holds(reader, next) {
                    let wet = feet == Cell::Water;
                    let under = wet && head == Cell::Water;
                    let cost = match (wet, door) {
                        (true, _) => SWIM + if under { UNDER } else { 0 },
                        (false, Some(_)) => FLAT + DOOR,
                        (false, None) => FLAT,
                    };
                    out.push((
                        Leg {
                            door,
                            ..Leg::new(next, Move::Walk)
                        },
                        cost,
                    ));
                    continue;
                }
                if door.is_some() {
                    continue;
                }
                let mut landed = false;
                for down in 1..=MAX_DROP {
                    let at = next - IVec3::Y * down;
                    if !self.pass(reader, at) {
                        break;
                    }
                    if self.holds(reader, at) {
                        out.push((
                            Leg::new(at, Move::Drop),
                            FLAT + DROP_PER_BLOCK * down as u32,
                        ));
                        landed = true;
                        break;
                    }
                }
                if !landed
                    && self.fillers
                    && on_ground
                    && !swimming
                    && self.get(reader, next - IVec3::Y) == Cell::Open
                {
                    out.push((Leg::new(next, Move::Bridge), BRIDGE));
                }
                continue;
            }
            // In the way: a step to jump onto, the room over it broken if need be
            if self.solid(reader, next) {
                let up = next + IVec3::Y;
                let mut breaks = Vec::new();
                let room = [node + IVec3::Y * 2, up + IVec3::Y, up];
                if let Some(ticks) = self.clear(reader, &room, &mut breaks) {
                    if self.pass(reader, up) || !breaks.is_empty() {
                        let cost = STEP_UP + Self::break_cost(ticks, breaks.len());
                        out.push((
                            Leg {
                                breaks,
                                ..Leg::new(up, Move::Up)
                            },
                            cost,
                        ));
                    }
                }
            }
            // or a way broken straight through, on ground
            if self.solid(reader, next - IVec3::Y) {
                let mut breaks = Vec::new();
                if let Some(ticks) = self.clear(reader, &[next + IVec3::Y, next], &mut breaks) {
                    if !breaks.is_empty() {
                        let cost = FLAT + Self::break_cost(ticks, breaks.len());
                        out.push((
                            Leg {
                                breaks,
                                ..Leg::new(next, Move::Walk)
                            },
                            cost,
                        ));
                    }
                }
            }
        }
        let (above, below) = (node + IVec3::Y, node - IVec3::Y);
        // Up and down a ladder, or in water
        match (here, self.get(reader, above)) {
            (Cell::Ladder, Cell::Ladder) | (Cell::Water, Cell::Water)
                if self.pass(reader, above + IVec3::Y) =>
            {
                let how = if swimming { Move::Swim } else { Move::Climb };
                out.push((Leg::new(above, how), CLIMB));
            }
            _ => {}
        }
        match self.get(reader, below) {
            Cell::Ladder => out.push((Leg::new(below, Move::Climb), CLIMB)),
            Cell::Water => out.push((Leg::new(below, Move::Swim), CLIMB + UNDER)),
            _ => {}
        }
        // A pillar: a jump, a block laid where the feet were
        if self.fillers && on_ground && here == Cell::Open && self.pass(reader, above) {
            let mut breaks = Vec::new();
            if let Some(ticks) = self.clear(reader, &[above + IVec3::Y], &mut breaks) {
                let cost = PILLAR + Self::break_cost(ticks, breaks.len());
                out.push((
                    Leg {
                        breaks,
                        ..Leg::new(above, Move::Pillar)
                    },
                    cost,
                ));
            }
        }
    }

    /// Expands at most `budget` more nodes: the way, once the search is over, and the nodes it
    /// expanded this time.
    fn run(&mut self, reader: &Reader, budget: usize) -> (Option<Found>, usize) {
        let mut spent = 0;
        let mut moves = Vec::new();
        let mut reached = None;
        let mut over = false;
        loop {
            let Some(Reverse((_, cost, i))) = self.open.pop() else {
                over = true;
                break;
            };
            if cost > self.nodes[i].cost {
                continue;
            }
            let node = self.nodes[i].leg.to;
            if self.target.reached(node) {
                reached = Some(i);
                over = true;
                break;
            }
            if self.expanded >= NODES {
                over = true;
                break;
            }
            if spent >= budget {
                // taken up again at the next tick
                self.open
                    .push(Reverse((cost + self.target.estimate(node), cost, i)));
                break;
            }
            self.expanded += 1;
            spent += 1;
            self.moves(reader, i, &mut moves);
            for (leg, step) in moves.drain(..) {
                let next = leg.to;
                if (next - self.start).abs().max_element() > RANGE {
                    continue;
                }
                let cost = cost + step;
                let j = match self.index.get(&next) {
                    Some(&j) if self.nodes[j].cost <= cost => continue,
                    Some(&j) => {
                        self.nodes[j] = Node { cost, from: i, leg };
                        j
                    }
                    None => {
                        self.nodes.push(Node { cost, from: i, leg });
                        self.index.insert(next, self.nodes.len() - 1);
                        self.nodes.len() - 1
                    }
                };
                let left = self.target.estimate(next);
                if left < self.best.0 {
                    self.best = (left, j);
                }
                self.open.push(Reverse((cost + left, cost, j)));
            }
        }
        if !over {
            return (None, spent);
        }
        let (last, reaches) = match reached {
            Some(i) => (i, true),
            None => (self.best.1, false),
        };
        let mut legs = Vec::new();
        let mut i = last;
        while i != 0 {
            legs.push(self.nodes[i].leg.clone());
            i = self.nodes[i].from;
        }
        legs.reverse();
        (Some(Found { legs, reaches }), spent)
    }
}

impl Search {
    /// Why a search that may break and lay blocks met no way to its goal, read from the cell
    /// nearest to it: the rule of the legs that stopped it, and that cell. A rule is a word for
    /// the black box (`crate::agent::blackbox`), never read by the legs.
    fn refusal(&self, reader: &Reader) -> (&'static str, IVec3) {
        let nearest = self.nodes[self.best.1].leg.to;
        let Target::Cell(goal) = self.target else {
            return ("no_way_on", nearest);
        };
        if self.expanded >= NODES {
            return ("search_budget", nearest);
        }
        if (goal - self.start).abs().max_element() > RANGE {
            return ("out_of_range", nearest);
        }
        let across = IVec3::new(goal.x - nearest.x, 0, goal.z - nearest.z);
        if across.abs().max_element() <= 1 {
            // right above or below: the legs dig no shaft down, and rise only on pillars
            if goal.y < nearest.y {
                return ("vertical_shaft", nearest);
            }
            if goal.y > nearest.y + 1 {
                return match self.fillers {
                    false => ("no_block_to_pillar", nearest),
                    true => ("no_room_to_rise", nearest),
                };
            }
        }
        // the cell the next step toward the goal would go through
        let step = across.clamp(IVec3::NEG_ONE, IVec3::ONE);
        let ahead = nearest
            + if step == IVec3::ZERO {
                IVec3::NEG_Y
            } else {
                step
            };
        let rule = match [reader.cell(ahead), reader.cell(ahead + IVec3::Y)] {
            [Cell::Hazard, _] | [_, Cell::Hazard] => "hazard",
            [Cell::Unknown, _] | [_, Cell::Unknown] => "unloaded",
            [Cell::Solid { breaks: None }, _] | [_, Cell::Solid { breaks: None }] => "unbreakable",
            [Cell::Tall, _] | [_, Cell::Tall] => "too_tall",
            [Cell::Water, _] => "water",
            [Cell::Open, _] if !self.fillers => "gap_without_blocks",
            _ => "no_way_on",
        };
        (rule, nearest)
    }
}

/// The most lines the legs keep for the black box, when nothing takes them.
const MOST_NOTES: usize = 64;

/// Notes the line `ev` of the legs in `notes`, for the black box.
fn note(notes: &mut Vec<Note>, ev: &'static str, fields: serde_json::Value) {
    if notes.len() >= MOST_NOTES {
        notes.remove(0);
    }
    notes.push((Src::Legs, ev, fields));
}

/// The way from `start` to `goal` over `chunks` for `player`, keeping out of `protected`, in
/// one go: for the tests and the tools that want it at once.
pub fn find(
    chunks: &ChunkMap,
    player: &Player,
    protected: &[Zone],
    start: IVec3,
    goal: IVec3,
) -> (Option<Found>, usize) {
    let reader = Reader {
        chunks,
        player,
        protected,
    };
    let fillers = filler_slot(player).is_some();
    let mut search = Search::new(start, Target::Cell(goal), fillers, false);
    let (found, spent) = search.run(&reader, NODES);
    if found.as_ref().is_some_and(|found| found.reaches) {
        return (found, spent);
    }
    let mut search = Search::new(start, Target::Cell(goal), fillers, true);
    let (found, more) = search.run(&reader, NODES);
    (found, spent + more)
}

/// How hard the legs try, once the body does not get on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
enum Tier {
    #[default]
    Walking,
    /// A new search, and a jump.
    Search,
    /// A step aside.
    Aside,
    /// The block ahead broken.
    Break,
    /// A block laid under the feet.
    Pillar,
    /// Nothing worked: the legs say so, and go round the tiers again.
    Told,
}

impl Tier {
    fn next(self) -> Self {
        match self {
            Self::Walking => Self::Search,
            Self::Search => Self::Aside,
            Self::Aside => Self::Break,
            Self::Break => Self::Pillar,
            Self::Pillar | Self::Told => Self::Told,
        }
    }
}

/// A door the legs opened, to shut once past it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Opened {
    at: IVec3,
    /// Whether the body went through it.
    passed: bool,
    /// The ticks spent shutting it.
    shutting: u32,
}

/// The legs of a body of Claude: its way and how it goes.
#[derive(Clone, Debug, Default)]
pub struct Legs {
    /// The zones the legs never break a block in: the base, the builds.
    pub protected: Vec<Zone>,
    /// The steps of the way, the next first.
    path: Vec<Leg>,
    /// The cell of the goal the way goes to.
    path_to: Option<IVec3>,
    /// Whether the way reaches its goal, or the nearest cell the search met.
    reaches: bool,
    /// The search under way, and the goal it is for.
    search: Option<(IVec3, Search)>,
    repath_in: u32,
    /// The ticks the next step has taken.
    leg_ticks: u32,
    /// The doors opened on the way, to shut behind.
    opened: Vec<Opened>,
    /// The ticks before the next click on a door.
    click_wait: u32,
    /// How hard the legs try, where the body stood when they began to, and the ticks it has
    /// not moved since.
    tier: Tier,
    anchor: Vec3,
    still: u32,
    /// The ticks of a step aside left, and its way.
    aside: u32,
    aside_way: Vec2,
    /// Where the body is stuck, once the legs tried all they know, and how far it was from its
    /// goal then: it is no longer once nearer.
    pub stuck_at: Option<IVec3>,
    told_left: f32,
    /// The nearest the body came to its goal.
    best_left: f32,
    /// The nodes the searches of these legs expanded, in all (for the tests and the reports).
    pub expanded: usize,
    /// The rule that refused the last way searched to its goal, if one did (for the black box).
    pub refused: Option<&'static str>,
    /// What the legs noted for the black box, until it is taken (`take_notes`), and whether
    /// they told the way to this goal was found.
    notes: Vec<Note>,
    found_told: bool,
}

/// What the legs do this tick, for the pilot to make into its input.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stride {
    pub wish: Option<Vec2>,
    pub jump: bool,
    /// Whether the jump key is held though the feet are off the ground: up a ladder, in water.
    pub hold_jump: bool,
    pub sneak: bool,
    /// The block broken, with the slot to hold.
    pub mine: Option<(IVec3, Option<u32>)>,
    /// The cell a block is laid in, with the slot of the block.
    pub place: Option<(IVec3, u32)>,
    /// The door or gate clicked on.
    pub click: Option<IVec3>,
    /// Whether the last search found no way to the goal.
    pub no_path: bool,
}

/// The middle of a cell.
fn centre(cell: IVec3) -> Vec3 {
    cell.as_vec3() + Vec3::splat(0.5)
}

/// The way across from `feet` to the middle of `cell`, none once there.
fn toward(feet: Vec3, cell: IVec3, near: f32) -> Option<Vec2> {
    let to = centre(cell);
    let flat = Vec2::new(to.x - feet.x, to.z - feet.z);
    (flat.length() > near).then(|| flat.normalize_or_zero())
}

/// Whether the box of `player` overlaps `cell`.
fn overlaps(player: &Player, feet: Vec3, cell: IVec3) -> bool {
    let half = player.width / 2.0;
    let low = cell.as_vec3();
    feet.x + half > low.x
        && feet.x - half < low.x + 1.0
        && feet.z + half > low.z
        && feet.z - half < low.z + 1.0
        && feet.y < low.y + 1.0
        && feet.y + player.height > low.y
}

/// Whether the cell `at` holds a shut door or gate, or an open one.
fn door_state(chunks: &ChunkMap, at: IVec3) -> Option<bool> {
    let id = chunks.get_block(at)?.id;
    if id.door().is_some() {
        return Some(
            matches!(id, BlockId::OpenDoor | BlockId::OpenDoorTop)
                || matches!(id.form(), Some(Form::Door { open: true, .. })),
        );
    }
    match id.form() {
        Some(Form::FenceGate { open }) => Some(open),
        _ => None,
    }
}

/// Whether the cell `at` holds a block to break (no liquid).
fn breakable_here(chunks: &ChunkMap, at: IVec3) -> bool {
    chunks
        .get_block(at)
        .is_some_and(|block| block.id.get_visibility() != BlockTransparency::Liquid)
}

impl Legs {
    /// The cell of the goal the way goes to.
    pub fn goal(&self) -> Option<IVec3> {
        self.path_to
    }

    /// Notes the line `ev` of the legs for the black box.
    fn note(&mut self, ev: &'static str, fields: serde_json::Value) {
        note(&mut self.notes, ev, fields);
    }

    /// What the legs noted for the black box since the last call.
    pub fn take_notes(&mut self) -> Vec<Note> {
        std::mem::take(&mut self.notes)
    }

    /// The way still to go.
    pub fn path(&self) -> &[Leg] {
        &self.path
    }

    /// Forgets the way: a new one is searched at the next tick.
    pub fn forget(&mut self) {
        self.path.clear();
        self.search = None;
        self.repath_in = 0;
        self.leg_ticks = 0;
    }

    /// Stops: no goal.
    pub fn rest(&mut self) {
        self.forget();
        self.path_to = None;
        self.best_left = f32::MAX;
        self.tier = Tier::Walking;
        self.still = 0;
        self.aside = 0;
        self.stuck_at = None;
    }

    /// The stride of `player` standing, with no way to go: a door it came through shut behind
    /// it, if one is to be.
    pub fn idle(&mut self, player: &Player, chunks: &ChunkMap) -> Option<Stride> {
        self.click_wait = self.click_wait.saturating_sub(1);
        let feet = player.position - Vec3::Y * player.height / 2.0;
        self.shut_behind(player, chunks, feet, player.standing_eyes())
    }

    /// The stride of `player` toward `goal` (its feet) this tick, spending at most the nodes of
    /// `nodes_left` on a search.
    pub fn stride(
        &mut self,
        player: &Player,
        chunks: &ChunkMap,
        goal: Vec3,
        nodes_left: &mut usize,
    ) -> Stride {
        let feet = player.position - Vec3::Y * player.height / 2.0;
        let feet_cell = (feet + Vec3::Y * 0.01).floor().as_ivec3();
        let eyes = player.standing_eyes();
        self.click_wait = self.click_wait.saturating_sub(1);

        // A door opened on the way is shut once the body is through it
        if let Some(stride) = self.shut_behind(player, chunks, feet, eyes) {
            return stride;
        }

        // The way: searched again when the goal moves, when it is old, or when it ran out
        let goal_cell = (goal + Vec3::Y * 0.01).floor().as_ivec3();
        if self.path_to != Some(goal_cell) {
            // a goal that moves a little (a mob followed) keeps the way, searched again soon
            let near = self
                .path_to
                .is_some_and(|old| (old - goal_cell).abs().max_element() <= 2);
            if !near {
                self.refused = None;
                self.found_told = false;
                self.note(
                    "path_asked",
                    json!({ "start": feet_cell.to_array(), "goal": goal_cell.to_array() }),
                );
                self.best_left = f32::MAX;
                self.path.clear();
                self.search = None;
                self.repath_in = 0;
                self.leg_ticks = 0;
            }
            self.path_to = Some(goal_cell);
        }
        let due = self.repath_in == 0;
        if due && self.search.is_none() {
            let across = Vec2::new(
                (goal_cell - feet_cell).x as f32,
                (goal_cell - feet_cell).z as f32,
            );
            let target = if across.length() > (RANGE - 8) as f32 {
                let step = across.normalize() * SPAN as f32;
                let column =
                    feet_cell + IVec3::new(step.x.round() as i32, 0, step.y.round() as i32);
                Target::Column(column.x, column.z)
            } else {
                Target::Cell(goal_cell)
            };
            let fillers = filler_slot(player).is_some();
            self.search = Some((goal_cell, Search::new(feet_cell, target, fillers, false)));
        }
        let mut no_path = false;
        let mut retry = None;
        if let Some((_, search)) = self.search.as_mut() {
            let budget = TICK_NODES.min(*nodes_left);
            if budget > 0 {
                shared::perf_scope!("server.bots.legs");
                let reader = Reader {
                    chunks,
                    player,
                    protected: &self.protected,
                };
                let (found, spent) = search.run(&reader, budget);
                *nodes_left = nodes_left.saturating_sub(spent);
                self.expanded += spent;
                if let Some(found) = found {
                    let column = matches!(search.target, Target::Column(..));
                    // no way round: one that breaks and lays blocks, at once
                    if !found.reaches && !search.works {
                        retry = Some(search.target);
                    }
                    let seen = search.expanded;
                    let refusal = (!found.reaches && search.works && !column)
                        .then(|| search.refusal(&reader));
                    match refusal {
                        Some((rule, nearest)) => {
                            let fresh = self.refused != Some(rule);
                            self.refused = Some(rule);
                            if fresh {
                                let cut = found.legs.len();
                                note(
                                    &mut self.notes,
                                    "path_refused",
                                    json!({
                                        "start": feet_cell.to_array(),
                                        "goal": goal_cell.to_array(),
                                        "rule": rule,
                                        "at": nearest.to_array(),
                                        "nearest": nearest.to_array(),
                                        "seen": seen,
                                        "cut": cut,
                                    }),
                                );
                            }
                        }
                        None if found.reaches && !self.found_told => {
                            self.refused = None;
                            self.found_told = true;
                            note(
                                &mut self.notes,
                                "path_found",
                                json!({
                                    "goal": goal_cell.to_array(),
                                    "length": found.legs.len(),
                                    "seen": seen,
                                    "works": search.works,
                                }),
                            );
                        }
                        None => {}
                    }
                    self.reaches = found.reaches || column;
                    // a stretch that got nowhere is no way either
                    no_path =
                        retry.is_none() && !found.reaches && !(column && !found.legs.is_empty());
                    self.path = found.legs;
                    // the body walked on while the search ran: the steps it is past are behind
                    if let Some(i) = self
                        .path
                        .iter()
                        .take(8)
                        .rposition(|leg| leg.to == feet_cell)
                    {
                        self.path.drain(..=i);
                    }
                    self.search = None;
                    self.repath_in = REPATH_TICKS;
                    self.leg_ticks = 0;
                }
            }
        }
        if let Some(target) = retry {
            let fillers = filler_slot(player).is_some();
            self.search = Some((goal_cell, Search::new(feet_cell, target, fillers, true)));
        }
        self.repath_in = self.repath_in.saturating_sub(1);
        if !self.reaches && self.path.is_empty() && self.search.is_none() {
            no_path = true;
        }

        // The steps behind
        while let Some(leg) = self.path.first() {
            let to = centre(leg.to);
            let across = Vec2::new(to.x - feet.x, to.z - feet.z).length();
            let dy = leg.to.y - feet_cell.y;
            let done = match leg.how {
                Move::Walk | Move::Drop | Move::Swim => across < 0.4 && dy.abs() <= 1,
                Move::Up | Move::Bridge => across < 0.4 && dy <= 0,
                Move::Climb | Move::Pillar => {
                    across < 0.6 && dy <= 0 && (leg.how != Move::Pillar || player.on_ground)
                }
            };
            if !done {
                break;
            }
            self.path.remove(0);
            self.leg_ticks = 0;
            if self.path.is_empty() {
                // at the end of a stretch, or of a way that stopped short: the next one
                self.repath_in = 0;
            }
        }

        let mut stride = self.step(player, chunks, feet, feet_cell, eyes, goal);
        stride.no_path = no_path;
        let left = feet.distance(goal);
        self.follow(player, chunks, feet, feet_cell, left, &mut stride);
        stride
    }

    /// The stride of the next step of the way.
    fn step(
        &mut self,
        player: &Player,
        chunks: &ChunkMap,
        feet: Vec3,
        feet_cell: IVec3,
        eyes: Vec3,
        goal: Vec3,
    ) -> Stride {
        let in_liquid =
            shared::players::collision::is_player_in_liquid(&player.position, player, chunks);
        let mut stride = Stride {
            hold_jump: in_liquid,
            ..Default::default()
        };
        // a body inside a block (come back into the ground) jumps out of it toward its goal,
        // as a bot does: no way starts from there
        let embedded = chunks
            .get_block(feet_cell)
            .is_some_and(|block| matches!(block.id.get_hitbox(), BlockHitbox::FullBlock));
        if embedded {
            let flat = Vec2::new(goal.x - feet.x, goal.z - feet.z);
            stride.wish = Some(flat.normalize_or_zero()).filter(|wish| *wish != Vec2::ZERO);
            stride.jump = true;
            self.repath_in = 0;
            return stride;
        }
        if self.aside > 0 {
            self.aside -= 1;
            stride.wish = Some(self.aside_way);
            stride.jump = true;
            return stride;
        }
        let Some(leg) = self.path.first().cloned() else {
            // at the cell of the goal, the last steps to it; else no way (yet): the body waits
            // where it stands, never walking blind off the world
            let flat = Vec2::new(goal.x - feet.x, goal.z - feet.z);
            let wish = Some(flat.normalize_or_zero()).filter(|wish| *wish != Vec2::ZERO);
            if self.reaches && flat.length() < 1.5 {
                stride.wish = wish;
            } else if self.search.is_none() {
                // no way at all (a body come back inside a block): straight at the goal as a
                // bot goes, only onto ground that is there
                stride.wish = wish.filter(|wish| {
                    let ahead = (feet + Vec3::new(wish.x, 0.0, wish.y) * 0.8 + Vec3::Y * 0.01)
                        .floor()
                        .as_ivec3();
                    let solid = |at: IVec3| {
                        chunks.get_block(at).is_some_and(|block| {
                            !matches!(block.id.get_hitbox(), BlockHitbox::None)
                        })
                    };
                    !solid(ahead + IVec3::Y)
                        && (1..=MAX_DROP + 1).any(|down| solid(ahead - IVec3::Y * down))
                });
            }
            return stride;
        };
        self.leg_ticks += 1;
        // A door on the way: in reach of it, the body stops and clicks it open
        if let Some(door) = leg.door {
            if door_state(chunks, door) == Some(false) {
                if eyes.distance(centre(door)) <= DOOR_REACH {
                    stride.click = self.click(door);
                    if !self.opened.iter().any(|opened| opened.at == door) {
                        self.opened.push(Opened {
                            at: door,
                            passed: false,
                            shutting: 0,
                        });
                    }
                    return stride;
                }
                stride.wish = toward(feet, door, 0.1);
                return stride;
            }
        }
        // The blocks in the way, from the top, each with the tool that breaks it fastest
        if let Some(&cell) = leg
            .breaks
            .iter()
            .find(|&&cell| breakable_here(chunks, cell))
        {
            if eyes.distance(centre(cell)) <= super::BLOCK_REACH - 0.3 {
                let id = chunks.get_block(cell).map(|block| block.id);
                stride.mine = Some((cell, id.and_then(|id| tool_slot(player, id))));
                return stride;
            }
            stride.wish = toward(feet, cell, 0.1);
            return stride;
        }
        match leg.how {
            Move::Pillar => {
                let under = leg.to - IVec3::Y;
                stride.wish = toward(feet, under, 0.15);
                if chunks.get_block(under).is_none() {
                    match filler_slot(player) {
                        Some(slot) => {
                            stride.jump = stride.wish.is_none();
                            // laid once the feet are out of its cell
                            if feet.y > under.y as f32 + 1.0 - 0.05
                                || !overlaps(player, feet, under)
                            {
                                stride.place = Some((under, slot));
                            }
                        }
                        None => self.forget(),
                    }
                }
            }
            Move::Bridge => {
                let under = leg.to - IVec3::Y;
                if chunks.get_block(under).is_none() {
                    match filler_slot(player) {
                        Some(slot) => {
                            stride.sneak = true;
                            stride.wish = toward(feet, leg.to, 0.1);
                            stride.place = Some((under, slot));
                        }
                        None => self.forget(),
                    }
                } else {
                    stride.wish = toward(feet, leg.to, 0.1);
                }
            }
            Move::Climb => {
                stride.wish = toward(feet, leg.to, 0.15);
                if leg.to.y > feet_cell.y {
                    stride.hold_jump = true;
                    stride.jump = true;
                }
            }
            Move::Swim => {
                stride.wish = toward(feet, leg.to, 0.15);
                stride.hold_jump = leg.to.y >= feet_cell.y;
            }
            Move::Up => {
                stride.wish = toward(feet, leg.to, 0.1);
                let to = centre(leg.to);
                let across = Vec2::new(to.x - feet.x, to.z - feet.z).length();
                if across < 1.6 {
                    stride.jump = true;
                    stride.hold_jump |= in_liquid
                        || chunks
                            .get_block(feet_cell)
                            .is_some_and(|b| b.id.is_climbable());
                }
            }
            Move::Walk | Move::Drop => {
                stride.wish = toward(feet, leg.to, 0.1);
            }
        }
        stride
    }

    /// Clicks on the door `at`: at once, then again only once the last click had time to show.
    fn click(&mut self, at: IVec3) -> Option<IVec3> {
        if self.click_wait > 0 {
            return None;
        }
        self.click_wait = CLICK_TICKS;
        Some(at)
    }

    /// The stride that shuts a door the legs opened, once the body is through it.
    fn shut_behind(
        &mut self,
        player: &Player,
        chunks: &ChunkMap,
        feet: Vec3,
        eyes: Vec3,
    ) -> Option<Stride> {
        let mut shut = None;
        let mut i = 0;
        while i < self.opened.len() {
            let opened = self.opened[i];
            let state = door_state(chunks, opened.at);
            let cells = [opened.at, opened.at + IVec3::Y, opened.at - IVec3::Y];
            let in_it = cells.iter().any(|&cell| overlaps(player, feet, cell));
            let near = eyes.distance(centre(opened.at));
            let forget = state.is_none()
                || (state == Some(false) && opened.passed)
                || near > super::BLOCK_REACH + 2.0
                || opened.shutting > SHUT_TICKS;
            if forget {
                self.opened.remove(i);
                continue;
            }
            let opened = &mut self.opened[i];
            if in_it {
                opened.passed = true;
            }
            // through it, out of its swing, and the way does not go back through it
            let back = self
                .path
                .iter()
                .take(3)
                .any(|leg| leg.door == Some(opened.at) || leg.to == opened.at);
            if shut.is_none()
                && opened.passed
                && !in_it
                && state == Some(true)
                && !back
                && near <= DOOR_REACH
            {
                opened.shutting += 1;
                shut = Some(opened.at);
            }
            i += 1;
        }
        let at = shut?;
        Some(Stride {
            click: self.click(at),
            ..Default::default()
        })
    }

    /// Follows how the body gets on: when it does not, the legs try harder, a tier at a time.
    fn follow(
        &mut self,
        player: &Player,
        chunks: &ChunkMap,
        feet: Vec3,
        feet_cell: IVec3,
        left: f32,
        stride: &mut Stride,
    ) {
        // stuck until it gets nearer to its goal, whatever it tries meanwhile
        if self.stuck_at.is_some() && left < self.told_left - MOVED * 3.0 {
            self.stuck_at = None;
        }
        // getting on: across, or up or down once standing, or along a ladder or in water
        let across = Vec2::new(feet.x - self.anchor.x, feet.z - self.anchor.z).length();
        let rises = matches!(
            self.path.first().map(|leg| leg.how),
            Some(Move::Climb | Move::Swim | Move::Up)
        );
        let up_down = (feet.y - self.anchor.y).abs() > 0.9 && (player.on_ground || rises);
        // the tiers start again only once the body is nearer to its goal than it ever was:
        // a body that steps about where it is stuck is still stuck
        if left < self.best_left - 1.0 {
            self.best_left = left;
            self.tier = Tier::Walking;
        }
        if across > MOVED || up_down {
            self.anchor = feet;
            self.still = 0;
            return;
        }
        let working = stride.mine.is_some() || stride.click.is_some() || stride.place.is_some();
        // no way found, and none searched: the body stands, and is stuck once it waited
        if self.path.is_empty() && self.search.is_none() && !working && stride.wish.is_none() {
            self.still += 1;
            if self.still >= STILL_TICKS * 3 {
                self.still = 0;
                if self.stuck_at.is_none() {
                    self.told_left = left;
                    let goal = self.path_to.map(|goal| goal.to_array());
                    self.note(
                        "stuck",
                        json!({ "at": feet_cell.to_array(), "goal": goal, "why": "no_way" }),
                    );
                }
                self.stuck_at = Some(feet_cell);
            }
            return;
        }
        let wants = stride.wish.is_some() || stride.jump;
        if working && self.leg_ticks < LEG_TICKS {
            return;
        }
        if !wants && !working {
            return;
        }
        self.still += 1;
        if self.still < STILL_TICKS && self.leg_ticks < LEG_TICKS {
            return;
        }
        self.still = 0;
        self.leg_ticks = 0;
        self.tier = self.tier.next();
        let ahead = stride
            .wish
            .map(|wish| {
                if wish.x.abs() >= wish.y.abs() {
                    IVec3::new(wish.x.signum() as i32, 0, 0)
                } else {
                    IVec3::new(0, 0, wish.y.signum() as i32)
                }
            })
            .unwrap_or(IVec3::X);
        let attempt = self.tier;
        let effect = match self.tier {
            Tier::Walking => return,
            Tier::Search => {
                self.forget();
                stride.jump = true;
                "searched_again"
            }
            Tier::Aside => {
                let way = stride.wish.unwrap_or(Vec2::X);
                // to one side, then the other next time
                self.aside_way = if self.aside_way.perp_dot(way) > 0.0 {
                    -way.perp()
                } else {
                    way.perp()
                };
                self.aside = ASIDE_TICKS;
                "stepped_aside"
            }
            Tier::Break => {
                let reader = Reader {
                    chunks,
                    player,
                    protected: &self.protected,
                };
                let cells = [feet_cell + ahead + IVec3::Y, feet_cell + ahead];
                let breaks: Vec<IVec3> = cells
                    .into_iter()
                    .filter(|&cell| matches!(reader.cell(cell), Cell::Solid { breaks: Some(_) }))
                    .collect();
                if breaks.is_empty() {
                    "nothing_to_break"
                } else {
                    self.path.insert(
                        0,
                        Leg {
                            breaks,
                            ..Leg::new(feet_cell + ahead, Move::Walk)
                        },
                    );
                    self.repath_in = REPATH_TICKS;
                    "broke_ahead"
                }
            }
            Tier::Pillar => {
                let room = chunks.get_block(feet_cell + IVec3::Y * 2).is_none();
                if room && player.on_ground && filler_slot(player).is_some() {
                    self.path
                        .insert(0, Leg::new(feet_cell + IVec3::Y, Move::Pillar));
                    self.repath_in = REPATH_TICKS;
                    "laid_a_pillar"
                } else {
                    "no_pillar"
                }
            }
            Tier::Told => {
                if self.stuck_at.is_none() {
                    self.told_left = left;
                    let goal = self.path_to.map(|goal| goal.to_array());
                    self.note(
                        "stuck",
                        json!({ "at": feet_cell.to_array(), "goal": goal, "why": "tried_all" }),
                    );
                }
                self.stuck_at = Some(feet_cell);
                // and round the tiers again
                self.tier = Tier::Walking;
                self.forget();
                "told"
            }
        };
        let attempt = format!("{attempt:?}").to_lowercase();
        let at = feet_cell.to_array();
        self.note(
            "unstick",
            json!({ "attempt": attempt, "effect": effect, "at": at }),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::players::game_mode::GameMode;
    use shared::world::{BlockData, BlockDirection, ItemId, ItemStack};

    /// A floor of stone at y = 0 over x, z in -20..20, loaded around, and a body at the origin.
    fn floor() -> (ChunkMap, Player) {
        let mut chunks = ChunkMap::with_loaded_region(IVec3::splat(-32), IVec3::splat(31));
        chunks.fill_box(
            IVec3::new(-20, 0, -20),
            IVec3::new(20, 0, 20),
            BlockId::Stone,
        );
        let mut player = Player::new(
            1,
            "body".into(),
            Vec3::new(0.5, 1.9, 0.5),
            Default::default(),
        );
        player.game_mode = GameMode::Survival;
        (chunks, player)
    }

    /// The lowest tool that harvests stone, from the data.
    fn pickaxe() -> ItemId {
        ItemId::all()
            .filter(|item| {
                item.tool()
                    .is_some_and(|tool| BlockId::Stone.is_harvested_by(Some(tool)))
            })
            .min_by_key(|item| item.tool().map(|tool| tool.tier.mining_level()))
            .expect("a tool harvests stone")
    }

    fn give(player: &mut Player, item: ItemId, nb: u32) {
        player.inventory.add_item_to_inventory(ItemStack {
            item_id: item,
            item_type: item.get_default_type(),
            nb,
        });
    }

    fn put(chunks: &mut ChunkMap, at: IVec3, id: BlockId) {
        chunks.set_block(at, BlockData::new(id, BlockDirection::Front));
    }

    /// A wall of `id` two high along x = 3, across the floor.
    fn wall(chunks: &mut ChunkMap, id: BlockId) {
        chunks.fill_box(IVec3::new(3, 1, -20), IVec3::new(3, 2, 20), id);
    }

    /// The bug caught: the walker of the bots took a closed door for a wall, and a body never
    /// went into a house. Its way goes through the door, which it opens.
    #[test]
    fn the_way_goes_through_a_closed_door_which_it_opens() {
        let (mut chunks, player) = floor();
        wall(&mut chunks, BlockId::OakPlanks);
        put(&mut chunks, IVec3::new(3, 1, 0), BlockId::Door);
        put(&mut chunks, IVec3::new(3, 2, 0), BlockId::DoorTop);
        let (found, _) = find(
            &chunks,
            &player,
            &[],
            IVec3::new(0, 1, 0),
            IVec3::new(6, 1, 0),
        );
        let found = found.unwrap();
        assert!(found.reaches);
        assert!(found
            .legs
            .iter()
            .any(|leg| leg.door == Some(IVec3::new(3, 1, 0))));
        assert!(
            found.legs.iter().all(|leg| leg.breaks.is_empty()),
            "{found:?}"
        );
    }

    /// The bug caught: a body broke its way through what someone built. Through a wall of
    /// planks there is no way; through a wall of rock there is one, broken.
    #[test]
    fn the_legs_break_the_rock_in_the_way_but_never_a_built_wall() {
        let (mut chunks, player) = floor();
        // a pit around the goal so that no way goes round the wall
        wall(&mut chunks, BlockId::OakPlanks);
        let (found, _) = find(
            &chunks,
            &player,
            &[],
            IVec3::new(0, 1, 0),
            IVec3::new(6, 1, 0),
        );
        assert!(!found.is_some_and(|found| found.reaches));

        wall(&mut chunks, BlockId::Stone);
        let (found, _) = find(
            &chunks,
            &player,
            &[],
            IVec3::new(0, 1, 0),
            IVec3::new(6, 1, 0),
        );
        assert!(
            !found.is_some_and(|found| found.reaches),
            "no rock is dug by hand"
        );
        let mut player = player;
        give(&mut player, pickaxe(), 1);
        let (found, _) = find(
            &chunks,
            &player,
            &[],
            IVec3::new(0, 1, 0),
            IVec3::new(6, 1, 0),
        );
        let found = found.unwrap();
        assert!(found.reaches);
        assert!(found.legs.iter().any(|leg| !leg.breaks.is_empty()));
        // and never in a zone kept
        let kept = [(IVec3::new(3, 0, -20), IVec3::new(3, 3, 20))];
        let (found, _) = find(
            &chunks,
            &player,
            &kept,
            IVec3::new(0, 1, 0),
            IVec3::new(6, 1, 0),
        );
        assert!(!found.is_some_and(|found| found.reaches));
    }

    /// The bug caught: a body at the bottom of a pit of its own digging waited there for ever.
    /// Holding blocks, it rises on pillars; without, it breaks steps up the rock.
    #[test]
    fn a_body_in_a_pit_rises_on_pillars_or_breaks_its_way_up() {
        let (mut chunks, mut player) = floor();
        chunks.fill_box(
            IVec3::new(-20, 1, -20),
            IVec3::new(20, 5, 20),
            BlockId::Stone,
        );
        for y in 1..=5 {
            chunks.remove_block(IVec3::new(0, y, 0));
        }
        let goal = IVec3::new(4, 6, 0);
        give(&mut player, ItemId::Dirt, 16);
        let (found, _) = find(&chunks, &player, &[], IVec3::new(0, 1, 0), goal);
        let found = found.unwrap();
        assert!(found.reaches, "{found:?}");
        assert!(found.legs.iter().any(|leg| leg.how == Move::Pillar));

        player.inventory.inner.clear();
        give(&mut player, pickaxe(), 1);
        let (found, _) = find(&chunks, &player, &[], IVec3::new(0, 1, 0), goal);
        let found = found.unwrap();
        assert!(found.reaches, "{found:?}");
        assert!(found.legs.iter().all(|leg| leg.how != Move::Pillar));
    }

    /// The bug caught: water was a wall to the walker, and a river cut the way. The legs swim.
    #[test]
    fn the_way_swims_across_a_river() {
        let (mut chunks, player) = floor();
        // a river two deep along x = 3..=5
        for x in 3..=5 {
            for z in -20..=20 {
                for y in -1..=0 {
                    put(&mut chunks, IVec3::new(x, y, z), BlockId::Water);
                }
                put(&mut chunks, IVec3::new(x, -2, z), BlockId::Stone);
            }
        }
        let (found, _) = find(
            &chunks,
            &player,
            &[],
            IVec3::new(0, 1, 0),
            IVec3::new(8, 1, 0),
        );
        let found = found.unwrap();
        assert!(found.reaches, "{found:?}");
        assert!(found.legs.iter().any(|leg| leg.to.x == 4));
    }

    /// The bug caught: the walker knew no ladder, and the floor above was out of reach.
    #[test]
    fn the_way_climbs_a_ladder_to_the_floor_above() {
        let (mut chunks, player) = floor();
        // a floor at y = 4 over x in 2..=8, a hole at x = 2 with a ladder up the wall at x = 1
        chunks.fill_box(
            IVec3::new(1, 1, -20),
            IVec3::new(1, 6, 20),
            BlockId::OakPlanks,
        );
        chunks.fill_box(
            IVec3::new(2, 4, -20),
            IVec3::new(8, 4, 20),
            BlockId::OakPlanks,
        );
        chunks.remove_block(IVec3::new(2, 4, 0));
        for y in 1..=4 {
            put(&mut chunks, IVec3::new(2, y, 0), BlockId::Ladder);
        }
        let start = IVec3::new(5, 1, 0);
        let mut player = player;
        player.position = centre(start) + Vec3::Y * 0.4;
        let (found, _) = find(&chunks, &player, &[], start, IVec3::new(6, 5, 0));
        let found = found.unwrap();
        assert!(found.reaches, "{found:?}");
        assert!(found.legs.iter().any(|leg| leg.how == Move::Climb));
        assert!(found
            .legs
            .iter()
            .all(|leg| leg.breaks.is_empty() && leg.how != Move::Pillar));
    }

    /// The bug caught: a body stuck over a goal in the rock under its feet, with nothing in the
    /// black box to say which rule of the legs refused the way. The legs dig no shaft down: the
    /// way to a cell right under the body is refused by that rule, and the line says it.
    #[test]
    fn a_way_refused_notes_the_rule_that_refused_it() {
        let (mut chunks, mut player) = floor();
        chunks.fill_box(
            IVec3::new(-20, -12, -20),
            IVec3::new(20, 0, 20),
            BlockId::Stone,
        );
        give(&mut player, pickaxe(), 1);
        let goal = Vec3::new(0.5, -8.0, 0.5);
        let mut legs = Legs::default();
        let mut notes = Vec::new();
        for _ in 0..40 {
            let mut nodes = ALL_TICK_NODES;
            legs.stride(&player, &chunks, goal, &mut nodes);
            notes.extend(legs.take_notes());
        }
        assert!(
            notes.iter().any(|(_, ev, _)| *ev == "path_asked"),
            "{notes:?}"
        );
        let refused = notes
            .iter()
            .find(|(_, ev, _)| *ev == "path_refused")
            .unwrap_or_else(|| panic!("no way refused: {notes:?}"));
        assert_eq!(refused.2["rule"], "vertical_shaft", "{:?}", refused.2);
        assert_eq!(legs.refused, Some("vertical_shaft"));
        // told once, not at each search again
        let told = notes
            .iter()
            .filter(|(_, ev, _)| *ev == "path_refused")
            .count();
        assert_eq!(told, 1, "{notes:?}");
    }
}
