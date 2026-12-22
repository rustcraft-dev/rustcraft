//! The Pass's bots: each builds a bridge of its wool straight across the corridor, in the lane
//! of its start, a block after the other from the edge of its base, standing on the last one it
//! laid; the bridge whole (a player's or its own), it runs over it and drops into the other
//! side's goal. A player of the other side within reach is struck first, the sword in hand. Wool
//! across its way, where it walks (a wall a player built on the bridge, or over a cell it has yet
//! to lay), it breaks from the cell before, the top first.
//!
//! A bot takes a role from what its side sees (`common::tactics::roles`): it attacks, or defends
//! while a foe is closer to a goal than it is. A defender shoots at the foe, breaks the end of
//! its bridge, or walls its lane when its side leads, and takes its sword once the foe is near.
//! An attacker picks its lane at each start (`choose_lane`: the bridge already there, off the
//! walls and the foes), and may first lay a few blocks in another, as a feint. In Classic both
//! shoot at a foe out on the corridor, sneaking, a full draw at a time, their hand not sure.
//!
//! Each plays its way, from its id and temper: some bridges turn a block aside once on the way (a
//! step laid to the side), as a person's seldom run straight; and now and then a bot walks to the
//! edge without sneaking and may fall, or stops a moment before it runs for the goal.
//!
//! In Breach, a bot throws a fireball at a foe out on the corridor within reach, beyond the
//! sword's, one at a time, rather than go to meet it; it keeps its last for a foe come over its
//! half.
//!
//! In Footprints, a bot lays nothing: it runs the road along the quickest way that holds
//! (`common::road::Road::way`), each in the lane it likes, around the trails, jumping the small
//! holes. It fights on the gold at the middle, where it can stand, and strikes on its way
//! elsewhere; a defender waits there for a foe who comes. With no way on, it waits on firm
//! ground for the snow to come back; a wall across every lane, it breaks, never standing long on
//! one block.

use common::road::{passed, ROAD_HALF_Z};
use common::tactics::{self, Guard, Lane, Mate, Role, Seen, Threat};
use common::{Variant, BASE_NEAR, CORRIDOR_U, FLOOR_Y, GOAL_FAR, GOAL_NEAR, KEYSTONE};
use rustcraft_minigame_kit::bot_ai::{self, BotMind};
use rustcraft_minigame_kit::Ctx;
use rustcraft_modapi::bots::{standing, Orders};
use rustcraft_modapi::prelude::*;

use crate::{Passes, Step};

/// How near a player of the other side must be for a bot to strike it rather than build; how
/// often it looks at the point again to choose what it does, in ticks.
const STRIKE_REACH: f32 = 2.8;
const FIGHT_REACH: f32 = 5.5;
const THINK_TICKS: u64 = 15;
/// The ticks between two arrows of a bot, and more drawn on top.
const BOW_REST: u64 = 40;
/// How far a foe out on the corridor may be for a bot to throw a fireball at it, and how near:
/// closer, the blast would throw the bot too, and the sword is at hand.
const FIRE_REACH: f32 = 16.0;
const FIRE_NEAREST: f32 = 5.0;
/// The slots of the wool, and of the bow or the fireballs (`Passes::release`).
const WOOL_SLOT: u8 = 1;
const BOW_SLOT: u8 = 2;
const FIREBALL_SLOT: u8 = 2;
/// How near its lane a bot must be, across, before it sneaks to the edge.
const SNEAK_REACH: f32 = 2.2;
/// How near a foe who comes must be for a defender to wait for it on the gold of Footprints, and
/// how many cells along its way a bot looks at for a wall.
const WAIT_REACH: f32 = 8.0;
const WALL_AHEAD: usize = 5;
/// The ticks before a block falls at which a bot leaves it, its hand late by some.
const LEAVE_TICKS: u64 = 9;
/// What `BotMind::step` holds, for the block it lays (`BotMind::cell`): it sneaks to the edge,
/// or walks there carelessly.
const CAREFUL: u32 = 0;
const CARELESS: u32 = 1;
/// The salts of the leanings (`bot_ai::leaning`) and of the draws (`bot_ai::roll`).
const CROOKED: u64 = 0xBA02;
const KINK_AT: u64 = 0xBA03;
const KINK_SIDE: u64 = 0xBA04;
const LANE: u64 = 0xBA05;
const SLIP: u64 = 0xBA11;
const WHIM: u64 = 0xBA13;
const FEINT: u64 = 0xBA14;
const AIM_ACROSS: u64 = 0xBA15;
const AIM_UP: u64 = 0xBA16;
const REST: u64 = 0xBA17;
const PAUSE: u64 = 0xBA12;

/// What a bot is about since its last start.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Plan {
    role: Role,
    /// The tick it chooses again at, and since when it defends.
    think: u64,
    guards: Option<u64>,
    /// The lane it builds in, and the one it feints in first.
    lane: Option<i32>,
    feint: Option<i32>,
    /// While it shoots: the tick it began to draw at, and the point it aims at.
    draw: Option<(u64, [f32; 3])>,
    /// The tick it may draw again at.
    rested: u64,
}

/// The nearest foe a bot may go at (`bot_ai::may_engage`), and what it needs of it.
#[derive(Clone, Copy)]
struct Foe {
    player: PlayerId,
    feet: Vec3,
    /// How far it is from the bot.
    far: f32,
}

impl Passes {
    /// The orders of the bot `bot` for this tick.
    pub(crate) fn drive_bot(&mut self, ctx: &mut Ctx, bot: PlayerId) {
        let Some(index) = self.index_of(bot) else {
            ctx.host.order_bot(bot, &standing());
            return;
        };
        let fighter = &self.fighters[index];
        let (side, penned) = (fighter.side, fighter.penned.is_some());
        let feet = bot_ai::feet(ctx, bot);
        let (Some(feet), Step::Running, false) = (feet, self.step, penned) else {
            ctx.host.order_bot(bot, &standing());
            return;
        };
        let other = 1 - side;
        let foe = self
            .foes(ctx, side)
            .filter(|&(player, _)| bot_ai::may_engage(ctx, bot, player))
            .map(|(player, at)| Foe {
                player,
                feet: at,
                far: bot_ai::distance(feet, at),
            })
            .min_by(|a, b| a.far.total_cmp(&b.far));
        // a fight begun on its base goes on past the reach of its sword: it steps out of it
        // between two flurries (`bot_ai::fight`)
        let fought = ctx.mind(bot).target;
        let at_hand = foe.is_some_and(|foe| {
            let holds = fought == Some(foe.player) && to_edge(side, feet) <= 0.0;
            foe.far <= if holds { FIGHT_REACH } else { STRIKE_REACH }
        });
        if ctx.now() >= self.fighters[index].plan.think {
            self.think(ctx, index, feet);
        }
        let role = self.fighters[index].plan.role;
        if self.variant == Variant::Footprints {
            let foe = foe.map(|foe| (foe.player, foe.far, at_hand));
            // the one who runs the road keeps to it; the gold is where a defender waits
            let orders = self.road_orders(ctx, bot, side, feet, foe, role == Role::Defend);
            engage(ctx, bot, orders.attack);
            ctx.host.select_slot(bot, 0);
            ctx.host.order_bot(bot, &orders);
            return;
        }
        // a foe at hand: the sword
        if let Some(foe) = foe.filter(|_| at_hand) {
            self.fighters[index].plan.draw = None;
            engage(ctx, bot, Some(foe.player));
            ctx.host.select_slot(bot, 0);
            let orders = strike(ctx, bot, side, feet, foe.player);
            ctx.host.order_bot(bot, &orders);
            return;
        }
        // Breach: a fireball at a foe out on the corridor, at its feet, rather than a walk to it
        if let Some((foe, target)) = self.fireball_target(ctx, index, feet) {
            engage(ctx, bot, Some(foe));
            ctx.host.select_slot(bot, FIREBALL_SLOT);
            let orders = Orders {
                look_at: Some(target),
                use_item: true,
                sneak: true,
                ..standing()
            };
            ctx.host.order_bot(bot, &orders);
            return;
        }
        // Classic: the bow, let go once drawn
        let drawn = self.fighters[index].plan.draw.is_some();
        if let Some(orders) = self.shoot(ctx, index, feet, foe) {
            if !drawn {
                engage(ctx, bot, foe.map(|foe| foe.player));
            }
            ctx.host.select_slot(bot, BOW_SLOT);
            ctx.host.order_bot(bot, &orders);
            return;
        }
        if role == Role::Defend {
            if let Some((slot, orders)) = self.guard_orders(ctx, index, feet) {
                engage(ctx, bot, orders.attack);
                ctx.host.select_slot(bot, slot);
                ctx.host.order_bot(bot, &orders);
                return;
            }
        }
        engage(ctx, bot, None);
        ctx.host.select_slot(bot, WOOL_SLOT);
        let past = common::u_of(other, feet.x.floor() as i32) >= BASE_NEAR;
        let lane = match self.fighters[index].plan.lane {
            Some(lane) => lane,
            None => self.pick_lane(ctx, index),
        };
        // a feint: the first cells of another bridge, then its own
        if let Some(aside) = self.fighters[index].plan.feint {
            let laid = tactics::FEINT_CELLS;
            let cell = common::bridge(side, aside, None)
                .into_iter()
                .take(laid)
                .find(|&(x, z)| world::get_block(pos(x, z)) == AIR);
            match cell {
                Some((x, z)) if !past && ctx.host.count_item(bot, self.items.wool[side]) > 0 => {
                    let orders = lay(feet, [x, FLOOR_Y, z], true);
                    ctx.host.order_bot(bot, &orders);
                    return;
                }
                _ => self.fighters[index].plan.feint = None,
            }
        }
        let bridge = bridge(bot, side, lane);
        let end_lane = bridge.last().map_or(lane, |&(_, z)| z);
        let hole_at = bridge
            .iter()
            .position(|&(x, z)| world::get_block(pos(x, z)) == AIR && [x, FLOOR_Y, z] != KEYSTONE);
        let hole = hole_at.map(|i| bridge[i]);
        // wool where it walks, from the cell of the bridge it is on to the other base: before
        // the next hole, or over it, it is broken first
        let wall = (!past)
            .then(|| blocking(&bridge, feet))
            .flatten()
            .filter(|&(i, _)| hole_at.is_none_or(|hole| i <= hole));
        if let Some((i, block)) = wall {
            let before = match i {
                0 => [common::x_of(side, BASE_NEAR), FLOOR_Y, bridge[0].1],
                _ => [bridge[i - 1].0, FLOOR_Y, bridge[i - 1].1],
            };
            let orders = Orders {
                goal: Some(bot_ai::on_top(before)),
                mine: Some(block),
                ..standing()
            };
            ctx.host.order_bot(bot, &orders);
            return;
        }
        let now = ctx.elapsed_ticks();
        let mut mind: BotMind = ctx.mind(bot);
        let out_of_wool = ctx.host.count_item(bot, self.items.wool[side]) == 0;
        let orders = match hole {
            // no wool left for the rest (Breach's, its bridge blown up): it steps off into the
            // void, which gives it back at its base
            Some((x, z)) if out_of_wool => Orders {
                direct: true,
                ..bot_ai::go_to(bot_ai::on_top([x, FLOOR_Y - 1, z]), false)
            },
            // the next block of the bridge, laid from the edge of the one before it: it walks
            // at the hole sneaking, which stops it at the edge, its eyes over the void, from
            // where it sees the face it lays the block against; now and then it forgets to
            Some((x, z)) => {
                let cell = [x, FLOOR_Y, z];
                if mind.cell != Some(cell) {
                    mind.cell = Some(cell);
                    let slips = bot_ai::roll(ctx, bot, SLIP) < 0.03 * slip_chance(ctx, bot);
                    mind.step = if slips { CARELESS } else { CAREFUL };
                    mind.until = 0;
                }
                lay(feet, cell, mind.step == CAREFUL)
            }
            None => {
                // over the bridge, then straight into the goal at the back of the other base
                let lane = end_lane;
                let far_end = bot_ai::on_top([common::x_of(other, BASE_NEAR), FLOOR_Y, lane]);
                if mind.cell.is_some() {
                    // the bridge whole: a moment, maybe, before the run
                    mind.cell = None;
                    mind.until = now + bot_ai::hesitation(ctx, bot, PAUSE).unwrap_or(0);
                }
                if now < mind.until {
                    Orders {
                        look_at: Some(far_end),
                        ..standing()
                    }
                } else if past || bot_ai::across(feet, far_end) < 0.8 {
                    let u = (GOAL_NEAR + GOAL_FAR) / 2;
                    let goal = bot_ai::on_top([common::x_of(other, u), FLOOR_Y, 0]);
                    Orders {
                        direct: true,
                        ..bot_ai::go_to(goal, true)
                    }
                } else {
                    bot_ai::go_to(far_end, true)
                }
            }
        };
        ctx.set_mind(bot, mind);
        ctx.host.order_bot(bot, &orders);
    }

    /// The players of the other side in play, with their feet.
    fn foes<'a, 'c>(
        &'a self,
        ctx: &'a Ctx<'c>,
        side: usize,
    ) -> impl Iterator<Item = (PlayerId, Vec3)> + use<'a, 'c> {
        self.fighters
            .iter()
            .filter(move |f| f.side != side && f.penned.is_none() && ctx.is_alive(f.player))
            .filter_map(|f| Some((f.player, bot_ai::feet(ctx, f.player)?)))
    }

    /// The foe closest to the goal of `side`, out on the corridor or on its base, and how far it
    /// is from the edge of that base.
    fn threat(&self, ctx: &Ctx, side: usize) -> Option<(PlayerId, Vec3, f32)> {
        self.foes(ctx, side)
            .map(|(foe, at)| (foe, at, to_edge(side, at)))
            .filter(|&(.., far)| far < to_edge(side, edge_of(1 - side)))
            .min_by(|a, b| a.2.total_cmp(&b.2))
    }

    /// The bot of the fighter `index` looks at the point again: its role among the bots of its
    /// side.
    fn think(&mut self, ctx: &Ctx, index: usize, feet: Vec3) {
        let now = ctx.now();
        let (bot, side) = (self.fighters[index].player, self.fighters[index].side);
        let mates: Vec<(PlayerId, Mate)> = self
            .fighters
            .iter()
            .filter(|f| f.side == side && ctx.is_alive(f.player) && ctx.is_bot(f.player))
            .filter_map(|f| {
                let at = bot_ai::feet(ctx, f.player)?;
                let mate = Mate {
                    caution: ctx.temper(f.player).caution,
                    to_theirs: to_edge(1 - side, at),
                };
                Some((f.player, mate))
            })
            .collect();
        let guards = self.fighters[index].plan.guards;
        let seen = Seen {
            lead: self.goals[side] as i32 - self.goals[1 - side] as i32,
            threat: self.threat(ctx, side).map(|(.., far)| far),
            guarded: guards.map_or(0, |since| now.saturating_sub(since)),
        };
        let natures: Vec<Mate> = mates.iter().map(|&(_, mate)| mate).collect();
        let roles = tactics::roles(seen, &natures);
        let role = mates
            .iter()
            .position(|&(mate, _)| mate == bot)
            .map_or(Role::Attack, |i| roles[i]);
        let on_base = to_edge(side, feet) <= 0.0;
        let plan = &mut self.fighters[index].plan;
        plan.think = now + THINK_TICKS;
        match (role, seen.threat) {
            (Role::Defend, _) => {
                plan.guards.get_or_insert(now);
            }
            // one who waits on its bridge: it guards again only once the foe went
            (Role::Attack, Some(_)) if seen.guarded >= tactics::GUARD_TICKS => {}
            (Role::Attack, _) => plan.guards = None,
        }
        if plan.role != role && on_base {
            // back to its bridge: maybe another, by what stands now
            plan.lane = None;
        }
        plan.role = role;
    }

    /// The bot of the fighter `index` chooses the lane it builds in, and whether it feints first.
    fn pick_lane(&mut self, ctx: &Ctx, index: usize) -> i32 {
        let (bot, side) = (self.fighters[index].player, self.fighters[index].side);
        let foes: Vec<Vec3> = self.foes(ctx, side).map(|(_, at)| at).collect();
        let lanes = tactics::LANES.map(|z| {
            let cells = bridge(bot, side, z);
            let full = |y: i32, (x, z): (i32, i32)| world::get_block(bot_ai::cell(x, y, z)) != AIR;
            Lane {
                z,
                holes: cells.iter().filter(|&&at| !full(FLOOR_Y, at)).count() as u32,
                walls: cells.iter().filter(|&&at| full(FLOOR_Y + 1, at)).count() as u32,
                held: foes
                    .iter()
                    .any(|at| to_edge(1 - side, *at) > -3.0 && (at.z - z as f32 - 0.5).abs() < 1.5),
                whim: bot_ai::roll(ctx, bot, WHIM ^ z as u64),
            }
        });
        let lane = tactics::choose_lane(&lanes);
        let at_home = foes.iter().any(|&at| to_edge(1 - side, at) <= 0.0);
        let mine = lanes.iter().find(|l| l.z == lane).map_or(0, |l| l.holes);
        // a bridge to finish is no secret: only a new one is feinted
        let feint = tactics::feint(
            lane,
            at_home && mine as i32 > BASE_NEAR,
            ctx.host.count_item(bot, self.items.wool[side]),
            ctx.temper(bot).skill,
            bot_ai::roll(ctx, bot, FEINT),
        );
        let plan = &mut self.fighters[index].plan;
        plan.lane = Some(lane);
        plan.feint = feint;
        lane
    }

    /// The orders of the bot of the fighter `index` while it shoots with its bow, in Classic: it
    /// begins when `foe`, the nearest one, is out on the corridor within reach and in sight, and
    /// holds its aim until the arrow is gone.
    fn shoot(&mut self, ctx: &Ctx, index: usize, feet: Vec3, foe: Option<Foe>) -> Option<Orders> {
        if self.variant != Variant::Classic {
            return None;
        }
        let now = ctx.now();
        let bot = self.fighters[index].player;
        if self.fighters[index].plan.draw.is_none() {
            let plan = &self.fighters[index].plan;
            let foe = foe.filter(|foe| {
                now >= plan.rested
                    && tactics::BOW_REACH.contains(&foe.far)
                    && (foe.feet.x.floor() as i32).abs() <= CORRIDOR_U
                    && (foe.feet.y - feet.y).abs() < 4.0
            })?;
            if ctx.host.count_item(bot, self.items.arrow) == 0 {
                return None;
            }
            let eyes = [feet.x, feet.y + EYES_UP, feet.z];
            let body = [foe.feet.x, foe.feet.y + 0.9, foe.feet.z];
            let temper = ctx.temper(bot);
            let rest = BOW_REST as f32 * (0.5 + bot_ai::roll(ctx, bot, REST) * (2.0 - temper.hand));
            let plan = &mut self.fighters[index].plan;
            plan.rested = now + tactics::DRAW_TICKS + rest as u64;
            if !in_sight(eyes, body) {
                return None;
            }
            let off = [AIM_ACROSS, AIM_UP].map(|salt| 2.0 * bot_ai::roll(ctx, bot, salt) - 1.0);
            plan.draw = Some((now, tactics::aim(eyes, body, temper.hand, off)));
        }
        let (since, aim) = self.fighters[index].plan.draw?;
        let held = now.saturating_sub(since);
        if held >= tactics::DRAW_TICKS + tactics::LOOSE_TICKS {
            self.fighters[index].plan.draw = None;
            return None;
        }
        Some(Orders {
            look_at: Some(crate::vec3(aim)),
            use_item: held < tactics::DRAW_TICKS,
            sneak: true,
            ..standing()
        })
    }

    /// The slot and the orders of the bot of the fighter `index` while it defends; none when no
    /// foe comes.
    fn guard_orders(&self, ctx: &Ctx, index: usize, feet: Vec3) -> Option<(u8, Orders)> {
        let (bot, side) = (self.fighters[index].player, self.fighters[index].side);
        let (foe, at, to_ours) = self.threat(ctx, side)?;
        let lane = (at.z.floor() as i32).clamp(-common::BASE_HALF_Z, common::BASE_HALF_Z);
        let full = |[x, y, z]: [i32; 3]| world::get_block(bot_ai::cell(x, y, z)) != AIR;
        let edge = common::x_of(side, BASE_NEAR);
        let front = common::x_of(side, BASE_NEAR - 1);
        let wall = tactics::wall(side, lane);
        let threat = Threat {
            to_ours,
            to_me: bot_ai::distance(feet, at),
            joined: (lane - 1..=lane + 1).any(|z| full([front, FLOOR_Y, z])),
            walled: wall.iter().all(|&cell| full(cell)),
            wool: ctx.host.count_item(bot, self.items.wool[side]),
            lead: self.goals[side] as i32 - self.goals[1 - side] as i32,
        };
        // it stands at the edge of its base, before the cell it works on
        let post = |z: i32| {
            let z = z.clamp(-common::BASE_HALF_Z, common::BASE_HALF_Z);
            Some(bot_ai::on_top([edge, FLOOR_Y, z]))
        };
        let watch = Orders {
            goal: post(lane),
            sprint: true,
            look_at: Some(Vec3 {
                y: at.y + 1.5,
                ..at
            }),
            ..standing()
        };
        Some(match tactics::guard(threat) {
            // enough of them at it: it holds its post
            Guard::Meet if !bot_ai::may_engage(ctx, bot, foe) => (0, watch),
            Guard::Meet => (0, strike(ctx, bot, side, feet, foe)),
            Guard::Wall => match wall.into_iter().find(|&cell| !full(cell)) {
                Some([x, y, z]) => (
                    WOOL_SLOT,
                    Orders {
                        goal: post(z),
                        place: Some(bot_ai::cell(x, y, z)),
                        ..standing()
                    },
                ),
                None => (0, watch),
            },
            Guard::Cut => match tactics::cut(side, lane, |x, z| full([x, FLOOR_Y, z])) {
                Some((x, z)) => (
                    WOOL_SLOT,
                    Orders {
                        goal: post(z),
                        mine: Some(pos(x, z)),
                        ..standing()
                    },
                ),
                None => (0, watch),
            },
            Guard::Watch => (0, watch),
        })
    }

    /// The orders of the bot `bot` of `side` in Footprints, its feet at `feet`; `foe` the nearest
    /// one, how far it is and whether the sword reaches it.
    fn road_orders(
        &self,
        ctx: &Ctx,
        bot: PlayerId,
        side: usize,
        feet: Vec3,
        foe: Option<(PlayerId, f32, bool)>,
        defender: bool,
    ) -> Orders {
        let other = 1 - side;
        let now = ctx.now();
        let (x, z) = (feet.x.floor() as i32, feet.z.floor() as i32);
        let attack = foe.filter(|&(.., at_hand)| at_hand).map(|(foe, ..)| foe);
        if common::u_of(other, x) >= BASE_NEAR {
            // on the other base: straight into its goal
            let u = (GOAL_NEAR + GOAL_FAR) / 2;
            let goal = bot_ai::on_top([common::x_of(other, u), FLOOR_Y, 0]);
            return Orders {
                direct: true,
                attack,
                ..bot_ai::go_to(goal, true)
            };
        }
        let lane = ((bot_ai::leaning(bot, LANE) * 3.0) as i32).min(2) - ROAD_HALF_Z;
        let edge = common::x_of(side, BASE_NEAR);
        if common::u_of(side, x) > BASE_NEAR {
            // on its base: to the front edge, at its lane
            return Orders {
                attack,
                ..bot_ai::go_to(bot_ai::on_top([edge, FLOOR_Y, lane]), true)
            };
        }
        let gold =
            |(x, z): (i32, i32)| common::in_zone(common::keystone(self.variant), [x, FLOOR_Y, z]);
        let firm = gold((x, z)) || x == edge;
        if gold((x, z)) {
            if let Some(foe) = attack {
                return bot_ai::hunt(foe);
            }
            // a defender lets a foe who comes over the snow come to it
            let coming = foe.filter(|&(_, far, _)| defender && far <= WAIT_REACH);
            if let Some(at) = coming.and_then(|(foe, ..)| ctx.host.position(foe)) {
                if common::u_of(other, at.x.floor() as i32) < BASE_NEAR {
                    return Orders {
                        look_at: Some(at),
                        ..standing()
                    };
                }
            }
        }
        // the ways on: across; else, off the snow, to the gold or back to its base
        let across = |(x, _): (i32, i32)| x == common::x_of(other, BASE_NEAR);
        let from = (x, z.clamp(-ROAD_HALF_Z, ROAD_HALF_Z));
        let mut shut: Vec<(i32, i32)> = Vec::new();
        let mut wall = None;
        let mut way = loop {
            let way = self
                .road
                .way(from, now, lane, across, |cell| shut.contains(&cell));
            let Some(way) = way else { break None };
            // a wall on it: another way, else the first met is the one to break
            let mut cells = passed(&way);
            cells.truncate(WALL_AHEAD);
            match blocking(&cells, feet) {
                Some((i, block)) if i > 0 => {
                    wall.get_or_insert(block);
                    shut.push(cells[i]);
                }
                _ => break Some(way),
            }
        };
        let mine = wall.filter(|_| way.is_none());
        if way.is_none() && !firm && mine.is_none() {
            way = self
                .road
                .way(from, now, lane, |at| gold(at) || at.0 == edge, |_| false);
        }
        if let Some(next) = way.as_deref().and_then(ahead) {
            return Orders {
                attack,
                ..bot_ai::leap(feet, bot_ai::on_top([next.0, FLOOR_Y, next.1]))
            };
        }
        // held by a wall, or waiting for the snow: on firm ground it stands; on the snow, from a
        // block to the next before each falls
        let aside = [(0, 1), (0, -1), (1, 0), (-1, 0)]
            .map(|(dx, dz)| (x + dx, z + dz))
            .into_iter()
            .filter(|_| !firm && !self.road.holds_at((x, z), now + LEAVE_TICKS))
            .find(|&at| self.road.holds_at(at, now + 2 * LEAVE_TICKS));
        Orders {
            goal: aside.map(|(x, z)| bot_ai::on_top([x, FLOOR_Y, z])),
            direct: aside.is_some(),
            mine,
            attack: attack.filter(|_| mine.is_none()),
            ..standing()
        }
    }

    /// Where the bot of the fighter `index`, its feet at `feet`, throws a fireball, in Breach: at
    /// the feet of the nearest foe it may go at out on the corridor within `FIRE_REACH` and beyond
    /// `FIRE_NEAREST`, while none of its fireballs flies; its last one only at a foe come over
    /// its half. And that foe.
    fn fireball_target(&self, ctx: &Ctx, index: usize, feet: Vec3) -> Option<(PlayerId, Vec3)> {
        let fighter = &self.fighters[index];
        let (bot, side) = (fighter.player, fighter.side);
        if self.variant != Variant::Breach
            || fighter.fireballs == 0
            || self.flying.iter().any(|f| f.owner == bot)
        {
            return None;
        }
        let far = |at: Vec3| {
            ((at.x - feet.x).powi(2) + (at.y - feet.y).powi(2) + (at.z - feet.z).powi(2)).sqrt()
        };
        self.foes(ctx, side)
            .filter(|&(foe, _)| bot_ai::may_engage(ctx, bot, foe))
            .filter(|(_, at)| (at.x.floor() as i32).abs() <= CORRIDOR_U)
            .filter(|&(_, at)| (FIRE_NEAREST..=FIRE_REACH).contains(&far(at)))
            .filter(|(_, at)| fighter.fireballs > 1 || common::u_of(side, at.x.floor() as i32) > 0)
            .min_by(|&(_, a), &(_, b)| far(a).total_cmp(&far(b)))
            .map(|(foe, at)| {
                let y = at.y + 0.3;
                (foe, Vec3 { y, ..at })
            })
    }
}

/// The orders of the bot `bot` of `side`, its feet at `feet`, against `foe`: a whole fight on its
/// base, where there is room to step back (`bot_ai::fight`); out on a bridge it only strikes.
fn strike(ctx: &Ctx, bot: PlayerId, side: usize, feet: Vec3, foe: PlayerId) -> Orders {
    if to_edge(side, feet) <= 0.0 {
        bot_ai::fight(ctx, bot, foe, None)
    } else {
        bot_ai::hunt(foe)
    }
}

/// Notes whom the bot `bot` goes at, no one with none, for the other bots to read
/// (`bot_ai::may_engage`).
fn engage(ctx: &mut Ctx, bot: PlayerId, foe: Option<PlayerId>) {
    let mut mind = ctx.mind(bot);
    if mind.target != foe {
        mind.target = foe;
        ctx.set_mind(bot, mind);
    }
}

/// The eyes of a player over its feet.
const EYES_UP: f32 = 1.7;

/// How far the feet `at` are from the front edge of the base of `side`, along the corridor: 0 or
/// less on the base.
fn to_edge(side: usize, at: Vec3) -> f32 {
    BASE_NEAR as f32 - (at.x - 0.5) * common::toward(side) as f32 - 0.5
}

/// The feet of a player at the front edge of the base of `side`.
fn edge_of(side: usize) -> Vec3 {
    bot_ai::on_top([common::x_of(side, BASE_NEAR), FLOOR_Y, 0])
}

/// Whether no block stands between `from` and `to`, looked at each half block.
fn in_sight(from: [f32; 3], to: [f32; 3]) -> bool {
    let far = (0..3)
        .map(|i| (to[i] - from[i]).powi(2))
        .sum::<f32>()
        .sqrt();
    let steps = (far * 2.0) as i32;
    (1..steps).all(|step| {
        let at = |i: usize| from[i] + (to[i] - from[i]) * step as f32 / steps as f32;
        let [x, y, z] = [at(0), at(1), at(2)].map(|v| v.floor() as i32);
        world::get_block(bot_ai::cell(x, y, z)) == AIR
    })
}

/// Orders that lay the block of the bridge at `cell`: it walks there, and sneaks once near the
/// edge (`careful`), which stops it there.
fn lay(feet: Vec3, cell: [i32; 3], careful: bool) -> Orders {
    let at = bot_ai::on_top(cell);
    let near = bot_ai::across(feet, at) < SNEAK_REACH;
    Orders {
        goal: Some(at),
        place: near.then(|| pos(cell[0], cell[2])),
        sneak: careful && near,
        ..standing()
    }
}

/// How much more than an average player the bot `bot` slips: a weak, tilted or tired one more.
fn slip_chance(ctx: &Ctx, bot: PlayerId) -> f32 {
    let temper = ctx.temper(bot);
    (1.0 - temper.skill) + temper.tilt + 0.5 * temper.fatigue
}

/// The bridge of the bot `bot` of `side` from the lane `lane` (`common::bridge`): straight
/// across, or for a crooked one turning a block aside once, somewhere in its middle half.
fn bridge(bot: PlayerId, side: usize, lane: i32) -> Vec<(i32, i32)> {
    let crooked = bot_ai::leaning(bot, CROOKED) < 0.4;
    let turn = crooked.then(|| {
        let at = bot_ai::leaning(bot, KINK_AT);
        let aside = if bot_ai::leaning(bot, KINK_SIDE) < 0.5 {
            -1
        } else {
            1
        };
        (at, aside)
    });
    common::bridge(side, lane, turn)
}

/// The cell of `way` a bot runs at from its first: the last before it turns, a few cells on at
/// most, or the next one when it is a jump away.
fn ahead(way: &[(i32, i32)]) -> Option<(i32, i32)> {
    let step = |i: usize| (way[i].0 - way[i - 1].0, way[i].1 - way[i - 1].1);
    let last = (1..way.len().min(4))
        .take_while(|&i| step(i) == step(1) && (i == 1 || step(i).0.abs() <= 1))
        .last()?;
    Some(way[last])
}

/// The first block in the way of a bot whose feet are at `feet` along `bridge`, from the cell of
/// it nearest to them on: where its body passes over a cell (the two blocks over the floor's
/// height), the upper one first, which its eyes meet first. With its index in `bridge`.
fn blocking(bridge: &[(i32, i32)], feet: Vec3) -> Option<(usize, BlockPos)> {
    let off = |&(x, z): &(i32, i32)| bot_ai::across(feet, bot_ai::on_top([x, FLOOR_Y, z]));
    let here = (0..bridge.len()).min_by(|&a, &b| off(&bridge[a]).total_cmp(&off(&bridge[b])))?;
    bridge
        .iter()
        .enumerate()
        .skip(here)
        .find_map(|(i, &(x, z))| {
            [FLOOR_Y + 2, FLOOR_Y + 1]
                .into_iter()
                .map(|y| bot_ai::cell(x, y, z))
                .find(|&block| world::get_block(block) != AIR)
                .map(|block| (i, block))
        })
}

fn pos(x: i32, z: i32) -> BlockPos {
    bot_ai::cell(x, FLOOR_Y, z)
}
