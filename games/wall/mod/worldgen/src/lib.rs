//! The Wall's worldgen, as the pack's `worldgen.wasm`: lays the map of `common` (the platform at
//! its widest and the glass gallery) in the chunks of a void world.

use common::Cell;
use rustcraft_modapi::prelude::*;

/// The blocks of the map.
struct Wall {
    glass: BlockId,
    floor: BlockId,
    trim: BlockId,
}

impl Worldgen for Wall {
    fn init() -> (Self, Vec<Region>) {
        let region = Region::from(common::region());
        let wall = Self {
            glass: block("glass"),
            floor: block(common::FLOOR_BLOCK),
            trim: block(common::TRIM_BLOCK),
        };
        (wall, vec![region])
    }

    fn generate(&mut self, chunk: BlockPos, cells: &mut Cells) -> bool {
        cells.lay(chunk, |x, y, z| {
            Some(match common::cell(x, y, z) {
                Cell::Air => return None,
                Cell::Glass => self.glass,
                Cell::Floor => self.floor,
                Cell::Trim => self.trim,
            })
        })
    }

    fn surface(&self, x: i32, z: i32) -> Option<i32> {
        common::surface(x, z)
    }
}

rustcraft_modapi::worldgen!(Wall);
