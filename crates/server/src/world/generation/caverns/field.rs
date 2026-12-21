//! A noise of the caves, read cell after cell: sampled every `STEP` blocks on a grid aligned on the
//! world and interpolated in between, as those that carve the caves (`Caves`), so that a cell reads
//! the same whichever chunk asks, from past an edge of a round world too. The samples asked for
//! lately are kept by each thread: the cells next to each other and the chunks next to each other
//! read the same ones; and the corners of the last cubes of the grid each field was read in.

use std::cell::RefCell;
use std::sync::atomic::{AtomicU32, Ordering};

use bevy::prelude::*;

use super::Noise3;

const STEP: i32 = 4;
/// How many samples a thread keeps: those of the caves of a few chunks around.
const KEPT: usize = 1 << 14;

#[derive(Clone, Copy)]
struct Sample {
    /// The field it is of; 0 is none.
    field: u32,
    corner: IVec3,
    value: f32,
}

/// The eight corners of a cube of the grid, its lowest `low`, as `Field::get` reads them.
#[derive(Clone, Copy)]
struct Cube {
    /// The field it is of; 0 is none.
    field: u32,
    low: IVec3,
    corners: [f32; 8],
}

/// How many fields a thread keeps the last cubes of, by their numbers: more than a world has.
const CUBES: usize = 8;
/// How many cubes a thread keeps of each field, by their place: a cell and those a few blocks
/// away that it reads too (`Caverns::skin_biome`) do not take each other's.
const CUBES_PER_FIELD: usize = 32;

struct Kept {
    samples: Box<[Sample]>,
    cubes: Box<[Cube]>,
}

thread_local! {
    static KEPT_SAMPLES: RefCell<Kept> = RefCell::new(Kept {
        samples: vec![Sample { field: 0, corner: IVec3::ZERO, value: 0. }; KEPT]
            .into_boxed_slice(),
        cubes: vec![Cube { field: 0, low: IVec3::ZERO, corners: [0.; 8] }; CUBES * CUBES_PER_FIELD]
            .into_boxed_slice(),
    });
}

pub struct Field {
    noise: Noise3,
    /// Its own number among the fields of the process.
    id: u32,
}

impl Field {
    pub fn new(noise: Noise3) -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(1);
        Self {
            noise,
            id: NEXT.fetch_add(1, Ordering::Relaxed),
        }
    }

    pub fn get(&self, pos: IVec3) -> f64 {
        // by the axis: a division of vectors (`IVec3::div_euclid`) is not inlined
        let low = IVec3::new(
            pos.x.div_euclid(STEP),
            pos.y.div_euclid(STEP),
            pos.z.div_euclid(STEP),
        );
        let middle = self.noise.middle();
        let t = ((pos - low * STEP).as_vec3() + Vec3::new(middle, 0., middle)) / STEP as f32;
        KEPT_SAMPLES.with_borrow_mut(|kept| {
            let place = (low.x & 3 | (low.z & 3) << 2 | (low.y & 1) << 4) as usize;
            let cube = &mut kept.cubes[self.id as usize % CUBES * CUBES_PER_FIELD + place];
            if cube.field != self.id || cube.low != low {
                let samples = &mut kept.samples;
                let mut at = |x, y, z| self.sample(samples, low + IVec3::new(x, y, z));
                *cube = Cube {
                    field: self.id,
                    low,
                    corners: [
                        at(0, 0, 0),
                        at(1, 0, 0),
                        at(0, 1, 0),
                        at(1, 1, 0),
                        at(0, 0, 1),
                        at(1, 0, 1),
                        at(0, 1, 1),
                        at(1, 1, 1),
                    ],
                };
            }
            let [c000, c100, c010, c110, c001, c101, c011, c111] = cube.corners;
            let along_x = [
                c000.lerp(c100, t.x),
                c010.lerp(c110, t.x),
                c001.lerp(c101, t.x),
                c011.lerp(c111, t.x),
            ];
            let near = along_x[0].lerp(along_x[1], t.y);
            let far = along_x[2].lerp(along_x[3], t.y);
            f64::from(near.lerp(far, t.z))
        })
    }

    /// The noise at the corner `corner` of the grid.
    fn sample(&self, samples: &mut [Sample], corner: IVec3) -> f32 {
        // the corners next to each other never share a slot: 32 along x and z, 16 along y
        let at = (corner.x & 31 | (corner.z & 31) << 5 | (corner.y & 15) << 10) as usize;
        let slot = &mut samples[(at ^ (self.id as usize).wrapping_mul(0x9e5)) % KEPT];
        if slot.field != self.id || slot.corner != corner {
            *slot = Sample {
                field: self.id,
                corner,
                value: self.noise.at_corner(corner * STEP) as f32,
            };
        }
        slot.value
    }
}

#[cfg(test)]
mod tests {
    use shared::world::Sheets;

    use super::*;

    #[test]
    fn a_field_reads_the_same_whatever_was_read_before() {
        let field = || Field::new(Noise3::new(7, 1, (30., 20.), None));
        let (one, other) = (field(), field());
        let cells = (0..4000).map(|i| IVec3::new(i * 7 % 90 - 40, i * 3 % 50 - 60, i * 11 % 70));
        let there: Vec<f64> = cells.clone().map(|cell| one.get(cell)).collect();
        let mut back: Vec<f64> = cells.rev().map(|cell| other.get(cell)).collect();
        back.reverse();
        assert_eq!(there, back);
    }

    /// The bug caught: a biome of the caves cut along the edge of a sheet.
    #[test]
    fn a_field_goes_on_over_the_edges_of_a_round_world() {
        let land = Sheets::earth();
        let field = Field::new(Noise3::new(7, 1, (30., 20.), Some(&land)));
        for out in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y] {
            for k in 0..200 {
                let past = out * (land.half() + 2 + k % 9) + out.perp() * (k * 13 - 1300);
                let on = land.column(past);
                assert_ne!(past, on);
                let [there, here] = [past, on].map(|at| field.get(IVec3::new(at.x, k % 40, at.y)));
                assert!((there - here).abs() < 1e-3, "{past} {on}: {there} {here}");
            }
        }
    }
}
