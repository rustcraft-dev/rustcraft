//! The rare wonders of the seas of the Atlas that shape the sea floor (lot L17 of the Living Sea,
//! `docs/rfcs/living-sea.md`): the blue holes, round shafts sunk into the shallow warm shelf,
//! ringed with coral, and the barrier reefs, long walls of coral along the warm coasts with a
//! lagoon behind them. The other wonders (the drowned towns, the ship graveyards, the sargasso
//! seas) are built by the server on the sea floor as it is.
//!
//! As the seamounts are, each is decided by the hash of a square of the map, `BLUE_HOLE_CELL` or
//! `BARRIER_REEF_CELL` blocks wide, which holds one at most, wholly inside it: the square tries a
//! few places and keeps the first whose climate suits it. A column reads the wonder of its own
//! square only.

use std::cell::RefCell;

use bevy::math::IVec2;

use super::coast::{square_hash, unit};
use super::{
    lerp, smoothstep, splitmix64, ClimatePoint, Fractal, SeaRelief, Seabed, Spot, TerrainNoises,
    BOUNDS_SEA, COAST, SEA_LEVEL,
};

/// A blue hole may sink in each square of `BLUE_HOLE_CELL` blocks, by `BLUE_HOLE_CHANCE`, at the
/// first of `BLUE_HOLE_TRIES` places on the shelf of a warm sea (over `BLUE_HOLE_WARM`), within
/// `BLUE_HOLE_SHELF` under the coast in continentalness, where the shelf lies between
/// `BLUE_HOLE_DEPTH` blocks deep, as it does all around it.
pub const BLUE_HOLE_CELL: i32 = 2048;
const BLUE_HOLE_CHANCE: f64 = 0.7;
const BLUE_HOLE_TRIES: u64 = 240;
const BLUE_HOLE_WARM: f64 = 0.15;
const BLUE_HOLE_SHELF: (f64, f64) = (0.02, 0.16);
const BLUE_HOLE_DEPTH: (i32, i32) = (3, 14);
/// Its shaft is between `BLUE_HOLE_RADIUS` blocks wide, ragged by `BLUE_HOLE_RAGGED` of it, its
/// floor between `BLUE_HOLE_FLOOR` high, a bowl rising by `BLUE_HOLE_BOWL` toward its walls; a
/// rim of coral `BLUE_HOLE_RIM` blocks wide rings it, `BLUE_HOLE_RIM_DEPTH` under the sea.
const BLUE_HOLE_RADIUS: (f64, f64) = (12.0, 20.0);
const BLUE_HOLE_RAGGED: f64 = 0.12;
const BLUE_HOLE_FLOOR: (f64, f64) = (-22.0, -8.0);
const BLUE_HOLE_BOWL: f64 = 10.0;
const BLUE_HOLE_RIM: f64 = 6.0;
const BLUE_HOLE_RIM_DEPTH: (f64, f64) = (1.6, 3.5);
/// The shelf is looked at this far around the rim, on `BLUE_HOLE_SEA_SAMPLES` points.
const BLUE_HOLE_SEA_AROUND: f64 = 12.0;
const BLUE_HOLE_SEA_SAMPLES: usize = 12;

/// A barrier reef may stand in each square of `BARRIER_REEF_CELL` blocks, by
/// `BARRIER_REEF_CHANCE`, around the first of `BARRIER_REEF_TRIES` places on the shelf of a warm
/// sea (over `BARRIER_REEF_WARM`), between `BARRIER_REEF_SHELF` under the coast: it runs along
/// the coast within between `BARRIER_REEF_REACH` blocks of that place, so it is twice that long,
/// sinking toward its ends from `BARRIER_REEF_ENDS` of the way.
pub const BARRIER_REEF_CELL: i32 = 2048;
const BARRIER_REEF_CHANCE: f64 = 0.75;
const BARRIER_REEF_TRIES: u64 = 12;
const BARRIER_REEF_WARM: f64 = 0.25;
const BARRIER_REEF_SHELF: (f64, f64) = (0.04, 0.16);
const BARRIER_REEF_REACH: (f64, f64) = (300.0, 460.0);
const BARRIER_REEF_ENDS: f64 = 0.7;
/// Its crest runs at `BARRIER_REEF_AT` of the width of the shelf from the coast, between
/// `BARRIER_REEF_OUT` blocks out, wandering by `BARRIER_REEF_WANDER` along a noise of
/// `BARRIER_REEF_WANDER_WAVELENGTH`; between `BARRIER_REEF_CREST` blocks wide, its top between
/// `BARRIER_REEF_TOP` under the sea, awash in places; its face falls `BARRIER_REEF_FORE` a block
/// toward the open sea, its back `BARRIER_REEF_BACK` a block into a lagoon at most
/// `BARRIER_REEF_LAGOON` deep. Passes cut it where a noise of `BARRIER_REEF_PASSES_WAVELENGTH`
/// passes `BARRIER_REEF_PASSES`, as deep as `BARRIER_REEF_PASS_DEPTH`.
const BARRIER_REEF_AT: f64 = 0.7;
const BARRIER_REEF_OUT: (f64, f64) = (70.0, 240.0);
const BARRIER_REEF_WANDER: f64 = 16.0;
const BARRIER_REEF_WANDER_WAVELENGTH: f64 = 260.0;
const BARRIER_REEF_CREST: (f64, f64) = (5.0, 14.0);
const BARRIER_REEF_TOP: (f64, f64) = (0.6, 2.8);
const BARRIER_REEF_FORE: f64 = 1.4;
const BARRIER_REEF_BACK: f64 = 0.55;
const BARRIER_REEF_LAGOON: f64 = 9.0;
const BARRIER_REEF_PASSES_WAVELENGTH: f64 = 150.0;
const BARRIER_REEF_PASSES: (f64, f64) = (0.42, 0.58);
const BARRIER_REEF_PASS_DEPTH: f64 = 8.0;

const SALT_BLUE_HOLES: u64 = 61;
const SALT_BARRIER_REEFS: u64 = 62;
const SALT_REEF_WANDER: u64 = 63;
const SALT_REEF_PASSES: u64 = 64;
const SALT_REEF_CREST: u64 = 65;

/// The noises of the wonders of the sea floor.
pub(super) struct WonderNoises {
    wander: Fractal,
    passes: Fractal,
    crest: Fractal,
}

impl WonderNoises {
    pub(super) fn new(seed: u32) -> Self {
        Self {
            wander: Fractal::new(seed, SALT_REEF_WANDER, 2, BARRIER_REEF_WANDER_WAVELENGTH),
            passes: Fractal::new(seed, SALT_REEF_PASSES, 2, BARRIER_REEF_PASSES_WAVELENGTH),
            crest: Fractal::new(
                seed,
                SALT_REEF_CREST,
                2,
                BARRIER_REEF_PASSES_WAVELENGTH / 2.0,
            ),
        }
    }
}

/// A blue hole (`TerrainNoises::blue_hole_of`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlueHole {
    pub middle: (f64, f64),
    pub radius: f64,
    /// The height of the middle of its floor.
    pub floor: f64,
    /// How deep its rim lies under the sea.
    rim: f64,
}

/// A barrier reef (`TerrainNoises::barrier_reef_of`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BarrierReef {
    /// The place on the shelf it runs past, the middle of its length.
    pub anchor: (f64, f64),
    /// How far from its anchor it reaches along the coast.
    pub reach: f64,
}

/// The sites of a kind of wonder a thread read last, by terrain and square: one for every square of
/// a block of 4x4 squares, so that those of its neighbours never take a column's place.
type KeptSites<T> = RefCell<[(u64, i32, i32, Option<T>); 16]>;

thread_local! {
    static BLUE_HOLES: KeptSites<BlueHole> = const { RefCell::new([(u64::MAX, 0, 0, None); 16]) };
    static BARRIER_REEFS: KeptSites<BarrierReef> =
        const { RefCell::new([(u64::MAX, 0, 0, None); 16]) };
}

thread_local! {
    /// Whether the thread is looking for a blue hole, reading the shelf as it is without them.
    static FINDING_HOLES: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// What `read` gives of the shelf without the blue holes, which it may read to find one.
fn without_holes<T>(read: impl FnOnce() -> T) -> T {
    let before = FINDING_HOLES.with(|finding| finding.replace(true));
    let value = read();
    FINDING_HOLES.with(|finding| finding.set(before));
    value
}

impl TerrainNoises {
    /// The site of a wonder in the square `(cx, cz)`, kept in `kept` for the next columns, or found
    /// by `find`.
    fn kept_site<T: Copy>(
        &self,
        kept: &'static std::thread::LocalKey<KeptSites<T>>,
        cx: i32,
        cz: i32,
        find: impl FnOnce() -> Option<T>,
    ) -> Option<T> {
        let slot = (cx.rem_euclid(4) as usize) << 2 | cz.rem_euclid(4) as usize;
        let found = kept.with_borrow(|kept| {
            let (number, x, z, site) = kept[slot];
            (number == self.number && x == cx && z == cz).then_some(site)
        });
        found.unwrap_or_else(|| {
            let site = find();
            kept.with_borrow_mut(|kept| kept[slot] = (self.number, cx, cz, site));
            site
        })
    }

    /// The `attempt`th place the square `(cx, cz)` of `cell` blocks tries, `margin` blocks at
    /// least inside it, by `hash`.
    fn wonder_place(
        hash: u64,
        (cx, cz): (i32, i32),
        cell: i32,
        margin: f64,
        attempt: u64,
    ) -> (f64, f64) {
        let bits = splitmix64(hash ^ attempt.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let free = f64::from(cell) - 2.0 * margin;
        (
            f64::from(cx * cell) + margin + free * unit(bits, 0),
            f64::from(cz * cell) + margin + free * unit(bits, 16),
        )
    }

    /// Whether the area within `reach` blocks of `middle` lies on one sheet of a round world,
    /// away from the Bounds; always on flat land.
    fn wonder_fits(&self, middle: (f64, f64), reach: f64) -> bool {
        self.land.as_ref().is_none_or(|land| {
            let low = IVec2::new((middle.0 - reach) as i32, (middle.1 - reach) as i32);
            let high = IVec2::new((middle.0 + reach) as i32, (middle.1 + reach) as i32);
            let gap = land.corner_gap(middle.0 as f32, middle.1 as f32).0;
            land.keeps(low, high) && f64::from(gap) > BOUNDS_SEA.1 + reach
        })
    }

    /// The blue hole of the square of `BLUE_HOLE_CELL` blocks `cell`, if one sinks there.
    pub fn blue_hole_of(&self, cell: IVec2) -> Option<BlueHole> {
        let (cx, cz) = (cell.x, cell.y);
        self.kept_site(&BLUE_HOLES, cx, cz, || self.find_blue_hole(cx, cz))
    }

    fn find_blue_hole(&self, cx: i32, cz: i32) -> Option<BlueHole> {
        self.sea.as_ref()?;
        let hash = square_hash(self.seed, SALT_BLUE_HOLES, cx, cz);
        if unit(hash, 0) >= BLUE_HOLE_CHANCE {
            return None;
        }
        let more = splitmix64(hash);
        let radius = lerp(BLUE_HOLE_RADIUS.0, BLUE_HOLE_RADIUS.1, unit(more, 0));
        let around = radius * (1.0 + BLUE_HOLE_RAGGED) + BLUE_HOLE_RIM + BLUE_HOLE_SEA_AROUND;
        let margin = around + 64.0;
        (0..BLUE_HOLE_TRIES).find_map(|attempt| {
            let middle = Self::wonder_place(hash, (cx, cz), BLUE_HOLE_CELL, margin, attempt);
            let climate = self.climate(middle.0, middle.1);
            let under = COAST - climate.continentalness;
            let shelf = |(x, z): (f64, f64)| {
                let shape = self.column_shape(x as i32, z as i32);
                let depth = SEA_LEVEL - shape.height;
                shape.seabed == Some(Seabed::Shelf)
                    && (BLUE_HOLE_DEPTH.0..=BLUE_HOLE_DEPTH.1).contains(&depth)
            };
            let suits = climate.temperature > BLUE_HOLE_WARM
                && (BLUE_HOLE_SHELF.0..BLUE_HOLE_SHELF.1).contains(&under)
                && self.wonder_fits(middle, margin)
                && without_holes(|| {
                    shelf(middle)
                        && (0..BLUE_HOLE_SEA_SAMPLES).all(|k| {
                            let angle =
                                std::f64::consts::TAU * k as f64 / BLUE_HOLE_SEA_SAMPLES as f64;
                            shelf((
                                middle.0 + around * angle.cos(),
                                middle.1 + around * angle.sin(),
                            ))
                        })
                });
            suits.then(|| BlueHole {
                middle,
                radius,
                floor: lerp(BLUE_HOLE_FLOOR.0, BLUE_HOLE_FLOOR.1, unit(more, 16)),
                rim: lerp(BLUE_HOLE_RIM_DEPTH.0, BLUE_HOLE_RIM_DEPTH.1, unit(more, 32)),
            })
        })
    }

    /// The barrier reef of the square of `BARRIER_REEF_CELL` blocks `cell`, if one stands there.
    pub fn barrier_reef_of(&self, cell: IVec2) -> Option<BarrierReef> {
        let (cx, cz) = (cell.x, cell.y);
        self.kept_site(&BARRIER_REEFS, cx, cz, || self.find_barrier_reef(cx, cz))
    }

    fn find_barrier_reef(&self, cx: i32, cz: i32) -> Option<BarrierReef> {
        self.sea.as_ref()?;
        let hash = square_hash(self.seed, SALT_BARRIER_REEFS, cx, cz);
        if unit(hash, 0) >= BARRIER_REEF_CHANCE {
            return None;
        }
        let more = splitmix64(hash);
        let reach = lerp(BARRIER_REEF_REACH.0, BARRIER_REEF_REACH.1, unit(more, 0));
        (0..BARRIER_REEF_TRIES).find_map(|attempt| {
            let anchor = Self::wonder_place(hash, (cx, cz), BARRIER_REEF_CELL, reach, attempt);
            let climate = self.climate(anchor.0, anchor.1);
            let under = COAST - climate.continentalness;
            let suits = climate.temperature > BARRIER_REEF_WARM
                && (BARRIER_REEF_SHELF.0..BARRIER_REEF_SHELF.1).contains(&under)
                && self.wonder_fits(anchor, reach);
            suits.then_some(BarrierReef { anchor, reach })
        })
    }

    /// The sea floor at `floor`, of the part `seabed`, of the column `(x, z)` read at `spot`,
    /// shaped by the wonder it lies in, if any: `under` the coast in continentalness, `out`
    /// blocks from the coast, on a shelf whose edge lies at `edge` under the coast.
    pub(super) fn sea_wonders(
        &self,
        relief: &SeaRelief,
        (x, z): (i32, i32),
        spot: Spot,
        climate: &ClimatePoint,
        (under, out, edge): (f64, Option<f64>, f64),
        floor: f64,
        seabed: Seabed,
    ) -> (f64, Seabed) {
        // the wonders keep to the shelf of the warm seas, which the climate of a column tells
        // within a little of the climate of the place its wonder was found by
        let warm = BLUE_HOLE_WARM.min(BARRIER_REEF_WARM) - 0.08;
        if climate.temperature < warm || !(0.0..edge + 0.04).contains(&under) {
            return (floor, seabed);
        }
        let column = (f64::from(x) + 0.5, f64::from(z) + 0.5);
        let mut shaped = (floor, seabed);
        let reef_cell = IVec2::new(x, z).div_euclid(IVec2::splat(BARRIER_REEF_CELL));
        if let (Some(reef), Some(out)) = (self.barrier_reef_of(reef_cell), out) {
            shaped = barrier_reef(
                &relief.wonders,
                &reef,
                column,
                spot,
                (under, out, edge),
                shaped,
            );
        }
        let hole_cell = IVec2::new(x, z).div_euclid(IVec2::splat(BLUE_HOLE_CELL));
        let finding = FINDING_HOLES.with(std::cell::Cell::get);
        if let Some(hole) = (!finding).then(|| self.blue_hole_of(hole_cell)).flatten() {
            let ragged = relief.isles.get(spot);
            shaped = blue_hole(&hole, column, ragged, shaped);
        }
        shaped
    }
}

/// The distance between two places.
fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

/// The ground `(floor, seabed)` of the column at `column` near the blue hole `hole`, whose shaft
/// and rim are ragged by `ragged`, in `[-1, 1]`.
fn blue_hole(
    hole: &BlueHole,
    column: (f64, f64),
    ragged: f64,
    (floor, seabed): (f64, Seabed),
) -> (f64, Seabed) {
    let sea = SEA_LEVEL as f64;
    let reach = distance(column, hole.middle) / (1.0 + BLUE_HOLE_RAGGED * ragged);
    if reach < hole.radius {
        let within = reach / hole.radius;
        return (
            hole.floor + BLUE_HOLE_BOWL * within.powi(4),
            Seabed::BlueHole,
        );
    }
    let rim = reach - hole.radius;
    if rim >= BLUE_HOLE_RIM {
        return (floor, seabed);
    }
    // the rim of coral, near the surface by the shaft, falling to the shelf at its outer edge
    let top = sea - hole.rim - 0.6 * ragged;
    let edge = smoothstep(BLUE_HOLE_RIM, BLUE_HOLE_RIM * 0.45, rim);
    let height = lerp(floor, top.max(floor), edge);
    let part = if edge > 0.4 { Seabed::Reef } else { seabed };
    (height, part)
}

/// The ground `(floor, seabed)` of the column at `column`, read at `spot`, by the barrier reef
/// `reef`: `under` the coast, `out` blocks from it, on a shelf whose edge lies at `edge`.
fn barrier_reef(
    noises: &WonderNoises,
    reef: &BarrierReef,
    column: (f64, f64),
    spot: Spot,
    (under, out, edge): (f64, f64, f64),
    (floor, seabed): (f64, Seabed),
) -> (f64, Seabed) {
    let along = distance(column, reef.anchor);
    if along >= reef.reach || under <= 0.0 || out <= 0.0 {
        return (floor, seabed);
    }
    let sea = SEA_LEVEL as f64;
    // the continentalness falls about evenly across the shelf: its width in blocks
    let shelf = edge * out / under;
    let line = (BARRIER_REEF_AT * shelf).clamp(BARRIER_REEF_OUT.0, BARRIER_REEF_OUT.1)
        + BARRIER_REEF_WANDER * noises.wander.get(spot);
    let across = out - line;
    let reach = 0.5
        * lerp(
            BARRIER_REEF_CREST.0,
            BARRIER_REEF_CREST.1,
            0.5 + 0.5 * noises.crest.get(spot),
        );
    let from_crest = across.abs() - reach;
    let lagoon_side = across < 0.0;
    // the weight of the reef: whole along its middle, sinking toward its ends
    let whole = smoothstep(reef.reach, BARRIER_REEF_ENDS * reef.reach, along);
    if whole <= 0.0 {
        return (floor, seabed);
    }
    let pass = smoothstep(
        BARRIER_REEF_PASSES.0,
        BARRIER_REEF_PASSES.1,
        noises.passes.get(spot),
    );
    let top =
        sea - lerp(
            BARRIER_REEF_TOP.0,
            BARRIER_REEF_TOP.1,
            0.5 + 0.5 * noises.crest.get(spot * 3.0),
        ) - BARRIER_REEF_PASS_DEPTH * pass
            - (1.0 - whole) * 6.0;
    let wall = if from_crest <= 0.0 {
        top
    } else if lagoon_side {
        top - BARRIER_REEF_BACK * from_crest
    } else {
        top - BARRIER_REEF_FORE * from_crest
    };
    let reef = floor.max(lerp(floor, wall, whole));
    let part = if reef > floor + 1.0 {
        Seabed::Reef
    } else {
        seabed
    };
    // the lagoon behind it, shallower than the shelf would be
    let lagoon = if lagoon_side {
        lerp(floor, floor.max(sea - BARRIER_REEF_LAGOON), whole)
    } else {
        floor
    };
    (reef.max(lagoon), part)
}
