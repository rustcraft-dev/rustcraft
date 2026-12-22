//! The Pit's bots: each chooses once per stratum the spot it steers its fall over
//! (`common::tactics`), and slams there. In a race it takes the way that stops it the least; in
//! a round for points it goes for the ember hearts, the rings and the targets of the ledges,
//! until the ceiling is on its heels. A good diver looks many strata down, for a slam goes
//! through all the glass under it and nothing stops it; a weak one sees only the next two. Each
//! takes a moment to see where it goes before it slams. Falling at magma it cannot steer clear
//! of, it looks down and blows a gust or two, which brakes it and throws it towards its way.
//!
//! Stood on a floor of glass, it waits over its way for it to crack; stood on a ledge, it walks
//! off it at the opening nearest. It misses taps now and then, and gusts too late, as skilled as
//! it is.

use common::tactics::{self, End, Fall, Way};
use common::{Goal, Mode, Stratum, Tile, BOTTOM_Y};
use rustcraft_minigame_kit::bot_ai;
use rustcraft_minigame_kit::Ctx;
use rustcraft_modapi::bots::{standing, Orders};
use rustcraft_modapi::prelude::*;

use crate::{Pit, Step};

/// The salts of its draws: a missed slam, a gust it does not think of.
const MISSED: u64 = 0x917A;
const LATE: u64 = 0x917B;
/// The room under the feet a slam needs, in blocks.
const SLAM_ROOM: f32 = 3.2;
/// How near its spot a diver slams, in blocks across.
const ALIGNED: f32 = 0.7;
/// The seconds before the magma at which a diver braces for a gust, and the ticks it takes to
/// look down before it blows.
const BRACE_SECS: f32 = 0.5;
const AIM_TICKS: u64 = 3;
/// The ticks between two looks at the same stratum.
const RETHINK_TICKS: u64 = 12;

/// Whether the hand of the bot misses a tap: a clumsy, tilted or tired one more.
fn slips(ctx: &Ctx, bot: PlayerId, salt: u64) -> bool {
    let temper = ctx.temper(bot);
    let p = 0.02 + 0.25 * (1.0 - temper.hand) + 0.15 * temper.tilt + 0.1 * temper.fatigue;
    bot_ai::roll(ctx, bot, salt) < p
}

/// The middle of the opening of `stratum` nearest `(x, z)`: 2 by 2 cells of air.
fn opening(stratum: &Stratum, x: f32, z: f32) -> Option<(f32, f32)> {
    let far = |&(cx, cz): &(f32, f32)| (cx - x).powi(2) + (cz - z).powi(2);
    Stratum::cells()
        .filter(|&(cx, cz)| {
            [(0, 0), (1, 0), (0, 1), (1, 1)].iter().all(|&(dx, dz)| {
                common::inside(cx + dx, cz + dz) && stratum.tile(cx + dx, cz + dz) == Tile::Air
            })
        })
        .map(|(cx, cz)| (cx as f32 + 1.0, cz as f32 + 1.0))
        .min_by(|a, b| far(a).total_cmp(&far(b)))
}

impl Pit {
    /// The way of the bot `bot` in `fall`, chosen again at each stratum and now and then above
    /// it: kept in its mind, the stratum in `step`, the target in `target`, the tick it has taken the stratum in
    /// at in `target_until`.
    fn bot_way(&self, ctx: &mut Ctx, bot: PlayerId, fall: &Fall, stratum: i32) -> Option<Way> {
        let now = ctx.elapsed_ticks();
        let mut mind = ctx.mind(bot);
        let index = stratum - BOTTOM_Y;
        if mind.step != index as u32 || now >= mind.until || mind.goal.is_none() {
            let standing: Vec<usize> = (0..self.targets.len())
                .filter(|&target| self.targets[target].mob.is_some())
                .collect();
            let way = tactics::way(&self.layout, fall, &standing);
            if mind.step != index as u32 {
                let hand = ctx.temper(bot).hand;
                mind.target_until = now + tactics::reaction(hand, bot_ai::noise(bot ^ now));
            }
            mind.step = index as u32;
            mind.until = now + RETHINK_TICKS;
            mind.goal = way.map(|way| [way.x, stratum as f32, way.z]);
            mind.target = way.and_then(|way| way.target).map(|target| target as u64);
            ctx.set_mind(bot, mind);
        }
        let [x, _, z] = mind.goal?;
        Some(Way {
            x,
            z,
            target: mind.target.map(|target| target as usize),
        })
    }

    /// The orders of the bot `bot` for this tick.
    pub(crate) fn drive_bot(&mut self, ctx: &mut Ctx, bot: PlayerId) {
        let diving = self
            .divers
            .iter()
            .any(|p| p.player == bot && p.diver.diving());
        let feet = bot_ai::feet(ctx, bot);
        let air = players::air_moves(bot);
        let (Some(feet), Some(air), true, Step::Running(_)) = (feet, air, diving, self.step) else {
            ctx.host.order_bot(bot, &standing());
            return;
        };
        let at = [feet.x, feet.y, feet.z];
        // the next stratum under its feet, the one it stands on included
        let next = self
            .layout
            .strata
            .iter()
            .find(|stratum| (stratum.y as f32) < feet.y - 0.5);
        // past the last one, or at the bottom: nothing more to do but land
        let Some(stratum) = next.filter(|_| feet.y >= (BOTTOM_Y + 3) as f32) else {
            ctx.host.order_bot(bot, &standing());
            return;
        };
        let layer = stratum.y;
        let drop = feet.y - (layer + 1) as f32;
        let temper = ctx.temper(bot);
        let skill = temper.skill.clamp(0.0, 1.0);
        let falling = -air.velocity.y;
        let gap = self.ceiling_height(ctx) - feet.y;
        let boldness = (0.5 + 0.5 * temper.confidence - 0.5 * temper.caution).clamp(0.0, 1.0);
        let fall = Fall {
            feet: at,
            reach: tactics::reach(drop, falling),
            view: 2 + (4.0 * skill).round() as usize,
            greed: tactics::greed(self.mode != Mode::Multi(Goal::Race), gap, boldness),
        };
        let opening = opening(stratum, feet.x, feet.z);
        let Some(way) = self.bot_way(ctx, bot, &fall, layer) else {
            ctx.host.order_bot(bot, &standing());
            return;
        };
        let to = |x: f32, z: f32, sprint: bool| Orders {
            direct: true,
            ..bot_ai::go_to(bot_ai::v(x, feet.y, z), sprint)
        };
        let now = ctx.elapsed_ticks();
        if air.on_ground && drop <= 0.1 {
            // off the ledge at the opening nearest; on a floor of glass, over its way until it
            // cracks (`common::CRACK_TICKS`)
            let orders = match opening {
                Some((x, z)) => to(x, z, true),
                None => to(way.x, way.z, false),
            };
            ctx.host.order_bot(bot, &orders);
            return;
        }
        let mut orders = to(way.x, way.z, false);
        let across = ((way.x - feet.x).powi(2) + (way.z - feet.z).powi(2)).sqrt();
        let soon = drop < falling * BRACE_SECS;
        if tactics::over_magma(&self.layout, at) && soon && across > ALIGNED && !air.slamming {
            // it cannot steer clear in time: a gust down and away from its way
            if air.gusts_left > 0 && !bot_ai::blunders(ctx, bot, LATE ^ layer as u64) {
                let side = 2.0 / across;
                orders.look_at = Some(bot_ai::v(
                    feet.x - (way.x - feet.x) * side,
                    feet.y - 3.0,
                    feet.z - (way.z - feet.z) * side,
                ));
                orders.use_accessory = now % (AIM_TICKS + 1) == AIM_TICKS;
            }
            ctx.host.order_bot(bot, &orders);
            return;
        }
        // where a slam from here ends, as far as it looks
        let (broken, end) = tactics::plunge(&self.layout, feet.x, feet.y, feet.z, fall.view);
        let crush = way.target.is_some() && across <= ALIGNED;
        let worth_it = crush || (end != End::Magma && broken > 0 && self.glass_below(at).is_some());
        // greedy, it waits to be over its prize; in a hurry any glass will do
        let there = across <= ALIGNED || (fall.greed < 0.5 && way.target.is_none());
        let ready = now >= ctx.mind(bot).target_until;
        if !air.on_ground && drop >= SLAM_ROOM && worth_it && there && ready {
            // a tap of sneak: pressed a tick, let go the next
            orders.sneak = now.is_multiple_of(2) && !slips(ctx, bot, MISSED ^ (now / 10));
        }
        ctx.host.order_bot(bot, &orders);
    }
}
