//! The Skyway's worldgen, as the pack's `worldgen.wasm`: lays the glass box the players wait in,
//! at the spawn of a void world, and the gold starts of both routes east of it (`common::cell`).
//! The modules of the courses are saved maps, which the gameplay places.

use rustcraft_modapi::prelude::*;

/// The blocks the worldgen lays, by their names in `common`.
struct Start {
    glass: BlockId,
    gold: BlockId,
}

impl Worldgen for Start {
    fn init() -> (Self, Vec<Region>) {
        let walls = (
            [-common::BOX_HALF, common::BOX_Y, -common::BOX_HALF],
            [
                common::BOX_HALF,
                common::BOX_Y + common::BOX_WALL,
                common::BOX_HALF,
            ],
        );
        let mut regions = vec![Region::from(walls)];
        regions.extend(common::start_regions().into_iter().map(Region::from));
        let start = Self {
            glass: block(common::GLASS),
            gold: block(common::GOLD),
        };
        (start, regions)
    }

    fn generate(&mut self, chunk: BlockPos, cells: &mut Cells) -> bool {
        cells.lay(chunk, |x, y, z| {
            Some(match common::cell(x, y, z) {
                None => return None,
                Some(common::GLASS) => self.glass,
                Some(_) => self.gold,
            })
        })
    }

    fn surface(&self, x: i32, z: i32) -> Option<i32> {
        common::surface(x, z)
    }
}

rustcraft_modapi::worldgen!(Start);
