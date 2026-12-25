//! The Pit's worldgen, as the pack's `worldgen.wasm`: lays the map of `common` (the shaft's
//! walls and their glowing rings, its lid, its glowing bottom and the glass gallery) in the
//! chunks of a void world. The strata are the gameplay's, laid each round.

use common::Cell;
use rustcraft_modapi::prelude::*;

/// The blocks of the map.
struct Pit {
    wall: BlockId,
    glow: BlockId,
    core: BlockId,
    lid: BlockId,
    gallery: BlockId,
}

impl Worldgen for Pit {
    fn init() -> (Self, Vec<Region>) {
        let region = Region::from(common::region());
        let pit = Self {
            wall: block(common::WALL_BLOCK),
            glow: block(common::GLOW_BLOCK),
            core: block(common::CORE_BLOCK),
            lid: block(common::LID_BLOCK),
            gallery: block(common::GALLERY_BLOCK),
        };
        (pit, vec![region])
    }

    fn generate(&mut self, chunk: BlockPos, cells: &mut Cells) -> bool {
        cells.lay(chunk, |x, y, z| {
            Some(match common::cell(x, y, z) {
                Cell::Air => return None,
                Cell::Wall => self.wall,
                Cell::Glow => self.glow,
                Cell::Core => self.core,
                Cell::Lid => self.lid,
                Cell::Gallery => self.gallery,
            })
        })
    }

    fn surface(&self, x: i32, z: i32) -> Option<i32> {
        common::surface(x, z)
    }
}

rustcraft_modapi::worldgen!(Pit);
