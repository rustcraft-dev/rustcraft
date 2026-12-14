//! Rouille, the rust planet: dunes of red dust, flat-topped mesas whose cliffs show the strata
//! of the rock, canyons winding between them, and caps of snow at its two poles. Its relief is made
//! on the ball, in blocks of the ball (`ground`).

use crate::ground::{vein, Ground, Lay, LEAST_SCALE, RELIEF};
use crate::hash::{noise_at, smoothstep, splitmix64};
use crate::Material;

/// Its ground in the map, far enough aside from the other planets' for none to be seen from
/// another.
pub const GROUND: Ground = Ground {
    side: 384,
    pitch: 640,
    middle: [-4096, 2048],
    sea: 2688,
    bottom: 2560,
    top: 2912,
    corner: 5.0,
};
/// The radius of its ball, as wide as its sheets: `side / sqrt(4π / 6)`.
pub const RADIUS: f32 = 265.34;
pub const STRENGTH: f32 = 0.6;
/// The density of its air: too thin to breathe, thick enough for a parachute.
pub const AIR: f32 = 0.3;

/// The size of the mesas and of the canyons' bends, in blocks, the steps of a mesa, and how deep a
/// canyon goes.
const MESA_SPACING: f32 = 62.0;
const MESA_STEPS: [(f32, f32); 2] = [(0.28, 9.0), (0.5, 9.0)];
/// How steep the cliffs are: the share of the mesas' noise a step rises over.
const CLIFF: f32 = 0.035;
const CANYON_SPACING: f32 = 84.0;
const CANYON_WIDTH: f32 = 0.1;
const CANYON_DEPTH: f32 = 15.0;
/// The dunes: how far apart their crests are, how long, and how high.
const DUNE_ACROSS: f32 = 13.0;
const DUNE_ALONG: f32 = 46.0;
const DUNE_HEIGHT: f32 = 4.5;
/// The skin of dust, in blocks, and of the snow on the poles.
const DUST: f32 = 3.5;
const SNOW: f32 = 1.5;
/// How near the axis the snow starts, as the cosine.
const POLES: f32 = 0.9;
/// The thickness of a stratum, and the rocks of the strata in their order.
const STRATUM: f32 = 2.5;
const STRATA: [Material; 8] = [
    Material::RustRock,
    Material::RustRock,
    Material::OrangeClay,
    Material::RustRock,
    Material::RedClay,
    Material::RustRock,
    Material::BrownClay,
    Material::OrangeClay,
];
const ORES: [(u64, Material); 3] = [
    (16, Material::IronOre),
    (24, Material::CopperOre),
    (29, Material::GoldOre),
];

const SALT: u64 = 0x524F_5549;

/// Rouille, in a world.
#[derive(Debug, Clone)]
pub struct Rouille {
    key: u64,
    lay: Lay,
}

/// The ground of a column: how high it is, in the map, whether it is a cliff, and what its rock
/// is drawn from.
#[derive(Debug, Clone, Copy)]
struct Column {
    at: [i32; 2],
    way: [f32; 3],
    /// How wide a block is there on the ball (`LEAST_SCALE`).
    scale: f32,
    top: f32,
    cliff: bool,
    snowy: bool,
    corner: f32,
}

impl Rouille {
    /// `lay` is the engine's: where the columns of a ground are on its ball.
    pub fn new(seed: u64, lay: Lay) -> Self {
        Self {
            key: splitmix64(seed ^ SALT),
            lay,
        }
    }

    /// The height of the ground over the ball toward `way`, and whether it is a cliff.
    fn ground(&self, way: [f32; 3]) -> (f32, bool) {
        let on = way.map(|c| c * RADIUS);
        let noise = |salt: u64, at: [f32; 3], spacing: f32| noise_at(self.key, salt, at, spacing);
        // a finer noise frays the edges
        let fray = noise(1, on, 11.0) * 0.06;
        let high = noise(2, on, MESA_SPACING) + fray;
        let (mut mesa, mut cliff) = (0.0, false);
        for (from, step) in MESA_STEPS {
            let up = smoothstep(from, from + CLIFF, high);
            mesa += step * up;
            cliff |= up > 0.0 && up < 1.0;
        }
        let bend = noise(3, on, CANYON_SPACING).abs() + fray.abs();
        let dug = 1.0 - smoothstep(CANYON_WIDTH * 0.45, CANYON_WIDTH, bend);
        // no canyon through a mesa
        let dug = dug * (1.0 - smoothstep(0.1, MESA_STEPS[0].0, high));
        cliff |= dug > 0.02 && dug < 0.98;
        // the dunes: crests across the wind, which blows along x, bent by a wide noise
        let bent = noise(4, on, 37.0) * 9.0;
        let swept = [
            (on[0] + bent) / DUNE_ACROSS,
            on[1] / DUNE_ALONG,
            on[2] / DUNE_ALONG,
        ];
        let crest = 1.0 - noise(5, swept, 1.0).abs();
        let flat = (1.0 - dug) * (1.0 - smoothstep(0.1, MESA_STEPS[0].0, high));
        let dunes = DUNE_HEIGHT * crest * crest * crest * flat;
        (dunes + mesa - CANYON_DEPTH * dug, cliff)
    }

    /// The ground of the column `(x, z)`, if it is on a sheet.
    fn column(&self, x: i32, z: i32) -> Option<Column> {
        let corner = GROUND.corner_gap(GROUND.on_sheet(x, z)?);
        let place = (self.lay)(&GROUND, x, z);
        let scale = place.scale.max(LEAST_SCALE);
        let (height, cliff) = self.ground(place.way);
        let fray = noise_at(self.key, 6, place.way.map(|c| c * RADIUS), 17.0) * 0.03;
        Some(Column {
            at: [x, z],
            way: place.way,
            scale,
            top: GROUND.sea as f32 + height / scale,
            cliff,
            snowy: place.way[1].abs() + fray > POLES,
            corner,
        })
    }

    /// What the cell of `column` at the height `y` is made of, if anything.
    fn material(&self, column: &Column, y: i32) -> Option<Material> {
        if y < GROUND.bottom {
            return None;
        }
        let cell = [column.at[0], y, column.at[1]];
        if GROUND.is_bedrock(self.key, cell) {
            return Some(Material::Bedrock);
        }
        let depth = column.top - y as f32;
        // a spire is a tall butte, as its mesas
        if GROUND.in_spire(column.corner, y) {
            return Some(self.rock(column, cell));
        }
        if depth <= 0.0 {
            return None;
        }
        if column.snowy && depth < 2.0 * SNOW {
            return Some(if depth < SNOW {
                Material::Snow
            } else {
                Material::Ice
            });
        }
        Some(if depth < DUST && !column.cliff {
            Material::RustDust
        } else {
            self.rock(column, cell)
        })
    }

    /// The rock under its dust: strata as deep all around, a little bent, and ore.
    fn rock(&self, column: &Column, cell: [i32; 3]) -> Material {
        if let Some(ore) = vein(self.key, &ORES, cell) {
            return ore;
        }
        let far = RADIUS + (cell[1] - GROUND.sea) as f32 * column.scale;
        let bent = far + noise_at(self.key, 7, column.way.map(|c| c * far), 40.0) * 3.0;
        STRATA[(bent / STRATUM) as usize % STRATA.len()]
    }

    /// What the cell `cell` is made of, if anything: one cell, for the tests.
    pub fn material_at(&self, cell: [i32; 3]) -> Option<Material> {
        self.material(&self.column(cell[0], cell[2])?, cell[1])
    }

    pub fn fill_chunk(&self, low: [i32; 3], put: &mut dyn FnMut(usize, Material)) -> bool {
        GROUND.meets(low, RELIEF)
            && Ground::fill_chunk(
                low,
                |x, z| self.column(x, z),
                |column, y| self.material(column, y),
                put,
            )
    }
}
