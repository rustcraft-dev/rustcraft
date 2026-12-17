//! A ship graveyard: wrecks of every size heaped on a shoal, a great ship among them, some
//! heeled over, some broken in two, their masts standing or fallen, planks and barrels strewn
//! between them, and treasure maps in a few of their chests.

use super::*;

/// The shape of a hull, along its local z from the bow (-z) to the stern (+z): half as wide as
/// `half_width` plus one, half as long as `half_length` plus one, its deck `height` over its keel;
/// a great ship has a castle two blocks higher over its stern. Its masts stand at `masts` along z.
struct Hull {
    half_width: i32,
    half_length: i32,
    height: i32,
    castle: bool,
    masts: &'static [i32],
}

/// The great ship of the middle, then the others.
const GREAT_SHIP: Hull = Hull {
    half_width: 3,
    half_length: 11,
    height: 5,
    castle: true,
    masts: &[-5, 1, 6],
};
const SHIPS: [Hull; 2] = [
    Hull {
        half_width: 2,
        half_length: 5,
        height: 3,
        castle: false,
        masts: &[-1],
    },
    Hull {
        half_width: 2,
        half_length: 8,
        height: 4,
        castle: false,
        masts: &[-3, 3],
    },
];

/// How many pieces of wreckage lie strewn between the wrecks.
const DEBRIS: u64 = 28;

impl Hull {
    /// Whether the cell `(ax, z)` (`ax` from the keel's line, either side) lies within the hull.
    fn outline(&self, ax: i32, z: i32) -> bool {
        let (w, l) = (self.half_width, self.half_length);
        if !(-l..=l).contains(&z) {
            false
        } else if z == l {
            ax < w
        } else if z >= -(l - w) {
            ax <= w
        } else {
            ax <= w - (-z - (l - w))
        }
    }

    /// The castle over the stern.
    fn castle_from(&self) -> i32 {
        self.half_length - 4
    }

    /// The cell `(x, y, z)` of the hull from its keel: planks (`true`) or water inside it
    /// (`false`), or `None` outside it.
    fn cell(&self, x: i32, y: i32, z: i32) -> Option<bool> {
        let ax = x.abs();
        if !self.outline(ax, z) {
            return None;
        }
        let edge = !self.outline(ax + 1, z) || !self.outline(ax, z + 1) || !self.outline(ax, z - 1);
        let h = self.height;
        let stern = z >= self.half_length - 3;
        let castle = self.castle && z >= self.castle_from();
        match y {
            0 => Some(true),
            _ if y < h => Some(edge),
            _ if y == h => Some(edge && z >= -1 || stern),
            _ if castle && y < h + 2 => Some(edge),
            _ if castle && y == h + 2 => Some(true),
            _ => None,
        }
    }
}

/// The graveyard around `middle`, on the floor at its height, in the world of `seed`.
pub(super) fn lay_out(seed: u32, terrain: &TerrainNoises, middle: IVec3) -> Placed {
    let random = PositionRandom {
        seed,
        coords: [middle.x, middle.y, middle.z],
    };
    let mut layout = Layout::default();
    let count = GRAVEYARD_WRECKS.0
        + random.below(SALT_GRAVEYARD, GRAVEYARD_WRECKS.1 - GRAVEYARD_WRECKS.0 + 1) as u64;
    let start = random.unit(SALT_GRAVEYARD + 1) * TAU;
    let mut maps = 0;
    for i in 0..count {
        let salt = SALT_GRAVEYARD + 16 * (i + 1);
        let (hull, at) = if i == 0 {
            (&GREAT_SHIP, middle.xz())
        } else if i == 1 {
            // a second one, run onto the shoal beside the first
            let way = Vec2::from_angle(start) * GRAVEYARD_REACH * 0.6;
            (&GREAT_SHIP, middle.xz() + way.as_ivec2())
        } else {
            let angle = start + TAU * i as f32 / (count - 1) as f32 + random.unit(salt) * 0.6;
            let out = 12.0 + (GRAVEYARD_REACH - 12.0) * random.unit(salt + 1).sqrt();
            let hull = &SHIPS[random.below(salt + 2, SHIPS.len() as u64) as usize];
            (
                hull,
                middle.xz() + (Vec2::from_angle(angle) * out).as_ivec2(),
            )
        };
        let wreck = Wreck {
            turns: random.below(salt + 3, 4) as usize,
            heel: [0.0, 0.0, 0.3, -0.3, 0.55, -0.55][random.below(salt + 4, 6) as usize],
            broken: i > 0 && random.unit(salt + 5) < 0.35,
            planks: [
                BlockId::OakPlanks,
                BlockId::SprucePlanks,
                named_block("dark_oak_planks", BlockId::OakPlanks),
            ][random.below(salt + 6, 3) as usize],
        };
        let with_map = i > 0 && maps < GRAVEYARD_MAPS;
        if wreck.lay_out(seed, terrain, hull, at, with_map, &mut layout) && with_map {
            maps += 1;
        }
    }
    // planks, logs and barrels strewn on the floor between them
    for k in 0..DEBRIS {
        let salt = SALT_GRAVEYARD + 0x400 + 4 * k;
        let way = Vec2::from_angle(random.unit(salt) * TAU)
            * GRAVEYARD_REACH
            * 1.2
            * random.unit(salt + 1).sqrt();
        let column = middle.xz() + way.as_ivec2();
        let height = terrain.column_shape(column.x, column.y).height;
        if SEA_LEVEL - height < 3 {
            continue;
        }
        let piece = [
            named_block("oak_slab", BlockId::OakPlanks),
            named_block("spruce_slab", BlockId::SprucePlanks),
            BlockId::Barrel,
            BlockId::SpruceLog,
            BlockId::OakPlanks,
        ][random.below(salt + 2, 5) as usize];
        layout.set(column.extend(height + 1).xzy(), piece);
    }
    layout.placed(middle)
}

/// How a wreck of a graveyard lies.
struct Wreck {
    turns: usize,
    /// How far its decks lean, in blocks of height a block across.
    heel: f32,
    /// Whether its bow lies broken off beside it.
    broken: bool,
    planks: BlockId,
}

impl Wreck {
    /// Lays the wreck of `hull` out on the column `at`, with a treasure map in its chest if
    /// `with_map`. Whether it lies there: the water must be deep enough.
    fn lay_out(
        &self,
        seed: u32,
        terrain: &TerrainNoises,
        hull: &Hull,
        at: IVec2,
        with_map: bool,
        layout: &mut Layout,
    ) -> bool {
        let l = hull.half_length;
        let ends = [IVec2::ZERO, IVec2::new(0, l), IVec2::new(0, -l)];
        let Some(keel) = ends
            .into_iter()
            .map(|end| {
                let column = at + rotate(end, self.turns);
                terrain.column_shape(column.x, column.y).height
            })
            .min()
        else {
            return false;
        };
        if SEA_LEVEL - keel < WRECK_ROOM {
            return false;
        }
        let origin = at.extend(keel).xzy();
        let random = PositionRandom {
            seed,
            coords: origin.to_array(),
        };
        // the bow broken off where it is: it lies a few blocks off, leaning the other way
        let break_at = if self.broken {
            -l / 3 + random.below(SALT_GRAVEYARD + 1, 3)
        } else {
            i32::MIN
        };
        let shift = IVec2::new(
            2 + random.below(SALT_GRAVEYARD + 2, 3),
            -3 - random.below(SALT_GRAVEYARD + 3, 4),
        );
        let place = |x: i32, y: i32, z: i32| {
            let (flat, heel) = if z < break_at {
                (IVec2::new(x, z) + shift, -self.heel * 1.6)
            } else {
                (IVec2::new(x, z), self.heel)
            };
            let lean = (x as f32 * heel).round() as i32;
            origin + rotate(flat, self.turns).extend(y + lean).xzy()
        };
        let top = hull.height + if hull.castle { 2 } else { 0 };
        for x in -hull.half_width..=hull.half_width {
            for z in -l..=l {
                for y in 0..=top {
                    let Some(wall) = hull.cell(x, y, z) else {
                        continue;
                    };
                    let pos = place(x, y, z);
                    let decay = PositionRandom {
                        seed,
                        coords: pos.to_array(),
                    };
                    let rot = if z < -l / 2 { 0.32 } else { 0.14 };
                    let rotten = y > 0 && decay.unit(SALT_GRAVEYARD + 4) < rot;
                    if wall && !rotten {
                        layout.set(pos, self.planks);
                    } else if pos.y < SEA_LEVEL {
                        layout.set(pos, BlockId::Water);
                    }
                }
            }
        }
        // the masts, broken off standing, or fallen across the floor beside the hull
        for (k, &z) in hull.masts.iter().enumerate() {
            if z < break_at {
                continue;
            }
            let salt = SALT_GRAVEYARD + 8 + 2 * k as u64;
            if random.unit(salt) < 0.35 {
                let side = if random.unit(salt + 1) < 0.5 { -1 } else { 1 };
                for along in 0..4 + random.below(salt + 1, 5) {
                    let flat = origin.xz()
                        + rotate(
                            IVec2::new(side * (hull.half_width + 1 + along), z),
                            self.turns,
                        );
                    let height = terrain.column_shape(flat.x, flat.y).height;
                    if height < SEA_LEVEL - 1 {
                        layout.set(flat.extend(height + 1).xzy(), BlockId::SpruceLog);
                    }
                }
            } else {
                let mast = (hull.height + 2 + random.below(salt + 1, 2 * hull.height as u64))
                    .min(SEA_LEVEL - 2 - origin.y);
                for y in 1..=mast {
                    layout.set(place(0, y, z), BlockId::SpruceLog);
                }
                // its yard, with the rags of a sail under it
                if mast > hull.height + 4 {
                    let yard = origin.y + mast - 1;
                    for x in -hull.half_width - 1..=hull.half_width + 1 {
                        let at = place(x, 0, z).with_y(yard);
                        layout.set(at, self.planks);
                        for drop in 1..=2 + random.below(salt + 8 + x.unsigned_abs() as u64, 3) {
                            let rag = PositionRandom {
                                seed,
                                coords: at.to_array(),
                            };
                            if x != 0 && drop < mast - hull.height && rag.unit(drop as u64) < 0.6 {
                                layout.set(at - IVec3::Y * drop, BlockId::Wool);
                            }
                        }
                    }
                }
            }
        }
        // the chest, under the deck of the stern
        let chest = place(0, 1, l - 2);
        let facing = rotate_direction(BlockDirection::Back, self.turns);
        let mut loot = fill_container(seed, chest, structure_loot::SHIPWRECK);
        if with_map {
            let treasure = treasure_of(seed, terrain, origin);
            add_map(&mut loot, treasure, &random, SALT_GRAVEYARD + 6);
            layout.chest(
                treasure,
                BlockDirection::Front,
                fill_container(seed, treasure, structure_loot::BURIED_TREASURE),
            );
        }
        layout.chest(chest, facing, loot);
        true
    }
}
