//! SuperSimplex noise as the `noise` crate computes it (0.9), bit for bit, faster: the crate's
//! generic vectors round each base point through a call with checked casts, and pick each
//! gradient by a `match`. The worlds are generated from it, so any difference of a bit would
//! change them: a test compares the two over many points.

use noise::permutationtable::{NoiseHasher, PermutationTable};
use noise::NoiseFn;

const TO_REAL_CONSTANT_2D: f64 = -0.211_324_865_405_187;
const TO_SIMPLEX_CONSTANT_2D: f64 = 0.366_025_403_784_439;
const TO_SIMPLEX_CONSTANT_3D: f64 = -2.0 / 3.0;
const NORM_CONSTANT_2D: f64 = 1.0 / 0.054_282_952_886_616_23;
const NORM_CONSTANT_3D: f64 = 1.0 / 0.086_766_400_165_536_9;

/// The points of the lattice that may reach a point of the plane, by its region: their offsets
/// from the base point, and the offsets of the point from them.
#[rustfmt::skip]
const LATTICE_LOOKUP_2D: [([i8; 2], [f64; 2]); 4 * 8] =
    [([0, 0], [0_f64, 0_f64]),
     ([1, 1], [-0.577_350_269_189_626_f64, -0.577_350_269_189_626_f64]),
     ([-1, 0], [0.788_675_134_594_813_f64, -0.211_324_865_405_187_f64]),
     ([0, -1], [-0.211_324_865_405_187_f64, 0.788_675_134_594_813_f64]),

     ([0, 0], [0_f64, 0_f64]),
     ([1, 1], [-0.577_350_269_189_626_f64, -0.577_350_269_189_626_f64]),
     ([0, 1], [0.211_324_865_405_187_f64, -0.788_675_134_594_813_f64]),
     ([1, 0], [-0.788_675_134_594_813_f64, 0.211_324_865_405_187_f64]),

     ([0, 0], [0_f64, 0_f64]),
     ([1, 1], [-0.577_350_269_189_626_f64, -0.577_350_269_189_626_f64]),
     ([1, 0], [-0.788_675_134_594_813_f64, 0.211_324_865_405_187_f64]),
     ([0, -1], [-0.211_324_865_405_187_f64, 0.788_675_134_594_813_f64]),

     ([0, 0], [0_f64, 0_f64]),
     ([1, 1], [-0.577_350_269_189_626_f64, -0.577_350_269_189_626_f64]),
     ([2, 1], [-1.366_025_403_784_439_f64, -0.366_025_403_784_439_04_f64]),
     ([1, 0], [-0.788_675_134_594_813_f64, 0.211_324_865_405_187_f64]),

     ([0, 0], [0_f64, 0_f64]),
     ([1, 1], [-0.577_350_269_189_626_f64, -0.577_350_269_189_626_f64]),
     ([-1, 0], [0.788_675_134_594_813_f64, -0.211_324_865_405_187_f64]),
     ([0, 1], [0.211_324_865_405_187_f64, -0.788_675_134_594_813_f64]),

     ([0, 0], [0_f64, 0_f64]),
     ([1, 1], [-0.577_350_269_189_626_f64, -0.577_350_269_189_626_f64]),
     ([0, 1], [0.211_324_865_405_187_f64, -0.788_675_134_594_813_f64]),
     ([1, 2], [-0.366_025_403_784_439_04_f64, -1.366_025_403_784_439_f64]),

     ([0, 0], [0_f64, 0_f64]),
     ([1, 1], [-0.577_350_269_189_626_f64, -0.577_350_269_189_626_f64]),
     ([1, 0], [-0.788_675_134_594_813_f64, 0.211_324_865_405_187_f64]),
     ([0, 1], [0.211_324_865_405_187_f64, -0.788_675_134_594_813_f64]),

     ([0, 0], [0_f64, 0_f64]),
     ([1, 1], [-0.577_350_269_189_626_f64, -0.577_350_269_189_626_f64]),
     ([2, 1], [-1.366_025_403_784_439_f64, -0.366_025_403_784_439_04_f64]),
     ([1, 2], [-0.366_025_403_784_439_04_f64, -1.366_025_403_784_439_f64])];

/// The points of each of the two lattices that may reach a point of space, by its region.
#[rustfmt::skip]
const LATTICE_LOOKUP_3D: [[i8; 3]; 4 * 16] =
    [[0, 0, 0],[1, 0, 0],[0, 1, 0],[0, 0, 1],
     [1, 1, 1],[1, 0, 0],[0, 1, 0],[0, 0, 1],
     [0, 0, 0],[0, 1, 1],[0, 1, 0],[0, 0, 1],
     [1, 1, 1],[0, 1, 1],[0, 1, 0],[0, 0, 1],
     [0, 0, 0],[1, 0, 0],[1, 0, 1],[0, 0, 1],
     [1, 1, 1],[1, 0, 0],[1, 0, 1],[0, 0, 1],
     [0, 0, 0],[0, 1, 1],[1, 0, 1],[0, 0, 1],
     [1, 1, 1],[0, 1, 1],[1, 0, 1],[0, 0, 1],
     [0, 0, 0],[1, 0, 0],[0, 1, 0],[1, 1, 0],
     [1, 1, 1],[1, 0, 0],[0, 1, 0],[1, 1, 0],
     [0, 0, 0],[0, 1, 1],[0, 1, 0],[1, 1, 0],
     [1, 1, 1],[0, 1, 1],[0, 1, 0],[1, 1, 0],
     [0, 0, 0],[1, 0, 0],[1, 0, 1],[1, 1, 0],
     [1, 1, 1],[1, 0, 0],[1, 0, 1],[1, 1, 0],
     [0, 0, 0],[0, 1, 1],[1, 0, 1],[1, 1, 0],
     [1, 1, 1],[0, 1, 1],[1, 0, 1],[1, 1, 0]];

const DIAG: f64 = std::f64::consts::FRAC_1_SQRT_2;
const DIAG2: f64 = 0.577_350_269_189_625_8;

/// The gradients of the plane, by the hash of a point modulo 8.
#[rustfmt::skip]
const GRADIENTS_2D: [[f64; 2]; 8] = [
    [1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0],
    [DIAG, DIAG], [-DIAG, DIAG], [DIAG, -DIAG], [-DIAG, -DIAG],
];

/// The gradients of space, by the hash of a point modulo 32: the 12 edges of a cube twice, then
/// its 8 corners.
#[rustfmt::skip]
const GRADIENTS_3D: [[f64; 3]; 32] = [
    [DIAG, DIAG, 0.0], [-DIAG, DIAG, 0.0], [DIAG, -DIAG, 0.0], [-DIAG, -DIAG, 0.0],
    [DIAG, 0.0, DIAG], [-DIAG, 0.0, DIAG], [DIAG, 0.0, -DIAG], [-DIAG, 0.0, -DIAG],
    [0.0, DIAG, DIAG], [0.0, -DIAG, DIAG], [0.0, DIAG, -DIAG], [0.0, -DIAG, -DIAG],
    [DIAG, DIAG, 0.0], [-DIAG, DIAG, 0.0], [DIAG, -DIAG, 0.0], [-DIAG, -DIAG, 0.0],
    [DIAG, 0.0, DIAG], [-DIAG, 0.0, DIAG], [DIAG, 0.0, -DIAG], [-DIAG, 0.0, -DIAG],
    [0.0, DIAG, DIAG], [0.0, -DIAG, DIAG], [0.0, DIAG, -DIAG], [0.0, -DIAG, -DIAG],
    [DIAG2, DIAG2, DIAG2], [-DIAG2, DIAG2, DIAG2], [DIAG2, -DIAG2, DIAG2], [-DIAG2, -DIAG2, DIAG2],
    [DIAG2, DIAG2, -DIAG2], [-DIAG2, DIAG2, -DIAG2], [DIAG2, -DIAG2, -DIAG2], [-DIAG2, -DIAG2, -DIAG2],
];

/// `LATTICE_LOOKUP_3D` as numbers, read without a conversion each.
const LATTICE_OFFSETS_3D: [[f64; 3]; 4 * 16] = {
    let mut offsets = [[0.0; 3]; 4 * 16];
    let mut i = 0;
    while i < offsets.len() {
        let [x, y, z] = LATTICE_LOOKUP_3D[i];
        offsets[i] = [x as f64, y as f64, z as f64];
        i += 1;
    }
    offsets
};

/// The base point of the crate along an axis: one less than `v` truncated at 0 and below, so
/// not quite the floor (`-2.0` gives `-3`).
#[inline(always)]
fn base(v: f64) -> isize {
    if v <= 0.0 {
        v as isize - 1
    } else {
        v as isize
    }
}

/// `noise::SuperSimplex` of the same seed, 2D and 3D, to the bit.
#[derive(Clone, Copy)]
pub struct SuperSimplex {
    /// The crate's permutation table of the seed.
    table: [u8; 256],
}

impl SuperSimplex {
    pub fn new(seed: u32) -> Self {
        let table = PermutationTable::new(seed);
        // a hash of a single coordinate is its entry of the table
        Self {
            table: std::array::from_fn(|i| table.hash(&[i as isize]) as u8),
        }
    }

    #[inline(always)]
    fn entry(&self, index: usize) -> usize {
        usize::from(self.table[index & 0xff])
    }

    #[inline(always)]
    fn hash2(&self, [x, y]: [isize; 2]) -> usize {
        self.entry(self.entry(x as usize) ^ (y as usize & 0xff))
    }

    #[inline(always)]
    fn hash3(&self, [x, y, z]: [isize; 3]) -> usize {
        self.entry(self.entry(self.entry(x as usize) ^ (y as usize & 0xff)) ^ (z as usize & 0xff))
    }

    /// The contributions of one of the two lattices of `get` 3D to `value`, in the crate's order.
    #[inline(always)]
    fn lattice_3d(&self, point: [f64; 3], value: &mut f64) {
        let base_i = [base(point[0]), base(point[1]), base(point[2])];
        let rel = [
            point[0] - base_i[0] as f64,
            point[1] - base_i[1] as f64,
            point[2] - base_i[2] as f64,
        ];
        let index = usize::from(rel[0] + rel[1] + rel[2] >= 1.5) << 2
            | usize::from(-rel[0] + rel[1] + rel[2] >= 0.5) << 3
            | usize::from(rel[0] - rel[1] + rel[2] >= 0.5) << 4
            | usize::from(rel[0] + rel[1] - rel[2] >= 0.5) << 5;
        let offsets = &LATTICE_OFFSETS_3D[index..index + 4];
        for (lattice, offset) in LATTICE_LOOKUP_3D[index..index + 4].iter().zip(offsets) {
            let d = [rel[0] - offset[0], rel[1] - offset[1], rel[2] - offset[2]];
            let attn = 0.75 - (0.0 + d[0] * d[0] + d[1] * d[1] + d[2] * d[2]);
            let at = [
                base_i[0] + lattice[0] as isize,
                base_i[1] + lattice[1] as isize,
                base_i[2] + lattice[2] as isize,
            ];
            let g = GRADIENTS_3D[self.hash3(at) % 32];
            let contribution = attn.powi(4) * (0.0 + g[0] * d[0] + g[1] * d[1] + g[2] * d[2]);
            // without a branch the processor cannot mispredict: the sum never is -0.0, so
            // adding 0.0 where the crate adds nothing leaves it as it is
            *value += if attn > 0.0 { contribution } else { 0.0 };
        }
    }
}

impl NoiseFn<f64, 2> for SuperSimplex {
    #[inline]
    fn get(&self, [x, y]: [f64; 2]) -> f64 {
        let to_simplex = (0.0 + x + y) * TO_SIMPLEX_CONSTANT_2D;
        let point = [x + to_simplex, y + to_simplex];
        let base_i = [base(point[0]), base(point[1])];
        let rel = [point[0] - base_i[0] as f64, point[1] - base_i[1] as f64];
        // each of `rel` lies in [0, 1], so the floor of their sum is its truncation
        let sum = 0.0 + rel[0] + rel[1];
        let region_sum = (sum as u8) as f64;
        let index = usize::from(region_sum >= 1.0) << 2
            | usize::from(rel[0] - rel[1] * 0.5 + 1.0 - region_sum * 0.5 >= 1.0) << 3
            | usize::from(rel[1] - rel[0] * 0.5 + 1.0 - region_sum * 0.5 >= 1.0) << 4;
        let to_real = sum * TO_REAL_CONSTANT_2D;
        let real = [rel[0] + to_real, rel[1] + to_real];
        let mut value = 0.0;
        for (lattice, offset) in &LATTICE_LOOKUP_2D[index..index + 4] {
            let d = [real[0] + offset[0], real[1] + offset[1]];
            let attn = (2.0 / 3.0) - (0.0 + d[0] * d[0] + d[1] * d[1]);
            let at = [
                base_i[0] + lattice[0] as isize,
                base_i[1] + lattice[1] as isize,
            ];
            let g = GRADIENTS_2D[self.hash2(at) % 8];
            let contribution = attn.powi(4) * (0.0 + g[0] * d[0] + g[1] * d[1]);
            // as in `lattice_3d`, without a branch
            value += if attn > 0.0 { contribution } else { 0.0 };
        }
        value * NORM_CONSTANT_2D
    }
}

impl NoiseFn<f64, 3> for SuperSimplex {
    #[inline]
    fn get(&self, [x, y, z]: [f64; 3]) -> f64 {
        let to_simplex = (0.0 + x + y + z) * TO_SIMPLEX_CONSTANT_3D;
        let point = [-(x + to_simplex), -(y + to_simplex), -(z + to_simplex)];
        let second = [point[0] + 512.5, point[1] + 512.5, point[2] + 512.5];
        let mut value = 0.0;
        self.lattice_3d(point, &mut value);
        self.lattice_3d(second, &mut value);
        value * NORM_CONSTANT_3D
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::splitmix64;

    /// A coordinate from `bits`: mostly within a few thousand of the origin, at any fraction,
    /// sometimes a whole number or a half, where the lattices' regions meet.
    fn coordinate(bits: u64) -> f64 {
        let value = (bits >> 11) as f64 / (1u64 << 53) as f64 * 8000.0 - 4000.0;
        match bits % 8 {
            0 => value.round(),
            1 => value.round() + 0.5,
            2 => value * 1e-3,
            _ => value,
        }
    }

    /// The bug caught: a port that differs from the crate by a single bit anywhere, which would
    /// change every world.
    #[test]
    fn the_noise_is_the_crate_s_to_the_bit() {
        for seed in [0, 1, 42, 0xdead_beef, u32::MAX] {
            let ours = SuperSimplex::new(seed);
            let theirs = noise::SuperSimplex::new(seed);
            let mut bits = splitmix64(u64::from(seed));
            let mut next = || {
                bits = splitmix64(bits);
                coordinate(bits)
            };
            for _ in 0..200_000 {
                let flat = [next(), next()];
                assert_eq!(
                    ours.get(flat).to_bits(),
                    theirs.get(flat).to_bits(),
                    "{seed} {flat:?}"
                );
                let space = [next(), next(), next()];
                assert_eq!(
                    ours.get(space).to_bits(),
                    theirs.get(space).to_bits(),
                    "{seed} {space:?}"
                );
            }
            for corner in [[0.0, 0.0, 0.0], [-0.0, -2.0, 1.0], [-1.0, 0.5, -0.5]] {
                assert_eq!(ours.get(corner).to_bits(), theirs.get(corner).to_bits());
                let flat = [corner[0], corner[1]];
                assert_eq!(ours.get(flat).to_bits(), theirs.get(flat).to_bits());
            }
        }
    }

    /// How much faster than the crate it is. Run in release with `--ignored --nocapture`.
    #[test]
    #[ignore = "benchmark: run it in release with --ignored"]
    fn bench_super_simplex() {
        use std::hint::black_box;
        use std::time::Instant;
        let points: Vec<[f64; 3]> = (0..1_000_000u64)
            .map(|i| {
                let bits = splitmix64(i);
                [
                    coordinate(bits),
                    coordinate(splitmix64(bits)),
                    coordinate(bits.rotate_left(17)),
                ]
            })
            .collect();
        let ours = SuperSimplex::new(42);
        let theirs = noise::SuperSimplex::new(42);
        let time = |name: &str, f: &dyn Fn(&[f64; 3]) -> f64| {
            let start = Instant::now();
            let sum: f64 = points.iter().map(|p| f(black_box(p))).sum();
            let ns = start.elapsed().as_secs_f64() * 1e9 / points.len() as f64;
            println!("{name}: {ns:.1} ns a point ({sum})");
        };
        for _ in 0..2 {
            time("crate 3D", &|p| theirs.get(*p));
            time("ours 3D", &|p| ours.get(*p));
            time("crate 2D", &|p| theirs.get([p[0], p[1]]));
            time("ours 2D", &|p| ours.get([p[0], p[1]]));
        }
    }
}
