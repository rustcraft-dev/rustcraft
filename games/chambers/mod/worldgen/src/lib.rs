//! The Chambers' worldgen, as the pack's `worldgen.wasm`: lays the chambers of `common` in each
//! lane, and the glass box at the spawn, in the chunks of a void world.

use common::{Cell, Course};
use rustcraft_modapi::prelude::*;

/// The course, and the blocks it is made of.
struct Chambers {
    course: Course,
    plating: BlockId,
    panel: BlockId,
    glass: BlockId,
    airlock: BlockId,
    gold: BlockId,
    expert: BlockId,
}

impl Worldgen for Chambers {
    fn init() -> (Self, Vec<Region>) {
        let course = Course::new();
        // the box, and a region a lane: only the chunks a player comes near are made
        let regions = course.regions().into_iter().map(Region::from).collect();
        let chambers = Self {
            course,
            plating: block("portal_proof_plating"),
            panel: block("white_concrete"),
            glass: block("glass"),
            airlock: block("light_blue_stained_glass"),
            gold: block("gold_block"),
            expert: block("purple_concrete"),
        };
        (chambers, regions)
    }

    fn generate(&mut self, chunk: BlockPos, cells: &mut Cells) -> bool {
        cells.lay(chunk, |x, y, z| {
            Some(match self.course.cell(x, y, z) {
                Cell::Air => return None,
                Cell::Plating => self.plating,
                Cell::Panel => self.panel,
                Cell::Glass => self.glass,
                Cell::Airlock => self.airlock,
                Cell::Gold => self.gold,
                Cell::Expert => self.expert,
            })
        })
    }

    fn surface(&self, x: i32, z: i32) -> Option<i32> {
        self.course.surface(x, z)
    }
}

rustcraft_modapi::worldgen!(Chambers);
