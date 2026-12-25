//! Vertigo's worldgen, as the pack's `worldgen.wasm`: lays the cube (`common::cell`) in the
//! chunks of a void world: its shell of six coloured faces, its lights, the Prism in its middle,
//! and its gravity crystals, each facing the block that holds it.

use common::{Cell, Dir};
use rustcraft_modapi::prelude::*;

/// The blocks of the cube, by [`Cell::block`].
struct Cube {
    blocks: [BlockId; common::BLOCKS.len()],
}

fn way(dir: Dir) -> Way {
    match dir {
        Dir::Down => Way::Down,
        Dir::Up => Way::Up,
        Dir::North => Way::North,
        Dir::South => Way::South,
        Dir::East => Way::East,
        Dir::West => Way::West,
    }
}

impl Worldgen for Cube {
    fn init() -> (Self, Vec<Region>) {
        let cube = Cube {
            blocks: common::BLOCKS.map(block),
        };
        (cube, vec![Region::from(common::region())])
    }

    fn generate(&mut self, chunk: BlockPos, cells: &mut Cells) -> bool {
        let (x0, y0, z0) = (chunk.x * 16, chunk.y * 16, chunk.z * 16);
        let mut changed = false;
        for x in 0..16 {
            for y in 0..16 {
                for z in 0..16 {
                    let cell = common::cell(x0 + x as i32, y0 + y as i32, z0 + z as i32);
                    if let Some(kind) = cell.block() {
                        let index = cell_index(x, y, z);
                        cells[index] = self.blocks[kind];
                        if let Cell::Crystal(pull) = cell {
                            cells.set_facing(index, way(pull));
                        }
                        changed = true;
                    }
                }
            }
        }
        changed
    }

    fn surface(&self, x: i32, z: i32) -> Option<i32> {
        common::surface(x, z)
    }
}

rustcraft_modapi::worldgen!(Cube);
