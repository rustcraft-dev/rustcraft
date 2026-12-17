//! A drowned town: the ruins of a town sunk on the shelf. An avenue lined with columns runs from
//! a plaza with a fountain to a temple on its podium, among blocks of houses whose walls stand
//! broken, roofless, between alleys; a tower rises over them. Sand drifts into the houses,
//! corals or kelp grow on everything, sea pickles glow on the walls, and chests lie in the
//! rubble.
//!
//! The plan is drawn in local coordinates `(u, v)` around the middle, `u` along the avenue,
//! turned a quarter turn or more by the town's hash, each building standing on the ground under
//! it.

use std::collections::HashMap;

use super::*;

/// The avenue runs along `u` from `-TOWN_HALF` to `AVENUE_END`, `AVENUE_HALF` blocks each side of
/// its middle; cross streets at `CROSS_STREETS`, the plaza `PLAZA_HALF` blocks each way from the
/// middle. The temple stands from `TEMPLE_FROM` along `u`, `TEMPLE_HALF` blocks each side; the
/// tower at `TOWER`, `TOWER_RADIUS` wide.
const AVENUE_END: i32 = 19;
const AVENUE_HALF: i32 = 2;
const CROSS_STREETS: [i32; 2] = [-18, 0];
const PLAZA_HALF: i32 = 6;
const TEMPLE_FROM: i32 = 21;
const TEMPLE_HALF: i32 = 8;
const TOWER: (i32, i32) = (27, 23);
const TOWER_RADIUS: f32 = 4.5;
/// The highest a building of the town reaches: this far under the sea at least.
const UNDER_SEA: i32 = 3;

/// The town being laid out.
struct Town<'a> {
    seed: u32,
    random: PositionRandom<2>,
    middle: IVec2,
    turns: usize,
    warm: bool,
    terrain: &'a TerrainNoises,
    heights: HashMap<IVec2, i32>,
    layout: Layout,
    /// The highest block built on each column, which the corals and the kelp grow on.
    tops: HashMap<IVec2, i32>,
    /// The cells of the chests, which nothing grows over.
    chests: Vec<IVec3>,
}

/// The drowned town around `middle`, in the world of `seed`.
pub(super) fn lay_out(seed: u32, terrain: &TerrainNoises, middle: IVec2) -> Placed {
    let random = PositionRandom {
        seed,
        coords: [middle.x, middle.y],
    };
    let side = 2 * TOWN_HALF + 9;
    let low = middle - TOWN_HALF - 4;
    let shapes = terrain.column_shapes((low.x, low.y), side, side);
    let heights = shapes
        .iter()
        .enumerate()
        .map(|(i, shape)| {
            let i = i as i32;
            (low + IVec2::new(i % side, i / side), shape.height)
        })
        .collect();
    let mut town = Town {
        seed,
        middle,
        turns: random.below(SALT_TOWN + 1, 4) as usize,
        warm: terrain.climate_at(middle.x, middle.y).temperature > 0.2,
        terrain,
        heights,
        layout: Layout::default(),
        tops: HashMap::new(),
        chests: Vec::new(),
        random,
    };
    town.streets();
    town.houses();
    town.temple();
    town.tower();
    town.overgrowth();
    let height = town.ground(0, 0);
    town.layout.placed(middle.extend(height).xzy())
}

impl Town<'_> {
    /// The column of the town at `(u, v)`.
    fn at(&self, u: i32, v: i32) -> IVec2 {
        self.middle + rotate(IVec2::new(u, v), self.turns)
    }

    fn cell(&self, u: i32, y: i32, v: i32) -> IVec3 {
        self.at(u, v).extend(y).xzy()
    }

    /// The height of the ground at `(u, v)`.
    fn ground(&self, u: i32, v: i32) -> i32 {
        let at = self.at(u, v);
        self.heights
            .get(&at)
            .copied()
            .unwrap_or_else(|| self.terrain.column_shape(at.x, at.y).height)
    }

    /// A number in `[0, 1)` of the cell `(u, y, v)`.
    fn roll(&self, u: i32, y: i32, v: i32, salt: u64) -> f32 {
        PositionRandom {
            seed: self.seed,
            coords: self.cell(u, y, v).to_array(),
        }
        .unit(SALT_TOWN + salt)
    }

    /// Builds `id` at `(u, y, v)`, under the sea only.
    fn build(&mut self, u: i32, y: i32, v: i32, id: BlockId) {
        self.build_facing(u, y, v, id, BlockDirection::Front);
    }

    fn build_facing(&mut self, u: i32, y: i32, v: i32, id: BlockId, facing: BlockDirection) {
        if y >= SEA_LEVEL - 1 {
            return;
        }
        let at = self.cell(u, y, v);
        self.layout
            .set_facing(at, id, rotate_direction(facing, self.turns));
        let top = self.tops.entry(at.xz()).or_insert(i32::MIN);
        *top = (*top).max(y);
    }

    /// A chest at `at` facing `facing` (turned with the town), holding what `table` gives.
    fn chest(&mut self, at: IVec3, facing: BlockDirection, table: &[structure_loot::LootEntry]) {
        let loot = fill_container(self.seed, at, table);
        self.layout
            .chest(at, rotate_direction(facing, self.turns), loot);
        self.chests.push(at);
    }

    /// Leaves water at `(u, y, v)`.
    fn clear(&mut self, u: i32, y: i32, v: i32) {
        if y < SEA_LEVEL {
            let at = self.cell(u, y, v);
            self.layout.set(at, BlockId::Water);
        }
    }

    /// The stone of a ruined wall at `(u, y, v)`: hewn stone, mossy, cobbled, or limestone.
    fn masonry(&self, u: i32, y: i32, v: i32) -> BlockId {
        match self.roll(u, y, v, 1) {
            r if r < 0.5 => BlockId::HewnStone,
            r if r < 0.66 => BlockId::Cobblestone,
            r if r < 0.8 => named_block("moss", BlockId::Cobblestone),
            r if r < 0.92 => BlockId::Limestone,
            _ => named_block("polished_limestone", BlockId::Limestone),
        }
    }

    /// Whether `(u, v)` is a street, the avenue or the plaza.
    fn street(u: i32, v: i32) -> bool {
        let avenue = v.abs() <= AVENUE_HALF && u <= AVENUE_END;
        let cross = CROSS_STREETS.iter().any(|&c| (u - c).abs() <= 1) && v.abs() < TOWN_HALF - 1;
        let plaza = u.abs() <= PLAZA_HALF && v.abs() <= PLAZA_HALF;
        avenue || cross || plaza
    }

    /// The paving of the streets, broken and drifted over with sand, the fountain of the plaza
    /// and the columns along the avenue.
    fn streets(&mut self) {
        let paving = [
            BlockId::HewnStone,
            BlockId::HewnStone,
            BlockId::Cobblestone,
            named_block("polished_limestone", BlockId::Limestone),
        ];
        for u in -TOWN_HALF..=TOWN_HALF {
            for v in -TOWN_HALF..=TOWN_HALF {
                if !Self::street(u, v) {
                    continue;
                }
                let g = self.ground(u, v);
                // the corals and the sponges of the sea floor leave the way open
                for y in g + 1..=g + 4 {
                    self.clear(u, y, v);
                }
                let roll = self.roll(u, g, v, 2);
                if roll < 0.8 {
                    self.build(u, g, v, paving[(roll * 5.0) as usize % paving.len()]);
                }
            }
        }
        // the fountain: a basin around a pillar, a glow on its top
        let g = self.ground(0, 0);
        for u in -3..=3_i32 {
            for v in -3..=3_i32 {
                let ring = u.abs().max(v.abs());
                if ring == 3 && self.roll(u, g, v, 3) < 0.85 {
                    self.build(u, g + 1, v, BlockId::HewnStoneSlab);
                }
            }
        }
        for y in 1..=3 {
            let block = if y == 3 {
                "chiseled_limestone"
            } else {
                "polished_limestone"
            };
            self.build(0, g + y, 0, named_block(block, BlockId::Limestone));
        }
        self.build(0, g + 4, 0, named_block("sea_pickle", BlockId::Seagrass));
        // the columns along the avenue, standing, broken or fallen
        for u in (-TOWN_HALF + 4..AVENUE_END - 2).step_by(4) {
            if u.abs() <= PLAZA_HALF {
                continue;
            }
            for v in [-AVENUE_HALF - 1, AVENUE_HALF + 1] {
                let roll = self.roll(u, 0, v, 4);
                let g = self.ground(u, v);
                if roll < 0.55 {
                    self.column(u, g, v, 6);
                } else if roll < 0.8 {
                    self.column(u, g, v, 1 + (roll * 40.0) as i32 % 3);
                } else {
                    // fallen across the avenue's side
                    self.build(
                        u,
                        g + 1,
                        v,
                        named_block("chiseled_limestone", BlockId::Limestone),
                    );
                    let out = v.signum();
                    for k in 1..=4 {
                        let gk = self.ground(u, v + out * k);
                        self.build(
                            u,
                            gk + 1,
                            v + out * k,
                            named_block("polished_limestone", BlockId::Limestone),
                        );
                    }
                }
            }
        }
    }

    /// A column of `height` blocks on the ground at `g`: a base, a shaft, and a capital if it is
    /// whole.
    fn column(&mut self, u: i32, g: i32, v: i32, height: i32) {
        let height = height.min(SEA_LEVEL - UNDER_SEA - g);
        for y in 1..=height {
            let block = if y == 1 || (y == height && height >= 5) {
                "chiseled_limestone"
            } else {
                "polished_limestone"
            };
            self.build(u, g + y, v, named_block(block, BlockId::Limestone));
        }
    }

    /// The blocks of houses between the streets, the temple and the tower aside.
    fn houses(&mut self) {
        let bands_u = [
            (-TOWN_HALF + 1, -21),
            (-16, -3),
            (3, 16),
            (TEMPLE_FROM, TOWN_HALF - 1),
        ];
        let bands_v = [
            (AVENUE_HALF + 3, TOWN_HALF - 1),
            (-TOWN_HALF + 1, -AVENUE_HALF - 3),
        ];
        let mut lot = 0;
        for &(u0, u1) in &bands_u {
            for &(v0, v1) in &bands_v {
                let mut u = u0;
                while u + 4 <= u1 {
                    lot += 1;
                    let wu = (5 + self.random.below(SALT_TOWN + 10 + lot, 4)).min(u1 - u + 1);
                    let mut v = v0;
                    while v + 4 <= v1 {
                        lot += 1;
                        let wv = (5 + self.random.below(SALT_TOWN + 10 + lot, 5)).min(v1 - v + 1);
                        let (low, high) = (IVec2::new(u, v), IVec2::new(u + wu - 1, v + wv - 1));
                        if !self.taken(low, high) && self.random.unit(SALT_TOWN + 11 + lot) > 0.12 {
                            self.house(low, high, lot);
                        }
                        v += wv + 1 + self.random.below(SALT_TOWN + 12 + lot, 2);
                    }
                    u += wu + 2 + self.random.below(SALT_TOWN + 13 + lot, 2);
                }
            }
        }
    }

    /// Whether the rectangle from `low` to `high` meets the temple, the tower or a street.
    fn taken(&self, low: IVec2, high: IVec2) -> bool {
        let temple =
            high.x >= TEMPLE_FROM - 4 && low.y <= TEMPLE_HALF + 1 && high.y >= -TEMPLE_HALF - 1;
        let tower = {
            let nearest = IVec2::new(TOWER.0, TOWER.1).clamp(low, high);
            (nearest - IVec2::new(TOWER.0, TOWER.1)).as_vec2().length() < TOWER_RADIUS + 2.0
        };
        let street = (low.x..=high.x).any(|u| (low.y..=high.y).any(|v| Self::street(u, v)));
        temple || tower || street
    }

    /// A house from `low` to `high`: its floor on the ground under its middle, its walls broken,
    /// a doorway toward the avenue, windows, a fallen roof, sand drifted in, and a chest now and
    /// then.
    fn house(&mut self, low: IVec2, high: IVec2, lot: u64) {
        let salt = SALT_TOWN + 0x100 + 8 * lot;
        let middle = (low + high) / 2;
        let f = self.ground(middle.x, middle.y);
        let tall = self.random.unit(salt) < 0.18;
        let height = if tall {
            8
        } else {
            4 + self.random.below(salt + 1, 3)
        }
        .min(SEA_LEVEL - UNDER_SEA - f);
        if height < 3 {
            return;
        }
        // the door on the side nearest the avenue, at the middle of it
        let door_v = if low.y > 0 { low.y } else { high.y };
        let roofed = self.random.unit(salt + 2) < 0.3;
        for u in low.x..=high.x {
            for v in low.y..=high.y {
                let g = self.ground(u, v);
                // its foundation down to the ground, or its floor dug into it
                for y in g + 1..f {
                    self.build(u, y, v, BlockId::Cobblestone);
                }
                for y in f + 1..=g {
                    self.clear(u, y, v);
                }
                let wall = u == low.x || u == high.x || v == low.y || v == high.y;
                let drift = self.roll(u, f, v, 5) < 0.3;
                self.build(
                    u,
                    f,
                    v,
                    if drift {
                        BlockId::Sand
                    } else {
                        BlockId::HewnStone
                    },
                );
                if !wall {
                    for y in f + 1..f + height + 3 {
                        self.clear(u, y, v);
                    }
                    if tall && self.roll(u, f + 4, v, 6) < 0.5 {
                        self.build(u, f + 4, v, BlockId::HewnStoneSlab);
                    }
                    if roofed && self.roll(u, f + height, v, 7) < 0.4 {
                        self.build(u, f + height, v, BlockId::HewnStoneSlab);
                    }
                    continue;
                }
                // a wall, its top worn down, now and then to a stump
                let wear = match self.roll(u, f, v, 8) {
                    r if r < 0.5 => 0,
                    r if r < 0.78 => 1 + (r * 10.0) as i32 % 2,
                    _ => height - 1,
                };
                let door = v == door_v && (u - middle.x).abs() <= 0;
                for y in f + 1..=f + height - wear {
                    let window = y == f + 2
                        && ((u - low.x) % 3 == 1 && (v == low.y || v == high.y)
                            || (v - low.y) % 3 == 1 && (u == low.x || u == high.x));
                    if door && y <= f + 2 || window {
                        self.clear(u, y, v);
                    } else {
                        let block = self.masonry(u, y, v);
                        self.build(u, y, v, block);
                    }
                }
                for y in f + height - wear + 1..f + height + 3 {
                    self.clear(u, y, v);
                }
            }
        }
        // a chest or a barrel in a corner
        let corner = (low.x + 1, high.y - 1);
        let corner = if door_v == high.y {
            (low.x + 1, low.y + 1)
        } else {
            corner
        };
        match self.random.unit(salt + 3) {
            r if r < 0.35 => {
                let at = self.cell(corner.0, f + 1, corner.1);
                self.chest(at, BlockDirection::Back, structure_loot::SUNKEN_CITY);
            }
            r if r < 0.6 => self.build(corner.0, f + 1, corner.1, BlockId::Barrel),
            _ => {}
        }
    }

    /// The temple at the end of the avenue: a podium with steps, a colonnade around a cella
    /// whose altar glows, a chest beside it, its roof fallen.
    fn temple(&mut self) {
        let (u0, u1, half) = (TEMPLE_FROM, TOWN_HALF - 1, TEMPLE_HALF);
        let mut sum = 0;
        let mut count = 0;
        for u in u0..=u1 {
            for v in -half..=half {
                sum += self.ground(u, v);
                count += 1;
            }
        }
        let columns = 7;
        let p = (sum / count + 2).min(SEA_LEVEL - UNDER_SEA - columns - 3);
        let polished = named_block("polished_limestone", BlockId::Limestone);
        let chiseled = named_block("chiseled_limestone", BlockId::Limestone);
        // the podium
        for u in u0..=u1 {
            for v in -half..=half {
                let g = self.ground(u, v);
                for y in g + 1..p {
                    self.build(u, y, v, BlockId::Limestone);
                }
                for y in p + 1..=g {
                    self.clear(u, y, v);
                }
                let edge = u == u0 || u == u1 || v.abs() == half;
                self.build(u, p, v, if edge { chiseled } else { polished });
            }
        }
        // the steps up from the avenue
        let stairs = named_block("limestone_stairs", BlockId::Limestone);
        for k in 1..=4 {
            let top = p - k;
            for v in -4..=4 {
                let u = u0 - k;
                let g = self.ground(u, v);
                if top <= g {
                    continue;
                }
                for y in g + 1..top {
                    self.build(u, y, v, BlockId::Limestone);
                }
                // a stair faces whoever climbs it
                self.build_facing(u, top, v, stairs, BlockDirection::Left);
            }
        }
        // the colonnade, some columns broken, their entablature where they hold it
        let (cu0, cu1, cv) = (u0 + 1, u1 - 1, half - 1);
        let mut ring = Vec::new();
        for u in (cu0..=cu1).step_by(2) {
            ring.push((u, -cv));
            ring.push((u, cv));
        }
        for v in (-cv + 2..cv).step_by(2) {
            ring.push((cu0, v));
            ring.push((cu1, v));
        }
        let mut standing = Vec::new();
        for &(u, v) in &ring {
            let whole = self.roll(u, p, v, 9) < 0.7;
            let height = if whole {
                columns
            } else {
                1 + (self.roll(u, p, v, 10) * 4.0) as i32
            };
            self.column(u, p, v, height);
            if whole {
                standing.push((u, v));
            }
        }
        let top = p + columns + 1;
        for u in cu0..=cu1 {
            for v in -cv..=cv {
                let on_ring = u == cu0 || u == cu1 || v.abs() == cv;
                let held = standing
                    .iter()
                    .any(|&(su, sv)| (su - u).abs() + (sv - v).abs() <= 1);
                if on_ring && held {
                    self.build(u, top, v, polished);
                }
            }
        }
        // the cella, its doorway toward the avenue, its altar and its chest
        let (wu0, wu1, wv): (i32, i32, i32) = (u0 + 4, u1 - 3, 3);
        for u in wu0..=wu1 {
            for v in -wv..=wv {
                let wall = u == wu0 || u == wu1 || v.abs() == wv;
                let door = u == wu0 && v.abs() <= 1;
                let wear = (self.roll(u, p, v, 11) * 3.0) as i32;
                for y in p + 1..=p + columns - 1 - wear {
                    if wall && !(door && y <= p + 3) {
                        self.build(u, y, v, BlockId::HewnStone);
                    } else {
                        self.clear(u, y, v);
                    }
                }
                if !wall && self.roll(u, p, v, 12) < 0.25 {
                    self.build(u, p + columns - 1, v, BlockId::HewnStoneSlab);
                }
            }
        }
        let altar = wu1 - 2;
        self.build(altar, p + 1, 0, chiseled);
        self.build(
            altar,
            p + 2,
            0,
            named_block("glowcrystal", BlockId::Lantern),
        );
        for v in [-wv + 1, wv - 1] {
            self.build(
                wu0 + 1,
                p + 1,
                v,
                named_block("sea_pickle", BlockId::Seagrass),
            );
        }
        let at = self.cell(altar, p + 1, 2);
        self.chest(at, BlockDirection::Left, structure_loot::TEMPLE);
    }

    /// The tower, round, its top crumbling, slits in its wall, floors fallen in, a glow at its
    /// top and a chest at its foot.
    fn tower(&mut self) {
        let (tu, tv) = TOWER;
        let g0 = self.ground(tu, tv);
        let height = (SEA_LEVEL - UNDER_SEA - g0).min(22);
        let reach = TOWER_RADIUS.ceil() as i32;
        let mut highest = (tu, g0, tv);
        for u in tu - reach..=tu + reach {
            for v in tv - reach..=tv + reach {
                let d = IVec2::new(u - tu, v - tv).as_vec2().length();
                if d >= TOWER_RADIUS {
                    continue;
                }
                let g = self.ground(u, v);
                for y in g + 1..g0 {
                    self.build(u, y, v, BlockId::Cobblestone);
                }
                if d < TOWER_RADIUS - 1.2 {
                    // inside: water, and what is left of its floors
                    for y in g0 + 1..g0 + height + 3 {
                        let floor = (y - g0) % 6 == 0 && self.roll(u, y, v, 13) < 0.45;
                        if floor {
                            self.build(u, y, v, BlockId::HewnStoneSlab);
                        } else {
                            self.clear(u, y, v);
                        }
                    }
                    self.build(u, g0, v, BlockId::HewnStone);
                    continue;
                }
                let wear = match self.roll(u, g0, v, 14) {
                    r if r < 0.4 => 0,
                    r if r < 0.8 => 1 + (r * 10.0) as i32 % 3,
                    r => 4 + (r * 10.0) as i32 % 4,
                };
                let top = g0 + height - wear;
                let facing_avenue = u < tu && (v - tv).abs() <= 1;
                for y in g0..=top {
                    let slit = (y - g0) % 5 == 3 && (u == tu || v == tv);
                    if facing_avenue && (1..=3).contains(&(y - g0)) || slit {
                        self.clear(u, y, v);
                    } else {
                        let block = if self.roll(u, y, v, 15) < 0.15 {
                            named_block("moss", BlockId::Cobblestone)
                        } else {
                            BlockId::HewnStone
                        };
                        self.build(u, y, v, block);
                    }
                }
                if top > highest.1 {
                    highest = (u, top, v);
                }
            }
        }
        self.build(
            highest.0,
            highest.1 + 1,
            highest.2,
            named_block("glowcrystal", BlockId::Lantern),
        );
        let at = self.cell(tu, g0 + 1, tv);
        self.chest(at, BlockDirection::Front, structure_loot::SUNKEN_CITY);
    }

    /// The life grown over the ruins: corals and sea pickles in a warm sea, kelp and sea grass
    /// in the others, on the tops of the walls and on the streets.
    fn overgrowth(&mut self) {
        let corals = ["tube_coral", "branching_coral", "fan_coral", "soft_coral"]
            .map(|name| named_block(name, BlockId::Seagrass));
        let pickle = named_block("sea_pickle", BlockId::Seagrass);
        let brain = named_block("brain_coral", BlockId::AzureReef);
        let posidonia = named_block("posidonia", BlockId::Seagrass);
        let tops: Vec<(IVec2, i32)> = self.tops.iter().map(|(&at, &top)| (at, top)).collect();
        for (at, top) in tops {
            let y = top + 1;
            if y >= SEA_LEVEL - 1 {
                continue;
            }
            let random = PositionRandom {
                seed: self.seed,
                coords: [at.x, y, at.y],
            };
            // thick on the walls, thin on the paving, which must show
            let paving = self.heights.get(&at) == Some(&top);
            let roll = random.unit(SALT_TOWN + 0x200) * if paving { 4.0 } else { 1.0 };
            let cell = at.extend(y).xzy();
            if self.chests.contains(&cell) || self.chests.contains(&(cell - IVec3::Y)) {
                continue;
            }
            if roll < 0.05 {
                self.layout.set(cell, pickle);
            } else if self.warm {
                if roll < 0.28 {
                    self.layout
                        .set(cell, corals[random.below(SALT_TOWN + 0x201, 4) as usize]);
                } else if roll < 0.33 {
                    self.layout.set(cell - IVec3::Y, brain);
                }
            } else if roll < 0.12 {
                let length = 2 + random.below(SALT_TOWN + 0x202, 7);
                for dy in 0..length.min(SEA_LEVEL - 2 - y) {
                    self.layout.set(cell + IVec3::Y * dy, BlockId::Kelp);
                }
            } else if roll < 0.25 {
                self.layout.set(cell, posidonia);
            }
        }
    }
}
