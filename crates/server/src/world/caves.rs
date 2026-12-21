//! Caves: winding tunnels where a floor meets a wall, and wide chambers deep down where a noise
//! peaks. The floors are levels stacked every `LEVEL_SPACING / 2` blocks, raised and lowered by
//! a slow noise so that they tilt but never stand up; the walls are the zero surfaces of a noise
//! that changes slowly upwards, so they are steep. A tunnel therefore runs level or sloping,
//! never straight up, and it climbs to the surface where its level meets rising ground. A
//! third noise widens some tunnels into galleries and pinches others shut. The noises are
//! sampled on a coarse grid aligned on the world and interpolated in between, so a cell is
//! carved or not whichever chunk asks. Under height 0 of a deep world the chambers open wider
//! the deeper they are, into caverns. A finer noise and the beds of the rock roughen the walls.

use std::sync::{Mutex, PoisonError};

use bevy::math::DVec3;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use noise::NoiseFn;
use shared::world::depths::Underground;
use shared::world::simplex::SuperSimplex;
use shared::{
    world::{splitmix64, Sheets},
    CHUNK_SIZE,
};

/// The floors: `sin(2π (y + LEVEL_SHIFT × noise) / LEVEL_SPACING)` is zero on them, the noise
/// having the wavelengths below. `LEVEL_SHIFT` sets how steep a floor gets; the noise changes
/// so slowly upwards that the levels never cross.
const LEVEL_SPACING: f64 = 48.0;
const LEVEL_SHIFT: f64 = 28.0;
const LEVEL_SHIFT_WAVELENGTH: f64 = 128.0;
const LEVEL_SHIFT_WAVELENGTH_Y: f64 = 384.0;
/// The walls: the zero surfaces of a noise of these wavelengths, across and up.
const WALLS_WAVELENGTH: f64 = 72.0;
const WALLS_WAVELENGTH_Y: f64 = 160.0;
/// The floors are scaled by this before they are squared: it sets how high a tunnel is against
/// how wide.
const FLOORS_SCALE: f64 = 0.4;
/// A cell is in a tunnel where the sum of the squares of the floors and the walls is below
/// this, times a factor from `TUNNEL_SHUT` (a negative one closes the tunnel) to `TUNNEL_WIDE`
/// that a slow noise sets.
const TUNNEL_WIDTH: f64 = 0.02;
const TUNNEL_SHUT: f64 = -0.4;
const TUNNEL_WIDE: f64 = 2.6;
const TUNNEL_SIZE_WAVELENGTH: f64 = 96.0;

/// Chambers open where their noise exceeds `CHAMBER_FROM` below `CHAMBERS_BELOW`, the
/// threshold rising over `CHAMBER_FADE` blocks under that height so that their roofs are not
/// flat.
const CHAMBER_WAVELENGTH: f64 = 56.0;
const CHAMBER_WAVELENGTH_Y: f64 = 32.0;
const CHAMBER_FROM: f64 = 0.6;
const CHAMBERS_BELOW: i32 = 48;
const CHAMBER_FADE: i32 = 16;
/// Under height 0 of a deep world the threshold falls further, by `CAVERN_DROP` over
/// `CAVERN_FADE` blocks: the chambers there grow into caverns.
const CAVERNS_BELOW: i32 = 0;
const CAVERN_DROP: f64 = 0.22;
const CAVERN_FADE: i32 = 40;

/// The rock is rough: a noise of this wavelength pushes the walls of the chambers in and out by
/// `ROUGH_CHAMBERS` of their own noise, all of it in the caverns and half above, and widens and
/// pinches the tunnels by `ROUGH_TUNNELS` of their width.
const ROUGH_WAVELENGTH: f64 = 14.0;
const ROUGH_WAVELENGTH_Y: f64 = 9.0;
const ROUGH_CHAMBERS: f64 = 0.15;
const ROUGH_TUNNELS: f64 = 0.55;
/// The beds of the rock, `BED` blocks thick: each one stands out from the walls or sinks in them,
/// by up to this much of the noise of the chambers.
const BED: i32 = 3;
const BEDS: f64 = 0.045;

/// The noises are sampled every this many blocks, on each axis, and interpolated in between.
const STEP: i32 = 4;
/// Samples along each axis of a chunk, both of its faces included.
const SAMPLES: usize = (CHUNK_SIZE / STEP) as usize + 1;

// Salts: each noise of a world takes its seed from `(seed, salt)`. Apart from the terrain's.
const SALT_TUNNEL_A: u64 = 0x100;
const SALT_TUNNEL_B: u64 = 0x101;
const SALT_CHAMBERS: u64 = 0x102;
const SALT_TUNNEL_SIZE: u64 = 0x103;
const SALT_ROUGH: u64 = 0x104;
const SALT_BEDS: u64 = 0x105;

/// One SuperSimplex noise, stretched to its wavelengths and offset by its seed: a noise is
/// zero at its origin whatever its seed. In a round world it is read in the ball, so that it
/// goes on over the edges of the sheets: at the point of the ground of the column, farther from
/// the middle the higher the cell.
pub(crate) struct Noise3 {
    land: Option<Sheets>,
    noise: SuperSimplex,
    offset: [f64; 3],
    frequency: [f64; 3],
}

impl Noise3 {
    pub(crate) fn new(
        seed: u32,
        salt: u64,
        (wavelength, wavelength_y): (f64, f64),
        land: Option<&Sheets>,
    ) -> Self {
        let hash = splitmix64(splitmix64(seed as u64) ^ salt);
        let offset = |bits: u64| (bits & 0xffff) as f64 / 64.0;
        Self {
            land: land.copied(),
            noise: SuperSimplex::new((hash >> 32) as u32),
            offset: [offset(hash), offset(hash >> 16), offset(hash >> 48)],
            frequency: [1.0 / wavelength, 1.0 / wavelength_y, 1.0 / wavelength],
        }
    }

    /// The value at the cell `pos`: at its middle in a round world, which is the same place
    /// from past an edge.
    pub(crate) fn get(&self, pos: IVec3) -> f64 {
        match &self.land {
            Some(land) => {
                let ground = land.ground(f64::from(pos.x) + 0.5, f64::from(pos.z) + 0.5);
                self.on_ball(land, ground, pos.y)
            }
            None => self.on_flat(pos),
        }
    }

    /// The value at the point `corner` of the map.
    pub(crate) fn at_corner(&self, corner: IVec3) -> f64 {
        match &self.land {
            Some(land) => {
                let ground = land.ground(f64::from(corner.x), f64::from(corner.z));
                self.on_ball(land, ground, corner.y)
            }
            None => self.on_flat(corner),
        }
    }

    /// Where in a cell `get` reads it along x and z.
    pub(crate) fn middle(&self) -> f32 {
        if self.land.is_some() {
            0.5
        } else {
            0.0
        }
    }

    /// The value at the height `y` over the point `ground` of the ball of `land`.
    fn on_ball(&self, land: &Sheets, ground: DVec3, y: i32) -> f64 {
        let [across, up, _] = self.frequency;
        let [ox, oy, oz] = self.offset;
        let height = f64::from(y - land.sea) * up / across;
        let at = ground * ((1.0 + height / land.radius()) * across);
        self.noise.get([at.x + ox, at.y + oy, at.z + oz])
    }

    fn on_flat(&self, pos: IVec3) -> f64 {
        let [fx, fy, fz] = self.frequency;
        let [ox, oy, oz] = self.offset;
        self.noise.get([
            pos.x as f64 * fx + ox,
            pos.y as f64 * fy + oy,
            pos.z as f64 * fz + oz,
        ])
    }
}

/// The samples of the noises of the caves at a point of their grid.
#[derive(Clone, Copy)]
struct Point {
    floors: f64,
    walls: f64,
    tunnel_size: f64,
    rough: f64,
    /// Sampled only for the chunks that may hold chambers.
    chambers: Option<f64>,
}

/// How many points of the grid are kept before they are all let go: those of a couple of
/// thousand chunks, 64 bytes or so each.
const KEPT_POINTS: usize = 1 << 17;

/// The noises of the caves of a world, built once from its seed.
pub struct Caves {
    land: Option<Sheets>,
    underground: Underground,
    level_shift: Noise3,
    walls: Noise3,
    tunnel_size: Noise3,
    chambers: Noise3,
    rough: Noise3,
    beds: u64,
    /// The samples at the points of the grid asked for lately, by the point: the chunks next to
    /// each other share those of their faces.
    kept: Mutex<HashMap<IVec3, Point>>,
}

/// The cells of a chunk that the caves carve out.
pub struct CaveMask([u64; (CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE / 64) as usize]);

impl CaveMask {
    fn index(local: IVec3) -> usize {
        ((local.y * CHUNK_SIZE + local.z) * CHUNK_SIZE + local.x) as usize
    }

    pub fn contains(&self, local: IVec3) -> bool {
        let index = Self::index(local);
        self.0[index / 64] & (1 << (index % 64)) != 0
    }

    /// The cells carved of the row along x at the height `y` and the depth `z` of the chunk:
    /// bit `x` for the cell at `x`.
    pub fn row(&self, y: i32, z: i32) -> u16 {
        let index = Self::index(IVec3::new(0, y, z));
        (self.0[index / 64] >> (index % 64)) as u16
    }

    /// Whether the caves carve nothing of the chunk.
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(|&word| word == 0)
    }

    fn insert(&mut self, local: IVec3) {
        let index = Self::index(local);
        self.0[index / 64] |= 1 << (index % 64);
    }
}

impl Caves {
    pub fn new(seed: u32, underground: Underground, land: Option<&Sheets>) -> Self {
        Self {
            land: land.copied(),
            underground,
            level_shift: Noise3::new(
                seed,
                SALT_TUNNEL_A,
                (LEVEL_SHIFT_WAVELENGTH, LEVEL_SHIFT_WAVELENGTH_Y),
                land,
            ),
            walls: Noise3::new(
                seed,
                SALT_TUNNEL_B,
                (WALLS_WAVELENGTH, WALLS_WAVELENGTH_Y),
                land,
            ),
            tunnel_size: Noise3::new(
                seed,
                SALT_TUNNEL_SIZE,
                (TUNNEL_SIZE_WAVELENGTH, TUNNEL_SIZE_WAVELENGTH),
                land,
            ),
            chambers: Noise3::new(
                seed,
                SALT_CHAMBERS,
                (CHAMBER_WAVELENGTH, CHAMBER_WAVELENGTH_Y),
                land,
            ),
            rough: Noise3::new(
                seed,
                SALT_ROUGH,
                (ROUGH_WAVELENGTH, ROUGH_WAVELENGTH_Y),
                land,
            ),
            beds: splitmix64(u64::from(seed) ^ SALT_BEDS),
            kept: Mutex::default(),
        }
    }

    /// How far the bed of rock at the height `y` stands out, from -1 to 1.
    fn bed(&self, y: i32) -> f64 {
        let bits = splitmix64(self.beds ^ y.div_euclid(BED) as u64);
        (bits & 0xffff) as f64 / 32_767.5 - 1.0
    }

    /// The cells the caves carve out of the chunk whose lowest corner is `chunk_origin`,
    /// whatever is there: the caller keeps what must stay whole.
    pub fn carve(&self, chunk_origin: IVec3) -> CaveMask {
        self.carve_culled(chunk_origin, true)
    }

    /// `carve`, looking at every cell if not `cull`.
    fn carve_culled(&self, chunk_origin: IVec3, cull: bool) -> CaveMask {
        let mut mask = CaveMask([0; (CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE / 64) as usize]);
        let cave_floor = self.underground.cave_floor();
        if chunk_origin.y + CHUNK_SIZE <= cave_floor {
            return mask;
        }
        let caverns = self.underground == Underground::Deep;
        let deep = chunk_origin.y < CHAMBERS_BELOW;
        // the points of the ball the columns of the grid stand on
        let grounds = self.land.as_ref().map(|land| {
            let along = |v: i32, i: usize| f64::from(v + i as i32 * STEP);
            let (x, z) = (chunk_origin.x, chunk_origin.z);
            let grounds: [[DVec3; SAMPLES]; SAMPLES] = std::array::from_fn(|i| {
                std::array::from_fn(|k| land.ground(along(x, i), along(z, k)))
            });
            (land, grounds)
        });
        // the columns of a round world are read at their middle (`Noise3::get`)
        let middle = if grounds.is_some() { 0.5 } else { 0.0 };
        let value = |noise: &Noise3, pos: IVec3, (i, k): (usize, usize)| match &grounds {
            Some((land, grounds)) => noise.on_ball(land, grounds[i][k], pos.y),
            None => noise.on_flat(pos),
        };
        // The samples at the points of the grid of the chunk: those kept, and the others
        // computed and kept for the chunks around, which share the points of their faces.
        let lowest = chunk_origin / STEP;
        let at = |i: usize, j: usize, k: usize| lowest + IVec3::new(i as i32, j as i32, k as i32);
        let mut points = [[[None; SAMPLES]; SAMPLES]; SAMPLES];
        {
            let kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
            for (i, plane) in points.iter_mut().enumerate() {
                for (j, row) in plane.iter_mut().enumerate() {
                    for (k, point) in row.iter_mut().enumerate() {
                        *point = kept
                            .get(&at(i, j, k))
                            .filter(|point: &&Point| !deep || point.chambers.is_some())
                            .copied();
                    }
                }
            }
        }
        let mut made = Vec::new();
        for (i, plane) in points.iter_mut().enumerate() {
            for (j, row) in plane.iter_mut().enumerate() {
                for (k, point) in row.iter_mut().enumerate() {
                    if point.is_some() {
                        continue;
                    }
                    let pos = chunk_origin + IVec3::new(i as i32, j as i32, k as i32) * STEP;
                    let shift = value(&self.level_shift, pos, (i, k));
                    let level = pos.y as f64 + LEVEL_SHIFT * shift;
                    let sampled = Point {
                        floors: FLOORS_SCALE
                            * (std::f64::consts::TAU * level / LEVEL_SPACING).sin(),
                        walls: value(&self.walls, pos, (i, k)),
                        tunnel_size: value(&self.tunnel_size, pos, (i, k)),
                        rough: value(&self.rough, pos, (i, k)),
                        chambers: deep.then(|| value(&self.chambers, pos, (i, k))),
                    };
                    *point = Some(sampled);
                    made.push((at(i, j, k), sampled));
                }
            }
        }
        if !made.is_empty() {
            let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
            if kept.len() + made.len() > KEPT_POINTS {
                kept.clear();
            }
            kept.extend(made);
        }
        let sample = |of: fn(&Point) -> Option<f64>| -> Samples {
            std::array::from_fn(|i| {
                std::array::from_fn(|j| {
                    std::array::from_fn(|k| {
                        points[i][j][k]
                            .as_ref()
                            .and_then(of)
                            .expect("sampled above")
                    })
                })
            })
        };
        let floors = sample(|point| Some(point.floors));
        let walls = sample(|point| Some(point.walls));
        let tunnel_size = sample(|point| Some(point.tunnel_size));
        let rough = sample(|point| Some(point.rough));
        let chambers = deep.then(|| sample(|point| point.chambers));
        // the threshold of the chambers at the height `world_y`, and how rough they are there
        let chamber_from = |world_y: i32| {
            let chamber_from = CHAMBER_FROM
                + (1.0 - CHAMBER_FROM)
                    * ((world_y - (CHAMBERS_BELOW - CHAMBER_FADE)).max(0) as f64
                        / CHAMBER_FADE as f64);
            let chamber_from = if caverns {
                let depth = (CAVERNS_BELOW - world_y).clamp(0, CAVERN_FADE);
                chamber_from - CAVERN_DROP * depth as f64 / CAVERN_FADE as f64
            } else {
                chamber_from
            };
            let roughness = if caverns && world_y < CAVERNS_BELOW {
                1.0
            } else {
                0.5
            };
            (
                chamber_from + roughness * BEDS * self.bed(world_y),
                roughness,
            )
        };
        let chamber_from: [(f64, f64); CHUNK_SIZE as usize] =
            std::array::from_fn(|y| chamber_from(chunk_origin.y + y as i32));
        // The cubes of the grid that may hold a carved cell, by `[j][k]` then bit `i`: the
        // values interpolated in a cube lie between those at its corners, so where these keep
        // the floors or the walls too far from zero for the widest tunnel the others allow,
        // and the chambers under their threshold, no cell of the cube is carved, and none is
        // looked at. `SLACK` covers the rounding of the interpolation, far smaller.
        let mut open = [[0_u8; SAMPLES - 1]; SAMPLES - 1];
        for (j, plane) in open.iter_mut().enumerate() {
            for (k, row) in plane.iter_mut().enumerate() {
                for i in 0..SAMPLES - 1 {
                    let range = |samples: &Samples| corner_range(samples, i, j, k);
                    let gap = |(low, high): (f64, f64)| low.max(-high).max(0.0);
                    let (floor, wall) = (gap(range(&floors)), gap(range(&walls)));
                    let (smallest, largest) = range(&tunnel_size);
                    let shut = |size: f64| {
                        TUNNEL_SHUT + (TUNNEL_WIDE - TUNNEL_SHUT) * smoothstep(-0.4, 0.5, size)
                    };
                    let (rough_low, rough_high) = range(&rough);
                    let grain = |rough: f64| 1.0 + ROUGH_TUNNELS * rough;
                    let widest = [shut(smallest), shut(largest)]
                        .into_iter()
                        .flat_map(|a| [grain(rough_low), grain(rough_high)].map(|b| a * b))
                        .fold(f64::NEG_INFINITY, f64::max)
                        * TUNNEL_WIDTH;
                    let tunnel = floor * floor + wall * wall < widest + SLACK;
                    let chamber = chambers.as_ref().is_some_and(|chambers| {
                        let highest = range(chambers).1;
                        (0..STEP).any(|dy| {
                            let y = j as i32 * STEP + dy;
                            let (from, roughness) = chamber_from[y as usize];
                            chunk_origin.y + y < CHAMBERS_BELOW
                                && highest + roughness * ROUGH_CHAMBERS * rough_high + SLACK > from
                        })
                    });
                    if tunnel || chamber || !cull {
                        *row |= 1 << i;
                    }
                }
            }
        }
        let floors = AlongZ::new(&floors, middle);
        let walls = AlongZ::new(&walls, middle);
        let tunnel_size = AlongZ::new(&tunnel_size, middle);
        let rough = AlongZ::new(&rough, middle);
        let chambers = chambers.map(|chambers| AlongZ::new(&chambers, middle));

        for y in 0..CHUNK_SIZE {
            let world_y = chunk_origin.y + y;
            let open = &open[(y / STEP) as usize];
            if world_y < cave_floor || open.iter().all(|&row| row == 0) {
                continue;
            }
            let (chamber_from, roughness) = chamber_from[y as usize];
            let rough = rough.layer(y);
            let floors = floors.layer(y);
            let walls = walls.layer(y);
            let tunnel_size = tunnel_size.layer(y);
            let chambers = chambers
                .as_ref()
                .filter(|_| world_y < CHAMBERS_BELOW)
                .map(|c| c.layer(y));
            for z in 0..CHUNK_SIZE {
                let open = open[(z / STEP) as usize];
                for x in 0..CHUNK_SIZE {
                    if open & 1 << (x / STEP) == 0 {
                        continue;
                    }
                    let local = IVec3::new(x, y, z);
                    let floor = along_x(&floors, x, z, middle);
                    let wall = along_x(&walls, x, z, middle);
                    let size = smoothstep(-0.4, 0.5, along_x(&tunnel_size, x, z, middle));
                    let rough = along_x(&rough, x, z, middle);
                    let width = TUNNEL_WIDTH
                        * (TUNNEL_SHUT + (TUNNEL_WIDE - TUNNEL_SHUT) * size)
                        * (1.0 + ROUGH_TUNNELS * rough);
                    let tunnel = floor * floor + wall * wall < width;
                    let chamber = chambers.as_ref().is_some_and(|c| {
                        along_x(c, x, z, middle) + roughness * ROUGH_CHAMBERS * rough > chamber_from
                    });
                    if tunnel || chamber {
                        mask.insert(local);
                    }
                }
            }
        }
        mask
    }
}

/// `0` up to `edge0`, `1` from `edge1`, and a smooth S-curve in between.
fn smoothstep(edge0: f64, edge1: f64, value: f64) -> f64 {
    let t = ((value - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Noise samples taken every `STEP` blocks, `Samples`.
type Samples = [[[f64; SAMPLES]; SAMPLES]; SAMPLES];

/// How much the values interpolated in a cube of the grid may stray out of the range of its
/// corners, by rounding, at most: much more than they do.
const SLACK: f64 = 1e-9;

/// The least and the greatest of `samples` at the corners of the cube `(i, j, k)` of the grid,
/// between which every value interpolated in it lies (but for rounding: `SLACK`).
fn corner_range(samples: &Samples, i: usize, j: usize, k: usize) -> (f64, f64) {
    let mut range = (f64::INFINITY, f64::NEG_INFINITY);
    for plane in &samples[i..i + 2] {
        for row in &plane[j..j + 2] {
            for &value in &row[k..k + 2] {
                range = (range.0.min(value), range.1.max(value));
            }
        }
    }
    range
}

/// How far a coordinate read at `middle` of its block is between two samples, from 0 to 1.
fn between_samples(v: i32, middle: f64) -> f64 {
    ((v % STEP) as f64 + middle) / STEP as f64
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Noise samples interpolated along z, for each sample along x and y and each z of a chunk:
/// `interpolate` in steps, along z for the whole chunk, then along y for each layer, then along
/// x for each cell, each the same as it would be in one go.
struct AlongZ([[[f64; CHUNK_SIZE as usize]; SAMPLES]; SAMPLES]);

impl AlongZ {
    fn new(samples: &Samples, middle: f64) -> Self {
        Self(std::array::from_fn(|i| {
            std::array::from_fn(|j| {
                std::array::from_fn(|z| {
                    let k = z / STEP as usize;
                    lerp(
                        samples[i][j][k],
                        samples[i][j][k + 1],
                        between_samples(z as i32, middle),
                    )
                })
            })
        }))
    }

    /// The samples interpolated along z and y in the layer `y`, for each sample along x.
    fn layer(&self, y: i32) -> [[f64; CHUNK_SIZE as usize]; SAMPLES] {
        let j = (y / STEP) as usize;
        let ty = between_samples(y, 0.0);
        std::array::from_fn(|i| {
            std::array::from_fn(|z| lerp(self.0[i][j][z], self.0[i][j + 1][z], ty))
        })
    }
}

/// The value at `x` and `z` of a layer of `AlongZ::layer`.
fn along_x(layer: &[[f64; CHUNK_SIZE as usize]; SAMPLES], x: i32, z: i32, middle: f64) -> f64 {
    let i = (x / STEP) as usize;
    lerp(
        layer[i][z as usize],
        layer[i + 1][z as usize],
        between_samples(x, middle),
    )
}

/// The value at `local` of noise samples taken every `STEP` blocks, trilinearly interpolated.
#[cfg(test)]
fn interpolate(samples: &[[[f64; SAMPLES]; SAMPLES]; SAMPLES], local: IVec3) -> f64 {
    let (i, j, k) = (
        (local.x / STEP) as usize,
        (local.y / STEP) as usize,
        (local.z / STEP) as usize,
    );
    let t = |v: i32| (v % STEP) as f64 / STEP as f64;
    let (tx, ty, tz) = (t(local.x), t(local.y), t(local.z));
    let lerp = |a: f64, b: f64, t: f64| a + (b - a) * t;
    let along_z = |i: usize, j: usize| lerp(samples[i][j][k], samples[i][j][k + 1], tz);
    let along_y = |i: usize| lerp(along_z(i, j), along_z(i, j + 1), ty);
    lerp(along_y(i), along_y(i + 1), tx)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_samples_interpolated_in_steps_are_those_interpolated_at_once() {
        let samples: Samples = std::array::from_fn(|i| {
            std::array::from_fn(|j| {
                std::array::from_fn(|k| {
                    (splitmix64((i * 100 + j * 10 + k) as u64) % 1000) as f64 / 7.0 - 70.0
                })
            })
        });
        let along_z = AlongZ::new(&samples, 0.0);
        for y in 0..CHUNK_SIZE {
            let layer = along_z.layer(y);
            for z in 0..CHUNK_SIZE {
                for x in 0..CHUNK_SIZE {
                    let at_once = interpolate(&samples, IVec3::new(x, y, z));
                    assert_eq!(along_x(&layer, x, z, 0.0).to_bits(), at_once.to_bits());
                }
            }
        }
    }

    fn carved(caves: &Caves, chunk_pos: IVec3) -> Vec<IVec3> {
        let mask = caves.carve(chunk_pos * CHUNK_SIZE);
        let range = 0..CHUNK_SIZE;
        range
            .clone()
            .flat_map(|x| {
                range
                    .clone()
                    .flat_map(move |y| (0..CHUNK_SIZE).map(move |z| IVec3::new(x, y, z)))
            })
            .filter(|local| mask.contains(*local))
            .collect()
    }

    /// The bug caught: a cube of the grid skipped (`carve`) although it holds a carved cell.
    #[test]
    fn the_cubes_skipped_hold_no_carved_cell() {
        let land = Sheets::earth();
        let mut carved = 0;
        for (underground, land) in [
            (Underground::Deep, None),
            (Underground::Shallow, None),
            (Underground::Deep, Some(&land)),
        ] {
            let caves = Caves::new(42, underground, land);
            for x in -3..3 {
                for z in -3..3 {
                    for y in -5..5 {
                        let origin = IVec3::new(x * 5, y, z * 7) * CHUNK_SIZE;
                        let culled = caves.carve_culled(origin, true);
                        assert!(culled.0 == caves.carve_culled(origin, false).0, "{origin}");
                        carved += culled.0.iter().map(|w| w.count_ones()).sum::<u32>();
                    }
                }
            }
        }
        assert!(carved > 0);
    }

    #[test]
    fn caves_are_carved_underground_but_never_at_the_bottom_of_the_world() {
        // the share of the cells carved in the chunks from `lowest` to `highest`, along y
        let share = |underground: Underground, lowest: i32, highest: i32| {
            let caves = Caves::new(42, underground, None);
            let mut total = 0;
            for x in -3..3 {
                for z in -3..3 {
                    for y in lowest..=highest {
                        let cells = carved(&caves, IVec3::new(x, y, z));
                        for local in &cells {
                            assert!(y * CHUNK_SIZE + local.y >= underground.cave_floor());
                        }
                        total += cells.len();
                    }
                }
            }
            total as f64 / (6 * 6 * (highest - lowest + 1) * CHUNK_SIZE.pow(3)) as f64
        };
        // between one cell in a hundred and one in ten
        for underground in [Underground::Shallow, Underground::Deep] {
            let above = share(underground, 0, 3);
            assert!((0.01..0.1).contains(&above), "{underground:?} {above}");
        }
        // the caverns of the deep: wider, but rock still holds most of it
        let deep = share(Underground::Deep, -4, -1);
        assert!((0.1..0.4).contains(&deep), "{deep}");
        assert!(share(Underground::Shallow, -4, -1) == 0.0);
    }

    /// The bug caught: a tunnel that ends on a wall of rock along the edge of a sheet.
    #[test]
    fn the_caves_go_on_over_the_edges_of_a_round_world() {
        let land = Sheets::earth();
        let caves = Caves::new(42, Underground::Deep, Some(&land));
        let chunk = IVec3::splat(CHUNK_SIZE);
        let carved = |cell: IVec3| {
            let pos = cell.div_euclid(chunk);
            caves.carve(pos * CHUNK_SIZE).contains(cell - pos * chunk)
        };
        let mut open = 0;
        for out in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y] {
            for k in 0..600 {
                let along = out.perp() * (k * 7 - 2100);
                let edge = out * (land.half() + 1) + along;
                let cell = IVec3::new(edge.x, k % 90 - 50, edge.y);
                let on = land.column(edge);
                let there = IVec3::new(on.x, cell.y, on.y);
                assert_ne!(cell, there);
                assert_eq!(carved(cell), carved(there), "{cell} {there}");
                open += usize::from(carved(cell));
            }
        }
        assert!(open > 50, "{open} cells of caves");
    }

    #[test]
    fn the_caves_depend_only_on_the_seed() {
        // a single chunk may hold no cave for either seed: compare a row of them
        let row = |seed| -> Vec<Vec<IVec3>> {
            let caves = Caves::new(seed, Underground::Deep, None);
            (-4..4)
                .map(|x| carved(&caves, IVec3::new(x, 1, 3)))
                .collect()
        };
        let first = row(7);
        assert!(first.iter().any(|cells| !cells.is_empty()));
        assert_eq!(first, row(7));
        assert_ne!(first, row(8));
    }
}
