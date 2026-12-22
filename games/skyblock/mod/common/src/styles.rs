//! How a bot of Skyblock runs its island: one of three styles, from its taste. A **miner** climbs
//! the Forge and shows off its blocks, a **farmer** tills a field and blows the Fertile winds on
//! it, a **builder** smelts its cobblestone into stone, widens its island with it and walls a
//! hut. All of this is a choice: what to buy (`purchase`), which challenges to save for
//! (`Style::pursues`), what to do on a plot (`chore`). The gameplay (`bots`) carries it out.

use crate::challenges::{Challenge, Goal};
use crate::shop::{Upgrades, Ware, EXPANSION_COSTS, FORGE_COSTS, WINDS_COSTS};
use crate::timeline::HALF_FORGE;
use crate::{Island, SURFACE_Y};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Miner,
    Farmer,
    Builder,
}

impl Style {
    pub const ALL: [Style; 3] = [Style::Miner, Style::Farmer, Style::Builder];

    /// The style of a taste between 0 and 1.
    pub fn of(taste: f32) -> Style {
        let i = (taste.clamp(0.0, 1.0) * Style::ALL.len() as f32) as usize;
        Style::ALL[i.min(Style::ALL.len() - 1)]
    }

    /// Whether it saves the items of the challenge `c` rather than sell them. It delivers any
    /// other it happens to hold the items for.
    pub fn pursues(self, c: &Challenge) -> bool {
        let Goal::Deliver(item, _) = c.goal else {
            return false;
        };
        match item {
            "cobblestone" => true,
            "rye" | "rye_bread" | "carrot" | "potato" => self == Style::Farmer,
            "diamond" | "gold_ingot" | "tin_ingot" => self == Style::Miner,
            _ => self != Style::Farmer,
        }
    }

    /// The blocks it widens its island with, the first it holds first.
    pub fn fillers(self) -> &'static [&'static str] {
        match self {
            Style::Builder => &["stone", "dirt", "cobblestone"],
            _ => &["dirt", "cobblestone"],
        }
    }
}

/// What a bot weighs before it spends.
#[derive(Clone, Copy, Debug)]
pub struct Purse {
    pub coins: u32,
    pub up: Upgrades,
    /// Whether its island fills its zone.
    pub full: bool,
    /// Whether the travelling merchant is there, and whether he comes soon.
    pub traveller: bool,
    pub traveller_soon: bool,
    /// The place of its pickaxe among `bots::PICKAXES`, the best first.
    pub pickaxe: usize,
    pub animals: u32,
    /// Whether it holds or grows something to sow.
    pub seeds: bool,
    /// The seconds left to the round.
    pub left: u64,
}

/// The seconds from the end at which a bot turns its coins into blocks of the showcase, and those
/// it needs to lay one.
const LAST_SPENDING: u64 = 100;
const LAY_SECS: u64 = 12;
/// The seconds left past which a miner saves for the diamond block.
const SAVE_FOR_DIAMOND: u64 = 180;

/// The offer a bot buys now, none while it saves.
pub fn purchase(style: Style, p: &Purse) -> Option<u32> {
    let pays = |cost: u32| p.coins >= cost;
    if p.left < LAY_SECS {
        return None;
    }
    if p.left < LAST_SPENDING {
        return showcase(p.coins);
    }
    let forge = FORGE_COSTS.get(p.up.forge as usize).copied();
    if p.traveller {
        if forge.is_some_and(|cost| pays(cost.div_ceil(2))) {
            return Some(HALF_FORGE);
        }
        // from the second tier, the ores ask for a better pickaxe
        if p.up.forge >= 2 && p.pickaxe > 1 && pays(10) {
            return Some(72);
        }
        if style == Style::Miner && p.up.forge >= 3 && p.pickaxe > 0 && pays(24) {
            return Some(71);
        }
    }
    if style == Style::Farmer && !p.seeds {
        return pays(1).then(|| Ware::RyeSeeds.id());
    }
    match wish(style, p) {
        // half price in a moment: it waits
        Some(Ware::Forge) if p.traveller_soon => None,
        Some(ware) => pays(price(ware, &p.up)?).then(|| ware.id()),
        None if style == Style::Miner && p.left > SAVE_FOR_DIAMOND => {
            pays(price(Ware::DiamondBlock, &p.up)?).then(|| Ware::DiamondBlock.id())
        }
        None => showcase(p.coins),
    }
}

/// The dearest block of the showcase `coins` pay.
fn showcase(coins: u32) -> Option<u32> {
    [Ware::DiamondBlock, Ware::GoldBlock, Ware::IronBlock]
        .into_iter()
        .find(|w| w.purchase().is_some_and(|(_, _, cost)| coins >= cost))
        .map(Ware::id)
}

/// The coins of a ware for an island at `up`, none past the top of an upgrade.
fn price(ware: Ware, up: &Upgrades) -> Option<u32> {
    match ware {
        Ware::Forge => FORGE_COSTS.get(up.forge as usize).copied(),
        Ware::Expansion => EXPANSION_COSTS.get(up.expansion as usize).copied(),
        Ware::Winds => WINDS_COSTS.get(up.winds as usize).copied(),
        _ => ware.purchase().map(|(_, _, cost)| cost),
    }
}

/// What a style saves for next: the first step of its plan its island has not taken.
fn wish(style: Style, p: &Purse) -> Option<Ware> {
    use Ware::{Chicken, Expansion, Forge, Winds};
    let up = &p.up;
    let plan: &[(Ware, u8)] = match style {
        Style::Miner => &[(Forge, 3), (Expansion, 1), (Forge, 4)],
        Style::Farmer => &[
            (Winds, 1),
            (Forge, 1),
            (Chicken, 2),
            (Winds, 2),
            (Forge, 2),
            (Expansion, 1),
        ],
        Style::Builder => &[
            (Forge, 1),
            (Expansion, 1),
            (Forge, 2),
            (Expansion, 2),
            (Forge, 3),
        ],
    };
    // whatever its style, a full island widens
    if p.full && price(Expansion, up).is_some() {
        return Some(Expansion);
    }
    plan.iter()
        .find(|&&(ware, level)| {
            let has = match ware {
                Forge => up.forge,
                Expansion => up.expansion,
                Winds => up.winds,
                _ => p.animals.min(u32::from(u8::MAX)) as u8,
            };
            has < level
        })
        .map(|&(ware, _)| ware)
}

/// What stands on a plot of a field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plot {
    /// Grass or dirt under air.
    Grass,
    /// Tilled, nothing sown.
    Tilled,
    Growing,
    Ripe,
    /// Anything else: left alone.
    Other,
}

/// What a farmer does on a plot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chore {
    Till,
    Sow,
    /// Compost given to a crop.
    Feed,
    Reap,
}

/// The chore of a plot, for a farmer with or without a hoe, seeds and compost.
pub fn chore(plot: Plot, hoe: bool, seeds: bool, compost: bool) -> Option<Chore> {
    match plot {
        Plot::Ripe => Some(Chore::Reap),
        Plot::Tilled if seeds => Some(Chore::Sow),
        Plot::Growing if compost => Some(Chore::Feed),
        Plot::Grass if hoe && seeds => Some(Chore::Till),
        _ => None,
    }
}

/// The field, on the grass of the island, and the cell beside each plot it is worked from.
const FIELD: [([i32; 2], [i32; 2]); 7] = [
    ([1, -1], [1, -2]),
    ([2, -1], [2, -2]),
    ([3, -1], [3, -2]),
    ([4, -1], [4, -2]),
    ([5, 0], [5, -1]),
    ([0, 3], [-1, 3]),
    ([0, 5], [-1, 5]),
];
/// Where the blocks of the showcase stand, two high, along the edges of the island.
const SHOWCASE: [([i32; 2], [i32; 2]); 6] = [
    ([-5, 0], [-4, 0]),
    ([-5, 1], [-4, 1]),
    ([-5, -1], [-4, -1]),
    ([1, -5], [1, -4]),
    ([2, -5], [2, -4]),
    ([0, -5], [0, -4]),
];
/// The middle of the hut of a builder, in the notch of the L its widening fills first, and how
/// far its walls are.
const HUT: [i32; 2] = [4, 4];
const HUT_HALF: i32 = 2;
/// The top blocks a bot walks over to pick up the stars that fell, in turn.
const SWEEP: [[i32; 2]; 10] = [
    [-1, -1],
    [1, -2],
    [4, -2],
    [5, -4],
    [1, -4],
    [-1, -5],
    [-4, 0],
    [-1, 1],
    [-1, 5],
    [0, 3],
];

impl Island {
    /// The cells over the plots of the field, each with the top block it is worked from.
    pub fn field(&self) -> Vec<([i32; 3], [i32; 3])> {
        FIELD.iter().map(|&s| self.raised(s, 1)).collect()
    }

    /// The cells of the showcase, the lower ones first, each with the top block it is laid from.
    pub fn showcase(&self) -> Vec<([i32; 3], [i32; 3])> {
        (1..=2)
            .flat_map(|up| SHOWCASE.iter().map(move |&s| self.raised(s, up)))
            .collect()
    }

    /// The cells of the walls of a builder's hut, two high, a doorway left toward the island,
    /// each with the top block inside it is laid from: the corners of a level first, which the
    /// walls beside them would hide.
    pub fn hut(&self) -> Vec<([i32; 3], [i32; 3])> {
        let mut ring = Vec::new();
        for a in -HUT_HALF..=HUT_HALF {
            for b in -HUT_HALF..=HUT_HALF {
                let wall = a.abs() == HUT_HALF || b.abs() == HUT_HALF;
                let door = [a, b] == [-HUT_HALF, 0];
                if wall && !door {
                    ring.push([a, b]);
                }
            }
        }
        ring.sort_by_key(|[a, b]| a.abs() + b.abs() != 2 * HUT_HALF);
        (1..=2)
            .flat_map(|up| ring.iter().map(move |&at| (at, up)))
            .map(|([a, b], up)| {
                let inner = |v: i32| v.clamp(1 - HUT_HALF, HUT_HALF - 1);
                self.raised(
                    (
                        [HUT[0] + a, HUT[1] + b],
                        [HUT[0] + inner(a), HUT[1] + inner(b)],
                    ),
                    up,
                )
            })
            .collect()
    }

    /// The top blocks walked over in turn to pick up the stars.
    pub fn sweep(&self) -> Vec<[i32; 3]> {
        SWEEP
            .iter()
            .map(|&[a, b]| {
                let [x, z] = self.at(a, b);
                [x, SURFACE_Y, z]
            })
            .collect()
    }

    /// The cell `up` over a top block, and the top block it is worked from.
    fn raised(&self, ([a, b], [sa, sb]): ([i32; 2], [i32; 2]), up: i32) -> ([i32; 3], [i32; 3]) {
        let [x, z] = self.at(a, b);
        let [sx, sz] = self.at(sa, sb);
        ([x, SURFACE_Y + up, z], [sx, SURFACE_Y, sz])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{island_of, points, GRASS, TEAMS};

    fn block_at([x, y, z]: [i32; 3]) -> Option<&'static str> {
        crate::cell(x, y, z)
    }

    fn purse(coins: u32) -> Purse {
        Purse {
            coins,
            up: Upgrades::default(),
            full: false,
            traveller: false,
            traveller_soon: false,
            pickaxe: 2,
            animals: 0,
            seeds: true,
            left: 600,
        }
    }

    /// What a style buys over a round with coins to spare, one offer after the other.
    fn bought(style: Style, mut p: Purse) -> Vec<Ware> {
        let mut all = Vec::new();
        for _ in 0..12 {
            let Some(ware) = purchase(style, &p).and_then(Ware::of) else {
                break;
            };
            match ware {
                Ware::Forge => p.up.forge += 1,
                Ware::Expansion => p.up.expansion += 1,
                Ware::Winds => p.up.winds += 1,
                Ware::Chicken => p.animals += 1,
                _ => {}
            }
            all.push(ware);
        }
        all
    }

    #[test]
    fn each_style_climbs_its_own_way_and_ends_on_the_showcase() {
        let of = |style| bought(style, purse(10_000));
        assert_eq!(of(Style::Miner)[0], Ware::Forge);
        assert_eq!(of(Style::Farmer)[0], Ware::Winds);
        assert!(of(Style::Farmer).contains(&Ware::Chicken));
        assert!(!of(Style::Builder).contains(&Ware::Winds));
        for style in Style::ALL {
            let last = *of(style).last().unwrap();
            let (block, ..) = last.purchase().unwrap();
            assert!(points(block) > 10, "{style:?} ends with {last:?}");
        }
        let styles: Vec<Style> = [0.0, 0.5, 1.0].map(Style::of).to_vec();
        assert_eq!(styles, Style::ALL);
    }

    #[test]
    fn it_never_buys_what_it_cannot_pay_nor_what_it_could_not_lay() {
        for style in Style::ALL {
            for left in [0, 5, 60, 600] {
                assert_eq!(purchase(style, &Purse { left, ..purse(0) }), None);
            }
            assert_eq!(
                purchase(
                    style,
                    &Purse {
                        left: 5,
                        ..purse(500)
                    }
                ),
                None
            );
            // the coins left at the end go to blocks worth points
            let end = purchase(
                style,
                &Purse {
                    left: 60,
                    ..purse(500)
                },
            );
            assert_eq!(end, Some(Ware::DiamondBlock.id()));
        }
    }

    #[test]
    fn it_waits_for_the_half_price_forge_and_takes_it() {
        let soon = Purse {
            traveller_soon: true,
            ..purse(8)
        };
        assert_eq!(purchase(Style::Miner, &soon), None);
        let there = Purse {
            traveller: true,
            ..purse(FORGE_COSTS[0].div_ceil(2))
        };
        assert_eq!(purchase(Style::Miner, &there), Some(HALF_FORGE));
    }

    #[test]
    fn a_plot_goes_from_grass_to_its_harvest_and_is_sown_again() {
        assert_eq!(chore(Plot::Grass, true, true, false), Some(Chore::Till));
        assert_eq!(chore(Plot::Tilled, true, true, false), Some(Chore::Sow));
        assert_eq!(chore(Plot::Growing, true, true, false), None);
        assert_eq!(chore(Plot::Growing, true, true, true), Some(Chore::Feed));
        assert_eq!(chore(Plot::Ripe, false, false, false), Some(Chore::Reap));
        // no hole tilled for nothing
        assert_eq!(chore(Plot::Grass, true, false, false), None);
        assert_eq!(chore(Plot::Other, true, true, true), None);
    }

    #[test]
    fn the_field_the_showcase_and_the_sweep_stand_on_free_grass_apart() {
        for t in 0..TEAMS.len() {
            let island = island_of(t);
            let free = |[x, y, z]: [i32; 3]| (1..=2).all(|up| block_at([x, y + up, z]).is_none());
            let mut taken: Vec<[i32; 3]> = island
                .sapling_spots()
                .into_iter()
                .chain([island.furnace_spot()])
                .map(|(cell, _)| cell)
                .collect();
            for (cell, stand) in island.field().into_iter().chain(island.showcase()) {
                assert!(!taken.contains(&cell), "{t}: {cell:?} twice");
                taken.push(cell);
                let [x, _, z] = cell;
                assert!(block_at([x, SURFACE_Y, z]).is_some(), "{t}: {cell:?}");
                assert_eq!(block_at(cell), None);
                assert!(island.in_zone(cell, 0));
                assert!(block_at(stand).is_some() && free(stand), "{t}: {stand:?}");
            }
            // a hoe tills no wool of the island's edge
            for ([x, _, z], _) in island.field() {
                assert_eq!(block_at([x, SURFACE_Y, z]), Some(GRASS), "{t}: {x} {z}");
            }
            for at in island.sweep() {
                assert!(block_at(at).is_some() && free(at), "{t}: {at:?}");
            }
        }
    }

    #[test]
    fn a_hut_stands_on_cells_the_widening_fills_with_a_way_in() {
        for t in 0..TEAMS.len() {
            let island = island_of(t);
            let widened: Vec<[i32; 3]> =
                island.widen_cells(0).into_iter().map(|(c, _)| c).collect();
            let hut = island.hut();
            let ground = |[x, _, z]: [i32; 3]| [x, SURFACE_Y, z];
            for (i, &(cell, stand)) in hut.iter().enumerate() {
                assert!(island.in_zone(cell, 0));
                assert!(widened.contains(&ground(cell)) && widened.contains(&stand));
                assert!(hut.iter().all(|&(c, _)| ground(c) != stand));
                // laid on the ground, or on the wall laid before
                let [x, y, z] = cell;
                let under = [x, y - 1, z];
                let held = under == ground(cell) || hut[..i].iter().any(|(c, _)| *c == under);
                assert!(held, "{cell:?}");
            }
            // two cells of the ring are missing at one place: the doorway
            let ring = 8 * HUT_HALF as usize;
            assert_eq!(hut.len(), 2 * (ring - 1));
        }
    }
}
