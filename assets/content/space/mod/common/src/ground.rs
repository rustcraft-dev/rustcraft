//! The ground of a planet: six flat square sheets of the map (the engine's `world::globe`), the
//! faces of a cube spread on a ball, so that one walks around it with its down always the same.
//! Every planet has some, with bedrock at the bottom and a spire on each of the eight corners,
//! which the engine lets nobody into; its relief is made on the ball, where the sheets have no
//! edge (`Place`).

use crate::hash::{hash, unit};
use crate::{Box3, Material};

/// How high over the sea of its sheets the ground of a planet may rise, in blocks: what the
/// engine's ships wait for the chunks of (twice its `solar::RELIEF`).
pub const RELIEF: i32 = 64;
/// The spires of the corners: how wide at the foot, how tall, and how wide left at the top.
const SPIRE_FOOT: f32 = 11.0;
pub const SPIRE_HEIGHT: f32 = 56.0;
const SPIRE_TOP: f32 = 6.0;
/// The smallest scale the relief is drawn at: near a corner the blocks are smaller, and as many
/// more would be needed.
pub const LEAST_SCALE: f32 = 0.45;
/// The layers of bedrock at the bottom: one whole, then fewer and fewer of its blocks.
const BEDROCK: i32 = 4;
const SALT_BEDROCK: u64 = 7;

/// The side of the cells the veins of ore are drawn in, at most one in each, and the salt.
const VEIN_CELL: i32 = 12;
const SALT_VEIN: u64 = 0x5645_494E;

/// The sheets of the ground of a round planet (the mod API's `sheets`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ground {
    pub side: i32,
    pub pitch: i32,
    pub middle: [i32; 2],
    pub sea: i32,
    pub bottom: i32,
    pub top: i32,
    pub corner: f32,
}

/// Where the sheets lie in the map, in pitches from the middle of the first.
const LAYOUT: [[i32; 2]; 6] = [[0, 0], [1, 0], [-1, 0], [0, 1], [0, -1], [1, 1]];

impl Ground {
    /// The middles of its sheets.
    pub fn centres(&self) -> [[i32; 2]; 6] {
        LAYOUT.map(|at| [0, 1].map(|i| self.middle[i] + at[i] * self.pitch))
    }

    /// How far the column `(x, z)` is from the middle of the sheet it is on, if it is on one.
    pub fn on_sheet(&self, x: i32, z: i32) -> Option<[i32; 2]> {
        let half = self.side / 2;
        let within = |c: i32| (-half..half).contains(&c);
        self.centres()
            .into_iter()
            .map(|centre| [x - centre[0], z - centre[1]])
            .find(|[a, b]| within(*a) && within(*b))
    }

    /// How far the middle of a column at `at` from the middle of its sheet is from the nearest
    /// corner.
    pub fn corner_gap(&self, at: [i32; 2]) -> f32 {
        let aside = at.map(|c| self.side as f32 / 2.0 - (c as f32 + 0.5).abs());
        (aside[0] * aside[0] + aside[1] * aside[1]).sqrt()
    }

    /// The boxes of cells it may fill, one for each sheet, up to `over` blocks over its sea.
    pub fn cell_boxes(&self, over: i32) -> Vec<Box3> {
        let half = self.side / 2;
        self.centres()
            .iter()
            .map(|[x, z]| {
                (
                    [x - half, self.bottom, z - half],
                    [x + half - 1, self.sea + over - 1, z + half - 1],
                )
            })
            .collect()
    }

    /// Whether it may fill cells of the chunk whose lowest cell is `low`.
    pub fn meets(&self, low: [i32; 3], over: i32) -> bool {
        let chunk = (low, low.map(|c| c + 15));
        let boxes = self.cell_boxes(over);
        boxes.into_iter().any(|boxed| crate::meet(boxed, chunk))
    }

    /// Calls `put` with each cell of the chunk whose lowest cell is `low` that `material` fills,
    /// told the column of the cell (`column`, none off the sheets) and its height, and returns
    /// whether any was.
    pub fn fill_chunk<C>(
        low: [i32; 3],
        column: impl Fn(i32, i32) -> Option<C>,
        material: impl Fn(&C, i32) -> Option<Material>,
        put: &mut dyn FnMut(usize, Material),
    ) -> bool {
        let mut any = false;
        for x in 0..16 {
            for z in 0..16 {
                let Some(column) = column(low[0] + x, low[2] + z) else {
                    continue;
                };
                for y in 0..16 {
                    if let Some(material) = material(&column, low[1] + y) {
                        let index = crate::cell_index(x as usize, y as usize, z as usize);
                        put(index, material);
                        any = true;
                    }
                }
            }
        }
        any
    }

    /// Whether `cell`, of the planet of `key`, is of its bedrock: one layer whole at the bottom,
    /// then fewer and fewer blocks.
    pub fn is_bedrock(&self, key: u64, cell: [i32; 3]) -> bool {
        let low = cell[1] - self.bottom;
        let h = || hash(key, SALT_BEDROCK, cell) % BEDROCK as u64;
        low == 0 || (0..BEDROCK).contains(&low) && h() >= low as u64
    }

    /// Whether the cells at the height `y` of a column `corner` blocks from a corner are in the
    /// spire that stands there.
    pub fn in_spire(&self, corner: f32, y: i32) -> bool {
        let high = (y - self.sea) as f32;
        let wide = SPIRE_FOOT + (SPIRE_TOP - SPIRE_FOOT) * (high / SPIRE_HEIGHT).clamp(0.0, 1.0);
        high < SPIRE_HEIGHT && corner < wide
    }
}

/// Where a column of a ground is on the ball: the way to it from the middle, a unit, and how wide
/// a block is there, in blocks of the ball. The engine's (`terrain::place_on_ball`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    pub way: [f32; 3],
    pub scale: f32,
}

/// What gives the place of the column `(x, z)` of a ground.
pub type Lay = fn(&Ground, i32, i32) -> Place;

/// The ore of the vein that holds the cell at `off` from the centre of the planet of `key`, if
/// one does: balls of a few blocks, at most one in each cell of `VEIN_CELL`. `ores` are the
/// chances in a hundred, summed, that a cell holds a vein of each.
pub fn vein(key: u64, ores: &[(u64, Material)], off: [i32; 3]) -> Option<Material> {
    let cell = off.map(|c| c.div_euclid(VEIN_CELL));
    let h = hash(key, SALT_VEIN, cell);
    let &(_, ore) = ores.iter().find(|(below, _)| h % 100 < *below)?;
    let draw = |k: u32| (unit(h.rotate_left(k)) * (VEIN_CELL - 4) as f32) as i32 + 2;
    let centre = [draw(13), draw(29), draw(47)];
    let local = [0, 1, 2].map(|i| off[i].rem_euclid(VEIN_CELL) - centre[i]);
    let squares: i32 = local.iter().map(|c| c * c).sum();
    (squares <= 2 + (h >> 60) as i32 % 4).then_some(ore)
}
