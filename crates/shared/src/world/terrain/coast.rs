//! The coasts of the worlds of the Atlas biomes (lot L15 of the Living Sea,
//! `docs/rfcs/living-sea.md`): measured in blocks from the coast, so that most of them keep a
//! shelf however fast the land falls into the sea, and, along rare stretches of the rough lands,
//! sea cliffs with a foot of shingle, coves between their headlands, stacks and arches off them
//! and sea caves at the waterline.
//!
//! The continentalness tells how far inland a column lies, not in blocks: a coast is measured by
//! dividing it by how fast it changes there (`TerrainNoises::coast_slope`), read on a grid of
//! `COAST_GRID` blocks, which smooths the warps of the climate. Every shape here reads the
//! distance so measured, the way inland, the noises of `CoastNoises` at the column, and the
//! hashes of squares of the column's one place, as the spires and the seamounts do.

use bevy::math::{DVec2, IVec2};

use super::{lerp, smoothstep, splitmix64, Fractal, Spot, TerrainNoises, COAST, SEA_LEVEL};

/// The grid of the continentalness the coasts are measured on, in blocks.
pub(super) const COAST_GRID: i32 = 16;
/// The slowest change of the continentalness per block a coast is measured by: far from any
/// coast, where it hardly changes, the distance stays finite.
const COAST_SLOPE_MIN: f64 = 1e-4;
/// The coasts are measured from this far inland, in continentalness, where a cliff may rise,
/// and out to `SHORE_OUT` from the coast, as far as the shelf reaches.
const SHORE_IN: f64 = 0.15;
pub(super) const SHORE_OUT: f64 = 0.45;
/// The shelf reaches at least this many blocks out from the coast, give or take the share of
/// its width its wander gives it, however fast the continentalness falls there.
pub(super) const SHELF_BLOCKS: f64 = 80.0;

/// Sea cliffs stand where a noise of `CLIFFS_WAVELENGTH`, less the erosion times
/// `CLIFFS_EROSION` (the rough lands have them, the eroded flats their tidal flats), lies over
/// `CLIFFS_FROM`, wholly from `CLIFFS_FULL`; never on the hot wet coasts of the mangroves,
/// where the temperature and the humidity both pass `MANGROVE_FROM`.
const CLIFFS_WAVELENGTH: f64 = 1300.0;
const CLIFFS_FROM: f64 = 0.22;
const CLIFFS_FULL: f64 = 0.34;
const CLIFFS_EROSION: f64 = 0.35;
const MANGROVE_FROM: (f64, f64) = (0.15, 0.25);
/// The cliffs fade out within `SHEET_EDGE` blocks of an edge of the sheets of a round world,
/// which a sheer face would otherwise mark with a step.
const SHEET_EDGE: f64 = 40.0;
/// The land rises toward the edge of a cliff by between these many blocks (a noise of
/// `RISE_WAVELENGTH`), from `CLIFF_BACK` blocks behind it, its edge at least `CLIFF_LOWEST`
/// over the sea.
const CLIFF_RISE: (f64, f64) = (7.0, 26.0);
const RISE_WAVELENGTH: f64 = 340.0;
const CLIFF_BACK: f64 = 56.0;
const CLIFF_LOWEST: f64 = 9.0;
/// The edge of the cliffs bends in and out of the coast by up to `BAYS` blocks along a noise
/// of `BAYS_WAVELENGTH`, and `BAYS_FINE` along one of `BAYS_FINE_WAVELENGTH`: headlands and
/// bays. Where it bends in by more than `COVE_FROM`, its foot widens into the beach of a cove,
/// wholly from `COVE_FULL`, `COVE_BEACH` blocks wide, under cliffs lower by `COVE_LOWER` of
/// their rise.
const BAYS: f64 = 42.0;
const BAYS_WAVELENGTH: f64 = 240.0;
const BAYS_FINE: f64 = 7.0;
const BAYS_FINE_WAVELENGTH: f64 = 46.0;
const COVE_FROM: f64 = 10.0;
const COVE_FULL: f64 = 26.0;
const COVE_BEACH: f64 = 16.0;
const COVE_LOWER: f64 = 0.45;
/// A face falls sheer, or over up to `FACE_WIDTH` blocks in steps of between `FACE_STEP`
/// blocks, along a noise of `FACES_WAVELENGTH`.
const FACE_WIDTH: f64 = 9.0;
const FACE_STEP: (f64, f64) = (3.0, 6.0);
const FACES_WAVELENGTH: f64 = 280.0;
/// At its foot a platform of shingle between `FOOT_WIDTH` blocks wide lies awash, then the bed
/// falls by `FOOT_DROP` blocks over `FOOT_FALL`, and on by `FOOT_SLOPE` a block: the water
/// is deep under a cliff.
const FOOT_WIDTH: (f64, f64) = (1.0, 6.0);
const FOOT_DROP: (f64, f64) = (7.0, 16.0);
const FOOT_FALL: f64 = 12.0;
const FOOT_SLOPE: f64 = 0.06;
/// How far out from the face the rocky bed of a cliff reaches, past its foot.
const CLIFF_BED: f64 = 24.0;
/// The bed of a cliff rejoins the sea floor at `BED_BACK` times `CLIFF_BED` past the foot.
const BED_BACK: f64 = 4.0;
/// Weight of a cliff over which its columns are of the cliff (`Seabed::Cliff`, `Seabed::Cove`).
const CLIFF_PART: f64 = 0.5;

/// Sea stacks stand off the cliffs, from `STACKS_NEAR` to `STACKS_FAR` blocks out from the
/// face: one may stand in each square of `STACK_CELL` blocks, by `STACK_CHANCE`, of a radius
/// between `STACK_RADIUS`, `STACK_RUBBLE` times wider at its foot of rubble awash, as high as
/// between `STACK_HEIGHT` of the cliff, the farther the lower, at least `STACK_LOWEST` over the
/// sea. One in `ARCH_SHARE` is a fin set across the coast, between `ARCH_LENGTH` blocks long and
/// `ARCH_WIDTH` wide, pierced by an arch between `ARCH_SPAN` blocks wide and up to `ARCH_HEIGHT`
/// over the sea, under a bridge of `ARCH_BRIDGE` blocks at least.
const STACKS_NEAR: f64 = 5.0;
const STACKS_FAR: f64 = 70.0;
const STACK_CELL: i32 = 30;
const STACK_CHANCE: f64 = 0.55;
const STACK_RADIUS: (f64, f64) = (2.2, 6.5);
const STACK_RUBBLE: f64 = 1.45;
const STACK_HEIGHT: (f64, f64) = (0.55, 1.0);
const STACK_LOWEST: f64 = 6.0;
const ARCH_SHARE: f64 = 0.4;
const ARCH_LENGTH: (f64, f64) = (16.0, 28.0);
const ARCH_WIDTH: (f64, f64) = (5.0, 8.0);
const ARCH_SPAN: (f64, f64) = (5.0, 9.0);
const ARCH_HEIGHT: (f64, f64) = (5.0, 11.0);
const ARCH_BRIDGE: f64 = 3.0;

/// Sea caves open in the faces of the cliffs at the waterline: one may run inland from each
/// square of `CAVE_CELL` blocks, by `CAVE_CHANCE`, from a point within `CAVE_REACH` of the
/// face, between `CAVE_LENGTH` blocks long, between `CAVE_WIDTH` wide at its mouth, narrowing
/// inland and winding by `CAVE_WIND`, its vault up to between `CAVE_HEIGHT` over the sea, its
/// floor `CAVE_FLOOR` under it at the mouth, rising out of the water at its far end, under
/// `CAVE_ROOF` blocks of rock at least, and `CAVE_AIR` blocks of air over the water at least.
const CAVE_CELL: i32 = 72;
const CAVE_CHANCE: f64 = 0.7;
const CAVE_REACH: f64 = 70.0;
const CAVE_LENGTH: (f64, f64) = (20.0, 44.0);
const CAVE_WIDTH: (f64, f64) = (7.0, 12.0);
const CAVE_WIND: f64 = 3.0;
const CAVE_HEIGHT: (f64, f64) = (6.0, 11.0);
const CAVE_FLOOR: f64 = 3.0;
const CAVE_ROOF: f64 = 3.0;
const CAVE_AIR: f64 = 1.5;

const SALT_CLIFFS: u64 = 52;
const SALT_CLIFF_RISE: u64 = 53;
const SALT_BAYS: u64 = 54;
const SALT_BAYS_FINE: u64 = 55;
const SALT_FACES: u64 = 56;
const SALT_STACKS: u64 = 57;
const SALT_SEA_CAVES: u64 = 58;

/// The noises of the coasts of a world of the Atlas biomes.
pub(super) struct CoastNoises {
    cliffs: Fractal,
    rise: Fractal,
    bays: Fractal,
    bays_fine: Fractal,
    faces: Fractal,
}

impl CoastNoises {
    pub(super) fn new(seed: u32) -> Self {
        Self {
            cliffs: Fractal::new(seed, SALT_CLIFFS, 2, CLIFFS_WAVELENGTH),
            rise: Fractal::new(seed, SALT_CLIFF_RISE, 2, RISE_WAVELENGTH),
            bays: Fractal::new(seed, SALT_BAYS, 2, BAYS_WAVELENGTH),
            bays_fine: Fractal::new(seed, SALT_BAYS_FINE, 2, BAYS_FINE_WAVELENGTH),
            faces: Fractal::new(seed, SALT_FACES, 2, FACES_WAVELENGTH),
        }
    }
}

/// Where a column lies from the coast.
pub(super) struct Shore {
    /// In blocks: inland over 0, out to sea under it.
    pub distance: f64,
    /// The way inland, a unit vector in the frame of the column's one place (zero where the
    /// continentalness does not change).
    pub inland: DVec2,
    /// The cliff of the coast there, if one stands.
    pub cliff: Option<Cliff>,
}

/// A stretch of sea cliffs, as a column sees it.
pub(super) struct Cliff {
    /// How much of a cliff the coast is there, in `(0, 1]`: it fades in and out along the coast.
    pub weight: f64,
    /// Blocks inland from the edge of the cliff (out to sea under 0), which bends in and out of
    /// the coast.
    pub inland: f64,
    /// Blocks the land rises by toward the edge.
    rise: f64,
    /// Width of the face, 0 for a sheer one, and the height of its steps.
    face: f64,
    step: f64,
    /// Width of the foot, and how much of the beach of a cove it is, in `[0, 1]`.
    foot: f64,
    pub beach: f64,
    /// How far the bed falls past the foot.
    drop: f64,
}

impl Cliff {
    /// The land at `land` (before the rivers carve it), raised toward the edge of the cliff.
    pub fn raised(&self, land: f64) -> f64 {
        let lowest = SEA_LEVEL as f64 + CLIFF_LOWEST - land;
        land + self.weight * self.rise.max(lowest) * smoothstep(CLIFF_BACK, 0.0, self.inland)
    }

    /// The ground of the column where the cliff stands alone: the top of the cliff at `land`
    /// (raised) inland of its edge, then its face, its foot, and the bed falling under it to
    /// `sea_floor`. With the part of the cliff it is, if any.
    pub fn ground(&self, land: f64, sea_floor: f64) -> (f64, Option<super::Seabed>) {
        use super::Seabed;
        let sea = SEA_LEVEL as f64;
        let part = |part: Seabed| (self.weight >= CLIFF_PART).then_some(part);
        let at_foot = if self.beach >= 0.5 {
            Seabed::Cove
        } else {
            Seabed::Cliff
        };
        if self.inland >= 0.0 {
            let part = part(Seabed::Cliff).filter(|_| self.inland < CLIFF_BACK);
            return (land, part);
        }
        let out = -self.inland;
        // the back of the foot flush with the sea or, in a cove, a block over it; its front awash
        let back = sea + 0.4 + 0.8 * self.beach;
        let front = sea - 1.2;
        if out <= self.face {
            let height = lerp(land, back, out / self.face);
            let steps = (height - back).max(0.0) / self.step;
            let height = back + self.step * (steps.trunc() + steps.fract().powi(6));
            (height, part(Seabed::Cliff))
        } else if out <= self.face + self.foot {
            let height = lerp(back, front, (out - self.face) / self.foot);
            (height, part(at_foot))
        } else {
            let past = out - self.face - self.foot;
            let bed = front - self.drop * smoothstep(0.0, FOOT_FALL, past) - FOOT_SLOPE * past;
            let part = part(at_foot).filter(|_| past < CLIFF_BED);
            // back to the sea floor farther out, where the cliff no longer shapes it
            let rejoin = smoothstep(CLIFF_BED, BED_BACK * CLIFF_BED, past);
            (lerp(bed.min(sea_floor), sea_floor, rejoin), part)
        }
    }
}

/// A part of the ground of the coast laid over a column: its height, and the cells of the
/// column under it left open, if any (`ColumnShape::hollow`).
pub(super) struct Rock {
    pub height: f64,
    pub hollow: Option<(f64, f64)>,
}

/// The hash of the square `(cx, cz)` of the world of `seed`, salted.
fn square_hash(seed: u32, salt: u64, cx: i32, cz: i32) -> u64 {
    splitmix64(splitmix64(splitmix64(seed as u64 ^ salt) ^ cx as u32 as u64) ^ cz as u32 as u64)
}

/// 16 bits of `bits` from `shift`, in `[0, 1)`.
fn unit(bits: u64, shift: u32) -> f64 {
    (bits >> shift & 0xffff) as f64 / 65536.0
}

impl TerrainNoises {
    /// The continentalness of the place `(x, z)` of the map, as `climate` reads it.
    pub(super) fn continentalness_at(&self, x: f64, z: f64) -> f64 {
        let mut spot = self.spot(x, z) * self.climate_scale;
        for (warp_x, warp_z, amplitude) in &self.warps {
            let (dx, dz) = (amplitude * warp_x.get(spot), amplitude * warp_z.get(spot));
            spot = match spot {
                Spot::Flat(x, z) => Spot::Flat(x + dx, z + dz),
                Spot::Ball(at) => Spot::Ball(at + bevy::math::DVec3::new(dx, 0.0, dz)),
            };
        }
        let continentalness =
            (self.continentalness.get(spot) - self.continentalness_shift).clamp(-1.0, 1.0);
        let sunk = self.land.as_ref().map_or(0.0, |land| {
            let gap = land.corner_gap(x as f32, z as f32).0;
            smoothstep(super::BOUNDS_SEA.1, super::BOUNDS_SEA.0, f64::from(gap))
        });
        lerp(continentalness, -1.0, sunk)
    }

    /// The continentalness of the corner `(i, j)` of the grid of `COAST_GRID` blocks.
    pub(super) fn coast_corner(&self, i: i32, j: i32) -> f64 {
        let cell = f64::from(COAST_GRID);
        self.continentalness_at(f64::from(i) * cell, f64::from(j) * cell)
    }

    /// How fast the continentalness changes per block around the column `(x, z)`: its slope at
    /// the corners of the column's square of the grid of `COAST_GRID` blocks, by the corners
    /// around each, blended between them. `grid` gives the continentalness of a corner.
    fn coast_slope(&self, x: i32, z: i32, grid: &dyn Fn(i32, i32) -> f64) -> DVec2 {
        let cell = f64::from(COAST_GRID);
        let (i, j) = (x.div_euclid(COAST_GRID), z.div_euclid(COAST_GRID));
        let (tx, tz) = (
            (f64::from(x.rem_euclid(COAST_GRID)) + self.middle()) / cell,
            (f64::from(z.rem_euclid(COAST_GRID)) + self.middle()) / cell,
        );
        let at = |i: i32, j: i32| {
            DVec2::new(
                grid(i + 1, j) - grid(i - 1, j),
                grid(i, j + 1) - grid(i, j - 1),
            ) / (2.0 * cell)
        };
        let row = |j: i32| at(i, j).lerp(at(i + 1, j), tx);
        row(j).lerp(row(j + 1), tz)
    }

    /// Where the column `(x, z)` (its one place), read at `spot`, of continentalness
    /// `continentalness`, lies from the coast, and the cliff that stands there, if any: none
    /// farther inland than `SHORE_IN` nor farther out than `SHORE_OUT`.
    pub(super) fn shore(
        &self,
        noises: &CoastNoises,
        (x, z): (i32, i32),
        spot: Spot,
        climate: &super::ClimatePoint,
        grid: &dyn Fn(i32, i32) -> f64,
    ) -> Option<Shore> {
        let continentalness = climate.continentalness;
        if continentalness >= COAST + SHORE_IN || continentalness < COAST - SHORE_OUT {
            return None;
        }
        let mangrove = smoothstep(
            MANGROVE_FROM.0,
            MANGROVE_FROM.1,
            climate.temperature.min(climate.humidity),
        );
        let gate = noises.cliffs.get(spot) - CLIFFS_EROSION * climate.erosion;
        let weight = smoothstep(CLIFFS_FROM, CLIFFS_FULL, gate)
            * (1.0 - mangrove)
            * smoothstep(COAST + SHORE_IN, COAST + SHORE_IN - 0.05, continentalness)
            * smoothstep(0.0, SHEET_EDGE, self.sheet_gap(x, z));
        if continentalness >= COAST && weight == 0.0 {
            return None;
        }
        let slope = self.coast_slope(x, z, grid);
        let distance = (continentalness - COAST) / slope.length().max(COAST_SLOPE_MIN);
        let cliff = (weight > 0.0).then(|| {
            let unit = |noise: f64| (0.5 + 0.5 * noise).clamp(0.0, 1.0);
            let bite = BAYS * noises.bays.get(spot) + BAYS_FINE * noises.bays_fine.get(spot);
            let beach = smoothstep(COVE_FROM, COVE_FULL, bite);
            let rise = unit(noises.rise.get(spot));
            let faces = noises.faces.get(spot);
            Cliff {
                weight,
                inland: distance - bite,
                rise: lerp(CLIFF_RISE.0, CLIFF_RISE.1, rise) * (1.0 - COVE_LOWER * beach),
                face: FACE_WIDTH * smoothstep(0.05, 0.45, faces),
                step: lerp(FACE_STEP.0, FACE_STEP.1, unit(-faces)),
                foot: lerp(
                    lerp(FOOT_WIDTH.0, FOOT_WIDTH.1, unit(3.0 * faces)),
                    COVE_BEACH,
                    beach,
                ),
                beach,
                drop: lerp(FOOT_DROP.0, FOOT_DROP.1, rise) * (1.0 - 0.5 * beach),
            }
        });
        Some(Shore {
            distance,
            inland: slope.normalize_or_zero(),
            cliff,
        })
    }

    /// How many blocks the column `(x, z)` (its one place) lies within the edges of its sheet
    /// of a round world; unbounded in a flat one.
    fn sheet_gap(&self, x: i32, z: i32) -> f64 {
        self.land.as_ref().map_or(f64::INFINITY, |land| {
            let centre = land.centre(land.face_of(x as f32 + 0.5, z as f32 + 0.5));
            let aside = (IVec2::new(x, z) - centre).abs().max_element();
            f64::from(land.half() - aside)
        })
    }

    /// Whether the squares of `cell` blocks from `min` to `max` (in squares), and `reach`
    /// blocks around them, lie on one sheet of a round world: the shapes of the coast stand
    /// only in such, as the spires do.
    fn on_one_sheet(&self, min: IVec2, max: IVec2, cell: i32, reach: i32) -> bool {
        self.land
            .as_ref()
            .is_none_or(|land| land.keeps(min * cell - reach, (max + 1) * cell - 1 + reach))
    }

    /// The stacks off the cliff `cliff` over the column `(x, z)` (its one place), whose way
    /// inland is `inland` and whose land (before the coast sinks it) is at `land`, if any rises
    /// there over `floor`, its ground without them: the highest, and the arch through a fin.
    pub(super) fn stacks(
        &self,
        (x, z): (i32, i32),
        inland: DVec2,
        cliff: &Cliff,
        land: f64,
        floor: f64,
    ) -> Option<Rock> {
        let out = -cliff.inland;
        let reach = ARCH_LENGTH.1 / 2.0 * STACK_RUBBLE;
        if cliff.weight < CLIFF_PART
            || out < STACKS_NEAR - reach
            || out > STACKS_FAR + reach
            || inland == DVec2::ZERO
        {
            return None;
        }
        let sea = SEA_LEVEL as f64;
        let across = inland.perp();
        let at = DVec2::new(f64::from(x) + 0.5, f64::from(z) + 0.5);
        let (cx, cz) = (x.div_euclid(STACK_CELL), z.div_euclid(STACK_CELL));
        if !self.on_one_sheet(
            IVec2::new(cx - 1, cz - 1),
            IVec2::new(cx + 1, cz + 1),
            STACK_CELL,
            0,
        ) {
            return None;
        }
        let mut best: Option<Rock> = None;
        for (sx, sz) in (-1..=1).flat_map(|dz| (-1..=1).map(move |dx| (cx + dx, cz + dz))) {
            let hash = square_hash(self.seed, SALT_STACKS, sx, sz);
            if unit(hash, 0) >= STACK_CHANCE {
                continue;
            }
            let more = splitmix64(hash);
            let cell = f64::from(STACK_CELL);
            let middle = DVec2::new(
                (f64::from(sx) + 0.15 + 0.7 * unit(hash, 16)) * cell,
                (f64::from(sz) + 0.15 + 0.7 * unit(hash, 32)) * cell,
            );
            let offset = at - middle;
            // how far out the middle stands, as the column sees the coast
            let middle_out = out + offset.dot(inland);
            if !(STACKS_NEAR..=STACKS_FAR).contains(&middle_out) {
                continue;
            }
            let fin = unit(hash, 48) < ARCH_SHARE;
            // along the way inland and across it, or along axes of its own for a stack
            let (along, side) = if fin {
                (offset.dot(inland), offset.dot(across))
            } else {
                let turn = std::f64::consts::PI * unit(more, 48);
                let axis = DVec2::from_angle(turn);
                (offset.dot(axis), offset.perp_dot(axis))
            };
            let (long, wide) = if fin {
                (
                    lerp(ARCH_LENGTH.0, ARCH_LENGTH.1, unit(more, 0)) / 2.0,
                    lerp(ARCH_WIDTH.0, ARCH_WIDTH.1, unit(more, 16)) / 2.0,
                )
            } else {
                let radius = lerp(STACK_RADIUS.0, STACK_RADIUS.1, unit(more, 0));
                let stretch = 1.0 + 0.35 * unit(more, 16);
                (radius * stretch, radius / stretch)
            };
            let reach = ((along / long).powi(2) + (side / wide).powi(2)).sqrt();
            if reach >= STACK_RUBBLE {
                continue;
            }
            // as high as the cliff behind it, the farther out the lower
            let cliff_top = cliff.raised(land);
            let share = lerp(STACK_HEIGHT.0, STACK_HEIGHT.1, unit(more, 32))
                * (1.0 - 0.35 * smoothstep(STACKS_NEAR, STACKS_FAR, middle_out));
            let top = (sea + (cliff_top - sea) * share).max(sea + STACK_LOWEST);
            let rock = if reach < 1.0 {
                // a rounded edge over sheer sides
                let height = top - 3.0 * smoothstep(0.7, 1.0, reach);
                let hollow = fin.then(|| {
                    let span = lerp(ARCH_SPAN.0, ARCH_SPAN.1, unit(hash, 40)) / 2.0;
                    let centre = long * 0.5 * (unit(more, 40) - 0.5);
                    let within = (along - centre).abs() / span;
                    let vault = lerp(ARCH_HEIGHT.0, ARCH_HEIGHT.1, unit(hash, 56))
                        .min(height - ARCH_BRIDGE - sea);
                    (within < 1.0 && vault >= 2.0)
                        .then(|| (floor + 1.0, sea + vault * (1.0 - within * within).sqrt()))
                });
                Rock {
                    height,
                    hollow: hollow.flatten(),
                }
            } else {
                // boulders awash around its foot
                let boulder = unit(
                    splitmix64(hash ^ (x as u32 as u64) << 32 ^ z as u32 as u64),
                    0,
                );
                Rock {
                    height: sea - 1.6 + 1.4 * boulder,
                    hollow: None,
                }
            };
            if rock.height > floor && best.as_ref().is_none_or(|best| rock.height > best.height) {
                best = Some(rock);
            }
        }
        best
    }

    /// The sea cave in the cliff `cliff` under the column `(x, z)` (its one place), whose way
    /// inland is `inland` and whose ground is at `height`, if one runs there: the cells it
    /// leaves open, from its floor to its vault.
    pub(super) fn sea_cave(
        &self,
        (x, z): (i32, i32),
        inland: DVec2,
        cliff: &Cliff,
        height: f64,
    ) -> Option<(f64, f64)> {
        if cliff.weight < CLIFF_PART
            || cliff.inland < 0.0
            || cliff.inland > CAVE_LENGTH.1
            || inland == DVec2::ZERO
        {
            return None;
        }
        let sea = SEA_LEVEL as f64;
        let across = inland.perp();
        let at = DVec2::new(f64::from(x) + 0.5, f64::from(z) + 0.5);
        let (cx, cz) = (x.div_euclid(CAVE_CELL), z.div_euclid(CAVE_CELL));
        if !self.on_one_sheet(
            IVec2::new(cx - 1, cz - 1),
            IVec2::new(cx + 1, cz + 1),
            CAVE_CELL,
            0,
        ) {
            return None;
        }
        for (sx, sz) in (-1..=1).flat_map(|dz| (-1..=1).map(move |dx| (cx + dx, cz + dz))) {
            let hash = square_hash(self.seed, SALT_SEA_CAVES, sx, sz);
            if unit(hash, 0) >= CAVE_CHANCE {
                continue;
            }
            let more = splitmix64(hash);
            let cell = f64::from(CAVE_CELL);
            let start = DVec2::new(
                (f64::from(sx) + unit(hash, 16)) * cell,
                (f64::from(sz) + unit(hash, 32)) * cell,
            );
            let offset = at - start;
            if offset.length() > CAVE_REACH {
                continue;
            }
            let length = lerp(CAVE_LENGTH.0, CAVE_LENGTH.1, unit(more, 0));
            let along = cliff.inland / length;
            if along >= 1.0 {
                continue;
            }
            let wind =
                CAVE_WIND * (cliff.inland / 7.0 + std::f64::consts::TAU * unit(hash, 48)).sin();
            let side = offset.dot(across) + wind;
            let half =
                lerp(CAVE_WIDTH.0, CAVE_WIDTH.1, unit(more, 16)) * (1.0 - 0.55 * along) / 2.0;
            if side.abs() >= half {
                continue;
            }
            let round = (1.0 - (side / half).powi(2)).sqrt();
            let vault = lerp(CAVE_HEIGHT.0, CAVE_HEIGHT.1, unit(more, 32))
                * (1.0 - along).sqrt()
                * (0.4 + 0.6 * round);
            let top = (sea + vault).min(height - CAVE_ROOF);
            let bottom =
                sea - CAVE_FLOOR * round + (CAVE_FLOOR + 1.5) * smoothstep(0.5, 1.0, along);
            // its vault always over the water, out of which the far end rises
            if top >= bottom + 1.0 && top >= sea + CAVE_AIR {
                return Some((bottom, top));
            }
        }
        None
    }
}
