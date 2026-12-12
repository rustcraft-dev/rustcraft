//! The Pâle, the moon: its ground is the six sheets `GROUND` of the map (the engine's
//! `world::globe`), the faces of a cube spread on a ball of radius `RADIUS`, so that one walks
//! around it with its down always the same. A skin of regolith a few blocks deep over anorthosite
//! with veins of meteoric iron down to bedrock, and craters all over.
//!
//! The relief is made on the ball, where the sheets have no edge (`Place`), in blocks of the
//! ball. A crater is a parabolic bowl rising to a raised rim at its radius and falling back to
//! the ground at `RIM_REACH` radii. The younger (smaller) cut the older. The deeper ones hold ice
//! on their floors and some a lit gravity crystal in their wall. Dark seas lie under the craters,
//! a little lower than the rest. A spire of dark rock stands on each of the eight corners, which
//! the engine lets nobody into.

use crate::ball::vein;
use crate::hash::{apart, hash, noise_at, smoothstep, splitmix64, unit, way};
use crate::{Box3, Material, Way};

/// Its ground in the map: the engine's `Sheets`, in its terms.
pub const GROUND: Ground = Ground {
    side: 320,
    pitch: 576,
    middle: [0, 0],
    sea: 2688,
    bottom: 2560,
    top: 2912,
    corner: 5.0,
};
/// The radius of its ball, as wide as its sheets: `side / sqrt(4π / 6)`.
pub const RADIUS: f32 = 221.117;
/// The share of the world's gravity it pulls with.
pub const STRENGTH: f32 = 0.4;

/// What it was in the worlds made before its sheets: a ball of this radius, `OLD_DISTANCE` blocks
/// from the origin's column in a direction drawn from the seed, at this height.
pub const OLD_RADIUS: f32 = 192.0;
const OLD_CENTRE_Y: i32 = 4200;
const OLD_DISTANCE: i32 = 800;

/// The centre cell of the ball it was in the world of `seed`.
pub fn old_centre(seed: u64) -> [i32; 3] {
    let key = splitmix64(seed ^ SALT_PLACE);
    // a point of the circle around the origin's column, in integers
    let dx = (key % (2 * OLD_DISTANCE as u64 + 1)) as i32 - OLD_DISTANCE;
    let dz = (OLD_DISTANCE * OLD_DISTANCE - dx * dx).isqrt();
    let back = (key >> 32) & 1 == 1;
    [dx, OLD_CENTRE_Y, if back { -dz } else { dz }]
}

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
    fn corner_gap(&self, at: [i32; 2]) -> f32 {
        let aside = at.map(|c| self.side as f32 / 2.0 - (c as f32 + 0.5).abs());
        (aside[0] * aside[0] + aside[1] * aside[1]).sqrt()
    }
}

/// Where a column of `GROUND` is on the ball: the way to it from the middle, a unit, and how wide
/// a block is there, in blocks of the ball. The engine's (`terrain::place_on_ball`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    pub way: [f32; 3],
    pub scale: f32,
}

/// What gives the place of the column `(x, z)`.
pub type Lay = fn(i32, i32) -> Place;

/// How many craters are drawn, and their radii, the smallest more often.
const CRATERS: i32 = 190;
const SMALLEST_CRATER: f32 = 4.0;
const LARGEST_CRATER: f32 = 44.0;
/// Where a crater's rim falls back to the ball, in radii.
const RIM_REACH: f32 = 1.5;
/// A crater's depth and the height of its rim, as shares of its radius, plus a block.
const DEPTH_SHARE: f32 = 0.3;
const RIM_SHARE: f32 = 0.11;
/// A crater at least this deep holds ice on its floor, within this share of its radius, so deep.
const ICY_DEPTH: f32 = 7.0;
const ICY_FLOOR: f32 = 0.45;
const ICE_DEPTH: f32 = 2.0;
/// A crater of at least this radius may hold gravity crystals in its wall: this chance in a
/// hundred, one or two.
const CRYSTAL_RADIUS: f32 = 12.0;
const CRYSTAL_CHANCE: u64 = 45;
/// The skin of regolith, in blocks: this, and up to two more in patches of `SKIN_PATCH` blocks.
const SKIN: f32 = 3.0;
const SKIN_PATCH: i32 = 5;
/// The layers of bedrock at the bottom: one whole, then fewer and fewer of its blocks.
const BEDROCK: i32 = 4;
/// The spires of the corners: how wide at the foot, how tall, and how wide left at the top.
const SPIRE_FOOT: f32 = 11.0;
const SPIRE_HEIGHT: f32 = 56.0;
const SPIRE_TOP: f32 = 6.0;
/// The smallest scale the relief is drawn at: near a corner the blocks are smaller, and as many
/// more would be needed.
const LEAST_SCALE: f32 = 0.45;
/// The seas, plains of dark rock a little lower than the rest: how far apart, and how low.
const SEA_SPACING: f32 = 120.0;
const SEA_DEPTH: f32 = 3.0;
const ORES: [(u64, Material); 1] = [(14, Material::MeteoricIron)];

const SALT_PLACE: u64 = 0x5041_4C45;
const SALT_CRATER: u64 = 1;
const SALT_CRYSTAL: u64 = 2;
const SALT_SKIN: u64 = 4;
const SALT_BEDROCK: u64 = 7;
const SALT_SEA: u64 = 5;

/// A crater: its middle on the ball, its radius, the depth of its bowl and the height of its rim.
#[derive(Debug, Clone, Copy)]
struct Crater {
    middle: [f32; 3],
    /// The column of its middle.
    column: [i32; 2],
    radius: f32,
    depth: f32,
    rim: f32,
}

impl Crater {
    fn icy(&self) -> bool {
        self.depth >= ICY_DEPTH
    }
}

/// The Pâle of a world.
#[derive(Debug, Clone)]
pub struct Pale {
    key: u64,
    lay: Lay,
    /// The larger first: the smaller, younger, cut them.
    craters: Vec<Crater>,
    /// The lit gravity crystals, by their cell, each with its way.
    crystals: Vec<([i32; 3], Way)>,
}

/// The ground of a column: how high it is, in the map, what lies on it, and the foot of the spire
/// over it.
#[derive(Debug, Clone, Copy)]
struct Column {
    at: [i32; 2],
    top: f32,
    skin: Material,
    corner: f32,
}

impl Pale {
    /// The Pâle of the world of `seed`.
    pub fn new(seed: u64, lay: Lay) -> Self {
        let key = splitmix64(seed ^ SALT_PLACE);
        let mut pale = Self {
            key,
            lay,
            craters: plan_craters(key, lay),
            crystals: Vec::new(),
        };
        pale.crystals = pale.plan_crystals();
        pale
    }

    /// The boxes of cells its ground may fill, one for each sheet.
    pub fn cell_boxes(&self) -> Vec<Box3> {
        let half = GROUND.side / 2;
        let top = GROUND.sea + SPIRE_HEIGHT as i32 + 40;
        GROUND
            .centres()
            .iter()
            .map(|[x, z]| {
                (
                    [x - half, GROUND.bottom, z - half],
                    [x + half - 1, top, z + half - 1],
                )
            })
            .collect()
    }

    /// The lit gravity crystals, by their cell, each with its way.
    pub fn crystals(&self) -> impl Iterator<Item = ([i32; 3], Way)> + '_ {
        self.crystals.iter().copied()
    }

    /// How much of a sea there is at `on`, a point of the ball: 0 to 1 over its shore.
    fn sea(&self, on: [f32; 3]) -> f32 {
        let shore = noise_at(self.key, SALT_SEA, on, 13.0) * 0.07;
        let low = noise_at(self.key, SALT_SEA + 1, on, SEA_SPACING);
        smoothstep(0.2, 0.26, low + shore)
    }

    /// The height of the ground over the ball toward `way`, and what lies on it.
    fn ground(&self, way: [f32; 3], craters: &[Crater]) -> (f32, Material) {
        let on = way.map(|c| c * RADIUS);
        let sea = self.sea(on);
        let floor = -SEA_DEPTH * sea;
        let mut ground = floor;
        let mut skin = if sea > 0.5 {
            Material::DarkRock
        } else {
            Material::Regolith
        };
        for crater in craters {
            let t = apart(on, crater.middle) / crater.radius;
            if t < 1.0 {
                ground = floor - crater.depth + (crater.depth + crater.rim) * t * t;
                skin = if crater.icy() && t < ICY_FLOOR {
                    Material::Ice
                } else {
                    Material::Regolith
                };
            } else if t < RIM_REACH {
                let f = (RIM_REACH - t) / (RIM_REACH - 1.0);
                let rim = floor + crater.rim * f * f;
                if rim > ground {
                    (ground, skin) = (rim, Material::Regolith);
                }
            }
        }
        (ground, skin)
    }

    /// The ground of the column `(x, z)`, if it is on a sheet.
    fn column(&self, x: i32, z: i32, craters: &[Crater]) -> Option<Column> {
        let corner = GROUND.corner_gap(GROUND.on_sheet(x, z)?);
        let place = (self.lay)(x, z);
        let (height, skin) = self.ground(place.way, craters);
        Some(Column {
            at: [x, z],
            top: GROUND.sea as f32 + height / place.scale.max(LEAST_SCALE),
            skin,
            corner,
        })
    }

    /// What the cell of `column` at the height `y` is made of, if anything, but for the crystals.
    fn rock(&self, column: &Column, y: i32) -> Option<Material> {
        if y < GROUND.bottom {
            return None;
        }
        let cell = [column.at[0], y, column.at[1]];
        let low = y - GROUND.bottom;
        let h = || hash(self.key, SALT_BEDROCK, cell) % BEDROCK as u64;
        if low == 0 || (low < BEDROCK && h() >= low as u64) {
            return Some(Material::Bedrock);
        }
        let high = (y - GROUND.sea) as f32;
        let spire = SPIRE_FOOT + (SPIRE_TOP - SPIRE_FOOT) * (high / SPIRE_HEIGHT).clamp(0.0, 1.0);
        if high < SPIRE_HEIGHT && column.corner < spire {
            return Some(Material::DarkRock);
        }
        let depth = column.top - y as f32;
        if depth <= 0.0 {
            return None;
        }
        if column.skin == Material::Ice && depth < ICE_DEPTH {
            return Some(Material::Ice);
        }
        let patch = cell.map(|c| c.div_euclid(SKIN_PATCH));
        let deep = SKIN + (hash(self.key, SALT_SKIN, patch) % 3) as f32;
        if depth < deep && column.skin != Material::Ice {
            return Some(column.skin);
        }
        Some(vein(self.key, &ORES, cell).unwrap_or(Material::Anorthosite))
    }

    /// What the cell `cell` is made of, if anything: one cell, for the tests.
    pub fn material_at(&self, cell: [i32; 3]) -> Option<Material> {
        let crystal = self.crystals.iter().find(|(at, _)| *at == cell);
        if let Some(&(_, way)) = crystal {
            return Some(Material::Crystal(way));
        }
        self.rock(&self.column(cell[0], cell[2], &self.craters)?, cell[1])
    }

    pub fn fill_chunk(&self, low: [i32; 3], put: &mut dyn FnMut(usize, Material)) -> bool {
        let met = self.cell_boxes().into_iter().any(|boxed| {
            let high = low.map(|c| c + 15);
            crate::meet(boxed, (low, high))
        });
        if !met {
            return false;
        }
        // the craters around the chunk, as far as its blocks reach on the ball
        let on = (self.lay)(low[0] + 7, low[2] + 7).way.map(|c| c * RADIUS);
        let near: Vec<Crater> = self
            .craters
            .iter()
            .filter(|c| apart(on, c.middle) < RIM_REACH * c.radius + 24.0)
            .copied()
            .collect();
        let mut any = false;
        for x in 0..16 {
            for z in 0..16 {
                let Some(column) = self.column(low[0] + x, low[2] + z, &near) else {
                    continue;
                };
                for y in 0..16 {
                    if let Some(material) = self.rock(&column, low[1] + y) {
                        put(
                            crate::cell_index(x as usize, y as usize, z as usize),
                            material,
                        );
                        any = true;
                    }
                }
            }
        }
        for (at, way) in self.crystals() {
            let local = [0, 1, 2].map(|i| at[i] - low[i]);
            if local.iter().all(|c| (0..16).contains(c)) {
                let [x, y, z] = local.map(|c| c as usize);
                put(crate::cell_index(x, y, z), Material::Crystal(way));
                any = true;
            }
        }
        any
    }

    /// The lit gravity crystals of the walls of the larger craters: each in the air over the
    /// bowl's slope, most of the way out to the rim, facing a block that holds it.
    fn plan_crystals(&self) -> Vec<([i32; 3], Way)> {
        let mut crystals: Vec<([i32; 3], Way)> = Vec::new();
        for (index, crater) in self.craters.iter().enumerate() {
            let h = |k: i32| hash(self.key, SALT_CRYSTAL, [index as i32, k, 0]);
            if crater.radius < CRYSTAL_RADIUS || h(0) % 100 >= CRYSTAL_CHANCE {
                continue;
            }
            for k in 0..1 + (h(1) % 2) as i32 {
                // most of the way out of the bowl, toward a drawn side, on the same sheet
                let side = way(self.key, SALT_CRYSTAL, [index as i32, k]);
                let length = (side[0] * side[0] + side[2] * side[2]).sqrt();
                if length < 0.2 {
                    continue;
                }
                let [cx, cz] = crater.column;
                let far = 0.8 * crater.radius / (self.lay)(cx, cz).scale.max(LEAST_SCALE);
                let aside = |c: f32| (c / length * far).round() as i32;
                let (x, z) = (cx + aside(side[0]), cz + aside(side[2]));
                let Some(column) = self.column(x, z, &self.craters) else {
                    continue;
                };
                let solid = |[x, y, z]: [i32; 3]| {
                    let column = self.column(x, z, &self.craters);
                    column.is_some_and(|column| self.rock(&column, y).is_some())
                };
                // the first cell of air over the ground there
                let at = [x, column.top.ceil() as i32, z];
                if solid(at) {
                    continue;
                }
                let holder = [0, 1, 2]
                    .into_iter()
                    .flat_map(|axis| [Way::along(axis, 1), Way::along(axis, -1)])
                    .find(|way| {
                        let step = way.step();
                        solid([0, 1, 2].map(|i| at[i] + step[i]))
                    });
                if let Some(way) = holder {
                    if crystals.iter().all(|(other, _)| *other != at) {
                        crystals.push((at, way));
                    }
                }
            }
        }
        crystals
    }
}

/// The craters of the Pâle of `key`, the larger first, so that the smaller, younger, cut them.
fn plan_craters(key: u64, lay: Lay) -> Vec<Crater> {
    let mut craters: Vec<Crater> = Vec::new();
    for index in 0..CRATERS {
        let t = unit(hash(key, SALT_CRATER, [index, -1, 0]));
        let radius = SMALLEST_CRATER + (LARGEST_CRATER - SMALLEST_CRATER) * t * t * t;
        // overlaps, but no crater nearly on another's middle
        let place = (0..8)
            .map(|attempt| {
                let h = hash(key, SALT_CRATER, [index, attempt, 1]);
                let centre = GROUND.centres()[(h % 6) as usize];
                let aside = |h: u64| (unit(h) * GROUND.side as f32) as i32 - GROUND.side / 2;
                let column = [centre[0] + aside(h), centre[1] + aside(splitmix64(h))];
                let middle = lay(column[0], column[1]).way.map(|c| c * RADIUS);
                (column, middle)
            })
            .find(|(_, middle)| {
                craters
                    .iter()
                    .all(|c| apart(c.middle, *middle) >= 0.6 * (c.radius + radius))
            });
        craters.extend(place.map(|(column, middle)| Crater {
            middle,
            column,
            radius,
            depth: DEPTH_SHARE * radius + 1.0,
            rim: RIM_SHARE * radius + 1.0,
        }));
    }
    craters.sort_by(|a, b| b.radius.total_cmp(&a.radius));
    craters
}
