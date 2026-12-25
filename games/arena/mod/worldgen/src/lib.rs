//! The Cage's worldgen, as the pack's `worldgen.wasm`: lays the map of `common` (the floor and its
//! zone, the bases and their pedestals, the rim and the posts of the cage, and the gallery) in the
//! chunks of a void world.

use common::{Cell, KITS};
use rustcraft_modapi::prelude::*;

/// The blocks of the map.
struct Cage {
    floor: BlockId,
    bases: [BlockId; 2],
    pedestals: [BlockId; 5],
    zone: BlockId,
    rim: BlockId,
    glass: BlockId,
}

impl Worldgen for Cage {
    fn init() -> (Self, Vec<Region>) {
        let region = Region::from(common::region());
        let cage = Self {
            floor: block(common::FLOOR_BLOCK),
            bases: common::BASE_BLOCKS.map(block),
            pedestals: KITS.map(|kit| block(kit.pedestal())),
            zone: block(common::ZONE_BLOCK),
            rim: block(common::RIM_BLOCK),
            glass: block(common::GLASS_BLOCK),
        };
        (cage, vec![region])
    }

    fn generate(&mut self, chunk: BlockPos, cells: &mut Cells) -> bool {
        cells.lay(chunk, |x, y, z| {
            Some(match common::cell(x, y, z) {
                Cell::Air => return None,
                Cell::Floor => self.floor,
                Cell::Base(base) => self.bases[base],
                Cell::Pedestal(kit) => {
                    self.pedestals[KITS.iter().position(|&k| k == kit).unwrap_or(0)]
                }
                Cell::Zone => self.zone,
                Cell::Rim => self.rim,
                Cell::Glass => self.glass,
            })
        })
    }

    fn surface(&self, x: i32, z: i32) -> Option<i32> {
        common::surface(x, z)
    }
}

rustcraft_modapi::worldgen!(Cage);
