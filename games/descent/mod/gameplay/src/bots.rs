//! The Descent's bots: companions of the cordée. Each keeps near the nearest player who is not
//! a bot, on its feet, and strikes the mobs of the level (the guardian first) that come within
//! its sight; at the camp it stands where that player stands, on the rope or on the well, so
//! the choice stays the players'. A bot fallen waits in the cairn like anyone.
//!
//! What it weighs is in `common::tactics`. It strikes the guardian from the side away from the
//! players, so that it turns its back on them, and steps out of the reach of its power about
//! the time it expects it, once it has seen it, the better the bot the surer. The bot nearest
//! the brazier brings a fallen partner back as soon as no mob is near it, and at once with
//! every player down. The ember short, the bot nearest an ember heart goes for it.
//!
//! Each has its way: while its player has not chosen at the camp, a bot waits on the pad it
//! would choose, the well for a bold one with little to lose, the rope for a careful one or
//! with much loot carried, and follows its player once it stands on one; a greedy one goes for
//! the relics and embers near its player when no mob is in sight; and a careful one at low
//! health stops striking and keeps by its player.

use common::tactics::{self, Fallen};
use common::LEVEL_DEFS;
use rustcraft_minigame_kit::bot_ai;
use rustcraft_minigame_kit::Ctx;
use rustcraft_modapi::bots::{standing, Orders};
use rustcraft_modapi::prelude::*;

use crate::{Descent, Step};

/// How far a bot sees a mob to go and strike it, and how near it keeps to its player.
const SIGHT: f32 = 10.0;
const NEAR: f32 = 2.5;
/// How far from its player a greedy bot goes for a relic or an ember.
const PICKUP_REACH: f32 = 8.0;
/// How near the guardian a bot strikes it from.
const BLOW_REACH: f32 = 2.0;
/// The ticks before the power of the guardian at which a bot steps away: the best and the
/// weakest, which often leaves too late. Under this head, it does not count at all.
const EARLY_TICKS: (f32, f32) = (24.0, 4.0);
const COUNTS: f32 = 0.35;
/// The loot past which a bot grows careful of the well (it may lose it all down there).
const MUCH_LOOT: f32 = 60.0;
/// The salts of the leanings (`bot_ai::leaning`).
const GREEDY: u64 = 0xDE01;
const BOLD: u64 = 0xDE02;

/// A block short of the block at `at`, on the side of `from`.
fn beside(at: Vec3, from: Vec3) -> Vec3 {
    let back = 1.0 / bot_ai::distance(from, at).max(1.0);
    bot_ai::v(
        at.x + (from.x - at.x) * back,
        at.y,
        at.z + (from.z - at.z) * back,
    )
}

impl Descent {
    /// The orders of the bot `bot` for this tick.
    pub(crate) fn drive_bot(&mut self, ctx: &mut Ctx, bot: PlayerId) {
        let feet = bot_ai::feet(ctx, bot);
        let (Some(feet), false) = (feet, self.is_fallen(bot)) else {
            ctx.host.order_bot(bot, &standing());
            return;
        };
        // a careful one hurt keeps by its player
        let hurt = players::health(bot).is_some_and(|health| bot_ai::backs_off(ctx, bot, health));
        let fighting = matches!(self.step, Step::Explore | Step::Guardian);
        // a partner to bring back, at the camp too: it may be the only player
        if self.step != Step::Over {
            if let Some(at) = self.brazier_to_hold(ctx, bot, feet) {
                ctx.host.order_bot(bot, &bot_ai::go_to(at, true));
                return;
            }
        }
        // an ember heart when time is short
        if fighting {
            if let Some(at) = self.heart_to_take(ctx, bot, feet) {
                ctx.host.order_bot(bot, &bot_ai::go_to(at, true));
                return;
            }
        }
        // a mob in sight: the guardian, else the nearest of the hall
        let guardian = self.fight.as_ref().map(|fight| fight.mob());
        let seen: Vec<(MobId, Vec3, f32)> = guardian
            .into_iter()
            .chain(self.hall_mobs())
            .filter_map(|mob| Some((mob, mobs::position(mob)?)))
            .map(|(mob, at)| (mob, at, bot_ai::distance(feet, at)))
            .filter(|&(_, _, far)| far <= SIGHT)
            .collect();
        let prey = tactics::prey(
            seen.iter()
                .map(|&(mob, _, far)| (guardian == Some(mob), far)),
        );
        if let (Some(prey), true, false) = (prey, fighting, hurt) {
            let (mob, at, _) = seen[prey];
            let aim = bot_ai::v(at.x, at.y + 0.8, at.z);
            let (goal, strike) = match guardian == Some(mob) {
                true => self.guardian_stand(ctx, bot, feet, at),
                false => (at, true),
            };
            let orders = Orders {
                goal: Some(goal),
                sprint: true,
                look_at: Some(aim),
                strike,
                ..standing()
            };
            ctx.host.order_bot(bot, &orders);
            return;
        }
        // its player: the nearest one on its feet who is not a bot
        let players = self
            .cordee
            .iter()
            .filter(|r| !r.fallen && !ctx.is_bot(r.player))
            .map(|r| r.player)
            .collect::<Vec<_>>();
        let leader = bot_ai::nearest(ctx, feet, players, bot)
            .and_then(|(player, _)| bot_ai::feet(ctx, player));
        // a relic or an ember near its player, for a greedy one
        if let (Some(lead), Step::Explore | Step::Guardian, false) = (leader, self.step, hurt) {
            let stuck = ctx.host.bot_status(bot).is_some_and(|status| status.stuck);
            if bot_ai::leaning(bot, GREEDY) < 0.5 && !stuck {
                if let Some(pickup) = self.pickup_near(lead) {
                    ctx.host.order_bot(bot, &bot_ai::go_to(pickup, true));
                    return;
                }
            }
        }
        let orders = match leader {
            // at the camp, on the very spot of its choice once it chose, else on its own pad
            Some(at) if self.step == Step::Camp => match self.pad_of(at) {
                Some(_) => bot_ai::go_to(at, false),
                None => bot_ai::go_to(self.wished_pad(ctx, bot), false),
            },
            Some(at) if bot_ai::distance(feet, at) > NEAR => bot_ai::go_to(at, true),
            _ => standing(),
        };
        ctx.host.order_bot(bot, &orders);
    }

    /// The mobs of the hall and the escort.
    fn hall_mobs(&self) -> impl Iterator<Item = MobId> + '_ {
        self.mobs.iter().map(|&(hi, lo)| MobId { hi, lo })
    }

    /// The bots on their feet, and where.
    fn bots_up(&self, ctx: &Ctx) -> Vec<(PlayerId, Vec3)> {
        self.standing(ctx)
            .into_iter()
            .filter(|&p| ctx.is_bot(p))
            .filter_map(|p| Some((p, bot_ai::feet(ctx, p)?)))
            .collect()
    }

    /// Whether the bot `bot` is the nearest of the bots to `at`: one goes, not all of them.
    fn is_nearest(&self, ctx: &Ctx, bot: PlayerId, at: Vec3) -> bool {
        self.bots_up(ctx)
            .into_iter()
            .min_by(|a, b| bot_ai::distance(a.1, at).total_cmp(&bot_ai::distance(b.1, at)))
            .is_some_and(|(nearest, _)| nearest == bot)
    }

    /// Where the bot `bot` stands on the brazier, when it is the one to bring a partner back
    /// now: beside the fire.
    fn brazier_to_hold(&self, ctx: &Ctx, bot: PlayerId, feet: Vec3) -> Option<Vec3> {
        let down = |r: &&crate::Roped| r.fallen && ctx.is_alive(r.player);
        if !self.cordee.iter().any(|r| down(&r)) {
            return None;
        }
        let [x0, z0, _, z1] = common::BRAZIER;
        let at = bot_ai::v_of(common::world_feet(self.level, [x0, 1, (z0 + z1) / 2]));
        if !self.is_nearest(ctx, bot, at) {
            return None;
        }
        let guardian = self.fight.as_ref().map(|fight| fight.mob());
        let nearest_foe = guardian
            .into_iter()
            .chain(self.hall_mobs())
            .filter_map(mobs::position)
            .map(|mob| bot_ai::distance(at, mob))
            .fold(f32::MAX, f32::min);
        let standing = self.standing(ctx);
        let fallen = Fallen {
            all_players: standing.iter().all(|&p| ctx.is_bot(p)),
            nearest_foe,
            fight: self.step == Step::Guardian,
            others: standing.len().saturating_sub(1),
        };
        // the one on it already stays: `feet` there, a mob that comes is no reason to lose it
        let held = self.brazier.is_some_and(|(player, _)| player == bot)
            && bot_ai::distance(feet, at) < 2.0;
        (held || tactics::revives(&fallen)).then_some(at)
    }

    /// Where the bot `bot` goes for an ember heart, when the ember is short and it is the
    /// nearest bot to it. In a fight, someone else must stand.
    fn heart_to_take(&self, ctx: &Ctx, bot: PlayerId, feet: Vec3) -> Option<Vec3> {
        if !tactics::wants_heart(self.ember, ctx.temper(bot).caution)
            || (self.step == Step::Guardian && self.standing(ctx).len() < 2)
        {
            return None;
        }
        let def = &LEVEL_DEFS[self.level];
        let hearts = def.embers.iter().enumerate().filter(|&(i, _)| {
            let taken = self.taken.get(def.relics.len() + i);
            !taken.copied().unwrap_or(true)
        });
        hearts
            .map(|(_, &[x, _, z])| bot_ai::v_of(common::world_feet(self.level, [x, 1, z])))
            .min_by(|&a, &b| bot_ai::distance(feet, a).total_cmp(&bot_ai::distance(feet, b)))
            .filter(|&at| self.is_nearest(ctx, bot, at))
            // beside it: the heart is a block
            .map(|at| beside(at, feet))
    }

    /// Where the bot `bot` stands before the guardian at `at`, and whether it strikes: on the
    /// side away from the players, or out of the reach of the power it expects.
    fn guardian_stand(&self, ctx: &Ctx, bot: PlayerId, feet: Vec3, at: Vec3) -> (Vec3, bool) {
        let flat = |v: Vec3| {
            let [x, _, z] = common::local(self.level, [v.x, v.y, v.z]);
            [x, z]
        };
        let (me, foe) = (flat(feet), flat(at));
        let there = |[x, z]: [f32; 2]| bot_ai::v(feet.x + x - me[0], feet.y, feet.z + z - me[1]);
        let skill = ctx.temper(bot).skill;
        let early = EARLY_TICKS.1 + (EARLY_TICKS.0 - EARLY_TICKS.1) * skill;
        let power = tactics::power(LEVEL_DEFS[self.level].guardian).filter(|_| skill > COUNTS);
        if let Some(power) = power {
            if tactics::keeps_away(self.power_ready, ctx.now(), early as u64) {
                return (there(tactics::out_of(foe, me, power.reach)), false);
            }
        }
        let players: Vec<[f32; 2]> = self
            .standing(ctx)
            .into_iter()
            .filter(|&p| !ctx.is_bot(p))
            .filter_map(|p| bot_ai::feet(ctx, p))
            .map(flat)
            .filter(|p| common::past_threshold([p[0], 1.0, p[1]]))
            .collect();
        (
            there(tactics::draw_away(foe, me, &players, BLOW_REACH)),
            true,
        )
    }

    /// Follows the power of the guardian: it strikes once ready with anyone near, and is
    /// expected again after its wait.
    pub(crate) fn count_power(&mut self, ctx: &Ctx, now: u64) {
        let Some(power) = tactics::power(LEVEL_DEFS[self.level].guardian) else {
            return;
        };
        if self.power_ready.is_some_and(|ready| now < ready) {
            return;
        }
        let Some(at) = self.fight.as_ref().and_then(|f| mobs::position(f.mob())) else {
            return;
        };
        let near = self
            .standing(ctx)
            .into_iter()
            .filter_map(players::position)
            .any(|p| bot_ai::distance(p, at) <= power.reach);
        if near {
            self.power_ready = Some(now + power.every);
        }
    }

    /// The pad of the camp the feet `at` stand on, the rope or the well.
    fn pad_of(&self, at: Vec3) -> Option<[i32; 4]> {
        let feet = common::local(self.level, [at.x, at.y, at.z]);
        [common::ROPE, common::WELL]
            .into_iter()
            .filter(|&pad| pad != common::WELL || common::has_well(self.level))
            .find(|&pad| common::on_pad(feet, pad))
    }

    /// The middle of the pad the bot `bot` would choose: the well for a bold one with little
    /// loot at stake, else the rope.
    fn wished_pad(&self, ctx: &Ctx, bot: PlayerId) -> Vec3 {
        let caution = ctx.temper(bot).caution;
        let at_stake = (self.loot as f32 / MUCH_LOOT).min(1.0);
        let bold = bot_ai::leaning(bot, BOLD) > 0.3 + 0.5 * caution + 0.3 * at_stake;
        let pad = match bold && common::has_well(self.level) {
            true => common::WELL,
            false => common::ROPE,
        };
        let [x0, z0, x1, z1] = pad;
        bot_ai::v_of(common::world_feet(
            self.level,
            [(x0 + x1) / 2, 1, (z0 + z1) / 2],
        ))
    }

    /// Where to stand to take the nearest relic or ember of the level not taken, within reach
    /// of a player at `lead`: on the floor beside it, on the side of the player.
    fn pickup_near(&self, lead: Vec3) -> Option<Vec3> {
        let def = &LEVEL_DEFS[self.level];
        def.relics
            .iter()
            .chain(&def.embers)
            .enumerate()
            .filter(|&(i, _)| !self.taken.get(i).copied().unwrap_or(true))
            .map(|(_, &[x, _, z])| bot_ai::v_of(common::world_feet(self.level, [x, 1, z])))
            .map(|at| (at, bot_ai::distance(lead, at)))
            .filter(|&(_, far)| far <= PICKUP_REACH)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(at, _)| beside(at, lead))
    }
}
