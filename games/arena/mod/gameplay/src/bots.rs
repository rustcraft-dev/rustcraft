//! The Cage's bots. While the players choose, each walks to the pedestal of the kit of its taste
//! (`common::tactics::choose_kit`: a bold one the blade or the ember, a careful one the shield or
//! the bow, seldom the kit it has just lost with), now and then first to another one. In the
//! fight it goes after a player of another side in sight, not always the nearest, the one who put
//! it out last round first if it holds grudges, and plays its kit (`common::tactics::choose`): the
//! archer keeps its distance and shoots, the frost slows a foe near the rim, the ember dashes in
//! or out of a corner, the shield guards between its blows. It goes round its foe to strike it
//! outward, leaves the rim once a blow may throw it off, and goes back to a centre another side is
//! about to take; a keeper stands in the centre while no one is near, and takes it.
//!
//! It stops a moment before a new foe as a person sizes it up, thinks slower the weaker it is, and
//! backs off toward the middle once it took many hits, the more careful the sooner.

use common::tactics::{self, Move, View};
use common::{Kit, CAPTURE_SECS, FLOOR_Y, HALF, KITS};
use rustcraft_minigame_kit::bot_ai::{self, BotMind};
use rustcraft_minigame_kit::{Ctx, TICKS_PER_SECOND};
use rustcraft_modapi::bots::{standing, Orders};
use rustcraft_modapi::prelude::*;

use crate::{Cages, Step};

/// How far a bot sees a foe to go after it, in blocks; farther, it goes to the zone. A keeper of
/// the zone looks only so far, and one after its grudge farther.
const SIGHT: f32 = 12.0;
const KEEPER_SIGHT: f32 = 6.0;
const GRUDGE_SIGHT: f32 = 16.0;
/// How often a bot chooses its foe again, in ticks: a good one as often as the first, a weak
/// one as the second.
const THINK_TICKS: (u64, u64) = (14, 30);
/// What `BotMind::step` holds: the bot goes after its foe or to the zone, backs off, or sizes
/// up a new foe.
const HUNT: u32 = 0;
const BACK_OFF: u32 = 1;
const SIZE_UP: u32 = 2;
/// The salts of the leanings (`bot_ai::leaning`) and of the draws (`bot_ai::roll`).
const TASTE: u64 = 0xA001;
const FICKLE: u64 = 0xA002;
const KEEPER: u64 = 0xA003;
const GRUDGE: u64 = 0xA004;
const SPOT: u64 = 0xA005;
const PICK: u64 = 0xA101;
const PAUSE: u64 = 0xA102;
const RASH: u64 = 0xA103;
const AIM_ACROSS: u64 = 0xA104;
const AIM_UP: u64 = 0xA105;
const REST: u64 = 0xA106;
/// The slots of a kit's weapon, and of its second item: the archer's dagger, the frost, the
/// ember (`Kit::items`).
const WEAPON_SLOT: u8 = 0;
const SECOND_SLOT: u8 = 1;
/// The eyes of a player over its feet.
const EYES_UP: f32 = 1.7;
/// The ticks a bot tries to use the item of its kit before it gives up, and those between two
/// arrows, more drawn on top.
const CAST_TICKS: u64 = 25;
const BOW_REST: u64 = 14;
/// The guard of the shield: up for the first ticks of each beat while a foe is near, then the
/// blows.
const GUARD_BEAT: u64 = 34;
const GUARD_TICKS: u64 = 14;
const GUARD_REACH: f32 = 4.0;

/// What a bot is about in a round.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Plan {
    /// What it does, until it thinks again.
    now: Doing,
    /// The tick the item of its kit is recharged at, as it counts it.
    ready_at: u64,
    /// The kit it was put out with last round.
    last: Option<Kit>,
}

impl Plan {
    /// The plan of a new round, after one the bot was put out of with the kit `last`.
    pub(crate) fn after(last: Option<Kit>) -> Self {
        Plan {
            last,
            ..Default::default()
        }
    }
}

/// What takes a bot several ticks.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
enum Doing {
    /// Nothing that lasts: it chooses each time it thinks.
    #[default]
    Free,
    /// Its bow is drawn since the tick, aimed at the point.
    Drawing(u64, [f32; 3]),
    /// It uses its kit's item since the tick, looking at the point, having used it so many times
    /// before.
    Casting(u64, [f32; 3], u32),
}

impl Cages {
    /// The orders of the bot `bot` for this tick.
    pub(crate) fn drive_bot(&mut self, ctx: &mut Ctx, bot: PlayerId) {
        let Some(index) = self.index_of(bot) else {
            ctx.host.order_bot(bot, &standing());
            return;
        };
        let (side, down, hits) = {
            let f = &self.fighters[index];
            (f.side, f.down, f.hits)
        };
        let Some(feet) = bot_ai::feet(ctx, bot) else {
            return;
        };
        let orders = match self.step {
            Step::Choose(until) if !down => {
                let kit = self.kit_of(ctx, index, until);
                let base = common::base_of(side);
                bot_ai::go_to(bot_ai::on_top(common::pedestal(base, kit)), false)
            }
            Step::Fight if !down => self.fight_orders(ctx, index, hits, feet),
            _ => standing(),
        };
        ctx.host.order_bot(bot, &orders);
    }

    /// In the fight: a foe in sight, or the zone; backing off once hit too often.
    fn fight_orders(&mut self, ctx: &mut Ctx, index: usize, hits: u32, feet: Vec3) -> Orders {
        let (bot, side) = (self.fighters[index].player, self.fighters[index].side);
        if let Some(orders) = self.carry_on(ctx, index) {
            return orders;
        }
        let now = ctx.elapsed_ticks();
        let temper = ctx.temper(bot);
        let mut mind: BotMind = ctx.mind(bot);
        let foes = self
            .fighters
            .iter()
            .filter(|f| f.side != side && !f.down && ctx.is_alive(f.player))
            .map(|f| f.player)
            .collect::<Vec<_>>();
        let target_gone = mind.target.is_none_or(|target| !foes.contains(&target));
        if target_gone || now >= mind.until {
            let before = mind.target;
            mind.target = self.choose_foe(ctx, bot, feet, &foes);
            let (fast, slow) = THINK_TICKS;
            let think = slow - ((slow - fast) as f32 * temper.skill.clamp(0.0, 1.0)) as u64;
            mind.until = now + think;
            // the knock back grows with each hit (15 % a hit): health as a careful player
            // feels it
            let felt = 20u32.saturating_sub(hits * 2);
            mind.step = if mind.target.is_some() && bot_ai::backs_off(ctx, bot, felt) {
                BACK_OFF
            } else if mind.target.is_some() && mind.target != before {
                match bot_ai::hesitation(ctx, bot, PAUSE) {
                    Some(ticks) => {
                        mind.until = now + ticks;
                        SIZE_UP
                    }
                    None => HUNT,
                }
            } else {
                HUNT
            };
        }
        ctx.set_mind(bot, mind);
        let zone = || {
            // the zone, a little off its middle so that bots do not stand in each other
            let off = (bot_ai::leaning(bot, SPOT) - 0.5) * 1.2;
            bot_ai::v(0.5 + off, (FLOOR_Y + 1) as f32, 0.5 - off)
        };
        match (mind.target, mind.step) {
            (Some(foe), BACK_OFF) => match ctx.host.position(foe) {
                // cornered, it fights back
                Some(at) if bot_ai::distance(feet, at) < 2.5 => bot_ai::hunt(foe),
                Some(at) => bot_ai::go_to(away(feet, at), true),
                None => bot_ai::go_to(zone(), true),
            },
            // it watches the foe come, a step from where it stands
            (Some(foe), SIZE_UP) => Orders {
                look_at: ctx.host.position(foe),
                ..standing()
            },
            (Some(foe), _) => self.play(ctx, index, feet, foe, mind.until),
            (None, _) => bot_ai::go_to(zone(), true),
        }
    }

    /// The orders of what the bot of the fighter `index` has begun, a shot or the item of its
    /// kit; none once it is done.
    fn carry_on(&mut self, ctx: &Ctx, index: usize) -> Option<Orders> {
        let now = ctx.elapsed_ticks();
        let casts = self.fighters[index].casts;
        let bot = self.fighters[index].player;
        let plan = &mut self.fighters[index].plan;
        match plan.now {
            Doing::Free => None,
            Doing::Drawing(since, aim) => {
                let held = now.saturating_sub(since);
                if held >= tactics::DRAW_TICKS + tactics::LOOSE_TICKS {
                    plan.now = Doing::Free;
                    let slow = 2.5 - ctx.temper(bot).hand;
                    let rest = BOW_REST as f32 * (0.4 + slow * bot_ai::roll(ctx, bot, REST));
                    plan.ready_at = now + rest as u64;
                    return None;
                }
                Some(Orders {
                    look_at: Some(crate::vec3(aim)),
                    use_item: held < tactics::DRAW_TICKS,
                    slot: Some(WEAPON_SLOT),
                    ..standing()
                })
            }
            Doing::Casting(since, aim, before) => {
                if casts > before || now >= since + CAST_TICKS {
                    plan.now = Doing::Free;
                    let recharge = match self.fighters[index].kit {
                        Kit::Ember => common::EMBER_COOLDOWN,
                        _ => common::FROST_COOLDOWN,
                    };
                    let late = 60.0 * bot_ai::roll(ctx, bot, REST);
                    self.fighters[index].plan.ready_at = now + u64::from(recharge) + late as u64;
                    return None;
                }
                Some(Orders {
                    look_at: Some(crate::vec3(aim)),
                    use_item: true,
                    slot: Some(SECOND_SLOT),
                    ..standing()
                })
            }
        }
    }

    /// The orders of the bot of the fighter `index` against `foe`, by its kit and where both
    /// stand. It thinks of its place unless it is rash, as drawn for the time it thinks at
    /// (`thought`).
    fn play(&mut self, ctx: &Ctx, index: usize, feet: Vec3, foe: PlayerId, thought: u64) -> Orders {
        let now = ctx.elapsed_ticks();
        let me = &self.fighters[index];
        let (bot, kit, side) = (me.player, me.kit, me.side);
        let (Some(at), Some(other)) = (bot_ai::feet(ctx, foe), self.index_of(foe)) else {
            return standing();
        };
        let temper = ctx.temper(bot);
        let theirs = self.capture.side.is_some_and(|held| held != side) && !self.duel;
        let centre = self.capture.ticks as f32 / (CAPTURE_SECS * TICKS_PER_SECOND) as f32;
        // a keeper alone in the centre lets its foe come: it takes it meanwhile
        let far = bot_ai::distance(feet, at);
        let arr = |v: Vec3| [v.x, v.y, v.z];
        let holds = !self.duel
            && kit != Kit::Bow
            && far > GUARD_REACH + 1.0
            && common::feet_in_zone(arr(feet))
            && !common::feet_in_zone(arr(at))
            && bot_ai::leaning(bot, KEEPER) < 0.2 + 0.4 * temper.skill;
        if holds {
            return Orders {
                look_at: Some(eyes_of(at)),
                slot: Some(WEAPON_SLOT),
                ..standing()
            };
        }
        let rash = bot_ai::chance(bot ^ bot_ai::noise(thought ^ RASH));
        let move_ = tactics::choose(View {
            me: flat(feet),
            my_hits: me.hits,
            kit,
            ready: now >= me.plan.ready_at,
            foe: flat(at),
            foe_hits: self.fighters[other].hits,
            their_centre: if theirs { centre } else { 0.0 },
            patience: 0.75 - 0.4 * temper.skill,
            places: rash < 0.15 + 0.75 * temper.skill - 0.4 * temper.tilt,
        });
        // the archer strikes with its dagger
        let blade = if kit == Kit::Bow {
            SECOND_SLOT
        } else {
            WEAPON_SLOT
        };
        let fight = |goal: Option<Vec3>| Orders {
            goal,
            slot: Some(blade),
            ..bot_ai::hunt(foe)
        };
        let floor = |[x, z]: [f32; 2]| bot_ai::v(x + 0.5, (FLOOR_Y + 1) as f32, z + 0.5);
        match move_ {
            Move::Strike if kit == Kit::Shield && far < GUARD_REACH => {
                // each its own beat; up, the shield slows it and it does not strike
                let guards = (now + bot_ai::noise(bot) % GUARD_BEAT) % GUARD_BEAT < GUARD_TICKS;
                if guards {
                    Orders {
                        look_at: Some(eyes_of(at)),
                        use_item: true,
                        slot: Some(WEAPON_SLOT),
                        ..standing()
                    }
                } else {
                    fight(None)
                }
            }
            Move::Strike => fight(None),
            Move::Go(to) => fight(Some(floor(to))),
            Move::Contest => fight(Some(floor([0.0, 0.0]))),
            Move::Cast(to) => {
                let to = floor(to);
                let aim = [to.x, feet.y + EYES_UP - 0.3, to.z];
                let casts = self.fighters[index].casts;
                self.fighters[index].plan.now = Doing::Casting(now, aim, casts);
                standing()
            }
            Move::Shoot => {
                let eyes = [feet.x, feet.y + EYES_UP, feet.z];
                let body = [at.x, at.y + common::PLAYER_HEIGHT / 2.0, at.z];
                let off = [AIM_ACROSS, AIM_UP].map(|salt| 2.0 * bot_ai::roll(ctx, bot, salt) - 1.0);
                let aim = tactics::aim(eyes, body, temper.hand, off);
                self.fighters[index].plan.now = Doing::Drawing(now, aim);
                standing()
            }
        }
    }

    /// The kit of the bot of the fighter `index`, choosing until the tick `until`: its taste of
    /// the round; a fickle one walks first to another pedestal, and turns back with time to spare.
    fn kit_of(&self, ctx: &Ctx, index: usize, until: u64) -> Kit {
        let fighter = &self.fighters[index];
        let bot = fighter.player;
        let mut taste = [0.0; KITS.len()];
        for (i, taste) in taste.iter_mut().enumerate() {
            // mostly its own for the game, a little the whim of the round
            let whim = bot_ai::leaning(bot, TASTE ^ (u64::from(self.round) << 16 | i as u64) << 8);
            *taste = 0.75 * bot_ai::leaning(bot, TASTE ^ (i as u64) << 4) + 0.25 * whim;
        }
        let caution = ctx.temper(bot).caution;
        let kit = tactics::choose_kit(taste, caution, fighter.plan.last);
        let fickle = bot_ai::leaning(bot, FICKLE) < 0.2;
        let left = until.saturating_sub(ctx.now());
        if fickle && left > common::CHOOSE_SECS * TICKS_PER_SECOND * 2 / 3 {
            tactics::choose_kit(taste, caution, Some(kit))
        } else {
            kit
        }
    }

    /// The foe the bot `bot` goes after: the one who put it out last round, if it holds grudges
    /// and sees it; else one in sight, mostly the nearest.
    fn choose_foe(
        &self,
        ctx: &Ctx,
        bot: PlayerId,
        feet: Vec3,
        foes: &[PlayerId],
    ) -> Option<PlayerId> {
        let grudge = self
            .grudges
            .iter()
            .find(|(of, _)| *of == bot)
            .map(|&(_, by)| by)
            .filter(|&by| foes.contains(&by) && bot_ai::may_engage(ctx, bot, by))
            .filter(|_| bot_ai::leaning(bot, GRUDGE) < 0.5 + 0.4 * ctx.temper(bot).tilt);
        if let Some(by) = grudge {
            let near = ctx
                .host
                .position(by)
                .is_some_and(|at| bot_ai::distance(feet, at) <= GRUDGE_SIGHT);
            if near {
                return Some(by);
            }
        }
        let sight = if bot_ai::leaning(bot, KEEPER) < 0.25 {
            KEEPER_SIGHT
        } else {
            SIGHT
        };
        bot_ai::pick_target(ctx, bot, feet, foes.iter().copied(), PICK)
            .filter(|&(_, far)| far <= sight)
            .map(|(foe, _)| foe)
    }
}

/// The feet `at` as the tactics count them, flat from the middle of the floor.
fn flat(at: Vec3) -> tactics::Flat {
    [at.x - 0.5, at.z - 0.5]
}

/// The eyes of a player whose feet are at `at`.
fn eyes_of(at: Vec3) -> Vec3 {
    Vec3 {
        y: at.y + EYES_UP - 0.2,
        ..at
    }
}

/// Where a bot backs off to from a foe at `foe`: a few blocks away from it, but toward the
/// middle of the floor rather than its edge.
fn away(feet: Vec3, foe: Vec3) -> Vec3 {
    let (dx, dz) = (feet.x - foe.x, feet.z - foe.z);
    let length = (dx * dx + dz * dz).sqrt().max(0.1);
    let (x, z) = (feet.x + dx / length * 3.0, feet.z + dz / length * 3.0);
    // halfway back to the middle, and well inside the rim
    let room = (HALF - 2) as f32;
    let x = ((x + 0.5) / 2.0).clamp(-room, room);
    let z = ((z + 0.5) / 2.0).clamp(-room, room);
    bot_ai::v(x, (FLOOR_Y + 1) as f32, z)
}
