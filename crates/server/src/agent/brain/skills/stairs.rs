//! Down a staircase to a height and back up, and mining in branches at a height.
//!
//! The staircase digs one step at a time, a cell across and a cell down (or up), two cells high
//! and one more over the step for the head as the body walks down: never the block under its
//! feet. Before it breaks a cell, it looks at the faces of that cell: lava or water there, it
//! turns a quarter and tries another way, and gives up once every way is shut. A floor missing
//! under the next step is filled with a block held. Gravel and sand that fall into a cleared
//! cell are broken again once they landed.
//!
//! Mining in branches digs a corridor two cells high and, every third cell, branches to each
//! side; it breaks every ore it sees in the walls within its reach, and lays a torch every
//! eighth cell of the corridor when it holds one.

use std::collections::HashSet;

use bevy::math::{IVec3, Vec3};
use shared::world::{ores::ORES, BlockId, ItemId, ToolKind};

use super::{
    block_at, break_orders, centre, count, feet_cell, filler, go_orders, hold, idle, in_reach,
    is_liquid, is_solid, opens_onto_danger, place_orders, slot_of, support_cells, tool_for,
    ActionGate, Hold, Ticks, ACROSS,
};
use crate::agent::brain::needs::gives_light;
use crate::agent::brain::skill::{Skill, SkillCtx, Step};
use crate::bots::BotOrders;

/// How long a body tries to walk onto its next step before it turns, in ticks.
const STEP_TICKS: u32 = 20 * 4;
/// How long it works on one cell before it turns, in ticks.
const CELL_TICKS: u32 = 20 * 20;
/// How long a body in the water swims for dry ground before a staircase gives up, in ticks.
const SHORE_TICKS: u32 = 20 * 90;
/// The length of a corridor and of a branch, and the cells between two branches.
const CORRIDOR: i32 = 24;
const BRANCH: i32 = 5;
const BRANCH_EVERY: i32 = 3;
/// The six faces of a cell.
const FACES_AROUND: [IVec3; 6] = [
    IVec3::X,
    IVec3::NEG_X,
    IVec3::Y,
    IVec3::NEG_Y,
    IVec3::Z,
    IVec3::NEG_Z,
];
/// How many cells a staircase goes round a shut way by, and how many times at most.
const AROUND: i32 = 6;
const MOST_ROUNDS: u32 = 6;
/// How far off a body walks when even the way round is shut, in blocks, how near it gets, and
/// for how long at most, in ticks.
const OFF: i32 = 12;
const OFF_REACH: f32 = 1.5;
const OFF_TICKS: u32 = 20 * 30;
/// How long a body may be off the ground before the staircase goes on as if it stood.
const ALOFT_TICKS: u32 = 20 * 2;
/// A torch every so many cells of a corridor.
const TORCH_EVERY: i32 = 8;

/// What a cell asks before the body steps on.
enum Work {
    /// Break the block of this cell.
    Break(IVec3),
    /// Lay a block in this cell, the floor of the step.
    Fill(IVec3),
    /// Nothing: the way is open.
    Clear,
    /// The way is shut: a liquid, or nothing to break it or fill it with.
    Shut(String),
}

/// What the cells `cells` (to open, in order) and `floor` (to stand on) ask.
fn work_on(ctx: &SkillCtx, cells: &[IVec3], floor: IVec3) -> Work {
    let chunks = &ctx.world_map.chunks;
    let Some(player) = ctx.player() else {
        return Work::Shut("no body".to_string());
    };
    let underfoot = support_cells(player);
    for cell in cells {
        if is_liquid(chunks, *cell) {
            // a liquid in the way is plugged with a block held, as a player does
            // a block is laid against a face: in open water there is none in sight
            let face = crate::bots::sees_a_face_to_lay(chunks, *cell, player.standing_eyes(), None);
            return match filler(player) {
                Some(_) if face => Work::Fill(*cell),
                Some(_) => Work::Shut(
                    "a liquid lies ahead, with nothing to lay a block against".to_string(),
                ),
                None => Work::Shut("a liquid lies ahead, and no block to plug it".to_string()),
            };
        }
        if is_solid(chunks, *cell) {
            // the rule of every digger: never the block under the feet
            if underfoot.contains(cell) {
                return Work::Shut("the way down is under the feet".to_string());
            }
            // water let in is plugged after, with a block held; lava is never let in
            let plugs = filler(player).is_some();
            let lava = FACES_AROUND
                .iter()
                .any(|face| block_at(chunks, *cell + *face) == Some(BlockId::Lava));
            if lava || (!plugs && opens_onto_danger(chunks, *cell)) {
                return Work::Shut("lava or water lies behind the next block".to_string());
            }
            return Work::Break(*cell);
        }
    }
    if is_liquid(chunks, floor) {
        return Work::Shut("a liquid lies under the next step".to_string());
    }
    if !is_solid(chunks, floor) {
        return match filler(player) {
            Some(_) => Work::Fill(floor),
            None => Work::Shut("no floor under the next step, and no block to lay".to_string()),
        };
    }
    Work::Clear
}

/// The orders, or the step, that do `work` for the body.
fn do_work(ctx: &SkillCtx, gate: &mut ActionGate, work: &Work) -> Option<Step> {
    let player = ctx.player()?;
    match work {
        Work::Break(cell) => {
            let block = block_at(&ctx.world_map.chunks, *cell)?;
            let slot = match tool_for(player, block) {
                Ok(slot) => slot,
                // with no pickaxe left, a block a hand breaks (slowly, for nothing) is broken
                // by hand all the same: the way out; a body with one turns from what it cannot
                // harvest
                Err(_)
                    if !holds_a_pickaxe(player)
                        && crate::bots::legs::break_ticks(player, block).is_some() =>
                {
                    None
                }
                Err(why) => return Some(Step::Failed(why)),
            };
            Some(match slot.map(hold) {
                Some(Hold::Bring(action)) => {
                    gate.sent();
                    Step::Actions(vec![action])
                }
                Some(Hold::Slot(slot)) => Step::Orders(break_orders(player, *cell, Some(slot))),
                None => Step::Orders(break_orders(player, *cell, None)),
            })
        }
        Work::Fill(cell) => {
            let slot = filler(player)?;
            Some(match hold(slot) {
                Hold::Bring(action) => {
                    gate.sent();
                    Step::Actions(vec![action])
                }
                Hold::Slot(slot) => Step::Orders(place_orders(player, *cell, slot)),
            })
        }
        Work::Clear | Work::Shut(_) => None,
    }
}

/// Whether `player` holds a pickaxe of any tier.
fn holds_a_pickaxe(player: &shared::players::Player) -> bool {
    player.inventory.inner.values().any(|stack| {
        stack
            .item_id
            .tool()
            .is_some_and(|tool| tool.kind == ToolKind::Pickaxe)
    })
}

/// How far off the middle of its cell, across its way, a body may be before it steps on: a
/// tunnel is one cell wide, and a body off its middle scrapes its wall.
const OFF_MIDDLE: f32 = 0.15;

/// The orders that walk the body from the cell `here` onto the next cell `next` of a tunnel,
/// straight, jumping onto a step up: first back to the middle of the tunnel, across its way.
fn step_orders(
    player: &shared::players::Player,
    here: IVec3,
    next: IVec3,
    jump: bool,
) -> BotOrders {
    let feet = super::feet(player);
    let way = (next - here).with_y(0);
    let middle = centre(here);
    let off = if way.x != 0 {
        feet.z - middle.z
    } else {
        feet.x - middle.x
    };
    let goal = if off.abs() > OFF_MIDDLE {
        // back onto the middle line of the tunnel, half a cell ahead: a point nearer than the
        // pilot's arrival would not move it
        let ahead = way.as_vec3() * 0.5;
        if way.x != 0 {
            Vec3::new(feet.x + ahead.x, feet.y, middle.z)
        } else {
            Vec3::new(middle.x, feet.y, feet.z + ahead.z)
        }
    } else {
        centre(next) - Vec3::Y * 0.5
    };
    BotOrders {
        goal: Some(goal),
        direct: true,
        jump: jump && off.abs() <= OFF_MIDDLE,
        ..Default::default()
    }
}

/// Goes down a staircase, or up one, until the feet are at the height `y`.
pub struct Staircase {
    y: i32,
    /// The direction it digs in, among `ACROSS`.
    side: usize,
    /// The quarter turns made since it last moved: four is every way shut.
    turns: usize,
    /// The ticks spent on the cell, or on the step, under way.
    working: Ticks,
    /// The cell under way.
    cell: Option<IVec3>,
    gate: ActionGate,
    /// Why the last way was shut, for when every way is.
    shut: String,
    /// The height of the feet at the last tick, for the progress.
    at: Option<i32>,
    /// The orders of the step under way, kept while the body is in the air.
    moving: Option<BotOrders>,
    /// The dry ground a body in the water swims to first, and the ticks it swam.
    shore: Option<(IVec3, Ticks)>,
    /// Every way down shut: the side it digs a flat corridor toward to go round, and the cells
    /// of it left; and how many times it went round.
    aside: Option<(usize, i32)>,
    rounds: u32,
    /// The corridor round shut too: a point further off the legs walk to (breaking their way),
    /// and the ticks walked.
    off: Option<(Vec3, Ticks)>,
    /// The ticks spent on the edge of the step under the feet, and off the ground.
    edge: Ticks,
    aloft: Ticks,
}

impl Staircase {
    pub fn new(y: i32) -> Self {
        Self {
            y,
            side: 0,
            turns: 0,
            working: Ticks::default(),
            cell: None,
            gate: ActionGate::default(),
            shut: String::new(),
            at: None,
            moving: None,
            shore: None,
            aside: None,
            rounds: 0,
            off: None,
            edge: Ticks::default(),
            aloft: Ticks::default(),
        }
    }

    /// Starts digging toward `side` (among `ACROSS`).
    pub fn toward(mut self, side: usize) -> Self {
        self.side = side % ACROSS.len();
        self
    }

    fn turn(&mut self, why: String) {
        self.side = (self.side + 1) % ACROSS.len();
        self.turns += 1;
        self.working.reset();
        self.cell = None;
        self.shut = why;
    }
}

impl Skill for Staircase {
    fn name(&self) -> String {
        "staircase".to_string()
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
        // going further off to begin again: the legs walk, swim and break their way there
        if let Some((to, walked)) = self.off.as_mut() {
            let arrived = super::feet(player).distance(*to) < OFF_REACH;
            if arrived || walked.tick() > OFF_TICKS {
                self.off = None;
            } else {
                return Step::Orders(go_orders(*to, None));
            }
        }
        // no step is dug from the water, where the body floats: out of it first, onto the
        // nearest dry ground
        let chunks = &ctx.world_map.chunks;
        let afloat = !player.on_ground
            && (crate::agent::brain::instincts::swims(chunks, player)
                || over_water(chunks, player));
        if afloat {
            let from = feet_cell(player);
            if self.shore.is_none() {
                let land =
                    crate::agent::brain::horizon::nearest(chunks, ctx.horizon, from, 0, |c| {
                        !c.water
                    });
                let Some(land) = land else {
                    return Step::Failed("no dry ground in sight of the water".to_string());
                };
                self.shore = Some((land, Ticks::default()));
            }
            let (land, swum) = self.shore.as_mut().expect("set above");
            if swum.tick() > SHORE_TICKS {
                return Step::Failed(format!(
                    "the body could not swim out of the water to {} {} {}",
                    land.x, land.y, land.z
                ));
            }
            return Step::Orders(go_orders(centre(*land) - Vec3::Y * 0.5, None));
        }
        self.shore = None;
        // a body in the air keeps the way it went until it lands; one held up (water at its
        // feet, a ledge it bobs on) goes on as if it stood
        let aloft = !player.on_ground && self.aloft.tick() <= ALOFT_TICKS;
        if player.on_ground {
            self.aloft.reset();
        }
        if aloft {
            return match &self.moving {
                Some(orders) => Step::Orders(BotOrders {
                    jump: false,
                    ..orders.clone()
                }),
                None => idle(),
            };
        }
        self.moving = None;
        let here = feet_cell(player);
        if self.at != Some(here.y) {
            self.edge.reset();
        }
        self.at = Some(here.y);
        if here.y == self.y {
            return Step::Done;
        }
        // on the edge of a step dug under its feet cell: down into it first; a liquid there, or
        // a step it cannot get down into, is filled with a block held; still stuck there, the
        // legs take it further off to begin again
        let under = here - IVec3::Y;
        if !is_solid(&ctx.world_map.chunks, under) {
            let edge = self.edge.tick();
            if edge > STEP_TICKS * 6 && self.rounds < MOST_ROUNDS {
                self.edge.reset();
                self.rounds += 1;
                let side = ACROSS[(self.side + self.rounds as usize) % ACROSS.len()];
                self.off = Some((centre(here + side * OFF) - Vec3::Y * 0.5, Ticks::default()));
                return idle();
            }
            let stalled = edge > STEP_TICKS * 2;
            if stalled || is_liquid(&ctx.world_map.chunks, under) {
                if let Some(step) = do_work(ctx, &mut self.gate, &Work::Fill(under)) {
                    return step;
                }
            }
            // past the middle of the step, else the pilot is there already and stays on the edge
            let middle = centre(here) - Vec3::Y * 0.5;
            let inward = (middle - super::feet(player))
                .with_y(0.0)
                .normalize_or_zero();
            return Step::Orders(BotOrders {
                goal: Some(middle + inward * 0.5),
                direct: true,
                ..Default::default()
            });
        }
        if self.turns >= ACROSS.len() {
            // every way down shut (lava, water behind the rock): round it by a flat corridor,
            // then down again from further on
            if self.rounds >= MOST_ROUNDS {
                return Step::Failed(format!("every way is shut at y {}: {}", here.y, self.shut));
            }
            self.rounds += 1;
            self.turns = 0;
            if self.aside.take().is_some() {
                // the corridor round is shut too: the legs find a way further off
                let side = ACROSS[(self.side + self.rounds as usize) % ACROSS.len()];
                let to = centre(here + side * OFF) - Vec3::Y * 0.5;
                self.off = Some((to, Ticks::default()));
            } else {
                self.aside = Some((self.side, AROUND));
            }
        }
        let side = ACROSS[self.side];
        let down = self.y < here.y;
        let (next, cells, floor) = if self.aside.is_some() {
            let next = here + side;
            (next, vec![next + IVec3::Y, next], next - IVec3::Y)
        } else if down {
            let next = here + side - IVec3::Y;
            (
                next,
                vec![next + IVec3::Y * 2, next + IVec3::Y, next],
                next - IVec3::Y,
            )
        } else {
            let next = here + side + IVec3::Y;
            (
                next,
                vec![here + IVec3::Y * 2, next + IVec3::Y, next],
                here + side,
            )
        };
        let work = work_on(ctx, &cells, floor);
        match &work {
            Work::Shut(why) => {
                self.turn(why.clone());
                return idle();
            }
            Work::Break(cell) | Work::Fill(cell) => {
                if self.cell != Some(*cell) {
                    self.cell = Some(*cell);
                    self.working.reset();
                }
                if self.working.tick() > CELL_TICKS {
                    self.turn(format!(
                        "the cell {} {} {} would not give",
                        cell.x, cell.y, cell.z
                    ));
                    return idle();
                }
                return do_work(ctx, &mut self.gate, &work).unwrap_or_else(idle);
            }
            Work::Clear => {}
        }
        // the way is open: step onto it
        if self.cell != Some(next) {
            self.cell = Some(next);
            self.working.reset();
            // one cell more of the way round
            if let Some((side, left)) = self.aside {
                self.aside = (left > 1).then_some((side, left - 1));
            }
        }
        if self.working.tick() > STEP_TICKS {
            self.turn("the body could not step on".to_string());
            return idle();
        }
        self.turns = 0;
        let orders = step_orders(player, here, next, !down && self.aside.is_none());
        self.moving = Some(orders.clone());
        Step::Orders(orders)
    }

    fn progress(&self) -> String {
        match self.at {
            Some(at) => format!("staircase to y {} (at y {at})", self.y),
            None => format!("staircase to y {}", self.y),
        }
    }
}

/// Whether the first block under the feet of `player`, within a few cells, is a liquid: a body
/// that bobs over the water as it swims.
fn over_water(chunks: &shared::world::ChunkMap, player: &shared::players::Player) -> bool {
    let feet = feet_cell(player);
    (0..4)
        .map(|down| feet - IVec3::Y * down)
        .find(|cell| block_at(chunks, *cell).is_some())
        .is_some_and(|cell| is_liquid(chunks, cell))
}

/// Mines in branches at the height of the feet: a corridor toward `side`, branches to each
/// side every `BRANCH_EVERY` cells, the ores seen in the walls mined, until `wanted` (an item
/// and the count the inventory must hold) or the end of the corridor.
pub struct BranchMine {
    /// The cells the feet go through, in order, and the next one.
    path: Vec<IVec3>,
    next: usize,
    /// The height it mines at; the first tick goes down to it if the body is elsewhere.
    y: i32,
    stairs: Option<Staircase>,
    wanted: Option<(ItemId, u32)>,
    /// The ore under way, and the cells it gave up.
    ore: Option<IVec3>,
    refused: HashSet<IVec3>,
    working: Ticks,
    gate: ActionGate,
    /// The cells of the corridor laid a torch in.
    torches: HashSet<IVec3>,
    side: IVec3,
    started: bool,
}

impl BranchMine {
    pub fn new(y: i32, side: IVec3, wanted: Option<(ItemId, u32)>) -> Self {
        Self {
            path: Vec::new(),
            next: 0,
            y,
            stairs: None,
            wanted,
            ore: None,
            refused: HashSet::new(),
            working: Ticks::default(),
            gate: ActionGate::default(),
            torches: HashSet::new(),
            side,
            started: false,
        }
    }

    /// The cells of the corridor from `start` toward `side`, with its branches.
    fn lay_out(start: IVec3, side: IVec3) -> Vec<IVec3> {
        let across = IVec3::new(side.z, 0, -side.x);
        let mut path = Vec::new();
        for step in 1..=CORRIDOR {
            let cell = start + side * step;
            path.push(cell);
            if step % BRANCH_EVERY == 0 {
                for arm in [across, -across] {
                    for reach in 1..=BRANCH {
                        path.push(cell + arm * reach);
                    }
                    for reach in (0..BRANCH).rev() {
                        path.push(cell + arm * reach);
                    }
                }
            }
        }
        path
    }

    /// Whether `block` is one to mine as it is seen: an ore of the world, or the block that
    /// drops what is wanted.
    fn is_wanted(&self, block: BlockId) -> bool {
        ORES.iter()
            .any(|ore| ore.block == block && block != BlockId::Slate)
            || self.wanted.is_some_and(|(item, _)| {
                block
                    .get_drop_table()
                    .iter()
                    .any(|(_, drop, _)| *drop == item)
                    && block != BlockId::Stone
            })
    }

    /// An ore in reach, open to the air, safe to break and harvested by a tool held.
    fn ore_in_reach(&self, ctx: &SkillCtx) -> Option<IVec3> {
        let player = ctx.player()?;
        let chunks = &ctx.world_map.chunks;
        let here = feet_cell(player);
        let underfoot = support_cells(player);
        super::seen_blocks(chunks, here + IVec3::Y, 3, |block| self.is_wanted(block))
            .into_iter()
            .filter(|cell| !underfoot.contains(cell) && !self.refused.contains(cell))
            .filter(|cell| in_reach(player, *cell))
            .filter(|cell| !opens_onto_danger(chunks, *cell))
            .find(|cell| {
                block_at(chunks, *cell).is_some_and(|block| tool_for(player, block).is_ok())
            })
    }
}

impl Skill for BranchMine {
    fn name(&self) -> String {
        "branch mine".to_string()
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
        if let Some((item, target)) = self.wanted {
            if count(player, item) >= target {
                return Step::Done;
            }
        }
        let here = feet_cell(player);
        if !self.started {
            self.started = true;
            if here.y != self.y {
                self.stairs = Some(Staircase::new(self.y));
            }
        }
        if let Some(stairs) = &mut self.stairs {
            match stairs.tick(ctx) {
                Step::Done => self.stairs = None,
                step => return step,
            }
        }
        if self.path.is_empty() {
            self.path = Self::lay_out(feet_cell(player), self.side);
        }
        let chunks = &ctx.world_map.chunks;

        // an ore seen in the walls first
        if let Some(cell) = self.ore {
            if block_at(chunks, cell).is_none_or(|block| !self.is_wanted(block)) {
                self.ore = None;
                self.working.reset();
            } else if self.working.tick() > CELL_TICKS {
                self.refused.insert(cell);
                self.ore = None;
                self.working.reset();
            }
        }
        if self.ore.is_none() {
            self.ore = self.ore_in_reach(ctx);
            // the time on the corridor's cell counts on while no ore is in sight: reset each
            // tick, a cell the body cannot step on held it there for good
            if self.ore.is_some() {
                self.working.reset();
            }
        }
        if let Some(cell) = self.ore {
            let work = Work::Break(cell);
            return do_work(ctx, &mut self.gate, &work).unwrap_or_else(idle);
        }

        // then the corridor
        let Some(&next) = self.path.get(self.next) else {
            return Step::Done;
        };
        if here == next {
            self.next += 1;
            self.working.reset();
            // a torch on the floor behind, every so often along the corridor
            let behind = next - self.side;
            let along = (next - self.path[0]).dot(self.side);
            if along > 0
                && along % TORCH_EVERY == 0
                && !self.torches.contains(&behind)
                && block_at(chunks, behind).is_none()
            {
                if let Some(slot) = slot_of(player, gives_light, |_| 0) {
                    self.torches.insert(behind);
                    return match hold(slot) {
                        Hold::Slot(slot) => Step::Orders(place_orders(player, behind, slot)),
                        Hold::Bring(action) => {
                            self.gate.sent();
                            Step::Actions(vec![action])
                        }
                    };
                }
            }
            return idle();
        }
        let cells = [next + IVec3::Y, next];
        let work = work_on(ctx, &cells, next - IVec3::Y);
        if self.working.tick() > CELL_TICKS * 2 {
            // past a cell that will not give: the next one
            self.next += 1;
            self.working.reset();
            return idle();
        }
        match work {
            Work::Shut(_) => {
                // skip what is left of this branch, or of the corridor
                let corridor = |cell: IVec3| (cell - self.path[0]).cross(self.side) == IVec3::ZERO;
                self.next += 1;
                while self
                    .path
                    .get(self.next)
                    .is_some_and(|cell| !corridor(*cell))
                {
                    self.next += 1;
                }
                if corridor(next) {
                    // the corridor itself is shut: done here, the caller tries elsewhere
                    return Step::Done;
                }
                idle()
            }
            Work::Clear => Step::Orders(step_orders(player, here, next, false)),
            work => do_work(ctx, &mut self.gate, &work).unwrap_or_else(idle),
        }
    }

    fn progress(&self) -> String {
        format!(
            "mining in branches at y {} ({}/{})",
            self.y,
            self.next.min(self.path.len()),
            self.path.len()
        )
    }
}
