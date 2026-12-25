//! Collapse's worldgen, as the pack's `worldgen.wasm`: lays the map of `common` (three
//! floors of snow and the glass box over them) in the chunks of a void world.

use common::Cell;
use rustcraft_modapi::prelude::*;

/// The blocks of the map.
struct Floor {
    snow: BlockId,
    glass: BlockId,
}

impl Worldgen for Floor {
    fn init() -> (Self, Vec<Region>) {
        let region = Region::from(common::REGION);
        let floor = Self {
            snow: block("snow"),
            glass: block("glass"),
        };
        (floor, vec![region])
    }

    fn generate(&mut self, chunk: BlockPos, cells: &mut Cells) -> bool {
        cells.lay(chunk, |x, y, z| {
            Some(match common::cell(x, y, z) {
                Cell::Air => return None,
                Cell::Snow => self.snow,
                Cell::Glass => self.glass,
            })
        })
    }

    fn surface(&self, x: i32, z: i32) -> Option<i32> {
        common::surface(x, z)
    }
}

rustcraft_modapi::worldgen!(Floor);
