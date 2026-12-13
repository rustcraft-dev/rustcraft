//! The modules of the ships (`docs/rfcs/ship-modules.md`): engines, tanks, capsules, legs and
//! solar wings that span several blocks. A module is its core block, which holds what it does
//! (`parts::PartKind`, `power::PowerKind`) and which way it goes, and `ModuleFrame` blocks in the
//! rest of the cells it takes, which are solid, weigh and carry power. The core placed on a
//! vehicle puts its frames around it; a frame broken takes the whole module away (`settle`). The
//! client draws the model of the module in their place (`client::vehicles::modules`).
//!
//! A module's cells are given in its own axes: `y` out of the block it is placed against, its
//! core at `y = 0`; `z` up when it goes out of a side, and the way its block's direction gives
//! when it goes up or down; `x` across both (`axes`).

use std::collections::{BTreeMap, BTreeSet};

use bevy::math::{IVec3, Mat3, Quat, Vec3};

use super::parts::facing;
use crate::world::{BlockData, BlockDirection, BlockId, ChunkMap};

/// The cells a module takes: boxes of its own axes, their corners included.
type Cells = &'static [([i32; 3], [i32; 3])];

/// A kind of module.
#[derive(Debug, PartialEq)]
pub struct Module {
    pub id: BlockId,
    /// Its model, `assets/models/ship/<model>.glb`.
    pub model: &'static str,
    cells: Cells,
}

const WIDE_7: Cells = &[([-2, 0, -2], [2, 6, 2])];
const WIDE_4: Cells = &[([-2, 0, -2], [2, 3, 2])];
const WIDE_3: Cells = &[([-2, 0, -2], [2, 2, 2])];
const SLIM_4: Cells = &[([-1, 0, -1], [1, 3, 1])];
const SLIM_3: Cells = &[([-1, 0, -1], [1, 2, 1])];
const COCKPIT: Cells = &[([-1, 0, -1], [1, 4, 1])];
/// Wide at its foot, and the collar it docks with.
const CAPSULE: Cells = &[([-2, 0, -2], [2, 1, 2]), ([-1, 2, -1], [1, 3, 1])];
/// Down along its strut to its foot.
const LEG: Cells = &[
    ([0, 0, -1], [0, 0, 0]),
    ([0, 1, -2], [0, 1, -1]),
    ([0, 2, -4], [0, 2, -2]),
    ([0, 3, -5], [0, 3, -4]),
];
/// The last cell of a landing leg, from its core, in its own axes.
pub const LEG_FOOT: Vec3 = Vec3::new(0.0, 3.0, -5.0);
const SWEPT: Cells = &[([-2, 0, 0], [2, 2, 0]), ([-2, 3, 0], [0, 5, 0])];
const BOOM: Cells = &[([0, 0, 0], [0, 6, 0])];

pub static MODULES: [Module; 12] = [
    module(BlockId::HeavyEngine, "heavy_engine", WIDE_7),
    module(BlockId::MainEngine, "main_engine", SLIM_4),
    module(BlockId::IonDrive, "ion_drive", SLIM_3),
    module(BlockId::TankSection, "tank_section", WIDE_4),
    module(BlockId::SlimTank, "slim_tank", SLIM_4),
    module(BlockId::ServiceSection, "service_section", WIDE_3),
    module(BlockId::Capsule, "capsule", CAPSULE),
    module(BlockId::NoseCone, "nose_cone", SLIM_3),
    module(BlockId::CockpitNose, "cockpit_nose", COCKPIT),
    module(BlockId::SweptWing, "swept_wing", SWEPT),
    module(BlockId::LandingLeg, "landing_leg", LEG),
    module(BlockId::SolarWing, "solar_wing", BOOM),
];

const fn module(id: BlockId, model: &'static str, cells: Cells) -> Module {
    Module { id, model, cells }
}

impl Module {
    /// The module whose core is a block `id`.
    pub fn of(id: BlockId) -> Option<&'static Self> {
        // the engine blocks of the modules follow one another: most blocks are told at once
        if id.index() < BlockId::HeavyEngine.index() || id.index() > BlockId::SolarWing.index() {
            return None;
        }
        MODULES.iter().find(|module| module.id == id)
    }

    /// The cells, in the grid, of one whose core is `block` at `at`, its core's among them.
    pub fn cells_at(&self, at: IVec3, block: &BlockData) -> Vec<IVec3> {
        let turn = axes(block);
        let mut cells = Vec::new();
        for (lo, hi) in self.cells {
            for x in lo[0]..=hi[0] {
                for y in lo[1]..=hi[1] {
                    for z in lo[2]..=hi[2] {
                        let local = Vec3::new(x as f32, y as f32, z as f32);
                        cells.push(at + (turn * local).round().as_ivec3());
                    }
                }
            }
        }
        cells
    }

    /// How far it goes out of the block it is placed against, in blocks.
    pub fn length(&self) -> i32 {
        self.cells
            .iter()
            .map(|(_, hi)| hi[1] + 1)
            .max()
            .unwrap_or(1)
    }
}

/// The axes of a module whose core is `block`, in the grid's.
pub fn axes(block: &BlockData) -> Mat3 {
    let out = facing(block).as_vec3();
    let up = if out.y == 0.0 {
        Vec3::Y
    } else {
        block.direction.offset().as_vec3()
    };
    Mat3::from_cols(out.cross(up), out, up)
}

/// The turn of a module whose core is `block`, in the grid.
pub fn rotation(block: &BlockData) -> Quat {
    Quat::from_mat3(&axes(block))
}

/// The cores of the modules among `blocks`.
pub fn cores(blocks: impl IntoIterator<Item = (IVec3, BlockData)>) -> Vec<(IVec3, BlockData)> {
    blocks
        .into_iter()
        .filter(|(_, block)| Module::of(block.id).is_some())
        .collect()
}

/// The core of the module the frame at `cell` is of.
pub fn core_of(grid: &ChunkMap, cell: IVec3) -> Option<(IVec3, BlockData)> {
    if grid.get_block(cell)?.id != BlockId::ModuleFrame {
        return None;
    }
    // its core is within the longest module's reach, whichever way that goes
    let reach = MODULES.iter().map(Module::length).max().unwrap_or(1);
    for x in -reach..=reach {
        for y in -reach..=reach {
            for z in -reach..=reach {
                let at = cell + IVec3::new(x, y, z);
                let Some(block) = grid.get_block(at).copied() else {
                    continue;
                };
                let holds = Module::of(block.id)
                    .is_some_and(|module| module.cells_at(at, &block).contains(&cell));
                if holds {
                    return Some((at, block));
                }
            }
        }
    }
    None
}

/// What `settle` changed.
#[derive(Debug, Default, PartialEq)]
pub struct Settled {
    /// The cells changed.
    pub changed: BTreeSet<[i32; 3]>,
    /// The cores taken out again, with no room for their module.
    pub refused: Vec<BlockId>,
}

/// Makes the modules of `grid`, whose blocks are `blocks`, whole: a core without any frame gets
/// its own, or is taken out where a block is in the way; one that lost a frame goes with all the
/// others; and a frame of no module goes.
pub fn settle(grid: &mut ChunkMap, blocks: &[(IVec3, BlockData)]) -> Settled {
    let mut settled = Settled::default();
    let mut loose: BTreeSet<[i32; 3]> = blocks
        .iter()
        .filter(|(_, block)| block.id == BlockId::ModuleFrame)
        .map(|(cell, _)| cell.to_array())
        .collect();
    let cores = cores(blocks.iter().copied());
    if loose.is_empty() && cores.is_empty() {
        return settled;
    }
    let mut missing: BTreeMap<[i32; 3], Vec<IVec3>> = BTreeMap::new();
    for (at, block) in &cores {
        let module = Module::of(block.id).expect("a core");
        let frames: Vec<IVec3> = module
            .cells_at(*at, block)
            .into_iter()
            .filter(|cell| cell != at)
            .collect();
        if frames.iter().all(|cell| loose.contains(&cell.to_array())) {
            for cell in frames {
                loose.remove(&cell.to_array());
            }
        } else {
            missing.insert(at.to_array(), frames);
        }
    }
    for (at, frames) in missing {
        let at = IVec3::from_array(at);
        let free = |cell: &IVec3| super::in_grid(*cell) && grid.get_block(*cell).is_none();
        if frames.iter().all(free) {
            let frame = BlockData::new(BlockId::ModuleFrame, BlockDirection::Front);
            for cell in frames {
                super::load_chunk(grid, crate::world::global_block_to_chunk_pos(&cell));
                grid.set_block(cell, frame);
                settled.changed.insert(cell.to_array());
            }
            continue;
        }
        let core = grid.remove_block(at).map(|block| block.id);
        settled.changed.insert(at.to_array());
        if !frames.iter().any(|cell| loose.contains(&cell.to_array())) {
            settled.refused.extend(core);
        }
    }
    for cell in loose {
        grid.remove_block(IVec3::from_array(cell));
        settled.changed.insert(cell);
    }
    settled
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vehicles::parts::facing_block;
    use crate::vehicles::{Vehicle, VehiclePose};

    const WAYS: [IVec3; 6] = [
        IVec3::X,
        IVec3::NEG_X,
        IVec3::Y,
        IVec3::NEG_Y,
        IVec3::Z,
        IVec3::NEG_Z,
    ];

    fn ship(id: BlockId, toward: IVec3) -> Vehicle {
        let core = BlockData::new(BlockId::VehicleCore, BlockDirection::Front);
        Vehicle::from_blocks(
            [(-toward, core), (IVec3::ZERO, facing_block(id, toward))],
            VehiclePose::default(),
        )
    }

    /// The bug caught: a module whose frames are not where its model is, or that overlap its
    /// mount, once it is turned.
    #[test]
    fn a_module_placed_any_way_takes_all_its_cells_out_of_its_mount() {
        for module in &MODULES {
            for toward in WAYS {
                let ship = ship(module.id, toward);
                let cells = module.cells_at(IVec3::ZERO, ship.block(IVec3::ZERO).unwrap());
                let unique: BTreeSet<_> = cells.iter().map(|cell| cell.to_array()).collect();
                assert_eq!(unique.len(), cells.len(), "{:?}", module.id);
                assert_eq!(
                    ship.len(),
                    cells.len() + 1,
                    "{:?} toward {toward}",
                    module.id
                );
                assert!(cells.iter().all(|cell| cell.dot(toward) >= 0));
                assert!(ship.split_off_is_none(), "{:?} holds together", module.id);
            }
        }
    }

    #[test]
    fn a_frame_broken_takes_the_module_away_and_nothing_else() {
        for module in &MODULES {
            let mut ship = ship(module.id, IVec3::Y);
            let core = *ship.block(IVec3::ZERO).unwrap();
            let frame = *module.cells_at(IVec3::ZERO, &core).last().unwrap();
            assert_eq!(core_of(&ship.grid, frame), Some((IVec3::ZERO, core)));
            ship.set_block(frame, None).unwrap();
            assert_eq!(ship.len(), 1, "{:?}", module.id);
            assert!(ship.take_refused().is_empty());
        }
    }

    #[test]
    fn a_module_with_a_block_in_its_way_is_refused_and_breaks_nothing() {
        let mut ship = ship(BlockId::TankSection, IVec3::Y);
        let before = ship.len();
        let beside = facing_block(BlockId::HeavyEngine, IVec3::X);
        ship.set_block(IVec3::new(2, -1, 0), Some(beside)).unwrap();
        assert_eq!(ship.len(), before);
        assert_eq!(ship.take_refused(), [BlockId::HeavyEngine]);
    }
}
