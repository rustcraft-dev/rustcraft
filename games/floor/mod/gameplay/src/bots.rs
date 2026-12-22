//! Collapse's bots: they keep moving over snow still whole, where it leaves a way out, away from
//! what crumbles and from the edge, and dig the snow under a player near them, the good ones
//! ahead of it. They read the dangers of the round (`common::tactics`), each noticed late, the
//! weaker the bot the later: off a patch that colours and the mark of an ember, into the hole of
//! a wall that comes. A bot goes down on purpose, over sound snow, when its floor is about to
//! fall or leaves it no way, and leaves a shred of snow with the rocket shovel.
//!
//! Each has its way: a timid one keeps to the middle of the floor, which everyone crumbles; a
//! weak one sees worse where the snow holds; some dig under every player they can, some never.
//! Left on a few blocks of snow, a nervous one panics, jumping where it should walk.

use common::tactics::{self, Danger, Exit, Manner, Move, View};
use common::{Ember, Modifier, Sweep, FLOORS};
use rustcraft_minigame_kit::bot_ai::{self, BotMind};
use rustcraft_minigame_kit::{Ctx, TICKS_PER_SECOND};
use rustcraft_modapi::bots::{standing, Orders};
use rustcraft_modapi::prelude::*;

use crate::{pos, Floor, Step};

/// How often a bot chooses its next cell, in ticks (the snow it stands on falls a second after
/// it stepped on it), and how soon it may choose again when a danger presses.
const THINK_TICKS: u64 = 12;
const PRESSED_TICKS: u64 = 5;
/// How near a player must be for a bot to dig under it, from its eyes to the cell.
const DIG_REACH: f32 = 4.0;
/// The ticks before a floor turns red at which a bot leaves it: the most careful, the boldest.
const LEAVE_TICKS: (u64, u64) = (90, 25);
/// The ticks a weak bot takes to notice a danger.
const NOTICE_TICKS: f32 = 16.0;
/// How good a bot must be to dig ahead of a runner.
const LEADS: f32 = 0.5;
/// What `BotMind::step` holds: the bot walks, panics and jumps until `BotMind::until`, digs its
/// way down, or launches itself.
const WALK: u32 = 0;
const PANIC: u32 = 1;
const DOWN: u32 = 2;
const ROCKET: u32 = 3;
/// How long a panic lasts, in ticks, and the snow left that leaves a bot calm.
const PANIC_TICKS: (u64, u64) = (8, 18);
const CALM_AROUND: usize = 5;
/// The ticks a launch is tried, and a way down dug.
const ROCKET_TICKS: u64 = 16;
const DOWN_TICKS: u64 = 40;
/// The salts of the leanings (`bot_ai::leaning`) and of the draws (`bot_ai::roll`).
const TIMID: u64 = 0xF001;
const DIGGER: u64 = 0xF002;
const PANICS: u64 = 0xF101;
const PAUSE: u64 = 0xF102;
const PANIC_LENGTH: u64 = 0xF103;
const ROCKETS: u64 = 0xF104;

impl Floor {
    /// The snow of the floor `floor` about `here`: what does not crumble yet.
    fn view(&self, floor: i32, here: [i32; 2]) -> View {
        View::read(here, |[x, z]| {
            let cell = [x, floor, z];
            world::get_block(pos(cell)) == self.blocks.snow
                && !self.crumbling.iter().any(|(other, _)| *other == cell)
        })
    }

    /// Whether the floor `index` is about to turn red, or did, for a bot of this caution.
    fn leaves(&self, ctx: &Ctx, index: usize, caution: f32) -> bool {
        let Some(at) = common::collapse_ticks(self.mode, index) else {
            return false;
        };
        let warn = common::COLLAPSE_WARN_SECS * TICKS_PER_SECOND;
        let (careful, bold) = LEAVE_TICKS;
        let early = bold as f32 + (careful - bold) as f32 * caution;
        self.live(ctx) + warn + early as u64 >= at
    }

    /// The orders of the bot `bot` for this tick.
    pub(crate) fn drive_bot(&mut self, ctx: &mut Ctx, bot: PlayerId) {
        let up = self.runners.iter().any(|r| r.player == bot && !r.out);
        let feet = bot_ai::feet(ctx, bot);
        // the floor it stands on, none in the air
        let index = feet.and_then(|feet| {
            FLOORS
                .iter()
                .position(|&y| feet.y >= y as f32 + 0.9 && feet.y <= y as f32 + 1.2)
        });
        let (Some(feet), Some(index), true, Step::Running) = (feet, index, up, self.step) else {
            ctx.host.order_bot(bot, &standing());
            return;
        };
        let floor = FLOORS[index];
        let now = ctx.elapsed_ticks();
        let here = [feet.x.floor() as i32, feet.z.floor() as i32];
        let mut mind: BotMind = ctx.mind(bot);
        let status = ctx.host.bot_status(bot);
        let temper = ctx.temper(bot);
        let busy = mind.step != WALK && now < mind.until;
        // gone from under it, or crumbling: another
        let goal_lost = mind.cell.is_none_or(|cell| {
            cell[1] != floor
                || world::get_block(pos(cell)) != self.blocks.snow
                || self.crumbling.iter().any(|(other, _)| *other == cell)
        });
        // an ember is noticed after it fell a while, a wall after a few rows
        let late = ((1.0 - temper.skill) * NOTICE_TICKS) as i32;
        let fallen = |e: &Ember| floor + common::EMBER_START - e.y;
        let embers: Vec<Ember> = self
            .embers
            .iter()
            .filter(|e| fallen(e) * common::EMBER_FALL_TICKS as i32 >= late)
            .copied()
            .collect();
        let rows = |s: &Sweep| s.z * s.dir + self.radius + 1;
        let sweeps: Vec<Sweep> = self
            .sweeps
            .iter()
            .filter(|s| rows(s) * common::WALL_STEP_TICKS as i32 >= late)
            .copied()
            .collect();
        let danger = Danger::on(index, &embers, &sweeps);
        let pressed = danger.presses(here) && now.is_multiple_of(PRESSED_TICKS);
        let think = goal_lost
            || pressed
            || now >= mind.until
            || status.is_some_and(|status| status.arrived || status.stuck);
        if think && !busy {
            let view = self.view(floor, here);
            let falling = self.leaves(ctx, index, temper.caution);
            let below = FLOORS
                .get(index + 1)
                .filter(|_| falling || view.way_out() < CALM_AROUND + 1)
                .map(|&below| self.view(below, here));
            let timid = bot_ai::leaning(bot, TIMID) < 0.2 + 0.2 * temper.caution;
            let manner = Manner {
                fear: if timid { 1.2 } else { 0.35 },
                blur: 2.0 + 4.0 * (1.0 - temper.skill).clamp(0.0, 1.0) + 2.0 * temper.tilt,
            };
            let exit = Exit {
                below: below.as_ref(),
                falling,
                rocket: self.modifier == Modifier::Rockets && !bot_ai::blunders(ctx, bot, ROCKETS),
            };
            let next = tactics::choose(&view, &danger, &exit, manner, |[x, z]| {
                bot_ai::chance(bot ^ now.rotate_left(17) ^ ((x as u64) << 32) ^ z as u64)
            });
            let (step, cell, ticks) = match next {
                Some(Move::Walk(cell)) => (WALK, Some(cell), THINK_TICKS),
                Some(Move::Down(cell)) => (DOWN, Some(cell), DOWN_TICKS),
                Some(Move::Rocket(cell)) => (ROCKET, Some(cell), ROCKET_TICKS),
                None => (WALK, None, THINK_TICKS),
            };
            mind.cell = cell.map(|[x, z]| [x, floor, z]);
            mind.until = now + ticks;
            mind.step = step;
            // a moment's doubt before going on: never long, the snow does not wait
            if let Some(ticks) = bot_ai::hesitation(ctx, bot, PAUSE).filter(|_| !pressed) {
                mind.until += ticks.min(6);
            }
            // a few blocks of snow left around it: a nervous one panics and jumps
            if step == WALK && view.way_out() < CALM_AROUND && bot_ai::blunders(ctx, bot, PANICS) {
                mind.step = PANIC;
                let (least, most) = PANIC_TICKS;
                let length = bot_ai::roll(ctx, bot, PANIC_LENGTH) * (most - least) as f32;
                mind.until = now + least + length as u64;
            }
        }
        let goal = mind.cell.map(bot_ai::on_top);
        // whom it digs at, for the other bots to read (`bot_ai::may_engage`)
        mind.target = None;
        let orders = match (mind.step, mind.cell) {
            (DOWN, Some(cell)) => {
                // over it: it looks down and digs; a floor already red falls by itself
                let over = bot_ai::across(feet, bot_ai::on_top(cell)) < 0.45;
                let digs = over && world::get_block(pos(cell)) == self.blocks.snow;
                Orders {
                    goal,
                    sprint: !over,
                    mine: digs.then(|| pos(cell)),
                    ..standing()
                }
            }
            (ROCKET, Some(cell)) => Orders {
                look_at: goal,
                use_item: bot_ai::across(feet, bot_ai::on_top(cell)) > 1.5,
                ..standing()
            },
            _ => {
                let trap = self.trap(ctx, bot, feet, floor);
                mind.target = trap.map(|(prey, _)| prey);
                Orders {
                    goal,
                    sprint: true,
                    jump: mind.step == PANIC && now < mind.until,
                    mine: trap.map(|(_, cell)| pos(cell)),
                    ..standing()
                }
            }
        };
        ctx.host.order_bot(bot, &orders);
        ctx.set_mind(bot, mind);
    }

    /// The snow the bot `bot` digs to drop a player near it, once in a while, and that player:
    /// one it may go at (`bot_ai::may_engage`).
    fn trap(
        &self,
        ctx: &Ctx,
        bot: PlayerId,
        feet: Vec3,
        floor: i32,
    ) -> Option<(PlayerId, [i32; 3])> {
        // some dig whenever they can, some never, most one time in two
        let digger = bot_ai::leaning(bot, DIGGER);
        let now = ctx.elapsed_ticks();
        if digger >= 0.85 || (digger >= 0.3 && !(now / 30 + bot).is_multiple_of(2)) {
            return None;
        }
        let eyes = bot_ai::v(feet.x, feet.y + 1.6, feet.z);
        let others = self
            .runners
            .iter()
            .filter(|r| !r.out && r.player != bot && bot_ai::may_engage(ctx, bot, r.player))
            .map(|r| r.player);
        let (prey, _) = bot_ai::nearest(ctx, eyes, others.collect::<Vec<_>>(), bot)?;
        let at = bot_ai::feet(ctx, prey)?;
        if (at.y - (floor as f32 + 1.0)).abs() >= 0.3 {
            return None;
        }
        let look = players::look(prey).map_or([0.0, 0.0], |look| [look.x, look.z]);
        let ahead = ctx.temper(bot).skill > LEADS;
        // ahead of it, else under it when nothing holds there
        [ahead, false]
            .into_iter()
            .map(|ahead| tactics::trap([at.x, at.z], look, ahead))
            .map(|[x, z]| [x, floor, z])
            // never the snow it stands on
            .filter(|&[x, _, z]| [x, z] != [feet.x.floor() as i32, feet.z.floor() as i32])
            .find(|&cell| {
                world::get_block(pos(cell)) == self.blocks.snow
                    && bot_ai::distance(eyes, bot_ai::on_top(cell)) <= DIG_REACH
            })
            .map(|cell| (prey, cell))
    }
}
