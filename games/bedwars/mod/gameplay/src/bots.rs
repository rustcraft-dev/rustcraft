//! Bed Wars' bots: a clear head, a human hand. Each team of bots has a plan for the round
//! (`common::tactics`: rush, pressure, fortress, diamonds, siege) and deals its roles
//! (`bot_team::deal_roles`); a lone bot of its team, beside a human or not, does it all in turn.
//! What each does now, by priority:
//!
//! - it runs from a lit TNT and from an enemy dragon, and climbs before the rising void, on a
//!   column of its own blocks at last;
//! - low, it eats a golden apple, or falls back to its base;
//! - with a TNT to set at the base it raids, it runs for the bed, who strikes it or not;
//! - else it goes after a foe at hand, one on its base while its bed stands, or the one who strikes a
//!   teammate near it; never one across the void, which it cannot reach. A person is fought by a
//!   few bots at a time only (`bot_ai::may_engage`), at a bed too: the other keepers mend it;
//! - it throws a fireball at a foe who bridges, who keeps the bed it raids or who lands at its
//!   base, or at a shell, never close by, nor twice in a row at the same one, and misses at times;
//! - it cuts the bridge a foe comes on;
//! - on its raid ([`BedWars::raid`]): it follows its way (`tactics::Ways`), laying the blocks that
//!   miss (a bridge egg over a long gap), sets its TNT against the shell of the bed, backs off
//!   while it burns, comes back through the breach, and breaks what is left with its hands or its
//!   pickaxe; copper before a bot with no pickaxe sends it home to buy one;
//! - at home it lays or mends the shell of its bed, a brick at a time from where it sees where it
//!   goes (`bot_team::next_brick`), buys its list (`tactics::wish`), waits at the forge for what it
//!   cannot do without (past the opening, one bot of a team at a time), fetches the diamonds, buys the
//!   upgrades, and walks its base.
//!
//! A team rests between two raids (`tactics::raid_rest`): it mends and arms again. It goes for a team
//! with a person in it neither early nor along with everyone else (`tactics::Ease`), and leaves the
//! blocks its own person laid where they are.
//!
//! Its own bed gone, a bot has nothing to keep: it hunts. A bot that dies comes back as a player
//! does, its things lost, and starts from what it can buy.
//!
//! A bot thinks every few ticks, not at each, spread over the bots: its orders hold in between.
//! Nothing here is saved: a mod loaded again in a round draws the same plans again.

use std::collections::BTreeMap;

use common::tactics::{
    deal_plans, layers, raid_rest, shell, shop_stand, still, wish, Column, Crew, Ease, Kit, Level,
    Needs, Plan, Role, Still, Stuff, Ways,
};
use common::{Resource, Ware, FEET_Y, SURFACE_Y, TEAMS};
use rustcraft_minigame_kit::bot_ai::{self, BotMind, Difficulty};
use rustcraft_minigame_kit::bot_team::{
    deal_roles, eyes_at, first_hit, first_to_break, next_brick, stand_away, stand_to_break,
    stand_to_lay, walk, Brick, Cell, Footing, Watch,
};
use rustcraft_minigame_kit::Ctx;
use rustcraft_modapi::bots::{standing, Orders};
use rustcraft_modapi::prelude::*;

use crate::wares::Called;
use crate::{arr, far, mob_id, pos, BedWars};

/// The ticks between two thoughts of a bot, and of one that fights, bridges or breaks.
const THINK: u64 = 5;
const THINK_FAST: u64 = 2;
/// How near a foe is for a bot to turn on it, on its way and at its ease.
const AT_HAND: f32 = 4.5;
const SIGHT: f32 = 8.0;
/// How far a bot still minds its base, and a teammate struck.
const HOME_REACH: f32 = 24.0;
const HELP_REACH: f32 = 14.0;
/// How far from a lit TNT a bot stays.
const TNT_SAFE: f32 = 8.5;
/// From how far to how far a bot throws a fireball: farther than its blast throws.
const THROW: (f32, f32) = (6.0, 24.0);
/// Until what second of the round a rusher with no teammate leaves its bed's shell as it first is.
const ALONE_SECS: u64 = 240;
/// The ticks between two fireballs of a bot, and on one foe, by whichever bot.
const THROW_REST: u64 = 160;
const VICTIM_REST: u64 = 200;
/// How near a keeper a bot buys (the game's reach is 6 blocks), and the ticks between purchases.
const SHOP_NEAR: f32 = 4.5;
const BUY_TICKS: u64 = 10;
/// The second of the round until which a whole team may stand at its forge.
const OPENING_SECS: u64 = 75;
/// The ticks a bot waits at the forge for what it must have before it makes do.
const PATIENCE: u64 = 45 * 20;
/// The second of the round from which none waits at a forge: the dragons are near.
const LATE_SECS: u64 = 600;
/// How near an enemy dragon is for a bot to get out of its way.
const DRAGON_NEAR: f32 = 7.0;
/// The ticks a bot tries a brick, and leaves alone one that does not go.
const BRICK_TICKS: u64 = 4 * 20;
const SKIP_TICKS: u64 = 20 * 20;
/// The ticks a way is kept before it is looked for again.
const ROUTE_TICKS: u64 = 10 * 20;
/// The hotbar, and the ticks a bot stays in place before it shakes itself free.
const HOTBAR: u8 = 9;
const STILL_TICKS: u64 = 6 * 20;
/// What shuts a bed in is worth a TNT from this many cells touching it filled.
const WORTH_TNT: usize = 5;
/// The salts of the draws (`bot_ai::roll`) and of the leanings.
const PICK: u64 = 0xBE11;
const EDGE: u64 = 0xBE12;
const WRONG_BUY: u64 = 0xBE13;
const AIM: u64 = 0xBE14;
const MISPLACED: u64 = 0xBE15;
const PATROL: u64 = 0xBE16;
const LATE: u64 = 0xBE17;

/// What the bots of a round share, and what each has in mind.
#[derive(Default)]
pub(crate) struct Bots {
    /// The start of the round it is for.
    round: u64,
    /// The map `ways` is of.
    map: usize,
    crews: Vec<Crew>,
    seed: u64,
    ways: Ways,
    /// The layers round the bed of each team (`tactics::layers`).
    layers: Vec<Vec<(Cell, u8)>>,
    /// The team each team goes for, and until when.
    targets: Vec<Option<(usize, u64)>>,
    /// When each team may set out on its next raid.
    raid_at: Vec<u64>,
    roles_at: u64,
    minds: BTreeMap<PlayerId, Mind>,
    /// The blocks the people laid, with their team: its bots leave them alone.
    by_people: BTreeMap<Cell, usize>,
    /// When each foe was last thrown a fireball.
    struck: BTreeMap<PlayerId, u64>,
    /// What each team did, told in the log at the end of the round.
    tally: Vec<Tally>,
}

#[derive(Clone, Copy, Debug, Default)]
struct Tally {
    tnt: u32,
    fireballs: u32,
    apples: u32,
    eggs: u32,
    cuts: u32,
    upgrades: u32,
    raids: u32,
    /// The second its bed broke, and whether a player broke it.
    bed: Option<(u64, bool)>,
    /// What still touched its bed then (its wool, its copper), and who was home of it.
    kept: (usize, usize, usize),
}

/// What a bot has in mind.
#[derive(Default)]
struct Mind {
    role: Option<Role>,
    think_at: u64,
    raiding: bool,
    /// Copper or clay stopped it with no pickaxe.
    hard: bool,
    route: Vec<Column>,
    route_to: Option<(Column, i32)>,
    route_at: u64,
    /// The brick it lays, from where, and until when it tries.
    brick: Option<(Brick, Cell, u64)>,
    skipped: Vec<(Cell, u64)>,
    /// When it looks for a brick to lay again, none going a moment ago.
    build_at: u64,
    /// Since when it waits at the forge, and the last tick it did.
    waits: Option<(u64, u64)>,
    bought_at: u64,
    /// The point it throws a fireball at, at whom, how many it had, and until when it tries.
    throw: Option<(Vec3, Option<PlayerId>, u32, u64)>,
    throw_at: u64,
    /// The cell its TNT goes to, from where, and until when it tries.
    tnt: Option<(Cell, Cell, u64)>,
    tnt_had: u32,
    /// The block of a bed it breaks, from where, what it costs, and until when it holds.
    breach: Option<(Cell, Cell, u32, u64)>,
    /// A block it digs out (a bridge, its own wool), from where, and until when.
    dig: Option<(Cell, Cell, u64)>,
    /// The holes of the way to the bed it goes for, and until when it counts on them.
    holes: Option<(usize, u32, u64)>,
    /// The apples and the eggs it had, to see the one it used, and when it uses another.
    apples_had: u32,
    ate_at: u64,
    eggs_had: u32,
    egg_at: u64,
    /// Until when it looks over the void before the first block.
    edge: Option<u64>,
    /// Since when it stands on an island of diamonds.
    errand: Option<u64>,
    errand_at: u64,
    patrol: Option<(Column, u64)>,
    watch: Watch,
    /// Shaking itself free toward there, until then.
    shake: Option<(Vec3, u64)>,
    slots: Vec<(ItemId, u8)>,
}

/// How a step of a way goes.
enum Step {
    Go(Orders),
    Arrived,
    /// A hole ahead, and nothing to lay in it.
    Short,
    Lost,
}

/// A foe a bot sees.
#[derive(Clone, Copy)]
struct FoeSeen {
    index: usize,
    player: PlayerId,
    at: Vec3,
    far: f32,
}

/// The feet of a player standing in the cell `feet`.
fn in_cell([x, y, z]: Cell) -> Vec3 {
    bot_ai::v(x as f32 + 0.5, y as f32, z as f32 + 0.5)
}

/// The cell of the feet `feet`, a hair up: feet on a block are in the cell over it.
fn cell_of(feet: Vec3) -> Cell {
    [feet.x, feet.y + 0.05, feet.z].map(|v| v.floor() as i32)
}

/// The feet on the top of the islands, or of a bridge, in the column `at`.
fn on_level([x, z]: Column) -> Vec3 {
    in_cell([x, SURFACE_Y + 1, z])
}

fn steps(a: Column, b: Column) -> i32 {
    (a[0] - b[0]).abs() + (a[1] - b[1]).abs()
}

fn wool_of(team: usize) -> ItemId {
    item(TEAMS[team].wool)
}

fn stuff_item(team: usize, stuff: u8) -> ItemId {
    match stuff {
        s if s == Stuff::Clay as u8 => item(TEAMS[team].clay),
        s if s == Stuff::Copper as u8 => item("copper_block"),
        _ => wool_of(team),
    }
}

impl BedWars {
    /// The orders of the bot `bot` for this tick: new ones when it thinks, else the last hold.
    pub(crate) fn drive_bot(&mut self, ctx: &mut Ctx, bot: PlayerId) {
        let fighting = self
            .index_of(bot)
            .filter(|&index| self.playing() && self.fighting(ctx, index));
        let (Some(index), Some(feet)) = (fighting, bot_ai::feet(ctx, bot)) else {
            // dead, it starts over
            if let Some(mind) = self.bots.minds.get_mut(&bot) {
                *mind = Mind {
                    role: mind.role,
                    hard: mind.hard,
                    ..Mind::default()
                };
            }
            if ctx.now().is_multiple_of(THINK) {
                ctx.host.order_bot(bot, &standing());
            }
            return;
        };
        let now = ctx.now();
        self.crews(ctx, now);
        let mut mind = self.bots.minds.remove(&bot).unwrap_or_default();
        if now < mind.think_at {
            self.bots.minds.insert(bot, mind);
            return;
        }
        let mut orders = self.bot_orders(ctx, index, feet, &mut mind, now);
        let busy = orders.attack.is_some() || orders.place.is_some() || orders.mine.is_some();
        mind.think_at = now + if busy { THINK_FAST } else { THINK };
        if mind.watch.still(arr(feet), now) > STILL_TICKS && orders.attack.is_none() {
            // in place too long: what it was at does not go, another way
            mind.route.clear();
            mind.breach = None;
            mind.tnt = None;
            if let Some((brick, ..)) = mind.brick.take() {
                mind.skipped.push((brick.cell, now + SKIP_TICKS));
            }
            let side = bot_ai::roll(ctx, bot, EDGE) * std::f32::consts::TAU;
            let aside = [feet.x + 2.0 * side.cos(), feet.z + 2.0 * side.sin()];
            let column = aside.map(|v| v.floor() as i32);
            if self.floor_at(column) {
                mind.shake = Some((on_level(column), now + 20));
            }
            mind.watch.rest(now);
        }
        if let Some((to, until)) = mind.shake {
            if now < until {
                orders = Orders {
                    jump: true,
                    ..bot_ai::go_to(to, false)
                };
            } else {
                mind.shake = None;
            }
        }
        ctx.host.order_bot(bot, &orders);
        self.bots.minds.insert(bot, mind);
    }

    /// Reads the map laid for the bots, all its bases standing: in the intro, for the round to
    /// start without it to do.
    pub(crate) fn survey(&mut self) {
        // the ways of a round played have lost the bases nobody held
        if self.bots.round != 0 || self.bots.map != self.map || self.bots.ways.is_empty() {
            self.bots = Bots {
                ways: Ways::new(self.map(), TEAMS.len()),
                map: self.map,
                ..Bots::default()
            };
        }
    }

    /// The bots' plans at the start of a round, and their roles, dealt again now and then as the
    /// bots of a team come and go.
    fn crews(&mut self, ctx: &mut Ctx, now: u64) {
        let crate::Step::Playing { start, .. } = self.step else {
            return;
        };
        let teams = self.sides.len();
        if self.bots.round != start || self.bots.crews.len() != teams {
            let seed = bot_ai::noise(start ^ self.fighters.first().map_or(0, |f| f.player));
            self.survey();
            let mut ways = std::mem::take(&mut self.bots.ways);
            ways.take_away(self.map(), teams);
            self.bots = Bots {
                round: start,
                crews: deal_plans(teams, seed),
                seed,
                ways,
                map: self.map,
                layers: (0..teams).map(|t| layers(self.map(), t)).collect(),
                targets: vec![None; teams],
                raid_at: vec![0; teams],
                tally: vec![Tally::default(); teams],
                ..Bots::default()
            };
        }
        if now < self.bots.roles_at {
            return;
        }
        self.bots.roles_at = now + 5 * 20;
        let secs = self.elapsed(ctx) / 20;
        for t in 0..teams {
            let members: Vec<PlayerId> = self
                .fighters
                .iter()
                .filter(|f| f.team == t && ctx.is_bot(f.player) && ctx.is_alive(f.player))
                .map(|f| f.player)
                .collect();
            let plan = self.bots.crews[t].plan;
            let roles = plan.roles(members.len());
            let roles = &roles[..members.len().min(roles.len())];
            let minds = &self.bots.minds;
            let dealt = deal_roles(roles, &members, |m| {
                minds
                    .get(&m)
                    .and_then(|mind| mind.role)
                    .filter(|r| roles.contains(r))
            });
            for (member, role) in dealt {
                // two of them, the diamonds once fetched: out
                let role = match role {
                    Role::Runner if members.len() == 2 && secs >= plan.sets_out() => Role::Raider,
                    role => role,
                };
                self.bots.minds.entry(member).or_default().role = Some(role);
            }
        }
    }

    /// A block laid at `at` by the fighter `index`: a person's is not its bots' to take out.
    pub(crate) fn note_block(&mut self, ctx: &Ctx, index: usize, at: Cell) {
        let f = &self.fighters[index];
        if ctx.is_bot(f.player) {
            self.bots.by_people.remove(&at);
        } else {
            self.bots.by_people.insert(at, f.team);
        }
    }

    /// The bed of team `t` is broken, by a player or by the clock: for the tally.
    pub(crate) fn note_bed(&mut self, ctx: &Ctx, t: usize, by_player: bool) {
        let secs = self.elapsed(ctx) / 20;
        let copper = block("copper_block");
        let (hard, soft): (Vec<Cell>, Vec<Cell>) = self
            .bots
            .layers
            .get(t)
            .into_iter()
            .flatten()
            .filter(|&&(cell, layer)| layer == 1 && self.placed.contains(&cell))
            .map(|&(cell, _)| cell)
            .partition(|&cell| world::get_block(pos(cell)) == copper);
        let home = (0..self.fighters.len())
            .filter(|&i| self.fighters[i].team == t && self.fighting(ctx, i))
            .filter_map(|i| bot_ai::feet(ctx, self.fighters[i].player))
            .filter(|&at| self.base(t).near(arr(at)))
            .count();
        if let Some(tally) = self.bots.tally.get_mut(t) {
            tally.bed = Some((secs, by_player));
            tally.kept = (soft.len(), hard.len(), home);
        }
    }

    /// The round over: what the teams of bots did, a line each in the log.
    pub(crate) fn tell_tally(&self, ctx: &mut Ctx) {
        for (t, (crew, tally)) in self.bots.crews.iter().zip(&self.bots.tally).enumerate() {
            let bed = match tally.bed {
                Some((secs, true)) => {
                    let (soft, hard, home) = tally.kept;
                    format!("bed broken by a player at {secs} s, {soft} soft {hard} copper round it, {home} home")
                }
                Some((secs, false)) => format!("bed gone at {secs} s"),
                None => "bed standing".to_string(),
            };
            let weak = if crew.weak { ", weak" } else { "" };
            ctx.host.log(&format!(
                "bed wars bots: team {t} {:?}{weak}: {} raids, {} tnt, {} fireballs, {} apples, {} eggs, {} bridges cut, {} upgrades, {bed}",
                crew.plan, tally.raids, tally.tnt, tally.fireballs, tally.apples, tally.eggs, tally.cuts, tally.upgrades
            ));
        }
    }

    /// What the cell `at` is to a body now: the map, the blocks laid, the beds that stand.
    fn footing(&self, at: Cell) -> Footing {
        if self.placed.contains(&at) {
            return Footing::Solid;
        }
        match self.bots.ways.still(at) {
            Still::Open => Footing::Open,
            Still::Tall => Footing::Tall,
            Still::Solid if at[1] == SURFACE_Y + 1 => {
                let gone = (0..self.sides.len())
                    .any(|t| !self.sides[t].bed && self.base(t).bed().contains(&at));
                match gone {
                    true => Footing::Open,
                    false => Footing::Solid,
                }
            }
            Still::Solid => Footing::Solid,
        }
    }

    /// Whether the column `at` holds a body at the height of the islands' top.
    fn floor_at(&self, at: Column) -> bool {
        self.bots.ways.ground(at) || self.placed.contains(&[at[0], SURFACE_Y, at[1]])
    }

    /// Whether the feet `at` are on blocks laid over the void: a bridge.
    fn on_bridge(&self, at: Vec3) -> bool {
        let [x, y, z] = cell_of(at);
        self.bots.ways.hole([x, z]) && (1..=2).any(|down| self.placed.contains(&[x, y - down, z]))
    }

    /// Whether one can walk about straight from `a` to `b`.
    fn joined(&self, a: Vec3, b: Vec3) -> bool {
        let far = bot_ai::across(a, b);
        let n = (far / 0.7).ceil().max(1.0) as i32;
        (1..n).all(|i| {
            let part = i as f32 / n as f32;
            let column =
                [a.x + (b.x - a.x) * part, a.z + (b.z - a.z) * part].map(|v| v.floor() as i32);
            !self.bots.ways.hole(column) || self.placed.contains(&[column[0], SURFACE_Y, column[1]])
        })
    }

    /// Whether nothing stands between the eyes over `feet` and `to`.
    fn sees(&self, feet: Vec3, to: Vec3) -> bool {
        let eyes = [feet.x, feet.y + 1.62, feet.z];
        first_hit(eyes, arr(to), |at| self.footing(at) != Footing::Open).is_none()
    }

    /// What the fighter `index` carries.
    fn kit(&self, index: usize) -> Kit {
        let f = &self.fighters[index];
        let count = |name: &str| players::count_item(f.player, item(name));
        let sword = (1..common::SWORDS.len())
            .rev()
            .find(|&tier| count(common::SWORDS[tier]) > 0)
            .unwrap_or(0);
        Kit {
            iron: count(Resource::Iron.item()),
            gold: count(Resource::Gold.item()),
            crystals: count(Resource::Crystal.item()),
            wool: count(TEAMS[f.team].wool),
            clay: count(TEAMS[f.team].clay),
            copper: count("copper_block"),
            tnt: count(common::TNT),
            fireballs: count(common::FIREBALL),
            apples: count(common::GOLDEN_APPLE),
            eggs: count(common::BRIDGE_EGG),
            towers: count(common::TOWER),
            sword: sword as u8,
            armour: f.armour,
            pickaxe: f.pickaxe,
        }
    }

    /// Puts `wanted` in the hand of `bot`: from its hotbar, or brought down from its bag in the
    /// place of a resource; false when it has none.
    fn hold(&self, ctx: &mut Ctx, bot: PlayerId, mind: &mut Mind, wanted: ItemId) -> bool {
        let known = mind.slots.iter().find(|(it, _)| *it == wanted).map(|s| s.1);
        let look = |ctx: &mut Ctx, slot: u8| {
            ctx.host.select_slot(bot, slot);
            players::held(bot)
        };
        if known.is_some_and(|slot| look(ctx, slot) == Some(wanted)) {
            return true;
        }
        mind.slots.retain(|(it, _)| *it != wanted);
        let mut free = None;
        let resources: Vec<ItemId> = Resource::ALL.iter().map(|r| item(r.item())).collect();
        for slot in 0..HOTBAR {
            match look(ctx, slot) {
                Some(held) if held == wanted => {
                    mind.slots.push((wanted, slot));
                    return true;
                }
                Some(held) if resources.contains(&held) => free = free.or(Some((slot, Some(held)))),
                None => free = Some((slot, None)),
                _ => {}
            }
        }
        let count = players::count_item(bot, wanted);
        let (Some((slot, held)), true) = (free, count > 0) else {
            return false;
        };
        // the whole of it in one stack, what does not fit given back
        let taken = players::take_item(bot, wanted, count);
        let aside = held.map(|held| (held, players::take_item(bot, held, u32::MAX)));
        ctx.host.set_slot(bot, slot, wanted, taken.min(64));
        if taken > 64 {
            ctx.host.give_item(bot, wanted, taken - 64);
        }
        if let Some((held, count)) = aside {
            ctx.host.give_item(bot, held, count);
        }
        if let Some(index) = self.index_of(bot) {
            self.enchant(ctx.host, index);
        }
        mind.slots.push((wanted, slot));
        ctx.host.select_slot(bot, slot);
        true
    }

    fn hold_sword(&self, ctx: &mut Ctx, bot: PlayerId, mind: &mut Mind, kit: &Kit) {
        self.hold(ctx, bot, mind, item(common::SWORDS[kit.sword as usize]));
    }

    /// The tool that breaks a block: the pickaxe, else its wool, which hits as the bare hand and
    /// wears nothing.
    fn hold_tool(&self, ctx: &mut Ctx, index: usize, mind: &mut Mind, kit: &Kit) {
        let bot = self.fighters[index].player;
        let tool = match kit.pickaxe {
            0 => wool_of(self.fighters[index].team),
            tier => item(common::PICKAXES[tier as usize - 1]),
        };
        if !self.hold(ctx, bot, mind, tool) {
            self.hold_sword(ctx, bot, mind, kit);
        }
    }

    /// The orders of the fighter `index`, thought afresh.
    fn bot_orders(
        &mut self,
        ctx: &mut Ctx,
        index: usize,
        feet: Vec3,
        mind: &mut Mind,
        now: u64,
    ) -> Orders {
        let team = self.fighters[index].team;
        let kit = self.kit(index);
        let secs = self.elapsed(ctx) / 20;
        if kit.tnt < mind.tnt_had && mind.tnt.take().is_some() {
            self.bots.tally[team].tnt += 1;
        }
        mind.tnt_had = kit.tnt;
        if let Some(orders) = self.flee_tnt(ctx, feet) {
            mind.brick = None;
            return orders;
        }
        if let Some(orders) = self.climb(ctx, index, feet, mind, &kit, secs) {
            return orders;
        }
        let foes: Vec<FoeSeen> = (0..self.fighters.len())
            .filter(|&i| self.fighters[i].team != team && self.fighting(ctx, i))
            .filter(|&i| self.fighters[i].shield_until <= now)
            .filter_map(|i| {
                let player = self.fighters[i].player;
                let at = bot_ai::feet(ctx, player)?;
                let far = bot_ai::distance(feet, at);
                Some(FoeSeen {
                    index: i,
                    player,
                    at,
                    far,
                })
            })
            .collect();
        if let Some(orders) = self.dodge_dragon(team, feet, &foes) {
            mind.brick = None;
            return orders;
        }
        if let Some(orders) = self.heal(ctx, index, feet, mind, &kit, &foes, now) {
            return orders;
        }
        if let Some(orders) = self.throwing(ctx, index, mind, &kit, now) {
            return orders;
        }
        if let Some(orders) = self.fight(ctx, index, feet, mind, &kit, &foes) {
            return orders;
        }
        if let Some(orders) = self.fireball_foe(ctx, index, feet, mind, &kit, &foes, now) {
            return orders;
        }
        let home = self.base(team).near(arr(feet));
        if home {
            if let Some(orders) = self.cut_bridge(ctx, index, feet, mind, &kit, &foes) {
                return orders;
            }
        }
        let role = mind.role.unwrap_or(Role::Solo);
        if mind.raiding {
            if let Some(orders) = self.raid(ctx, index, feet, mind, &kit, &foes, now) {
                return orders;
            }
            mind.raiding = false;
        }
        if let Some(orders) = self.errand(ctx, index, feet, mind, &kit, role, secs, now) {
            return orders;
        }
        if !home {
            // back to its base, over the bridges laid
            let centre = self.base(team).centre;
            return match self.travel(ctx, index, feet, mind, &kit, centre, 3, now) {
                Step::Go(orders) => orders,
                _ => bot_ai::go_to(on_level(centre), true),
            };
        }
        self.at_home(ctx, index, feet, mind, &kit, role, secs, now)
            .unwrap_or_else(|| self.walk_base(ctx, index, mind, now))
    }

    /// Away from a TNT that burns near.
    fn flee_tnt(&self, ctx: &Ctx, feet: Vec3) -> Option<Orders> {
        let danger = self
            .lit
            .iter()
            .filter_map(|lit| ctx.host.primed_tnt(lit.id))
            .map(|(at, _)| at)
            .filter(|&at| bot_ai::distance(feet, at) < TNT_SAFE)
            .min_by(|a, b| bot_ai::distance(feet, *a).total_cmp(&bot_ai::distance(feet, *b)))?;
        let stand = stand_away(cell_of(feet), arr(danger), TNT_SAFE + 1.0, 300, |at| {
            self.footing(at)
        });
        Some(bot_ai::go_to(in_cell(stand), true))
    }

    /// Out of the way of an enemy dragon that comes at it, unless a foe is upon it.
    fn dodge_dragon(&self, team: usize, feet: Vec3, foes: &[FoeSeen]) -> Option<Orders> {
        if foes.iter().any(|foe| foe.far < 4.0) {
            return None;
        }
        let danger = self
            .extras
            .creatures
            .iter()
            .filter(|c| c.called == Called::Dragon && c.team != team)
            .filter_map(|c| mobs::position(mob_id(c.mob)))
            .filter(|&at| bot_ai::distance(feet, at) < DRAGON_NEAR)
            .min_by(|a, b| bot_ai::distance(feet, *a).total_cmp(&bot_ai::distance(feet, *b)))?;
        let stand = stand_away(cell_of(feet), arr(danger), DRAGON_NEAR + 3.0, 300, |at| {
            self.footing(at)
        });
        Some(bot_ai::go_to(in_cell(stand), true))
    }

    /// Up, before the rising void: on its instant tower, the highest it can walk to, then on a
    /// column of what it has to lay.
    #[allow(clippy::too_many_arguments)]
    fn climb(
        &mut self,
        ctx: &mut Ctx,
        index: usize,
        feet: Vec3,
        mind: &mut Mind,
        kit: &Kit,
        secs: u64,
    ) -> Option<Orders> {
        let void = common::void_y(secs);
        if void <= common::FALL_Y || feet.y - void > 7.0 {
            return None;
        }
        let bot = self.fighters[index].player;
        if kit.towers > 0 && feet.y - void < 4.0 && self.hold(ctx, bot, mind, item(common::TOWER)) {
            return Some(Orders {
                use_item: true,
                ..standing()
            });
        }
        let from = cell_of(feet);
        let mut best = from;
        walk(
            from,
            300,
            |at| self.footing(at),
            |at, _| {
                if at[1] > best[1] {
                    best = at;
                }
                false
            },
        );
        if best[1] > from[1] {
            return Some(bot_ai::go_to(in_cell(best), true));
        }
        // no higher ground: it jumps, and lays a block where its feet were
        let team = self.fighters[index].team;
        let stuff = match (kit.wool, kit.clay) {
            (0, 0) => return None,
            (0, _) => item(TEAMS[team].clay),
            _ => wool_of(team),
        };
        let grounded = self.footing([from[0], from[1] - 1, from[2]]) != Footing::Open;
        let under = match grounded {
            true => from,
            false => [from[0], from[1] - 1, from[2]],
        };
        let free = !common::protected(self.map(), under)
            && self.footing([from[0], from[1] + 2, from[2]]) == Footing::Open;
        if !free || !self.hold(ctx, bot, mind, stuff) {
            return None;
        }
        mind.watch.rest(ctx.now());
        Some(Orders {
            goal: Some(in_cell(from)),
            place: Some(pos(under)),
            jump: true,
            ..standing()
        })
    }

    /// Low: a golden apple, else back to its base when a foe is near and it is not there.
    #[allow(clippy::too_many_arguments)]
    fn heal(
        &mut self,
        ctx: &mut Ctx,
        index: usize,
        feet: Vec3,
        mind: &mut Mind,
        kit: &Kit,
        foes: &[FoeSeen],
        now: u64,
    ) -> Option<Orders> {
        let bot = self.fighters[index].player;
        let team = self.fighters[index].team;
        let health = self.fighters[index].health;
        let near = foes.iter().any(|foe| foe.far < 7.0);
        let low = bot_ai::backs_off(ctx, bot, health);
        if kit.apples < mind.apples_had {
            self.bots.tally[team].apples += 1;
            mind.ate_at = now + 100;
        }
        mind.apples_had = kit.apples;
        if kit.apples > 0
            && (low || health <= 10 && !near)
            && now >= mind.ate_at
            && self.hold(ctx, bot, mind, item(common::GOLDEN_APPLE))
        {
            return Some(Orders {
                use_item: true,
                ..standing()
            });
        }
        let base = self.base(team);
        if low
            && near
            && self.sides[team].bed
            && !base.near(arr(feet))
            && mind.breach.is_none()
            && !self.carries_in(index, feet, mind, kit)
        {
            if let Step::Go(orders) = self.travel(ctx, index, feet, mind, kit, base.centre, 3, now)
            {
                mind.raiding = false;
                return Some(orders);
            }
        }
        None
    }

    /// Whether it is at the base it raids with a TNT to set, the bed standing: it runs for it, who
    /// strikes it or not.
    fn carries_in(&self, index: usize, feet: Vec3, mind: &Mind, kit: &Kit) -> bool {
        let target = self.bots.targets[self.fighters[index].team];
        mind.raiding
            && kit.tnt > 0
            && target.is_some_and(|(t, _)| self.sides[t].bed && self.base(t).near(arr(feet)))
    }

    /// After a foe at hand, on its base, or on a teammate.
    fn fight(
        &mut self,
        ctx: &mut Ctx,
        index: usize,
        feet: Vec3,
        mind: &mut Mind,
        kit: &Kit,
        foes: &[FoeSeen],
    ) -> Option<Orders> {
        let bot = self.fighters[index].player;
        let team = self.fighters[index].team;
        let base = self.base(team);
        let now = ctx.now();
        let bed = self.sides[team].bed;
        let minds_home = bed && far(arr(feet), base.spawn()) < HOME_REACH;
        let role = mind.role.unwrap_or(Role::Solo);
        // at the bed it came for, the TNT goes first, then the bed once it is nearly open: it
        // turns only on who is upon it, the escort on who comes
        let breach = mind.breach.filter(|_| mind.raiding);
        let breaking = breach.is_some();
        let opened = breach.is_some_and(|(_, _, cost, _)| cost < 45);
        if mind.tnt.is_some() || opened || self.carries_in(index, feet, mind, kit) {
            return None;
        }
        let sight = match role {
            _ if breaking && role != Role::Escort => 3.0,
            _ if mind.raiding && bed => AT_HAND,
            _ => SIGHT,
        };
        let kept = ctx.mind(bot).target;
        // who strikes a teammate near
        let struck: Vec<PlayerId> = self
            .fighters
            .iter()
            .filter(|f| f.team == team && f.player != bot)
            .filter(|f| {
                bot_ai::feet(ctx, f.player)
                    .is_some_and(|at| bot_ai::distance(at, feet) < HELP_REACH)
            })
            .filter_map(|f| f.last_hit)
            .filter(|&(_, at)| now.saturating_sub(at) < 60)
            .map(|(by, _)| by)
            .collect();
        let after: Vec<PlayerId> = foes
            .iter()
            .filter(|foe| {
                let leash = if kept == Some(foe.player) { 2.0 } else { 0.0 };
                let wanted = foe.far <= sight + leash
                    || minds_home && !breaking && base.near(arr(foe.at))
                    || foe.far <= HELP_REACH && !breaking && struck.contains(&foe.player);
                let level = (foe.at.y - feet.y).abs() < 4.0;
                wanted && (foe.far < 3.0 || level && self.joined(feet, foe.at))
            })
            .map(|foe| foe.player)
            .collect();
        let mut memory: BotMind = ctx.mind(bot);
        let foe = bot_ai::keep_target(ctx, bot, &mut memory, feet, after, PICK);
        ctx.set_mind(bot, memory);
        let foe = foe?;
        self.hold_sword(ctx, bot, mind, kit);
        mind.throw = None;
        Some(bot_ai::hunt(foe))
    }

    /// The fireball it is about to throw, until it left its hand.
    fn throwing(
        &mut self,
        ctx: &mut Ctx,
        index: usize,
        mind: &mut Mind,
        kit: &Kit,
        now: u64,
    ) -> Option<Orders> {
        let (aim, victim, had, until) = mind.throw?;
        if kit.fireballs < had || now >= until {
            if kit.fireballs < had {
                self.bots.tally[self.fighters[index].team].fireballs += 1;
                mind.throw_at = now + THROW_REST;
                if let Some(victim) = victim {
                    self.bots.struck.insert(victim, now);
                }
            } else {
                mind.throw_at = now + 40;
            }
            mind.throw = None;
            return None;
        }
        let bot = self.fighters[index].player;
        if !self.hold(ctx, bot, mind, item(common::FIREBALL)) {
            mind.throw = None;
            return None;
        }
        Some(Orders {
            look_at: Some(aim),
            use_item: true,
            sneak: true,
            ..standing()
        })
    }

    /// Whether a fireball bursting at `at` would throw a teammate of `index`, or itself.
    fn spares_mates(&self, ctx: &Ctx, index: usize, at: Vec3) -> bool {
        let team = self.fighters[index].team;
        self.fighters.iter().filter(|f| f.team == team).all(|f| {
            bot_ai::feet(ctx, f.player)
                .is_none_or(|feet| bot_ai::distance(feet, at) > common::BLAST_REACH + 1.0)
        })
    }

    /// `at` missed by as much as the bot's hand is weak: beside the bridge now and then.
    fn missed(&self, ctx: &Ctx, bot: PlayerId, at: Vec3) -> Vec3 {
        let off = 0.5 + 2.5 * (1.0 - ctx.temper(bot).hand);
        let draw = |salt: u64| (bot_ai::roll(ctx, bot, AIM ^ salt) - 0.5) * 2.0 * off;
        bot_ai::v(at.x + draw(1), at.y + 0.3 * draw(2), at.z + draw(3))
    }

    /// A fireball at a foe on a bridge, in sight, not one thrown at a moment ago.
    #[allow(clippy::too_many_arguments)]
    fn fireball_foe(
        &mut self,
        ctx: &mut Ctx,
        index: usize,
        feet: Vec3,
        mind: &mut Mind,
        kit: &Kit,
        foes: &[FoeSeen],
        now: u64,
    ) -> Option<Orders> {
        if kit.fireballs == 0 || now < mind.throw_at {
            return None;
        }
        let bot = self.fighters[index].player;
        let team = self.fighters[index].team;
        // a foe on a bridge; the one who keeps the bed it goes for, or who sets foot on its own
        // island, away from its bed
        let raided = self.bots.targets[team].filter(|_| mind.raiding);
        let own = self.base(team);
        let open = |at: [f32; 3]| {
            raided.is_some_and(|(t, _)| self.base(t).near(at))
                || own.near(at) && far(at, own.bed_centre()) > common::BLAST_REACH + 2.0
        };
        let foe = foes
            .iter()
            .filter(|foe| (THROW.0..THROW.1).contains(&foe.far))
            .filter(|foe| self.on_bridge(foe.at) || open(arr(foe.at)))
            .filter(|foe| {
                let last = self.bots.struck.get(&foe.player);
                last.is_none_or(|&at| now >= at + VICTIM_REST)
            })
            .filter(|foe| bot_ai::may_engage(ctx, bot, foe.player))
            .filter(|foe| self.spares_mates(ctx, index, foe.at))
            .filter(|foe| self.sees(feet, bot_ai::v(foe.at.x, foe.at.y + 0.9, foe.at.z)))
            .min_by(|a, b| a.far.total_cmp(&b.far))?;
        // at the blocks under its feet
        let aim = self.missed(ctx, bot, bot_ai::v(foe.at.x, foe.at.y + 0.1, foe.at.z));
        mind.throw = Some((aim, Some(foe.player), kit.fireballs, now + 30));
        self.throwing(ctx, index, mind, kit, now)
    }

    /// The bridge a foe comes on, cut before it.
    fn cut_bridge(
        &mut self,
        ctx: &mut Ctx,
        index: usize,
        feet: Vec3,
        mind: &mut Mind,
        kit: &Kit,
        foes: &[FoeSeen],
    ) -> Option<Orders> {
        let team = self.fighters[index].team;
        let foe = foes
            .iter()
            .filter(|foe| foe.far < 16.0 && self.on_bridge(foe.at))
            .min_by(|a, b| a.far.total_cmp(&b.far))?;
        let mate_out = self.fighters.iter().enumerate().any(|(i, f)| {
            i != index
                && f.team == team
                && bot_ai::feet(ctx, f.player).is_some_and(|at| self.on_bridge(at))
        });
        if mate_out {
            return None;
        }
        // the one it was at, while it holds
        if let Some((cell, _, until)) = mind.dig {
            if ctx.now() < until && self.placed.contains(&cell) && cell[1] == SURFACE_Y {
                return self.dig(ctx, index, feet, mind, kit, cell);
            }
        }
        let there = cell_of(foe.at);
        let cell = self
            .placed
            .iter()
            .copied()
            .filter(|c| c[1] == SURFACE_Y && self.bots.ways.hole([c[0], c[2]]))
            .filter(|c| steps([c[0], c[2]], [there[0], there[2]]) >= 2)
            .map(|c| (far(arr(feet), arr(in_cell(c))), c))
            // on its way to the base: nearer than the foe
            .filter(|&(away, _)| away < foe.far)
            .filter(|(_, c)| self.bots.by_people.get(c) != Some(&team))
            .min_by(|a, b| a.0.total_cmp(&b.0))?
            .1;
        let orders = self.dig(ctx, index, feet, mind, kit, cell);
        self.bots.tally[team].cuts += u32::from(orders.is_some());
        orders
    }

    /// Digs the block `cell` out, from one place until it is gone.
    fn dig(
        &mut self,
        ctx: &mut Ctx,
        index: usize,
        feet: Vec3,
        mind: &mut Mind,
        kit: &Kit,
        cell: Cell,
    ) -> Option<Orders> {
        let now = ctx.now();
        let stand = match mind.dig {
            Some((at, stand, until)) if at == cell && now < until => stand,
            _ => {
                let breach = stand_to_break(
                    cell_of(feet),
                    cell,
                    150,
                    |at| self.footing(at),
                    |at| (at == cell).then_some(1),
                )?;
                breach.stand
            }
        };
        // never the block under its own feet
        if [stand[0], stand[2]] == [cell[0], cell[2]] {
            return None;
        }
        if mind.dig.is_none_or(|(at, ..)| at != cell) {
            mind.dig = Some((cell, stand, now + 100));
        }
        self.hold_tool(ctx, index, mind, kit);
        let away = bot_ai::across(feet, in_cell(stand));
        Some(Orders {
            goal: Some(in_cell(stand)),
            mine: (away < 1.5).then(|| pos(cell)),
            sneak: away < 1.5,
            ..standing()
        })
    }

    /// The next step of the way to within `near` steps of `to`: walked, or a block laid.
    #[allow(clippy::too_many_arguments)]
    fn travel(
        &mut self,
        ctx: &mut Ctx,
        index: usize,
        feet: Vec3,
        mind: &mut Mind,
        kit: &Kit,
        to: Column,
        near: i32,
        now: u64,
    ) -> Step {
        let bot = self.fighters[index].player;
        let team = self.fighters[index].team;
        let [x, _, z] = cell_of(feet);
        let here = [x, z];
        if steps(here, to) <= near && self.floor_at(here) {
            return Step::Arrived;
        }
        let nearest = |route: &[Column]| {
            (0..route.len())
                .map(|i| (bot_ai::across(feet, on_level(route[i])), i))
                .min_by(|a, b| a.0.total_cmp(&b.0))
        };
        let off = nearest(&mind.route).is_none_or(|(far, _)| far > 2.5);
        if off || mind.route_to != Some((to, near)) || now >= mind.route_at {
            // from the nearest column with a floor: at an edge, its middle is over the void
            let start = (-5..=5)
                .flat_map(|dx| (-5..=5).map(move |dz| [here[0] + dx, here[1] + dz]))
                .filter(|&column| self.floor_at(column))
                .min_by(|a, b| {
                    bot_ai::across(feet, on_level(*a))
                        .total_cmp(&bot_ai::across(feet, on_level(*b)))
                });
            let Some(start) = start else {
                return Step::Lost;
            };
            // an egg in hand, its own bridge beside those laid already, where it is waited for:
            // a block to dig stands for each of theirs
            let flank = mind.raiding && kit.eggs > 0;
            let route = self.bots.ways.route(start, to, near, |at| {
                let laid = |y: i32| self.placed.contains(&[at[0], y, at[2]]);
                match at[1] - SURFACE_Y {
                    0 => laid(at[1]) && !(flank && self.bots.ways.hole([at[0], at[2]])),
                    1 if flank && self.bots.ways.hole([at[0], at[2]]) => {
                        laid(at[1]) || laid(SURFACE_Y)
                    }
                    _ => laid(at[1]),
                }
            });
            let Some(route) = route else {
                return Step::Lost;
            };
            mind.route = route;
            mind.route_to = Some((to, near));
            mind.route_at = now + ROUTE_TICKS;
            mind.edge = None;
        }
        let Some((_, mut at)) = nearest(&mind.route) else {
            return Step::Lost;
        };
        // over the edge of its last block, the nearest is the hole it lays
        while at > 0 && !self.floor_at(mind.route[at]) {
            at -= 1;
        }
        let last = mind.route.len() - 1;
        for next in at + 1..=last.min(at + 9) {
            let [x, z] = mind.route[next];
            // a block in its way
            let shut = [SURFACE_Y + 2, SURFACE_Y + 1]
                .into_iter()
                .map(|y| [x, y, z])
                .find(|cell| self.placed.contains(cell));
            if let (Some(cell), true) = (shut, next <= at + 2) {
                let eyes = [feet.x, feet.y + 1.62, feet.z];
                let first = first_to_break(eyes, cell, |at| self.footing(at));
                let first = first
                    .filter(|first| self.placed.contains(first))
                    .unwrap_or(cell);
                self.hold_tool(ctx, index, mind, kit);
                return Step::Go(Orders {
                    goal: Some(on_level(mind.route[at])),
                    mine: Some(pos(first)),
                    ..standing()
                });
            }
            if self.floor_at([x, z]) {
                continue;
            }
            // a hole: to its edge, then the block
            let edge = on_level(mind.route[next - 1]);
            if bot_ai::across(feet, edge) > 1.3 {
                return Step::Go(bot_ai::go_to(edge, true));
            }
            let way = [x - mind.route[next - 1][0], z - mind.route[next - 1][1]];
            let straight = (0..)
                .take_while(|&k| {
                    mind.route.get(next + k).is_some_and(|&column| {
                        column == [x + way[0] * k as i32, z + way[1] * k as i32]
                            && !self.floor_at(column)
                    })
                })
                .count();
            if kit.eggs < mind.eggs_had {
                self.bots.tally[team].eggs += 1;
                mind.egg_at = now + 30;
            }
            mind.eggs_had = kit.eggs;
            if now < mind.egg_at && straight > 1 {
                // an egg lays its bridge
                return Step::Go(bot_ai::go_to(edge, false));
            }
            if kit.eggs > 0 && straight >= 5 && self.hold(ctx, bot, mind, item(common::BRIDGE_EGG))
            {
                let aim = on_level([x + way[0] * 12, z + way[1] * 12]);
                return Step::Go(Orders {
                    look_at: Some(bot_ai::v(aim.x, aim.y + 1.6, aim.z)),
                    use_item: true,
                    ..standing()
                });
            }
            // what it lays: its wool, else whatever it has
            let blocks = [
                (kit.wool, wool_of(team)),
                (kit.clay, item(TEAMS[team].clay)),
            ];
            let Some(&(_, block)) = blocks.iter().find(|(count, _)| *count > 0) else {
                return Step::Short;
            };
            // a look over the void before the first block, as a person does
            let until = *mind
                .edge
                .get_or_insert_with(|| now + bot_ai::hesitation(ctx, bot, EDGE).unwrap_or(0));
            self.hold(ctx, bot, mind, block);
            let goal = on_level([x, z]);
            if now < until {
                return Step::Go(Orders {
                    look_at: Some(goal),
                    sneak: true,
                    ..standing()
                });
            }
            // at the edge of its last block, sneaking: it stops there, its eyes over the void,
            // and sees the side of the block before against which it lays the next
            return Step::Go(Orders {
                goal: Some(goal),
                place: Some(pos([x, SURFACE_Y, z])),
                sneak: true,
                ..standing()
            });
        }
        if at == last && bot_ai::across(feet, on_level(mind.route[last])) < 0.8 {
            return Step::Arrived;
        }
        Step::Go(bot_ai::go_to(on_level(mind.route[last.min(at + 8)]), true))
    }

    /// Whether a person plays in the team `t`.
    fn has_person(&self, ctx: &Ctx, t: usize) -> bool {
        self.fighters
            .iter()
            .any(|f| f.team == t && !ctx.is_bot(f.player))
    }

    /// The team the team `team` goes for: the nearest still in the round, a rusher's very
    /// nearest, the others' drawn a little apart, kept a while.
    fn bot_target(&mut self, ctx: &Ctx, team: usize, now: u64) -> Option<usize> {
        let stands = |t: usize| self.sides[t].bed || self.standing(ctx, t) > 0;
        if let Some((t, until)) = self.bots.targets[team] {
            if stands(t) && now < until {
                return Some(t);
            }
        }
        let secs = self.elapsed(ctx) / 20;
        let ease = match ctx.difficulty() {
            Difficulty::Relaxed => Ease::Relaxed,
            Difficulty::Normal => Ease::Normal,
            Difficulty::Tough => Ease::Tough,
        };
        // a team with a person in it: not too early, nor all at once
        let spared = |t: usize| {
            let others = (0..self.sides.len())
                .filter(|&o| o != team && self.bots.targets[o].is_some_and(|(at, _)| at == t))
                .filter(|&o| self.standing(ctx, o) > 0)
                .count();
            self.has_person(ctx, t) && !ease.may_raid(secs, others, self.bots.seed ^ t as u64)
        };
        let home = self.base(team).centre;
        let rush = self.bots.crews[team].plan == Plan::Rush;
        let seed = self.bots.seed ^ team as u64;
        let score = |t: usize| {
            let whim = if rush { 4.0 } else { 40.0 };
            // a team without its bed is soon out
            let easy = if self.sides[t].bed { 0.0 } else { 15.0 };
            let whim = whim * bot_ai::chance(bot_ai::noise(seed) ^ (t as u64 + 1));
            steps(self.base(t).centre, home) as f32 + whim - easy
        };
        let target = (0..self.sides.len())
            .filter(|&t| t != team && stands(t) && !spared(t))
            .min_by(|&a, &b| score(a).total_cmp(&score(b)));
        self.bots.targets[team] = target.map(|t| (t, now + 60 * 20));
        target
    }

    /// The raid: to the bed of the team it goes for, through what shuts it in; its players once
    /// it is broken. None when it cannot go on: home.
    #[allow(clippy::too_many_arguments)]
    fn raid(
        &mut self,
        ctx: &mut Ctx,
        index: usize,
        feet: Vec3,
        mind: &mut Mind,
        kit: &Kit,
        foes: &[FoeSeen],
        now: u64,
    ) -> Option<Orders> {
        let bot = self.fighters[index].player;
        let team = self.fighters[index].team;
        let target = self.bot_target(ctx, team, now)?;
        if !self.sides[target].bed {
            mind.breach = None;
            // its players, wherever they are; before their bed while they come back
            let prey = foes
                .iter()
                .filter(|foe| self.fighters[foe.index].team == target)
                .filter(|foe| bot_ai::may_engage(ctx, bot, foe.player))
                .min_by(|a, b| a.far.total_cmp(&b.far));
            let to = match prey {
                Some(foe) => {
                    let [x, _, z] = cell_of(foe.at);
                    [x, z]
                }
                None => self.base(target).at(-1, 0),
            };
            return match self.travel(ctx, index, feet, mind, kit, to, 3, now) {
                Step::Go(orders) => Some(orders),
                Step::Arrived => {
                    self.hold_sword(ctx, bot, mind, kit);
                    // told to the others, who leave a person alone past a few at it
                    let mut memory = ctx.mind(bot);
                    memory.target = prey.map(|foe| foe.player);
                    ctx.set_mind(bot, memory);
                    Some(match prey {
                        Some(foe) => bot_ai::hunt(foe.player),
                        None => bot_ai::go_to(on_level(to), false),
                    })
                }
                Step::Short | Step::Lost => None,
            };
        }
        let bed = self.base(target).bed();
        let middle = [bed[0][0], bed[0][2]];
        let [x, y, z] = cell_of(feet);
        let there = steps([x, z], middle) <= 8 && self.base(target).holds(x, z);
        if !there {
            mind.breach = None;
            return match self.travel(ctx, index, feet, mind, kit, middle, 6, now) {
                Step::Go(orders) => Some(orders),
                Step::Arrived => Some(bot_ai::go_to(on_level(middle), false)),
                Step::Short | Step::Lost => None,
            };
        }
        self.assault(ctx, index, feet, [x, y, z], mind, kit, target, now)
    }

    /// How many ticks the block `at` takes to break with a pickaxe of the tier `pickaxe`; none for
    /// one of the map.
    fn toil(&self, at: Cell, pickaxe: u8, beds: &[Cell]) -> Option<u32> {
        if beds.contains(&at) {
            return Some(10);
        }
        if !self.placed.contains(&at) {
            return None;
        }
        let laid = world::get_block(pos(at));
        // `Blocks::soft`: the wool and the clay of each team in turn, the planks, the ladder
        let hand = pickaxe == 0;
        Some(
            match self.blocks.soft.iter().position(|&soft| soft == laid) {
                Some(k) if k < 2 * TEAMS.len() && k % 2 == 0 => 16,
                Some(k) if k < 2 * TEAMS.len() => {
                    if hand {
                        125
                    } else {
                        20 / u32::from(pickaxe) + 4
                    }
                }
                Some(_) => 45,
                None if laid == block("copper_block") => {
                    if hand {
                        300
                    } else {
                        45 / u32::from(pickaxe) + 6
                    }
                }
                None if laid == block("obsidian") => 900,
                None => 12,
            },
        )
    }

    /// At the bed: the TNT against its shell, a fireball at it, or by hand.
    #[allow(clippy::too_many_arguments)]
    fn assault(
        &mut self,
        ctx: &mut Ctx,
        index: usize,
        feet: Vec3,
        here: Cell,
        mind: &mut Mind,
        kit: &Kit,
        target: usize,
        now: u64,
    ) -> Option<Orders> {
        let bot = self.fighters[index].player;
        let bed = self.base(target).bed();
        let at = |c: Cell| self.footing(c);
        let known = mind.breach.filter(|&(goal, stand, _, until)| {
            now < until
                && self.footing(goal) == Footing::Solid
                && self.footing(stand) == Footing::Open
        });
        let breach = known
            .map(|(goal, stand, cost, _)| (goal, stand, cost))
            .or_else(|| {
                bed.into_iter()
                    .filter_map(|goal| {
                        let toil = |c: Cell| self.toil(c, kit.pickaxe, &bed);
                        let breach = stand_to_break(here, goal, 200, at, toil)?;
                        Some((goal, breach.stand, breach.cost))
                    })
                    .min_by_key(|&(_, _, cost)| cost)
            });
        let shut = self.bots.layers[target]
            .iter()
            .filter(|&&(cell, layer)| layer == 1 && self.placed.contains(&cell))
            .count();
        let cost = breach.map_or(u32::MAX, |(_, _, cost)| cost);
        if known.is_none() {
            mind.breach = breach.map(|(goal, stand, cost)| (goal, stand, cost, now + 20));
        }
        // a fireball at the shell, as it comes, before its TNT
        if kit.fireballs > 0 && shut >= WORTH_TNT && now >= mind.throw_at {
            let aim = bot_ai::v_of(self.base(target).bed_centre());
            if bot_ai::distance(feet, aim) > THROW.0 - 0.5 && self.spares_mates(ctx, index, aim) {
                let aim = self.missed(ctx, bot, aim);
                mind.throw = Some((aim, None, kit.fireballs, now + 30));
                return self.throwing(ctx, index, mind, kit, now);
            }
        }
        // from where it laid it, a TNT goes in the free cell nearest the bed it can reach
        if mind
            .tnt
            .is_some_and(|(cell, _, until)| now >= until || self.footing(cell) != Footing::Open)
        {
            mind.tnt = None;
        }
        if mind.tnt.is_none() && kit.tnt > 0 && shut >= WORTH_TNT {
            let near = |c: &Cell| {
                bed.iter()
                    .map(|b| (0..3).map(|i| (b[i] - c[i]).abs()).sum::<i32>())
                    .min()
                    .unwrap_or(0)
            };
            let mut cells: Vec<Cell> = Vec::new();
            for x in -5..=5 {
                for y in 0..=2 {
                    for z in -5..=5 {
                        let c = [bed[0][0] + x, bed[0][1] + y, bed[0][2] + z];
                        let free = self.footing(c) == Footing::Open
                            && still(self.map(), c) == Still::Open
                            && !common::protected(self.map(), c);
                        if free && near(&c) <= 5 {
                            cells.push(c);
                        }
                    }
                }
            }
            let from = far(arr(feet), arr(in_cell(bed[0])));
            cells.sort_by_key(|c| {
                // on its side of the bed rather than round it
                let side = far(arr(feet), arr(in_cell(*c))) - from;
                near(c) * 10 + (side * 2.0) as i32
            });
            // misplaced now and then: farther out, it opens a corner only
            let first = match bot_ai::blunders(ctx, bot, MISPLACED) {
                true => cells.len() / 3,
                false => 0,
            };
            mind.tnt = cells
                .iter()
                .skip(first)
                .take(6)
                .find_map(|&c| Some((c, stand_to_lay(here, c, 200, at, |_| false)?, now + 80)));
        }
        if let Some((cell, stand, _)) = mind.tnt {
            if self.hold(ctx, bot, mind, item(common::TNT)) {
                return Some(Orders {
                    goal: Some(in_cell(stand)),
                    place: (bot_ai::across(feet, in_cell(stand)) < 1.5).then(|| pos(cell)),
                    ..standing()
                });
            }
            mind.tnt = None;
        }
        let Some((goal, stand, _)) = breach else {
            // nowhere to break it from yet: nearer
            return Some(bot_ai::go_to(in_cell(bed[0]), false));
        };
        if kit.pickaxe == 0 && cost > 150 {
            // copper, or clay all round: home for a pickaxe
            mind.hard = true;
            mind.breach = None;
            return None;
        }
        self.hold_tool(ctx, index, mind, kit);
        let eyes = match bot_ai::across(feet, in_cell(stand)) < 0.7 {
            true => [feet.x, feet.y + 1.62, feet.z],
            false => eyes_at(stand),
        };
        let first = first_to_break(eyes, goal, |c| self.footing(c)).unwrap_or(goal);
        let close = bot_ai::across(feet, in_cell(stand)) < 1.6;
        Some(Orders {
            goal: Some(in_cell(stand)),
            mine: close.then(|| pos(first)),
            sprint: !close,
            ..standing()
        })
    }

    /// The diamonds and the crystals, fetched and spent on the upgrades of the team.
    #[allow(clippy::too_many_arguments)]
    fn errand(
        &mut self,
        ctx: &mut Ctx,
        index: usize,
        feet: Vec3,
        mind: &mut Mind,
        kit: &Kit,
        role: Role,
        secs: u64,
        now: u64,
    ) -> Option<Orders> {
        let bot = self.fighters[index].player;
        let team = self.fighters[index].team;
        let plan = self.bots.crews[team].plan;
        let base = self.base(team);
        let side = &self.sides[team];
        let diamonds = players::count_item(bot, item(Resource::Diamond.item()));
        let next = plan.upgrade(side.upgrades, side.traps.len());
        let price = next.map(|ware| ware.offer(&self.holding(index)).cost.1);
        let home = base.near(arr(feet));
        if let (Some(ware), true) = (next, home && price.is_some_and(|p| diamonds >= p)) {
            let stand = in_cell(shop_stand(self.map(), team, true));
            if far(arr(feet), base.upgrades_feet()) <= SHOP_NEAR && now >= mind.bought_at {
                mind.bought_at = now + BUY_TICKS;
                let _ = self.buy(ctx, bot, Some(ware.id()));
                self.bots.tally[team].upgrades += 1;
            }
            return Some(Orders {
                look_at: (bot_ai::across(feet, stand) < 1.0)
                    .then(|| bot_ai::v_of(base.upgrades_feet())),
                ..bot_ai::go_to(stand, true)
            });
        }
        let crystals = plan == Plan::Siege && role != Role::Runner;
        let goes = match role {
            Role::Runner => secs >= 45,
            Role::Raider | Role::Solo => crystals && kit.eggs == 0 && (75..450).contains(&secs),
            _ => false,
        };
        // the bed first, and enough to lay on its way
        if !goes || !side.bed || secs > 520 || next.is_none() && !crystals || now < mind.errand_at {
            mind.errand = None;
            return None;
        }
        let drop = if crystals {
            self.map().crystal_drop()
        } else {
            let from = base.spawn();
            self.map()
                .diamond_drops()
                .into_iter()
                .min_by(|a, b| far(*a, from).total_cmp(&far(*b, from)))?
        };
        let enough = if crystals {
            // the price of a bridge egg
            kit.crystals >= 1
        } else {
            diamonds >= price.unwrap_or(4).max(2)
        };
        // so long there, and home with what it has
        let long = mind
            .errand
            .is_some_and(|since| now >= since + if crystals { 50 } else { 30 } * 20);
        if enough || long {
            mind.errand = None;
            mind.errand_at = now + if crystals { 60 } else { 20 } * 20;
            return None;
        }
        let to = [drop[0].floor() as i32, drop[2].floor() as i32];
        let near = if crystals { 7 } else { 3 };
        // once on its way, the first blocks it lays do not call it back
        let off = mind.route_to == Some((to, near));
        if home && !off && (kit.wool < 16 || kit.sword == 0) {
            return None;
        }
        match self.travel(ctx, index, feet, mind, kit, to, near, now) {
            Step::Go(orders) => Some(orders),
            Step::Arrived => {
                mind.errand.get_or_insert(now);
                // about the pad, not a post on it
                let turn = bot_ai::leaning(bot, now / 70) * std::f32::consts::TAU;
                let about = if (now / 70).is_multiple_of(2) {
                    0.8
                } else {
                    2.4
                };
                let at = bot_ai::v(
                    drop[0] + about * turn.cos(),
                    drop[1] - 0.1,
                    drop[2] + about * turn.sin(),
                );
                mind.watch.rest(now);
                Some(bot_ai::go_to(at, false))
            }
            Step::Short | Step::Lost => {
                mind.errand_at = now + 10 * 20;
                None
            }
        }
    }

    /// At its base: the shell of its bed, its shopping, then out.
    #[allow(clippy::too_many_arguments)]
    fn at_home(
        &mut self,
        ctx: &mut Ctx,
        index: usize,
        feet: Vec3,
        mind: &mut Mind,
        kit: &Kit,
        role: Role,
        secs: u64,
        now: u64,
    ) -> Option<Orders> {
        let bot = self.fighters[index].player;
        let team = self.fighters[index].team;
        let crew = self.bots.crews[team];
        let plan = crew.plan;
        let bed = self.sides[team].bed;
        let mut needs = Needs {
            hard: mind.hard,
            last_stand: !bed,
            ..Needs::default()
        };
        if bed && matches!(role, Role::Keeper | Role::Escort | Role::Solo) {
            let mut level = plan.level(secs);
            if role != Role::Keeper {
                // who goes out does not lay a bunker first
                level = level.min(Level::Solid);
            }
            if role == Role::Solo && plan == Plan::Rush && secs < ALONE_SECS {
                // alone, a rusher is out before it thinks of clay
                level = Level::Express;
            }
            let blueprint: Vec<Brick> = shell(
                &self.base(team),
                &self.bots.layers[team],
                level,
                crew,
                self.bots.seed,
            )
            .into_iter()
            .map(|(cell, stuff)| Brick {
                cell,
                stuff: stuff as u8,
            })
            .collect();
            if let Some(orders) = self.build(ctx, index, feet, mind, kit, &blueprint, now) {
                return Some(orders);
            }
            for brick in &blueprint {
                if self.footing(brick.cell) == Footing::Open {
                    match brick.stuff {
                        s if s == Stuff::Clay as u8 => needs.clay += 1,
                        s if s == Stuff::Copper as u8 => needs.copper += 1,
                        _ => needs.wool += 1,
                    }
                }
            }
            // the wool of the heart changed for copper, while nothing is over it
            if let Some(orders) = self.harden(ctx, index, feet, mind, kit, crew, level) {
                return Some(orders);
            }
            if plan.hard_heart(level) && kit.copper == 0 {
                needs.copper = needs.copper.max(self.soft_heart(team));
            }
        }
        // whether it is its time to go out
        let mate_out = self.fighters.iter().any(|f| {
            f.team == team
                && f.player != bot
                && self.bots.minds.get(&f.player).is_some_and(|m| m.raiding)
        });
        let covered = needs.wool == 0 || !bed;
        // not to the second: each when it feels ready
        let late = (bot_ai::leaning(bot, LATE) * 25.0) as u64;
        let goes = match role {
            _ if !bed => true,
            // a raid is over: the shell mended, and arms for the next
            _ if !mate_out && now < self.bots.raid_at[team] => false,
            Role::Raider => secs >= plan.sets_out() + late,
            Role::Solo => covered && secs >= plan.sets_out() + 10 + late,
            Role::Escort => covered && (mate_out || secs >= plan.sets_out() + 30 + late),
            Role::Runner => secs >= plan.sets_out() + 60,
            // its bed keeps it, until the last of the beds
            Role::Keeper => secs >= 480,
        };
        let target = self.bot_target(ctx, team, now);
        if let (true, Some(target)) = (goes || role == Role::Raider, target) {
            let known = mind
                .holes
                .filter(|&(t, _, until)| t == target && now < until);
            needs.holes = known.map(|(_, holes, _)| holes).or_else(|| {
                let bed = self.base(target).bed()[0];
                let placed = |at: Cell| self.placed.contains(&at);
                let ways = &self.bots.ways;
                let way = ways.route(self.base(team).centre, [bed[0], bed[2]], 6, placed)?;
                let holes = ways.holes(&way, placed);
                mind.holes = Some((target, holes, now + 5 * 20));
                Some(holes)
            });
        } else if role == Role::Runner {
            needs.wool = needs.wool.max(16);
        }
        let wished = wish(plan, role, secs, kit, &needs);
        if let Some(wished) = wished {
            let cost = wished.ware.offer(&self.holding(index)).cost;
            if kit.has(cost) {
                mind.waits = None;
                return Some(self.shopping(ctx, index, feet, mind, wished.ware, now));
            }
            // at the forge for it: past the opening, one of the team, and not for ever
            let since = match mind.waits {
                Some((since, last)) if now < last + 5 * 20 => since,
                _ => now,
            };
            let other = secs > OPENING_SECS
                && self.fighters.iter().any(|f| {
                    let mind = self.bots.minds.get(&f.player);
                    let waits = mind.and_then(|mind| mind.waits);
                    f.team == team && f.player != bot && waits.is_some_and(|w| now < w.1 + 20)
                });
            // the dragons near, it goes with what it has
            let patience = if secs >= LATE_SECS { 5 * 20 } else { PATIENCE };
            let enough = goes && now >= since + patience;
            // the raider is off: along with it, with what it has
            let along = role == Role::Escort
                && goes
                && bed
                && needs.holes.is_some_and(|holes| kit.wool >= holes);
            if !other && !enough && !along && wished.must {
                mind.waits = Some((since, now));
                return Some(self.wait_at_forge(index, feet, mind, now));
            }
            // it makes do without, but not without a block to bridge with
            let ready = needs.holes.is_some_and(|holes| kit.wool >= holes);
            if !(goes && (enough || along) && ready) {
                return None;
            }
        }
        if goes && needs.holes.is_some() {
            mind.raiding = true;
            if !mate_out {
                let some = bot_ai::roll(ctx, bot, LATE);
                self.bots.raid_at[team] = now
                    + (raid_rest(secs, self.standing(ctx, team)) as f32 * (0.8 + 0.4 * some))
                        as u64
                        * 20;
            }
            mind.waits = None;
            mind.route.clear();
            self.bots.tally[team].raids += 1;
            return self.raid(ctx, index, feet, mind, kit, &[], now);
        }
        None
    }

    /// The next brick of `blueprint` it has the stuff for.
    #[allow(clippy::too_many_arguments)]
    fn build(
        &mut self,
        ctx: &mut Ctx,
        index: usize,
        feet: Vec3,
        mind: &mut Mind,
        kit: &Kit,
        blueprint: &[Brick],
        now: u64,
    ) -> Option<Orders> {
        let bot = self.fighters[index].player;
        let team = self.fighters[index].team;
        mind.skipped.retain(|&(_, until)| now < until);
        let count = |stuff: u8| match stuff {
            s if s == Stuff::Clay as u8 => kit.clay,
            s if s == Stuff::Copper as u8 => kit.copper,
            _ => kit.wool,
        };
        if let Some((brick, _, until)) = mind.brick {
            if self.footing(brick.cell) != Footing::Open || count(brick.stuff) == 0 {
                mind.brick = None;
            } else if now >= until {
                mind.skipped.push((brick.cell, now + SKIP_TICKS));
                mind.brick = None;
            }
        }
        if mind.brick.is_none() && now >= mind.build_at {
            // no block in the face of anyone: a teammate is not walled in
            let people: Vec<Vec3> = self
                .fighters
                .iter()
                .filter(|f| f.player != bot)
                .filter_map(|f| bot_ai::feet(ctx, f.player))
                .collect();
            let clear = |cell: Cell| {
                people.iter().all(|&at| {
                    bot_ai::across(at, in_cell(cell)) > 1.5 || (at.y - cell[1] as f32).abs() > 2.5
                })
            };
            let wants = |brick: &Brick| {
                count(brick.stuff) > 0
                    && mind.skipped.iter().all(|&(cell, _)| cell != brick.cell)
                    && clear(brick.cell)
            };
            let next = next_brick(
                blueprint,
                cell_of(feet),
                260,
                3,
                |at| self.footing(at),
                wants,
            );
            mind.brick = next.map(|(brick, stand)| (brick, stand, now + BRICK_TICKS));
            if mind.brick.is_none() {
                mind.build_at = now + 20;
            }
        }
        let (brick, stand, _) = mind.brick?;
        if !self.hold(ctx, bot, mind, stuff_item(team, brick.stuff)) {
            mind.brick = None;
            return None;
        }
        mind.watch.rest(now);
        let near = bot_ai::across(feet, in_cell(stand)) < 1.5;
        Some(Orders {
            goal: Some(in_cell(stand)),
            place: near.then(|| pos(brick.cell)),
            ..standing()
        })
    }

    /// The cells of the heart of its shell that are of wool still.
    fn soft_cells(&self, team: usize) -> Vec<Cell> {
        let wool = block(TEAMS[team].wool);
        self.bots.layers[team]
            .iter()
            .copied()
            .filter(|&(cell, layer)| {
                layer == 1
                    && self.placed.contains(&cell)
                    && !self.bots.by_people.contains_key(&cell)
                    && world::get_block(pos(cell)) == wool
            })
            .map(|(cell, _)| cell)
            .collect()
    }

    fn soft_heart(&self, team: usize) -> u32 {
        self.soft_cells(team).len() as u32
    }

    /// Takes a wool of the heart of its shell out, for the copper it holds.
    #[allow(clippy::too_many_arguments)]
    fn harden(
        &mut self,
        ctx: &mut Ctx,
        index: usize,
        feet: Vec3,
        mind: &mut Mind,
        kit: &Kit,
        crew: Crew,
        level: Level,
    ) -> Option<Orders> {
        if kit.copper == 0 || !crew.plan.hard_heart(level) {
            return None;
        }
        let team = self.fighters[index].team;
        if let Some((cell, _, until)) = mind.dig {
            if ctx.now() < until && self.placed.contains(&cell) {
                return self.dig(ctx, index, feet, mind, kit, cell);
            }
        }
        self.soft_cells(team)
            .into_iter()
            .find_map(|cell| self.dig(ctx, index, feet, mind, kit, cell))
    }

    /// To the shopkeeper for `ware`, whose price it has.
    fn shopping(
        &mut self,
        ctx: &mut Ctx,
        index: usize,
        feet: Vec3,
        mind: &mut Mind,
        ware: Ware,
        now: u64,
    ) -> Orders {
        let bot = self.fighters[index].player;
        let team = self.fighters[index].team;
        let base = self.base(team);
        let near = far(arr(feet), base.shop_feet()) <= SHOP_NEAR;
        if near && now >= mind.bought_at {
            mind.bought_at = now + BUY_TICKS;
            // now and then a wrong click: wool it did not need
            let ware = match bot_ai::blunders(ctx, bot, WRONG_BUY) && ware != Ware::Tnt {
                true if players::count_item(bot, wool_of(team)) < 48 => Ware::Wool,
                _ => ware,
            };
            let _ = self.buy(ctx, bot, Some(ware.id()));
            mind.hard &= ware != Ware::Pickaxe;
        }
        // it looks at the shopkeeper once there: walking, it looks ahead
        Orders {
            look_at: near.then(|| bot_ai::v_of(base.shop_feet())),
            ..bot_ai::go_to(in_cell(shop_stand(self.map(), team, false)), true)
        }
    }

    /// On the pad of its forge, moving about a little as one who waits does.
    fn wait_at_forge(&self, index: usize, feet: Vec3, mind: &mut Mind, now: u64) -> Orders {
        let f = &self.fighters[index];
        let [x, _, z] = self.base(f.team).forge();
        if bot_ai::across(feet, bot_ai::v(x, FEET_Y, z)) < 2.0 {
            mind.watch.rest(now);
        }
        let turn = bot_ai::leaning(f.player, now / 70) * std::f32::consts::TAU;
        bot_ai::go_to(
            bot_ai::v(x + 1.1 * turn.cos(), FEET_Y, z + 1.1 * turn.sin()),
            true,
        )
    }

    /// About its base, between its bed and its front, looking out.
    fn walk_base(&self, ctx: &Ctx, index: usize, mind: &mut Mind, now: u64) -> Orders {
        const POINTS: [[i32; 2]; 7] = [
            [-5, 0],
            [-2, -3],
            [-2, 3],
            [-6, 3],
            [-6, -3],
            [1, 2],
            [1, -2],
        ];
        let f = &self.fighters[index];
        let (at, _) = match mind.patrol {
            Some(patrol) if now < patrol.1 => patrol,
            _ => {
                let k = (bot_ai::roll(ctx, f.player, PATROL) * POINTS.len() as f32) as usize;
                let [a, b] = POINTS[k.min(POINTS.len() - 1)];
                let stay = 60 + (bot_ai::roll(ctx, f.player, PATROL + 1) * 80.0) as u64;
                let patrol = (self.base(f.team).at(a, b), now + stay);
                mind.patrol = Some(patrol);
                patrol
            }
        };
        bot_ai::go_to(on_level(at), false)
    }
}
