//! Skyblock's bots: each runs its island in the style of its taste (`common::styles`): a miner
//! climbs the Forge, a farmer tills a field, a builder lays stone and walls a hut. By priority,
//! a bot
//!
//! - delivers at its merchant a challenge or the sky's order it holds the items for;
//! - walks over its island to pick up the stars of a Starfall, a weak one late;
//! - buys the next step of its style's plan (`styles::purchase`: it waits for the travelling
//!   merchant's half price when he comes soon), then blocks of the showcase, which it lays
//!   along the edge of its island;
//! - sells what it mined or grew beyond what it keeps for the challenges its style pursues and
//!   for the order open;
//! - lays its furnace, plants its saplings; a farmer works its field, a plot at a time, as a
//!   player does: the hoe, the seed, compost, the harvest;
//! - widens its island, a cell at a time from the middle out, from the edge of the cell before
//!   (`common::bots::widen_cells`); a builder walls its hut once the ground of it is laid;
//! - and else mines its generator with its best pickaxe, standing beside it.
//!
//! Bots have no crafting: every few seconds the gameplay gives a bot what its crafting would
//! (`common::bots`: a stone pickaxe, a furnace, an ore smelted, rye baked), and puts its hotbar
//! in order (the pickaxe, the blocks to lay, what it is about to use, the hoe). It keeps its
//! first 64 cobblestone for the Stonecutter while it is to do. As a person, a bot stops now and
//! then (`bot_ai::hesitation`), and a weak or tired one more: its level grows as a beginner's.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use common::bots::{
    FURNACE, HELD, HOE, IRON_PICKAXE, KEEP_COBBLESTONE, PICKAXES, SMELTING, STONE, STONE_PICKAXE,
};
use common::challenges::{self, Goal};
use common::shop::{Ware, COIN, FORGE_COSTS};
use common::styles::{self, Chore, Plot, Purse, Style};
use common::timeline::{Event, ORDER_OFFER};
use rustcraft_minigame_kit::bot_ai::{self, BotMind};
use rustcraft_minigame_kit::{Ctx, TICKS_PER_SECOND};
use rustcraft_modapi::bots::{standing, Orders};
use rustcraft_modapi::prelude::*;

use crate::{block, item, pos, Skyblock};

/// The hotbar of a bot: its pickaxe, the blocks it widens its island with, what it is about to
/// lay or use (its furnace, a sapling, a seed, a block of the showcase), and its hoe.
const PICK_SLOT: u8 = 0;
const BLOCK_SLOT: u8 = 1;
const USED_SLOT: u8 = 2;
const HOE_SLOT: u8 = 3;
/// The ticks between two looks of a farmer over its field, and between two checks that what it
/// is to use is in its hand; the first a multiple of `THINK_TICKS`, the ticks it chooses at.
const FIELD_TICKS: u64 = 3 * THINK_TICKS;
const HAND_TICKS: u64 = 20;
/// The seeds a farmer keeps to sow.
const SEEDS_KEPT: u32 = 8;
/// The ticks a bot walks toward each point of its sweep for the stars, the seconds it goes on
/// after the last fell, and those a weak bot may take to notice the first.
const SWEEP_TICKS: u64 = 40;
const SWEEP_AFTER: u64 = 12;
const NOTICE_SECS: f32 = 10.0;
/// The seconds before the travelling merchant from which a bot saves for his half price.
const SOON_SECS: u64 = 45;
/// How good a bot must be to think of it.
const FORESIGHT: f32 = 0.45;
/// The seconds between two "crafts" of a bot.
const CRAFT_SECS: u64 = 12;
/// The ticks between the crafts of two bots.
const CRAFT_STAGGER: u64 = 2;
/// The ticks between two purchases of a bot at its merchant.
const BUY_TICKS: u64 = 15;
/// How often a bot chooses what it does, in ticks.
const THINK_TICKS: u64 = 3;
/// How near its merchant a bot trades (the game's reach is 6 blocks).
const SHOP_NEAR: f32 = 4.0;
/// The ticks a bot tries a cell before it passes to the next.
const CELL_TICKS: u64 = 6 * TICKS_PER_SECOND;
/// The ticks a bot keeps its right button up as it comes to a new cell: a click that used an
/// item (the hoe) counts until the button is let go, and nothing is laid nor used before.
const RELEASE_TICKS: u64 = 6;
/// A bot that uses an item clicks for the first half of so many ticks, then lets go: a button
/// held uses it once only (compost, stage after stage).
const CLICK_TICKS: u64 = 24;
/// How long a farmer leaves a plot it could not work: a season, not the round.
const FALLOW_TICKS: u64 = 20 * TICKS_PER_SECOND;
/// The cobblestone a bot gathers before it builds with it, or sells it.
const BATCH: u32 = 16;
/// The salts of its draws.
const PAUSE: u64 = 0x5B01;
const PAUSE_AT: u64 = 0x5B02;
const STYLE: u64 = 0x5B03;

/// The bits of `BotMind::step`: it is building (until its blocks are gone), selling a batch of
/// cobblestone, standing a moment (until `BotMind::until`); from the 8th bit, the batches it
/// began.
const BUILDING: u32 = 1;
const SELLING: u32 = 2;
const PAUSED: u32 = 4;
/// The chore of the plot it is at (`Chore`), from `CHORE_SHIFT` on.
const CHORE: u32 = 0b111 << CHORE_SHIFT;
const CHORE_SHIFT: u32 = 4;
const BATCH_SHIFT: u32 = 8;
/// The chance, each tick it might hesitate, that a bot stands a moment.
const PAUSE_CHANCE: f32 = 0.01;

/// What a bot does now.
#[derive(Clone, Debug)]
pub(crate) enum Task {
    /// At its merchant, to run the offer `id`.
    Trade(u32),
    /// A block laid in a cell, from over a top block.
    Lay {
        cell: [i32; 3],
        stand: [i32; 3],
        slot: u8,
        item: Option<&'static str>,
    },
    /// The item of `slot` used on the block `on`: the hoe, compost.
    Use {
        on: [i32; 3],
        stand: [i32; 3],
        slot: u8,
        item: Option<&'static str>,
    },
    /// A crop broken.
    Reap { cell: [i32; 3], stand: [i32; 3] },
    /// Walking to a top block, for the stars that fell about it.
    Walk([i32; 3]),
    /// Its generator mined.
    Mine,
    /// A cell of its widening that did not take its block, left for the round.
    Skip([i32; 3]),
}

/// The task `task` on `cell`, given up after a while for the round.
fn within(mind: &mut BotMind, now: u64, cell: [i32; 3], task: Task) -> Task {
    if mind.cell != Some(cell) {
        mind.cell = Some(cell);
        mind.until = now + CELL_TICKS;
    }
    if now < mind.until {
        return task;
    }
    mind.cell = None;
    Task::Skip(cell)
}

/// `item` laid in `cell` from over `stand`.
fn laying(
    mind: &mut BotMind,
    now: u64,
    (cell, stand): ([i32; 3], [i32; 3]),
    item: &'static str,
) -> Task {
    let task = Task::Lay {
        cell,
        stand,
        slot: USED_SLOT,
        item: Some(item),
    };
    within(mind, now, cell, task)
}

/// The style of a bot, for the whole round.
fn style_of(bot: PlayerId) -> Style {
    Style::of(bot_ai::leaning(bot, STYLE))
}

/// The middle of a block, at the height `up` in it.
fn at_block([x, y, z]: [i32; 3], up: f32) -> Vec3 {
    bot_ai::v(x as f32 + 0.5, y as f32 + up, z as f32 + 0.5)
}

/// The cells of a widening and the top block each is laid from (`Island::widen_cells`).
type Widening = Rc<Vec<([i32; 3], [i32; 3])>>;

thread_local! {
    /// The widening of each island at each level of Expansion, worked out once in the instance:
    /// it never changes, and working it out takes longer than all the rest of a bot's tick.
    static WIDENINGS: RefCell<BTreeMap<(usize, usize), Widening>> =
        const { RefCell::new(BTreeMap::new()) };
}

/// The widening of the island of the team `team` at `expansion`.
fn widening(team: usize, expansion: usize) -> Widening {
    WIDENINGS.with(|all| {
        all.borrow_mut()
            .entry((team, expansion))
            .or_insert_with(|| Rc::new(common::island_of(team).widen_cells(expansion)))
            .clone()
    })
}

/// What a bot holds, each item counted once in its tick: a count is a call of the host, and its
/// task asks for some of them again and again.
struct Holds {
    bot: PlayerId,
    counted: RefCell<Vec<(&'static str, u32)>>,
}

impl Holds {
    fn of(bot: PlayerId) -> Self {
        Holds {
            bot,
            counted: RefCell::new(Vec::new()),
        }
    }

    fn count(&self, name: &'static str) -> u32 {
        if let Some(&(_, n)) = self.counted.borrow().iter().find(|(c, _)| *c == name) {
            return n;
        }
        let n = players::count_item(self.bot, item(name));
        self.counted.borrow_mut().push((name, n));
        n
    }
}

/// The feet of a player standing on the top block `under`.
fn over(under: [i32; 3]) -> Vec3 {
    bot_ai::on_top(under)
}

impl Skyblock {
    /// The orders of the bot `bot` for this tick.
    pub(crate) fn drive_bot(&mut self, ctx: &mut Ctx, bot: PlayerId) {
        let orders = match self.index_of(bot) {
            Some(index) if self.playing() => match bot_ai::feet(ctx, bot) {
                Some(feet) => self.bot_orders(ctx, index, feet),
                None => standing(),
            },
            _ => standing(),
        };
        ctx.host.order_bot(bot, &orders);
    }

    fn bot_orders(&mut self, ctx: &mut Ctx, index: usize, feet: Vec3) -> Orders {
        let bot = self.islanders[index].player;
        let now = ctx.elapsed_ticks();
        let mut mind: BotMind = ctx.mind(bot);
        // a pause now and then, a person's: longer for a weak or tired bot
        if mind.step & PAUSED != 0 {
            if now < mind.until {
                return standing();
            }
            mind.step &= !PAUSED;
        }
        if mind.cell.is_none() {
            if let Some(ticks) = bot_ai::hesitation(ctx, bot, PAUSE) {
                if bot_ai::roll(ctx, bot, PAUSE_AT) < PAUSE_CHANCE {
                    mind.step |= PAUSED;
                    mind.until = now + ticks * 4;
                    ctx.set_mind(bot, mind);
                    return standing();
                }
            }
        }
        let before = mind.cell;
        // it chooses a few times a second, the bots each in turn, and keeps at it in between: to
        // count what it holds and look over its island is most of its cost
        let kept = self.tasks.iter().position(|&(of, _)| of == bot);
        let thinks = (now + index as u64).is_multiple_of(THINK_TICKS);
        let task = match kept {
            Some(at) if !thinks => self.tasks[at].1.clone(),
            _ => {
                let task = self.bot_task(ctx, index, &mut mind, now);
                ctx.set_mind(bot, mind);
                match kept {
                    Some(at) => self.tasks[at].1 = task.clone(),
                    None => self.tasks.push((bot, task.clone())),
                }
                task
            }
        };
        let island = common::island_of(self.islanders[index].team);
        match task {
            Task::Skip(cell) => {
                if island.field().iter().any(|&(plot, _)| plot == cell) {
                    self.fallow.push((cell, now + FALLOW_TICKS));
                } else {
                    self.skipped.insert(cell);
                }
                self.tasks.retain(|&(of, _)| of != bot);
                return standing();
            }
            // what it lays or uses put in its hotbar before it goes, and again when its hand does
            // not hold it (a plot sown after it was tilled)
            Task::Lay { item: wanted, .. } | Task::Use { item: wanted, .. } => {
                let fresh = mind.cell != before;
                let missing = wanted.is_some_and(|name| {
                    now.is_multiple_of(HAND_TICKS) && players::held(bot) != Some(item(name))
                });
                if fresh || missing {
                    self.tidy(ctx, index, wanted);
                }
            }
            _ => {}
        }
        // it clicks with what it wants in hand only, so that its button comes up between two
        // things to do at a cell too (the hoe, then the seed)
        let click = |wanted: Option<&str>| {
            now + CELL_TICKS >= mind.until + RELEASE_TICKS
                && wanted.is_none_or(|name| players::held(bot) == Some(item(name)))
        };
        match task {
            Task::Trade(id) => {
                let stand = island.shop_stand();
                let near = bot_ai::across(feet, over(stand)) <= SHOP_NEAR;
                if near && now.is_multiple_of(BUY_TICKS) {
                    let _ = self.buy(ctx, bot, Some(id));
                    self.tasks.retain(|&(of, _)| of != bot);
                    self.tidy(ctx, index, None);
                }
                Orders {
                    goal: Some(over(stand)),
                    look_at: near.then(|| crate::vec3(island.shop_feet())),
                    ..standing()
                }
            }
            Task::Lay {
                cell,
                stand,
                slot,
                item: wanted,
            } => {
                let away = bot_ai::across(feet, over(stand));
                // a cell beside the block it stands on: it leans out over the edge, sneaking, from
                // where it sees the face it lays the block against
                let leans = cell[1] == stand[1] && away < 1.0;
                Orders {
                    goal: Some(over(if leans { cell } else { stand })),
                    place: click(wanted).then(|| pos(cell)),
                    sneak: away < 1.5,
                    slot: Some(slot),
                    ..standing()
                }
            }
            Task::Use {
                on,
                stand,
                slot,
                item: wanted,
            } => {
                let near = bot_ai::across(feet, over(stand)) < 1.0;
                // a crop is low, the soil is not
                let up = if wanted == Some("compost") { 0.3 } else { 0.9 };
                Orders {
                    goal: Some(over(stand)),
                    look_at: near.then(|| at_block(on, up)),
                    use_item: near && click(wanted) && now % CLICK_TICKS < CLICK_TICKS / 2,
                    slot: Some(slot),
                    ..standing()
                }
            }
            Task::Reap { cell, stand } => Orders {
                goal: Some(over(stand)),
                mine: Some(pos(cell)),
                slot: Some(PICK_SLOT),
                ..standing()
            },
            Task::Walk(at) => Orders {
                goal: Some(over(at)),
                ..standing()
            },
            Task::Skip(_) => standing(),
            Task::Mine => {
                let gen = island.generator();
                let here = world::get_block(pos(gen));
                // stone or ore in the cell: broken; else it waits for the flow, looking at it
                let solid = here != AIR && here != self.blocks.lava && here != self.blocks.water;
                Orders {
                    goal: Some(over(island.mine_stand())),
                    mine: solid.then(|| pos(gen)),
                    look_at: Some(at_block(gen, 0.5)),
                    slot: Some(PICK_SLOT),
                    ..standing()
                }
            }
        }
    }

    /// What the bot `index` does now.
    fn bot_task(&self, ctx: &Ctx, index: usize, mind: &mut BotMind, now: u64) -> Task {
        let f = &self.islanders[index];
        let bot = f.player;
        let side = &self.sides[f.team];
        let island = common::island_of(f.team);
        let style = style_of(bot);
        let holds = Holds::of(bot);
        let count = |name: &'static str| holds.count(name);
        let secs = now / TICKS_PER_SECOND;

        // a challenge or the order it holds the items for
        for c in side.done.next() {
            if let Goal::Deliver(name, n) = c.goal {
                if count(name) >= n {
                    return Task::Trade(c.id);
                }
            }
        }
        let order = self
            .order
            .as_ref()
            .filter(|o| !o.takers.contains(&f.team))
            .map(|open| open.order());
        if let Some(order) = order {
            if count(order.item) >= order.count {
                return Task::Trade(ORDER_OFFER + u32::from(order.id));
            }
        }

        // the stars that fall on its island
        let skill = ctx.temper(bot).skill;
        if self.stars_about(secs, ((1.0 - skill) * NOTICE_SECS) as u64) {
            mind.cell = None;
            let points = island.sweep();
            let i = (now / SWEEP_TICKS) as usize + index;
            return Task::Walk(points[i % points.len()]);
        }

        // what it buys
        let coins = count(COIN);
        let forge = side.upgrades.forge as usize;
        let expansion = side.upgrades.expansion as usize;
        let widen = self.widen_cell(f.team, expansion);
        let full = widen.is_none();
        if coins > 0 {
            let soon = self
                .timeline
                .iter()
                .any(|m| m.event == Event::Merchant && secs < m.at && m.at <= secs + SOON_SECS);
            let purse = Purse {
                coins,
                up: side.upgrades,
                full,
                traveller: self.traveller,
                traveller_soon: soon && skill > FORESIGHT,
                pickaxe: PICKAXES
                    .iter()
                    .position(|&p| count(p) > 0)
                    .unwrap_or(PICKAXES.len()),
                animals: side.animals,
                seeds: common::SEEDS.iter().any(|&s| count(s) > 0),
                left: self
                    .clock(ctx)
                    .map_or(0, |(_, left)| left / TICKS_PER_SECOND),
            };
            if let Some(offer) = styles::purchase(style, &purse) {
                return Task::Trade(offer);
            }
        }

        // what it sells: what it does not build with nor saves for a challenge or the order, the
        // cobblestone past its keep
        let stonecutter = challenges::CHALLENGES[0];
        let ordered = |name: &str| order.filter(|o| o.item == name).map_or(0, |o| o.count);
        let keep = if side.done.has(&stonecutter) {
            KEEP_COBBLESTONE.max(ordered("cobblestone"))
        } else {
            64
        };
        for ware in [
            Ware::SellDiamond,
            Ware::SellGold,
            Ware::SellIron,
            Ware::SellTin,
            Ware::SellCopper,
            Ware::SellCoal,
            Ware::SellRye,
            Ware::SellCarrots,
            Ware::SellPotatoes,
        ] {
            let (name, n, _) = ware.sale().expect("a sale");
            let saved = ordered(name) > 0
                || side.done.next().any(|c| {
                    style.pursues(c) && matches!(c.goal, Goal::Deliver(i, _) if i == name)
                });
            let seed = common::SEEDS.contains(&name) && style == Style::Farmer;
            let kept = if seed { SEEDS_KEPT } else { 0 };
            if !saved && count(name) >= n + kept {
                return Task::Trade(ware.id());
            }
        }
        // its furnace, then its saplings
        if count("furnace") > 0 {
            let spot = island.furnace_spot();
            if self.free(spot.0) {
                return laying(mind, now, spot, "furnace");
            }
        }
        if let Some((spot, sapling)) = self.sapling_spot(index, &holds) {
            return laying(mind, now, spot, sapling);
        }
        // the blocks of the showcase it won or bought
        let shown = ["diamond_block", "gold_block", "iron_block"]
            .into_iter()
            .find(|&b| count(b) > 0);
        if let Some(shown) = shown {
            if let Some(spot) = self.site(mind, &island.showcase()) {
                return laying(mind, now, spot, shown);
            }
        }
        if style == Style::Farmer {
            if let Some(task) = self.field_task(index, mind, now, &holds) {
                return task;
            }
        }

        // a batch of cobblestone sold, the next laid, in turns while it wants coins; its dirt and
        // its stone laid too
        let cobblestone = count("cobblestone");
        let stone = count("stone");
        let spare = count("dirt") + stone + cobblestone.saturating_sub(keep);
        let wants_coins = FORGE_COSTS.get(forge).is_some() || (full && expansion < 2);
        if mind.step & (BUILDING | SELLING) == 0 && spare >= BATCH {
            let batches = mind.step >> BATCH_SHIFT;
            mind.step |= if wants_coins && batches.is_multiple_of(2) {
                SELLING
            } else {
                BUILDING
            };
            mind.step = (mind.step & ((1 << BATCH_SHIFT) - 1)) | ((batches + 1) << BATCH_SHIFT);
        }
        if mind.step & SELLING != 0 {
            let (_, n, _) = Ware::SellCobblestone.sale().expect("a sale");
            if cobblestone >= keep + n {
                return Task::Trade(Ware::SellCobblestone.id());
            }
            mind.step &= !SELLING;
        }
        if mind.step & BUILDING != 0 && spare > 0 {
            if style == Style::Builder && stone > 0 {
                let hut = island.hut();
                let ground = |[x, _, z]: [i32; 3]| pos([x, common::SURFACE_Y, z]);
                let laid = |&(cell, stand): &([i32; 3], [i32; 3])| {
                    world::get_block(ground(cell)) != AIR && world::get_block(ground(stand)) != AIR
                };
                if hut.iter().all(laid) {
                    if let Some(spot) = self.site(mind, &hut) {
                        return laying(mind, now, spot, "stone");
                    }
                }
            }
            if let Some((cell, stand)) = widen {
                let task = Task::Lay {
                    cell,
                    stand,
                    slot: BLOCK_SLOT,
                    item: None,
                };
                return within(mind, now, cell, task);
            }
        }
        mind.step &= !BUILDING;
        mind.cell = None;
        Task::Mine
    }

    /// Whether stars lie about the islands at the second `secs`, for a bot that takes `late`
    /// seconds to notice them.
    fn stars_about(&self, secs: u64, late: u64) -> bool {
        self.timeline.iter().any(|m| {
            m.event == Event::Starfall && m.at + late <= secs && secs < m.end() + SWEEP_AFTER
        })
    }

    /// Whether a cell can take a block: air, and not one that would not take it.
    fn free(&self, cell: [i32; 3]) -> bool {
        !self.skipped.contains(&cell) && world::get_block(pos(cell)) == AIR
    }

    /// The first free cell of `spots`, whose block under it stands: the one it goes to already
    /// while it is free.
    fn site(&self, mind: &BotMind, spots: &[([i32; 3], [i32; 3])]) -> Option<([i32; 3], [i32; 3])> {
        let current = spots
            .iter()
            .find(|(cell, _)| mind.cell == Some(*cell) && self.free(*cell));
        let next = || {
            spots.iter().find(|&&(cell, _)| {
                let [x, y, z] = cell;
                self.free(cell) && world::get_block(pos([x, y - 1, z])) != AIR
            })
        };
        current.or_else(next).copied()
    }

    /// The chore of the field of the bot `index`, a farmer: the plot it is on, else the first
    /// that asks for one, looked for a few times a second.
    fn field_task(
        &self,
        index: usize,
        mind: &mut BotMind,
        now: u64,
        holds: &Holds,
    ) -> Option<Task> {
        let field = common::island_of(self.islanders[index].team).field();
        let on = field.iter().find(|(cell, _)| mind.cell == Some(*cell));
        if on.is_none() && !(now + index as u64).is_multiple_of(FIELD_TICKS) {
            return None;
        }
        let team = self.islanders[index].team;
        // the seed of a challenge open first, else the first it holds
        let wanted = self.sides[team].done.next().find_map(|c| match c.goal {
            Goal::Deliver(name, _) => common::SEEDS
                .into_iter()
                .find(|&s| s == name && holds.count(s) > 0),
            _ => None,
        });
        let seed = wanted.or_else(|| common::SEEDS.into_iter().find(|&s| holds.count(s) > 0));
        let hoe = holds.count("stone_hoe") > 0;
        let compost = holds.count("compost") > 0;
        let chore = |&(cell, stand): &([i32; 3], [i32; 3])| {
            if self.fallow.iter().any(|&(plot, _)| plot == cell) {
                return None;
            }
            let chore = styles::chore(self.plot(cell), hoe, seed.is_some(), compost)?;
            Some((cell, stand, chore))
        };
        let (cell, stand, chore) = on
            .and_then(chore)
            .or_else(|| field.iter().find_map(chore))?;
        // each chore has its own time: a plot reaped slowly is sown all the same
        let doing = (chore as u32 + 1) << CHORE_SHIFT;
        if mind.step & CHORE != doing {
            mind.step = (mind.step & !CHORE) | doing;
            mind.cell = None;
        }
        let [x, y, z] = cell;
        let task = match chore {
            Chore::Till => Task::Use {
                on: [x, y - 1, z],
                stand,
                slot: HOE_SLOT,
                item: Some("stone_hoe"),
            },
            Chore::Feed => Task::Use {
                on: cell,
                stand,
                slot: USED_SLOT,
                item: Some("compost"),
            },
            // a carrot or a potato is planted by a click on the soil, not laid as a block: sneaking,
            // as one who lays a block, it would be eaten
            Chore::Sow if seed != Some("rye") => Task::Use {
                on: [x, y - 1, z],
                stand,
                slot: USED_SLOT,
                item: seed,
            },
            Chore::Sow => Task::Lay {
                cell,
                stand,
                slot: USED_SLOT,
                item: seed,
            },
            Chore::Reap => Task::Reap { cell, stand },
        };
        Some(within(mind, now, cell, task))
    }

    /// What stands on the plot whose crop grows in `cell`.
    fn plot(&self, cell: [i32; 3]) -> Plot {
        let [x, y, z] = cell;
        let here = world::get_block(pos(cell));
        if here == AIR {
            let soil = world::get_block(pos([x, y - 1, z]));
            return if soil == block("tilled_soil") {
                Plot::Tilled
            } else if soil == block(common::GRASS) || soil == block(common::DIRT) {
                Plot::Grass
            } else {
                Plot::Other
            };
        }
        if self.blocks.growing.iter().any(|&(b, _)| b == here) {
            Plot::Growing
        } else if self.blocks.growing.iter().any(|&(_, next)| next == here) {
            // the last stage grows into nothing
            Plot::Ripe
        } else {
            Plot::Other
        }
    }

    /// The first cell of its island's widening that is still air, from a top block that stands.
    fn widen_cell(&self, team: usize, expansion: usize) -> Option<([i32; 3], [i32; 3])> {
        let cells = widening(team, expansion);
        let mut laid = self.widened.borrow_mut();
        if laid.len() <= team {
            laid.resize(team + 1, (expansion, 0));
        }
        if laid[team].0 != expansion {
            laid[team] = (expansion, 0);
        }
        // the cells before the one found last time are not read again: none of them could be
        // laid then, and a cell's stand comes before it, so the bot laying the one found does
        // not change that; a block of the top level placed or broken by a player, or anything
        // else within a second, does (`rescan_widening`)
        let from = laid[team].1.min(cells.len());
        let found = cells[from..].iter().position(|&(cell, stand)| {
            !self.skipped.contains(&cell)
                && world::get_block(pos(cell)) == AIR
                && world::get_block(pos(stand)) != AIR
        });
        laid[team].1 = from + found.unwrap_or(cells.len() - from);
        found.map(|i| cells[from + i])
    }

    /// The cells of the widening of the team `t` (of every team with none) read again from the
    /// first: a block of the top level may have come or gone (each second, and when a player
    /// places or breaks one).
    pub(crate) fn rescan_widening(&self, t: Option<usize>) {
        let mut laid = self.widened.borrow_mut();
        match t {
            Some(t) => {
                if let Some(entry) = laid.get_mut(t) {
                    entry.1 = 0;
                }
            }
            None => laid.clear(),
        }
    }

    /// A free spot for a sapling the bot `index` holds, where it stands to plant it, and the
    /// sapling; none when it holds none.
    fn sapling_spot(
        &self,
        index: usize,
        holds: &Holds,
    ) -> Option<(([i32; 3], [i32; 3]), &'static str)> {
        let f = &self.islanders[index];
        let sapling = common::SAPLINGS.into_iter().find(|&s| holds.count(s) > 0)?;
        let grass = block(common::GRASS);
        let dirt = block(common::DIRT);
        common::island_of(f.team)
            .sapling_spots()
            .into_iter()
            .find(|&(cell, _)| {
                let [x, y, z] = cell;
                let under = world::get_block(pos([x, y - 1, z]));
                !self.skipped.contains(&cell)
                    && world::get_block(pos(cell)) == AIR
                    && (under == grass || under == dirt)
            })
            .map(|spot| (spot, sapling))
    }

    /// Every few seconds, each bot's "crafting": the first recipe it can make, then its hotbar
    /// put in order. The bots craft a few ticks apart (`CRAFT_STAGGER`), so that the
    /// crafts of the eight islands do not all fall in one tick.
    pub(crate) fn bots_craft(&mut self, ctx: &mut Ctx, elapsed: u64) {
        let now = ctx.elapsed_ticks();
        self.fallow.retain(|&(_, until)| now < until);
        let every = CRAFT_SECS * TICKS_PER_SECOND;
        for index in 0..self.islanders.len() {
            let due = elapsed
                .checked_sub(index as u64 * CRAFT_STAGGER)
                .is_some_and(|at| at > 0 && at.is_multiple_of(every));
            if !due {
                continue;
            }
            let bot = self.islanders[index].player;
            if !ctx.is_bot(bot) || !ctx.is_alive(bot) {
                continue;
            }
            let team = self.islanders[index].team;
            let count = |name: &str| players::count_item(bot, item(name));
            let best = PICKAXES
                .iter()
                .position(|&p| count(p) > 0)
                .unwrap_or(PICKAXES.len());
            let furnace_laid =
                world::get_block(pos(common::island_of(team).furnace_spot().0)) == block("furnace");
            let forge = self.sides[team].upgrades.forge;
            let mut recipes = Vec::new();
            if best > 2 {
                recipes.push(STONE_PICKAXE);
            }
            if !furnace_laid && count("furnace") == 0 {
                recipes.push(FURNACE);
            }
            if best > 1 && forge >= 2 {
                recipes.push(IRON_PICKAXE);
            }
            let style = style_of(bot);
            if style == Style::Farmer && count(HOE.gives) == 0 {
                recipes.push(HOE);
            }
            if furnace_laid {
                // the bread for its challenge or an order: a farmer's rye is its seed too
                let bakes = count("rye") >= SEEDS_KEPT + 3;
                recipes.extend(SMELTING.into_iter().filter(|r| r.takes != "rye" || bakes));
                let done = self.sides[team].done.has(&challenges::CHALLENGES[0]);
                let keep = if done { KEEP_COBBLESTONE } else { 64 };
                if style == Style::Builder && count(STONE.takes) >= keep + STONE.count {
                    recipes.push(STONE);
                }
            }
            let Some(recipe) = recipes.into_iter().find(|r| count(r.takes) >= r.count) else {
                self.tidy(ctx, index, None);
                continue;
            };
            players::take_item(bot, item(recipe.takes), recipe.count);
            ctx.host.give_item(bot, item(recipe.gives), recipe.makes);
            self.tidy(ctx, index, None);
        }
    }

    /// The hotbar of the bot `index` put in order: its best pickaxe first, then its blocks to lay,
    /// then what it is about to use (`wanted`), then its hoe, the rest after them. Its inventory is emptied and filled
    /// again from what it held of `common::bots::HELD`.
    pub(crate) fn tidy(&self, ctx: &mut Ctx, index: usize, wanted: Option<&'static str>) {
        let bot = self.islanders[index].player;
        if !ctx.is_bot(bot) {
            return;
        }
        let held: Vec<(&str, u32)> = HELD
            .iter()
            .map(|&name| (name, players::count_item(bot, item(name))))
            .filter(|&(_, n)| n > 0)
            .collect();
        ctx.host.clear_inventory(bot);
        let mut left: Vec<(&str, u32)> = held.clone();
        let mut put = |slot: u8, name: &str, left: &mut Vec<(&str, u32)>| {
            if let Some(entry) = left.iter_mut().find(|(n, c)| *n == name && *c > 0) {
                let n = entry.1.min(64);
                ctx.host.set_slot(bot, slot, item(name), n);
                entry.1 -= n;
            }
        };
        if let Some(&pick) = PICKAXES
            .iter()
            .find(|&&p| held.iter().any(|(n, _)| *n == p))
        {
            put(PICK_SLOT, pick, &mut left);
        }
        if let Some(&filler) = style_of(bot)
            .fillers()
            .iter()
            .find(|&&b| held.iter().any(|(n, _)| *n == b))
        {
            put(BLOCK_SLOT, filler, &mut left);
        }
        if let Some(wanted) = wanted.filter(|&w| w != HOE.gives) {
            put(USED_SLOT, wanted, &mut left);
        }
        put(HOE_SLOT, HOE.gives, &mut left);
        for (name, n) in left {
            if n > 0 {
                ctx.host.give_item(bot, item(name), n);
            }
        }
    }
}
