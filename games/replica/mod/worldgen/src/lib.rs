//! Replica's worldgen, as the pack's `worldgen.wasm`: lays the map of `common` (the plots, the
//! pads of the models and the glass box) in the chunks of a void world.

use common::Cell;
use rustcraft_modapi::prelude::*;

/// The blocks of the map.
struct Replica {
    glass: BlockId,
    floor: BlockId,
    trim: BlockId,
    pad: BlockId,
}

impl Worldgen for Replica {
    fn init() -> (Self, Vec<Region>) {
        let region = Region::from(common::region());
        let replica = Self {
            glass: block("glass"),
            floor: block("white_concrete"),
            trim: block("cyan_concrete"),
            pad: block("light_gray_concrete"),
        };
        (replica, vec![region])
    }

    fn generate(&mut self, chunk: BlockPos, cells: &mut Cells) -> bool {
        cells.lay(chunk, |x, y, z| {
            Some(match common::cell(x, y, z) {
                Cell::Air => return None,
                Cell::Glass => self.glass,
                Cell::Floor => self.floor,
                Cell::Trim => self.trim,
                Cell::Pad => self.pad,
            })
        })
    }

    fn surface(&self, x: i32, z: i32) -> Option<i32> {
        common::surface(x, z)
    }
}

rustcraft_modapi::worldgen!(Replica);
