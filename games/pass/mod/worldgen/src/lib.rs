//! The Pass's worldgen, as the pack's `worldgen.wasm`: lays the map of `common` (the two bases and
//! their goals, the keystone, the pens and the gallery) in the chunks of a void world.

use common::Cell;
use rustcraft_modapi::prelude::*;

/// The blocks of the map.
struct Pass {
    floor: [BlockId; 2],
    under: BlockId,
    gold: BlockId,
    glass: BlockId,
}

impl Worldgen for Pass {
    fn init() -> (Self, Vec<Region>) {
        let region = Region::from(common::region());
        let pass = Self {
            floor: common::FLOOR_BLOCKS.map(block),
            under: block(common::UNDER_BLOCK),
            gold: block(common::GOLD_BLOCK),
            glass: block(common::GLASS_BLOCK),
        };
        (pass, vec![region])
    }

    fn generate(&mut self, chunk: BlockPos, cells: &mut Cells) -> bool {
        cells.lay(chunk, |x, y, z| {
            Some(match common::cell(x, y, z) {
                Cell::Air => return None,
                Cell::Floor(side) => self.floor[side],
                Cell::Under => self.under,
                Cell::Gold => self.gold,
                Cell::Glass => self.glass,
            })
        })
    }

    fn surface(&self, x: i32, z: i32) -> Option<i32> {
        common::surface(x, z)
    }
}

rustcraft_modapi::worldgen!(Pass);
