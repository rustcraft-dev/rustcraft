//! What the teams of bots of Bed Wars decide, pure and tested natively (the gameplay's `bots.rs`
//! carries it out): the plan of each team ([`deal_plans`]), the roles it deals ([`Plan::roles`]), when
//! it sets out, how it shuts its bed in ([`shell`]), what each bot buys next ([`wish`]) and the ways
//! across the map, over the bridges laid and to lay ([`Ways`]).
//!
//! The plans are those of players: some teams rush with TNT within a minute and a half, others
//! throw fireballs, keep a bunker, take the diamonds first or lay siege late. They err as players
//! do: about one team in four leaves a side of its bed bare ([`Crew::weak`]).

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use serde::{Deserialize, Serialize};

use crate::maps::{build, cell};
use crate::{protected, Base, MapDef, Resource, Upgrades, Ware, MAP_AT, MAP_SIZE, SURFACE_Y};

/// How a team of bots plays its round.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Plan {
    /// The bed covered in haste, two TNT and out: the nearest bed before its team is ready.
    Rush,
    /// Fireballs on who bridges and on the shells of wool.
    Pressure,
    /// A bunker round the bed, good armour, then out late.
    Fortress,
    /// The diamonds and the upgrades of the team first.
    Diamonds,
    /// The crystals, bridge eggs, and a raid of the whole team.
    Siege,
}

/// What a bot does in its team.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Role {
    /// Breaks the enemy beds.
    Raider,
    /// Covers the bed at first, then goes along with the raider.
    Escort,
    /// Keeps the bed: builds, mends, cuts the bridges that come.
    Keeper,
    /// Fetches the diamonds and the crystals, buys the upgrades.
    Runner,
    /// The only bot of its team: covers the bed, then raids.
    Solo,
}

/// A team's plan, and whether it leaves a side of its bed bare.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Crew {
    pub plan: Plan,
    pub weak: bool,
}

/// A number from `seed` (splitmix64).
fn noise(seed: u64) -> u64 {
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The teams 0 to `teams` in an order drawn from `seed`.
fn shuffled(teams: usize, seed: u64) -> Vec<usize> {
    let mut order: Vec<usize> = (0..teams).collect();
    order.sort_by_key(|&t| noise(seed ^ noise(t as u64 + 1)));
    order
}

/// The plans of the `teams` of a round, drawn from `seed`: dealt, not drawn one by one, so that
/// about a third of the teams rush in each round, and about one in four is weak.
pub fn deal_plans(teams: usize, seed: u64) -> Vec<Crew> {
    // a share of the teams, what is left of the division drawn too
    let share = |of: usize, salt: u64| (teams + (noise(seed ^ salt) % of as u64) as usize) / of;
    let (rushes, weak) = (share(3, 0xA1), share(4, 0xA2));
    let slow = [Plan::Pressure, Plan::Fortress, Plan::Siege, Plan::Diamonds];
    let first = noise(seed ^ 0xA3) as usize % slow.len();
    let mut crews = vec![
        Crew {
            plan: Plan::Rush,
            weak: false,
        };
        teams
    ];
    for (k, t) in shuffled(teams, seed ^ 0xA4).into_iter().enumerate() {
        if k >= rushes {
            crews[t].plan = slow[(first + k) % slow.len()];
        }
    }
    for t in shuffled(teams, seed ^ 0xA5).into_iter().take(weak) {
        crews[t].weak = true;
    }
    crews
}

/// How gently a team with a person in it is raided, as the difficulty of the bots says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ease {
    Relaxed,
    Normal,
    Tough,
}

impl Ease {
    /// The most teams of bots that go for a team with a person in it at a time; `seed` draws it
    /// for that team where it varies. None: as many as like.
    pub fn most_raids(self, seed: u64) -> Option<usize> {
        match self {
            Ease::Relaxed => Some(1),
            Ease::Normal => Some(1 + (noise(seed ^ 0xC1) % 2) as usize),
            Ease::Tough => None,
        }
    }

    /// The second of the round a team of bots may choose such a team from: the time for a person
    /// to buy and to cover the bed, before the raid even sets out.
    pub fn spares_until(self) -> u64 {
        match self {
            Ease::Relaxed => 150,
            Ease::Normal => 95,
            Ease::Tough => 0,
        }
    }

    /// Whether a team of bots may go for a team with a person in it at the second `secs`, while
    /// `others` teams of bots go for it already.
    pub fn may_raid(self, secs: u64, others: usize, seed: u64) -> bool {
        secs >= self.spares_until() && self.most_raids(seed).is_none_or(|most| others < most)
    }
}

/// The seconds from a raid of a team whose bed stands to its next, setting out at the second
/// `secs`: it mends its shell and arms again in between, the less the later it gets. A team of
/// more than two leaves someone at its bed anyway: it hardly rests.
pub fn raid_rest(secs: u64, team: usize) -> u64 {
    let rest = match secs {
        0..180 => 100,
        180..360 => 65,
        _ => 30,
    };
    if team > 2 {
        rest / 4
    } else {
        rest
    }
}

/// The strength of what is round a bed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Level {
    /// The eight cells that touch it, in wool.
    Express,
    /// A second layer over it, in clay.
    Solid,
    /// A third one in wool.
    Bunker,
}

impl Plan {
    /// The roles of a team of `bots` bots, the most needed first.
    pub fn roles(self, bots: usize) -> &'static [Role] {
        use Role::*;
        match (bots, self) {
            (0 | 1, _) => &[Solo],
            (2, Plan::Rush | Plan::Pressure | Plan::Siege) => &[Raider, Escort],
            (2, Plan::Fortress) => &[Raider, Keeper],
            (2, Plan::Diamonds) => &[Runner, Keeper],
            (_, Plan::Diamonds) => &[Runner, Keeper, Raider, Escort],
            (3, _) => &[Raider, Keeper, Escort],
            _ => &[Raider, Keeper, Escort, Runner],
        }
    }

    /// The second of the round the team sets out to raid at, at the earliest.
    pub fn sets_out(self) -> u64 {
        match self {
            Plan::Rush => 72,
            Plan::Pressure => 110,
            Plan::Diamonds => 170,
            Plan::Siege => 190,
            Plan::Fortress => 200,
        }
    }

    /// How strong the team wants its bed's shell at the second `secs` of the round.
    pub fn level(self, secs: u64) -> Level {
        let (solid, bunker) = match self {
            Plan::Fortress => (30, 110),
            Plan::Siege => (35, 180),
            Plan::Diamonds => (45, 170),
            Plan::Pressure => (75, 220),
            Plan::Rush => (100, 260),
        };
        if secs >= bunker {
            Level::Bunker
        } else if secs >= solid {
            Level::Solid
        } else {
            Level::Express
        }
    }

    /// Whether the heart of its shell is of copper at `level`, which no blast breaks: at once past
    /// the first haste for who means to keep its bed, with the bunker for the others.
    pub fn hard_heart(self, level: Level) -> bool {
        match self {
            Plan::Fortress | Plan::Siege | Plan::Diamonds => level > Level::Express,
            Plan::Pressure | Plan::Rush => level == Level::Bunker,
        }
    }

    /// The upgrades and traps the team buys, in its order.
    fn upgrades(self) -> &'static [Ware] {
        use Ware::*;
        match self {
            Plan::Rush | Plan::Pressure => &[Sharpness, Protection, Haste, Forge, Snare],
            Plan::Fortress => &[Protection, Snare, HealPool, Forge, Sharpness, Alarm],
            Plan::Diamonds => &[Forge, Sharpness, Protection, Snare, Forge, Protection],
            Plan::Siege => &[Forge, Protection, Sharpness, Haste, Alarm],
        }
    }

    /// The next upgrade or trap the team buys with `diamonds`, having `up` and `traps` waiting.
    pub fn upgrade(self, up: Upgrades, traps: usize) -> Option<Ware> {
        let mut had = [0u8; 3];
        self.upgrades().iter().copied().find(|ware| {
            // one listed twice is its next level
            let mut level = |k: usize, have: u8| {
                had[k] += 1;
                have < had[k]
            };
            match ware {
                Ware::Forge => level(0, up.forge),
                Ware::Protection => level(1, up.protection),
                Ware::Haste => level(2, up.haste),
                Ware::Sharpness => !up.sharpness,
                Ware::HealPool => !up.heal_pool,
                _ => traps == 0,
            }
        })
    }
}

/// What a brick of a shell is of (`bot_team::Brick::stuff`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stuff {
    Wool,
    Clay,
    Copper,
}

/// The cells round the bed of base `t`, from the nearest layer out, each layer from the ground up:
/// each with its layer, 1 to 3. A cell the map keeps free or fills is left out.
pub fn layers(map: &MapDef, t: usize) -> Vec<([i32; 3], u8)> {
    let base = map.base(t);
    let mut cells = Vec::new();
    for layer in 1..=3i32 {
        for up in 0..=layer {
            for a in 3 - layer..=4 + layer {
                for b in -layer..=layer {
                    let [x, z] = base.at(a, b);
                    let along = (3 - a).max(a - 4).max(0);
                    let at = [x, SURFACE_Y + 1 + up, z];
                    let free = !protected(map, at) && cell(map, at[0], at[1], at[2]).is_none();
                    if along + b.abs() + up == layer && free {
                        cells.push((at, layer as u8));
                    }
                }
            }
        }
    }
    cells
}

/// What the bed of `base` is shut in at `level` by a team of `crew`, in the order it is laid, out
/// of its [`layers`]. A weak team forgets a side: the cells of one flank, drawn from `seed`.
pub fn shell(
    base: &Base,
    layers: &[([i32; 3], u8)],
    level: Level,
    crew: Crew,
    seed: u64,
) -> Vec<([i32; 3], Stuff)> {
    let bare = if noise(seed ^ 0xB1).is_multiple_of(2) {
        1
    } else {
        -1
    };
    let most = match level {
        Level::Express => 1,
        Level::Solid => 2,
        Level::Bunker => 3,
    };
    layers
        .iter()
        .copied()
        .filter(|&(_, layer)| layer <= most)
        .filter(|&(at, _)| {
            let [a, b] = base.local(at[0], at[2]);
            !(crew.weak && a == 3 && b.signum() == bare)
        })
        .map(|(at, layer)| {
            let stuff = match (layer, level) {
                (1, _) if crew.plan.hard_heart(level) => Stuff::Copper,
                (2, _) => Stuff::Clay,
                _ => Stuff::Wool,
            };
            (at, stuff)
        })
        .collect()
}

/// Where a bot of base `t` stands to buy of the shopkeeper, or of the keeper of the `upgrades`:
/// before the counter, out of what shuts the bed in.
pub fn shop_stand(map: &MapDef, t: usize, upgrades: bool) -> [i32; 3] {
    let [x, z] = map.base(t).at(0, if upgrades { 3 } else { -3 });
    [x, SURFACE_Y + 1, z]
}

/// What a bot carries and wears.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Kit {
    pub iron: u32,
    pub gold: u32,
    pub crystals: u32,
    pub wool: u32,
    pub clay: u32,
    pub copper: u32,
    pub tnt: u32,
    pub fireballs: u32,
    pub apples: u32,
    pub eggs: u32,
    pub towers: u32,
    /// The tier of its best sword (0 the wooden one), of its armour and of its pickaxe.
    pub sword: u8,
    pub armour: u8,
    pub pickaxe: u8,
}

impl Kit {
    pub fn has(&self, (resource, price): (Resource, u32)) -> bool {
        price
            <= match resource {
                Resource::Iron => self.iron,
                Resource::Gold => self.gold,
                Resource::Crystal => self.crystals,
                Resource::Diamond => 0,
            }
    }
}

/// How much a bot wants a ware.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Want {
    /// It waits at its forge for it.
    Must,
    /// It keeps the price aside, and waits for nothing.
    Saved,
    /// Once nothing else needs the price.
    Nice,
}

/// What a bot needs its things for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Needs {
    /// The bricks of the bed's shell still to lay, by what they are of; none for a bot that does
    /// not build.
    pub wool: u32,
    pub clay: u32,
    pub copper: u32,
    /// The holes of its way, when it is to set out; none for one that stays.
    pub holes: Option<u32>,
    /// Whether the bed it goes for is shut in copper or clay, which a hand takes long to break.
    pub hard: bool,
    /// Its own bed is gone, or all of them: no more thought for tomorrow.
    pub last_stand: bool,
}

/// What a bot buys next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wish {
    pub ware: Ware,
    /// It does not go without: it waits at the forge for the price. The others it buys when it
    /// has the price.
    pub must: bool,
}

/// What a bot of `role` in a team of the plan `plan` buys next at the second `secs`, having `kit`,
/// for `needs`: the first of its list it lacks and has the price of, but in what it saves up for
/// something before it that it must have; else the first it must have, to wait for.
pub fn wish(plan: Plan, role: Role, secs: u64, kit: &Kit, needs: &Needs) -> Option<Wish> {
    use Ware::*;
    let raids = needs.holes.is_some();
    let fights = matches!(role, Role::Raider | Role::Escort | Role::Solo);
    let rush = plan == Plan::Rush;
    // alone, a rusher has the iron and the gold of one: it goes with the least
    let bare = rush && role == Role::Solo;
    let mut list: Vec<(bool, Want, Ware)> = Vec::new();
    let mut add = |lacks: bool, want: Want, ware: Ware| list.push((lacks, want, ware));
    let must = |must: bool| if must { Want::Must } else { Want::Nice };
    // the bed first
    add(kit.wool < needs.wool.min(16), Want::Must, Wool);
    if !needs.last_stand {
        add(
            kit.copper < needs.copper.min(12),
            must(role != Role::Raider && !bare),
            Copper,
        );
        add(
            kit.clay < needs.clay.min(32),
            must(role != Role::Raider && !bare),
            Clay,
        );
    }
    add(kit.sword == 0, Want::Must, StoneSword);
    if raids {
        // what a raid cannot do without
        let holes = needs.holes.unwrap_or(0);
        add(kit.pickaxe == 0, must(needs.hard || !rush), Pickaxe);
        add(kit.wool < (holes + 6).min(48), Want::Must, Wool);
        // dressed for its first raid; back from a death, it does not wait for it
        add(
            kit.armour == 0,
            must(fights && secs < 150 && !bare),
            BronzeArmour,
        );
        add(kit.tnt == 0, must(fights), Tnt);
        // a rusher's first raid is with two
        let two = rush && role == Role::Raider && secs < 120;
        add(kit.tnt < 2 && fights, must(two), Tnt);
    }
    // a fireball in the bag of whoever fights or keeps: for a bridge, a shell of wool, a foe at the
    // edge of its island. Its iron is put aside, or the wool would eat it a handful at a time
    let first = plan == Plan::Pressure && fights && secs < 130;
    let ball = match () {
        () if first || secs > 150 && raids && fights && !rush => Want::Must,
        () if secs > 75 && !needs.last_stand => Want::Saved,
        () => Want::Nice,
    };
    add(kit.fireballs == 0 && !bare, ball, Fireball);
    add(kit.armour == 0, Want::Nice, BronzeArmour);
    if plan == Plan::Siege {
        add(kit.eggs == 0 && raids, Want::Nice, BridgeEgg);
    }
    if kit.crystals > 0 {
        add(
            kit.armour < 3 && kit.crystals >= 6,
            Want::Nice,
            DiamondArmour,
        );
        add(kit.sword < 3 && kit.crystals >= 4, Want::Nice, DiamondSword);
    }
    let rich = secs > 90 || needs.last_stand;
    add(kit.armour < 2 && rich, Want::Nice, IronArmour);
    add(kit.sword < 2 && rich, Want::Nice, IronSword);
    add(kit.apples < 1 && rich, must(needs.last_stand), GoldenApple);
    add(
        kit.pickaxe < 3 && kit.pickaxe > 0 && raids,
        Want::Nice,
        Pickaxe,
    );
    add(kit.towers == 0 && needs.last_stand, Want::Nice, Tower);
    add(kit.fireballs < 2 && rich && !rush, Want::Nice, Fireball);
    add(kit.apples < 2 && rich, Want::Nice, GoldenApple);
    add(kit.tnt < 3 && raids && rich, Want::Nice, Tnt);
    add(kit.wool < 32 && fights, Want::Nice, Wool);
    let holding = crate::Holding {
        armour: kit.armour,
        pickaxe: kit.pickaxe,
        ..Default::default()
    };
    let mut saved: Vec<Resource> = Vec::new();
    let mut waits = None;
    for (_, want, ware) in list.into_iter().filter(|&(lacks, ..)| lacks) {
        let offer = ware.offer(&holding);
        if !offer.enabled || saved.contains(&offer.cost.0) {
            continue;
        }
        if kit.has(offer.cost) {
            return Some(Wish {
                ware,
                must: want == Want::Must,
            });
        }
        if want != Want::Nice {
            saved.push(offer.cost.0);
        }
        if want == Want::Must {
            waits = waits.or(Some(Wish { ware, must: true }));
        }
    }
    waits
}

/// What a cell of the map laid is to a body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Still {
    Open,
    Solid,
    /// Too tall to step onto.
    Tall,
}

/// What the cell `at` of the saved map is to a body: nothing for the flowers.
pub fn still(map: &MapDef, at: [i32; 3]) -> Still {
    build(map).name(at).map_or(Still::Open, still_of)
}

/// What a block of a saved map is to a body.
fn still_of(name: &str) -> Still {
    match name {
        "dandelion" | "poppy" | "heather" | "fern" | "tall_grass" | "ladder" => Still::Open,
        _ if name.ends_with("fence") || name.ends_with("wall") => Still::Tall,
        _ => Still::Solid,
    }
}

/// A column of the map.
pub type Column = [i32; 2];

/// What a way steps on in a column, at the height of the islands' top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Floor {
    /// An island's top, free to walk on.
    Ground,
    /// The void, to bridge.
    Hole,
    /// Something of the map stands there, or a block may not go there.
    Shut,
}

/// The ways across a map, at the height of its islands' top, for the teams in play, and what each
/// cell a body goes through is: read once from the map, a look at a time after that.
#[derive(Clone, Debug, Default)]
pub struct Ways {
    floors: Vec<Floor>,
    /// The cells of [`LEVELS`] levels from [`LOWEST`], a level after the other.
    cells: Vec<Still>,
}

/// The levels a body of the round goes through: from under the islands' top to over their roofs.
const LOWEST: i32 = SURFACE_Y - 3;
const LEVELS: i32 = 14;

const WIDTH: i32 = MAP_SIZE[0];
/// What a step costs over what is laid, over the void (a block to lay), and through a block
/// a player placed (to break), and a turn: a bridge is straight, as a player's.
const WALK: u32 = 2;
const LAY: u32 = 9;
const DIG: u32 = 14;
const TURN: u32 = 1;

impl Ways {
    /// The ways of `map` where the first `teams` bases stand, the others taken away.
    pub fn new(map: &MapDef, teams: usize) -> Self {
        let mut cells = vec![Still::Open; (WIDTH * WIDTH * LEVELS) as usize];
        for ([x, y, z], name) in build(map).all() {
            let level = y - LOWEST;
            if let (true, Some(i)) = ((0..LEVELS).contains(&level), Self::index([x, z])) {
                cells[(level * WIDTH * WIDTH) as usize + i] = still_of(name);
            }
        }
        let mut ways = Self {
            floors: Vec::new(),
            cells,
        };
        ways.floors = (0..WIDTH * WIDTH)
            .map(|i| {
                let (x, z) = (MAP_AT[0] + i % WIDTH, MAP_AT[2] + i / WIDTH);
                let free = (1..=2).all(|up| ways.still([x, SURFACE_Y + up, z]) == Still::Open);
                match ways.still([x, SURFACE_Y, z]) {
                    _ if !free => Floor::Shut,
                    Still::Solid => Floor::Ground,
                    Still::Open if !protected(map, [x, SURFACE_Y, z]) => Floor::Hole,
                    _ => Floor::Shut,
                }
            })
            .collect();
        ways.take_away(map, teams);
        ways
    }

    /// Takes the bases past the first `teams` away.
    pub fn take_away(&mut self, map: &MapDef, teams: usize) {
        for base in &map.bases()[teams.min(8)..] {
            let ([x0, _, z0], [x1, _, z1]) = base.region();
            for (x, z) in (x0..=x1).flat_map(|x| (z0..=z1).map(move |z| (x, z))) {
                let Some(i) = Self::index([x, z]).filter(|_| base.holds(x, z)) else {
                    continue;
                };
                self.floors[i] = Floor::Hole;
                for level in 0..LEVELS {
                    self.cells[(level * WIDTH * WIDTH) as usize + i] = Still::Open;
                }
            }
        }
    }

    /// What the cell `at` of the map is to a body, the bases of nobody taken away.
    pub fn still(&self, [x, y, z]: [i32; 3]) -> Still {
        let level = y - LOWEST;
        match Self::index([x, z]) {
            Some(i) if (0..LEVELS).contains(&level) => self
                .cells
                .get((level * WIDTH * WIDTH) as usize + i)
                .copied()
                .unwrap_or(Still::Open),
            // the rock under the islands, and the sky
            Some(i) if level < 0 && self.floors.get(i) == Some(&Floor::Ground) => Still::Solid,
            _ => Still::Open,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.floors.is_empty()
    }

    fn index([x, z]: Column) -> Option<usize> {
        let (i, j) = (x - MAP_AT[0], z - MAP_AT[2]);
        ((0..WIDTH).contains(&i) && (0..WIDTH).contains(&j)).then_some((j * WIDTH + i) as usize)
    }

    fn floor(&self, at: Column) -> Floor {
        Self::index(at)
            .and_then(|i| self.floors.get(i).copied())
            .unwrap_or(Floor::Shut)
    }

    /// Whether the top of an island is there to stand on.
    pub fn ground(&self, at: Column) -> bool {
        self.floor(at) == Floor::Ground
    }

    /// Whether the column is over the void, on the map as it was laid.
    pub fn hole(&self, at: Column) -> bool {
        self.floor(at) == Floor::Hole
    }

    /// The cheapest way from the column `from` to within `near` steps of `to`, one column beside
    /// the next, `from` included: over the islands and the blocks laid (`placed`), the void between
    /// to be bridged. None when there is no way.
    pub fn route(
        &self,
        from: Column,
        to: Column,
        near: i32,
        placed: impl Fn([i32; 3]) -> bool,
    ) -> Option<Vec<Column>> {
        let apart = |at: Column| (at[0] - to[0]).abs() + (at[1] - to[1]).abs();
        let start = Self::index(from)?;
        let size = self.floors.len();
        let mut cost = vec![u32::MAX; size];
        let mut back = vec![u32::MAX; size];
        let mut open = BinaryHeap::new();
        cost[start] = 0;
        open.push((Reverse(apart(from) as u32 * WALK), 0u32, from));
        while let Some((_, spent, at)) = open.pop() {
            let i = Self::index(at)?;
            if spent > cost[i] {
                continue;
            }
            if apart(at) <= near {
                let mut way = vec![at];
                let mut i = i;
                while back[i] != u32::MAX {
                    i = back[i] as usize;
                    let (x, z) = (i as i32 % WIDTH, i as i32 / WIDTH);
                    way.push([x + MAP_AT[0], z + MAP_AT[2]]);
                }
                way.reverse();
                return Some(way);
            }
            let came = (back[i] != u32::MAX).then(|| {
                let (x, z) = (back[i] as i32 % WIDTH, back[i] as i32 / WIDTH);
                [at[0] - x - MAP_AT[0], at[1] - z - MAP_AT[2]]
            });
            for step in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                let next = [at[0] + step[0], at[1] + step[1]];
                let Some(j) = Self::index(next) else {
                    continue;
                };
                let laid = |up: i32| placed([next[0], SURFACE_Y + up, next[1]]);
                let mut more = match self.floors[j] {
                    Floor::Shut => continue,
                    Floor::Ground => WALK,
                    Floor::Hole if laid(0) => WALK,
                    Floor::Hole => LAY,
                };
                more += DIG * (u32::from(laid(1)) + u32::from(laid(2)));
                if came.is_some_and(|came| came != step) {
                    more += TURN;
                }
                let total = spent + more;
                if total < cost[j] {
                    cost[j] = total;
                    back[j] = i as u32;
                    open.push((Reverse(total + apart(next) as u32 * WALK), total, next));
                }
            }
        }
        None
    }

    /// The blocks still to lay along `way`.
    pub fn holes(&self, way: &[Column], placed: impl Fn([i32; 3]) -> bool) -> u32 {
        way.iter()
            .filter(|&&[x, z]| self.hole([x, z]) && !placed([x, SURFACE_Y, z]))
            .count() as u32
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use rustcraft_minigame_kit::bot_team::{next_brick, walk, Brick, Footing};

    use super::*;
    use crate::{MAPS, TEAMS};

    #[test]
    fn some_teams_rush_and_some_do_not_in_each_full_round_and_about_a_third_over_many() {
        let (mut rushes, mut weak, mut all) = (0, 0, 0);
        for seed in 0..300 {
            let crews = deal_plans(TEAMS.len(), seed);
            let rush = crews.iter().filter(|c| c.plan == Plan::Rush).count();
            assert!(rush > 0 && rush < crews.len());
            rushes += rush;
            weak += crews.iter().filter(|c| c.weak).count();
            all += crews.len();
        }
        let part = |n: usize| n as f32 / all as f32;
        assert!((0.25..0.42).contains(&part(rushes)), "{}", part(rushes));
        assert!((0.15..0.35).contains(&part(weak)), "{}", part(weak));
    }

    /// Each team has who breaks beds and, but the lone one, who minds its own.
    #[test]
    fn a_team_of_any_size_has_a_bot_that_goes_out_and_one_that_minds_the_bed() {
        for plan in [
            Plan::Rush,
            Plan::Pressure,
            Plan::Fortress,
            Plan::Diamonds,
            Plan::Siege,
        ] {
            for bots in 1..=4 {
                let roles = plan.roles(bots);
                assert!(roles.len() >= bots);
                let has = |among: &[Role]| roles[..bots].iter().any(|r| among.contains(r));
                assert!(has(&[Role::Raider, Role::Runner, Role::Solo]), "{plan:?}");
                assert!(has(&[Role::Keeper, Role::Escort, Role::Solo]), "{plan:?}");
            }
            assert!(plan.level(0) <= plan.level(100) && plan.level(100) <= plan.level(500));
        }
    }

    fn world<'a>(
        map: &'static MapDef,
        placed: &'a HashSet<[i32; 3]>,
    ) -> impl FnMut([i32; 3]) -> Footing + 'a {
        move |at| match still(map, at) {
            Still::Solid => Footing::Solid,
            Still::Tall => Footing::Tall,
            Still::Open if placed.contains(&at) => Footing::Solid,
            Still::Open => Footing::Open,
        }
    }

    /// Every base's bunker, laid a brick at a time as the bots do: whole, and the builder then
    /// still walks to the forge, to the shop and out of its base.
    #[test]
    fn a_bunker_is_laid_whole_from_where_a_bot_stands_and_shuts_no_one_in() {
        let crew = Crew {
            plan: Plan::Fortress,
            weak: false,
        };
        for map in &MAPS {
            for t in 0..TEAMS.len() {
                let base = map.base(t);
                let blueprint: Vec<Brick> = shell(&base, &layers(map, t), Level::Bunker, crew, 0)
                    .into_iter()
                    .map(|(cell, stuff)| Brick {
                        cell,
                        stuff: stuff as u8,
                    })
                    .collect();
                let ground = |[x, z]: Column| [x, SURFACE_Y + 1, z];
                let mut placed = HashSet::new();
                let mut feet = ground(base.at(0, 0));
                while placed.len() < blueprint.len() {
                    let next = next_brick(&blueprint, feet, 500, 6, world(map, &placed), |_| true);
                    let Some((brick, stand)) = next else {
                        panic!(
                            "{} base {t}: {} of {} laid",
                            map.name,
                            placed.len(),
                            blueprint.len()
                        );
                    };
                    placed.insert(brick.cell);
                    feet = stand;
                }
                for goal in [
                    base.at(crate::FORGE_AT, 0),
                    base.at(0, -3),
                    base.at(0, 3),
                    base.at(crate::BASE_FRONT, 0),
                ] {
                    let goal = ground(goal);
                    let near = |at: [i32; 3]| {
                        (at[0] - goal[0]).abs() + (at[2] - goal[2]).abs() <= 1
                            && at[1] <= goal[1] + 1
                    };
                    assert!(
                        walk(feet, 900, world(map, &placed), |at, _| near(at)).is_some(),
                        "{} base {t}: shut out of {:?}",
                        map.name,
                        base.local(goal[0], goal[2])
                    );
                }
            }
        }
    }

    #[test]
    fn a_bot_buys_from_a_free_place_within_reach_of_each_keeper() {
        for map in &MAPS {
            for t in 0..TEAMS.len() {
                let base = map.base(t);
                for (upgrades, keeper) in [(false, base.shop_feet()), (true, base.upgrades_feet())]
                {
                    let [x, y, z] = shop_stand(map, t, upgrades);
                    assert!(still(map, [x, y, z]) == Still::Open);
                    assert!(still(map, [x, y + 1, z]) == Still::Open);
                    assert!(still(map, [x, y - 1, z]) == Still::Solid);
                    assert!(layers(map, t).iter().all(|&(at, _)| at != [x, y, z]));
                    let far = (x as f32 + 0.5 - keeper[0]).hypot(z as f32 + 0.5 - keeper[2]);
                    assert!(far < 4.0, "{far} from the keeper");
                }
            }
        }
    }

    #[test]
    fn a_way_joins_any_two_bases_and_takes_the_bridge_already_laid() {
        for map in &MAPS {
            let ways = Ways::new(map, TEAMS.len());
            for from in 0..TEAMS.len() {
                for to in (0..TEAMS.len()).filter(|&to| to != from) {
                    let (a, b) = (map.base(from).centre, map.base(to).at(3, 0));
                    let way = ways.route(a, b, 5, |_| false).expect("a way");
                    assert_eq!(way[0], a);
                    for pair in way.windows(2) {
                        let step =
                            (pair[0][0] - pair[1][0]).abs() + (pair[0][1] - pair[1][1]).abs();
                        assert_eq!(step, 1);
                    }
                    let holes = ways.holes(&way, |_| false);
                    assert!(holes > 0, "over the void");
                    // once laid, the way back costs no block
                    let laid: HashSet<[i32; 3]> =
                        way.iter().map(|&[x, z]| [x, SURFACE_Y, z]).collect();
                    let again = ways.route(a, b, 5, |c| laid.contains(&c)).unwrap();
                    assert_eq!(ways.holes(&again, |c| laid.contains(&c)), 0);
                }
            }
        }
    }

    #[test]
    fn a_way_goes_round_a_base_taken_away() {
        let map = &MAPS[0];
        let ways = Ways::new(map, 2);
        assert!(!ways.ground(map.base(4).centre));
        assert!(ways.ground(map.base(1).centre));
        let islands = map.diamond_islands();
        let way = ways.route(map.base(0).centre, islands[0], 2, |_| false);
        assert!(way.is_some(), "to the diamonds");
    }

    /// Paid out as a forge does, each bot ends with what its raid needs.
    #[test]
    fn a_raider_gets_its_tnt_and_the_blocks_of_its_way_and_never_buys_for_ever() {
        for plan in [Plan::Rush, Plan::Fortress, Plan::Siege] {
            let mut kit = Kit::default();
            let needs = Needs {
                holes: Some(12),
                hard: true,
                ..Needs::default()
            };
            let mut bought = 0;
            for secs in 0..400 {
                kit.iron += 1;
                kit.gold += u32::from(secs % 8 == 0);
                while let Some(wish) = wish(plan, Role::Raider, secs, &kit, &needs) {
                    let holding = crate::Holding {
                        armour: kit.armour,
                        pickaxe: kit.pickaxe,
                        ..Default::default()
                    };
                    let offer = wish.ware.offer(&holding);
                    if !kit.has(offer.cost) {
                        assert!(wish.must);
                        break;
                    }
                    match offer.cost.0 {
                        Resource::Iron => kit.iron -= offer.cost.1,
                        _ => kit.gold -= offer.cost.1,
                    }
                    match wish.ware {
                        Ware::Wool => kit.wool += offer.count,
                        Ware::Tnt => kit.tnt += 1,
                        Ware::Fireball => kit.fireballs += 1,
                        Ware::Pickaxe => kit.pickaxe += 1,
                        Ware::StoneSword => kit.sword = 1,
                        Ware::IronSword => kit.sword = 2,
                        Ware::BronzeArmour => kit.armour = 1,
                        Ware::IronArmour => kit.armour = 2,
                        Ware::GoldenApple => kit.apples += 1,
                        other => panic!("{other:?}"),
                    }
                    bought += 1;
                    assert!(bought < 100, "it buys without end"); // hygiene: a bound on a loop
                }
            }
            assert!(
                kit.tnt >= 2 && kit.wool > 12 && kit.pickaxe > 0,
                "{plan:?} {kit:?}"
            );
        }
    }

    /// A team with a person in it is left the time to cover its bed, and is not everyone's prey.
    #[test]
    fn a_person_is_spared_the_early_raids_and_the_crowds_the_more_so_the_easier() {
        use Ease::*;
        for seed in 0..50 {
            let teams = |ease: Ease, secs| {
                let mut on = 0;
                while on < 7 && ease.may_raid(secs, on, seed) {
                    on += 1;
                }
                on
            };
            for ease in [Relaxed, Normal] {
                assert_eq!(teams(ease, Plan::Rush.sets_out()), 0, "{ease:?}");
                assert!(teams(ease, 300) > 0, "{ease:?}: never raided at all");
            }
            assert_eq!(teams(Relaxed, 300), 1);
            assert!(teams(Relaxed, 300) <= teams(Normal, 300));
            assert!(teams(Normal, 300) < teams(Tough, 300));
            assert!(teams(Tough, 0) > 0);
        }
        let drawn = |most| (0..50).any(|seed| Normal.most_raids(seed) == Some(most));
        assert!(drawn(1) && drawn(2), "it varies from a team to another");
    }

    /// The first need it cannot pay is what a bot waits at its forge for.
    #[test]
    fn a_rusher_alone_waits_for_less_than_the_raider_of_a_team() {
        let kit = Kit {
            wool: 32,
            sword: 1,
            pickaxe: 1,
            tnt: 1,
            ..Kit::default()
        };
        let needs = Needs {
            clay: 18,
            holes: Some(12),
            ..Needs::default()
        };
        let waits = |role| wish(Plan::Rush, role, 80, &kit, &needs).is_some_and(|w| w.must);
        assert!(waits(Role::Raider), "it goes with one TNT and no armour");
        assert!(!waits(Role::Solo), "it waits at its forge, its raid ready");
    }

    #[test]
    fn each_upgrade_of_a_plan_is_asked_once_a_level() {
        for plan in [Plan::Rush, Plan::Fortress, Plan::Diamonds, Plan::Siege] {
            let (mut up, mut traps, mut bought) = (Upgrades::default(), 0, 0);
            while let Some(ware) = plan.upgrade(up, traps) {
                match ware {
                    Ware::Forge => up.forge += 1,
                    Ware::Protection => up.protection += 1,
                    Ware::Haste => up.haste += 1,
                    Ware::Sharpness => up.sharpness = true,
                    Ware::HealPool => up.heal_pool = true,
                    _ => traps += 1,
                }
                bought += 1;
                assert!(bought <= plan.upgrades().len());
            }
            assert!(bought > 0);
        }
    }
}
