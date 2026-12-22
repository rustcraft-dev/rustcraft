//! Replica's bots: each looks at the model while it shows, then lays its copy a block at a time,
//! layer after layer from the bottom up, at the pace of a quick player. It walks round its pad
//! to the side of the block it is at, takes the wool in hand and lays it as a player does, where
//! its look can reach; a cell it cannot aim at in time the game fills for it (`world::set_block`,
//! scored as a player's), its wool taken.
//!
//! It remembers a few blocks of the model at a time (`common::memory`), the last ones less sure,
//! then looks back at it: a lapse gives a block the colour of one beside it. Each builds its
//! way: its own order within a layer (along a row or a column, from one corner or the other,
//! from its id), its pace and its mistakes as good, tilted and tired as it is. A wrong block is
//! mostly put right at once, but now and then it goes unnoticed: the bot sees it when it looks
//! back at the model, and always once the rest of its copy is done, so that it finishes.

use common::memory;
use common::{Colour, BUILD_LAYERS, SIDE};
use rustcraft_minigame_kit::bot_ai::{self, BotMind};
use rustcraft_minigame_kit::Ctx;
use rustcraft_modapi::bots::{standing, Orders};
use rustcraft_modapi::prelude::*;

use crate::{at, pos, Replica, Step};

/// The ticks between two blocks of a bot, at least, how many more for a slow hand or a tired one, and
/// a spread.
const PACE_TICKS: u64 = 4;
const PACE_SLOW: f32 = 8.0;
const PACE_SPREAD: u64 = 8;
/// The ticks a bot tries to lay a block itself, before the game does it.
const HAND_TICKS: u64 = 24;
/// The chance of a wrong colour at each block, for an average player at ease.
const MISTAKE: f32 = 0.06;
/// How long a look back at the model lasts, in ticks.
const LOOK_TICKS: (u64, u64) = (20, 50);
/// What `BotMind::cell` holds while the bot looks back at the model, until `BotMind::until`.
const LOOKING: [i32; 3] = [1, 0, 0];
/// The salts of the leanings (`bot_ai::leaning`) and of the draws (`bot_ai::roll`).
const ROWS_FIRST: u64 = 0x5E01;
const FROM_X: u64 = 0x5E02;
const FROM_Z: u64 = 0x5E03;
const WRONG: u64 = 0x5E11;
const UNNOTICED: u64 = 0x5E12;
const LOOK_LENGTH: u64 = 0x5E13;

/// The block a bot is about to lay in a cell of its copy, or to take away (no colour), and the
/// tick at which it stops trying by itself. The colour is its place in `Colour::ALL`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Hand {
    bot: PlayerId,
    cell: [usize; 3],
    put: Option<u8>,
    until: u64,
}

impl Hand {
    fn colour(&self) -> Option<Colour> {
        Colour::ALL.get(self.put? as usize).copied()
    }
}

/// The slot a bot holds its wool in.
const WOOL_SLOT: u8 = 0;

/// The order a bot lays the cells of a layer in: along x or along z first, each from either
/// end.
#[derive(Clone, Copy)]
struct Order {
    rows_first: bool,
    from_x: bool,
    from_z: bool,
}

impl Order {
    fn of(bot: PlayerId) -> Self {
        Order {
            rows_first: bot_ai::leaning(bot, ROWS_FIRST) < 0.6,
            from_x: bot_ai::leaning(bot, FROM_X) < 0.7,
            from_z: bot_ai::leaning(bot, FROM_Z) < 0.7,
        }
    }

    /// The cells of the copy in this order, layer after layer from the bottom up.
    fn cells(self) -> impl Iterator<Item = [usize; 3]> {
        let flip = |from: bool, i: usize| if from { i } else { SIDE - 1 - i };
        (0..BUILD_LAYERS).flat_map(move |y| {
            (0..SIDE * SIDE).map(move |i| {
                let (outer, inner) = (i / SIDE, i % SIDE);
                let (x, z) = match self.rows_first {
                    true => (inner, outer),
                    false => (outer, inner),
                };
                [flip(self.from_x, x), y, flip(self.from_z, z)]
            })
        })
    }
}

impl Replica {
    /// The first cell of the copy of `plot` that differs from the model, in the order of the
    /// bot `bot`, but the wrong blocks it overlooked, and what it should hold.
    fn next_fix(&self, bot: PlayerId, origin: [i32; 3]) -> Option<([usize; 3], Option<Colour>)> {
        let model = self.model();
        Order::of(bot).cells().find_map(|cell| {
            let wanted = model.at(cell);
            let there = world::get_block(pos(at(origin, cell)));
            let differs = self.colour(there) != wanted || (wanted.is_none() && there != AIR);
            let overlooked = self.overlooked.contains(&(bot, cell));
            (differs && !overlooked).then_some((cell, wanted))
        })
    }

    /// The orders of the bot `bot` for this tick, and its block when its time comes.
    pub(crate) fn drive_bot(&mut self, ctx: &mut Ctx, bot: PlayerId) {
        let Some(builder) = self.builders.iter().find(|b| b.player == bot) else {
            ctx.host.order_bot(bot, &standing());
            return;
        };
        let plot = builder.plot();
        let stand = bot_ai::v_of(plot.stand());
        let model_centre = {
            let [x, y, z] = plot.model_origin();
            let half = (SIDE / 2) as f32;
            bot_ai::v(x as f32 + half + 0.5, y as f32 + 1.0, z as f32 + half + 0.5)
        };
        let building = self.step == Step::Build && builder.finished.is_none();
        let at_model = Orders {
            goal: Some(stand),
            look_at: Some(model_centre),
            ..standing()
        };
        if !building {
            self.hands.retain(|h| h.bot != bot);
            ctx.host.order_bot(bot, &at_model);
            return;
        }
        let now = ctx.elapsed_ticks();
        let mut mind: BotMind = ctx.mind(bot);
        if mind.cell == Some(LOOKING) {
            if now < mind.until {
                ctx.host.order_bot(bot, &at_model);
                return;
            }
            // what it looked at: the blocks it got wrong
            mind.cell = None;
            self.overlooked.retain(|&(of, _)| of != bot);
        }
        let origin = plot.build_origin();
        self.finish_hand(ctx, bot, origin, &mut mind);
        let fix = match self.next_fix(bot, origin) {
            Some(fix) => Some(fix),
            // the rest done: a look back at the model shows what it missed
            None if self.overlooked.iter().any(|&(of, _)| of == bot) => {
                self.look_back(ctx, bot, &mut mind);
                ctx.set_mind(bot, mind);
                ctx.host.order_bot(bot, &at_model);
                return;
            }
            None => None,
        };
        let Some((cell, wanted)) = fix else {
            ctx.host.order_bot(bot, &at_model);
            return;
        };
        let feet = bot_ai::feet(ctx, bot).unwrap_or(stand);
        let beside = bot_ai::v_of(memory::stand(plot, [feet.x, feet.z], cell));
        let target = pos(at(origin, cell));
        let here = world::get_block(target);
        // a wrong block there: it goes first
        let hand = self.hands.iter().find(|h| h.bot == bot && h.cell == cell);
        let put = match hand {
            Some(hand) => hand.colour(),
            None => {
                if now < mind.until {
                    // between two blocks: on its way to the next
                    let orders = Orders {
                        goal: Some(beside),
                        look_at: Some(middle(target)),
                        ..standing()
                    };
                    ctx.host.order_bot(bot, &orders);
                    return;
                }
                let put = self.recalled(ctx, bot, &mind, cell, wanted);
                self.hands.retain(|h| h.bot != bot);
                self.hands.push(Hand {
                    bot,
                    cell,
                    put: put.map(|colour| colour as u8),
                    until: now + HAND_TICKS,
                });
                if let Some(colour) = put {
                    self.take_in_hand(ctx, bot, colour);
                }
                put
            }
        };
        let orders = Orders {
            goal: Some(beside),
            look_at: Some(middle(target)),
            mine: (here != AIR).then_some(target),
            place: (here == AIR && put.is_some()).then_some(target),
            slot: Some(WOOL_SLOT),
            ..standing()
        };
        ctx.host.order_bot(bot, &orders);
    }

    /// The block the bot `bot` was at, laid as it meant to, or whose time is up and the game lays
    /// for it: on to the next.
    fn finish_hand(&mut self, ctx: &mut Ctx, bot: PlayerId, origin: [i32; 3], mind: &mut BotMind) {
        let Some(index) = self.hands.iter().position(|h| h.bot == bot) else {
            return;
        };
        let hand = &self.hands[index];
        let (cell, put, until) = (hand.cell, hand.colour(), hand.until);
        let target = pos(at(origin, cell));
        let here = world::get_block(target);
        let laid = (here == AIR) == put.is_none() && self.colour(here) == put;
        if !laid && ctx.elapsed_ticks() < until {
            return;
        }
        self.hands.remove(index);
        let wanted = self.model().at(cell);
        if !laid {
            // out of its look: done for it, its wool taken
            if let Some(old) = self.colour(here) {
                ctx.host.give_item(bot, self.item(old), 1);
            }
            if let Some(colour) = put {
                players::take_item(bot, self.item(colour), 1);
            }
            let block = put.map_or(AIR, |colour| self.wools[colour as usize].0);
            world::set_block(target, block);
            self.scored(ctx, bot, wanted, put);
        }
        self.next_block(ctx, bot, mind);
        if put != wanted && bot_ai::blunders(ctx, bot, UNNOTICED) {
            self.overlooked.push((bot, cell));
        }
        ctx.set_mind(bot, *mind);
    }

    /// What the bot `bot` remembers of `cell`, which holds `wanted` in the model: the blocks laid
    /// since its last look are counted by `BotMind::step`.
    fn recalled(
        &self,
        ctx: &Ctx,
        bot: PlayerId,
        mind: &BotMind,
        cell: [usize; 3],
        wanted: Option<Colour>,
    ) -> Option<Colour> {
        let temper = ctx.temper(bot);
        let unsure = 0.5 + (1.0 - temper.skill).clamp(0.0, 1.0) + temper.tilt;
        let span = memory::span(temper.skill, temper.fatigue);
        let lapse = memory::lapse(mind.step, span, MISTAKE * unsure);
        if wanted.is_none() || bot_ai::roll(ctx, bot, WRONG) >= lapse {
            return wanted;
        }
        let pick = bot_ai::noise(bot ^ ctx.elapsed_ticks());
        memory::mixed_up(self.model(), cell, pick).or(wanted)
    }

    /// The wool of `colour` in the hand of the bot `bot`, the others kept.
    fn take_in_hand(&self, ctx: &mut Ctx, bot: PlayerId, colour: Colour) {
        let held: Vec<(ItemId, u32)> = self
            .model()
            .colours()
            .into_iter()
            .map(|(colour, _)| self.item(colour))
            .map(|item| (item, players::count_item(bot, item)))
            .collect();
        let wool = self.item(colour);
        ctx.host.clear_inventory(bot);
        // one at least: a block it broke may not be back in its hand yet
        let count = held
            .iter()
            .find(|(item, _)| *item == wool)
            .map_or(0, |h| h.1);
        ctx.host.set_slot(bot, WOOL_SLOT, wool, count.max(1));
        for (item, count) in held {
            if item != wool && count > 0 {
                ctx.host.give_item(bot, item, count);
            }
        }
    }

    /// A block done: the bot rests before the next, and looks back at the model once it has
    /// laid what it remembered.
    fn next_block(&self, ctx: &Ctx, bot: PlayerId, mind: &mut BotMind) {
        let now = ctx.elapsed_ticks();
        let temper = ctx.temper(bot);
        mind.step += 1;
        let slow = PACE_SLOW * ((1.0 - temper.hand).clamp(0.0, 1.0) + 0.5 * temper.fatigue);
        mind.until = now + PACE_TICKS + slow as u64 + bot_ai::noise(bot ^ now) % PACE_SPREAD;
        if mind.step >= memory::span(temper.skill, temper.fatigue) {
            self.look_back(ctx, bot, mind);
        }
    }

    /// The bot `bot` looks back at the model for a moment.
    fn look_back(&self, ctx: &Ctx, bot: PlayerId, mind: &mut BotMind) {
        let (least, most) = LOOK_TICKS;
        let length = bot_ai::roll(ctx, bot, LOOK_LENGTH) * (most - least) as f32;
        mind.cell = Some(LOOKING);
        mind.step = 0;
        mind.until = ctx.elapsed_ticks() + least + length as u64;
    }
}

/// The middle of a block.
fn middle(at: BlockPos) -> Vec3 {
    bot_ai::v(at.x as f32 + 0.5, at.y as f32 + 0.5, at.z as f32 + 0.5)
}
