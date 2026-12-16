//! The Maze's worldgen, as the pack's `worldgen.wasm`: lays the map of `common`, the glass box at
//! the spawn and the course, in the chunks of a void world.

use common::{Cell, Maze};
use rustcraft_modapi::prelude::*;

/// The map, and the blocks it is made of.
struct Map {
    maze: Maze,
    glass: BlockId,
    gold: BlockId,
    checkpoint: BlockId,
    /// The platforms of the normal lines of each section, easy to hard: green, yellow, orange,
    /// red.
    steps: [BlockId; 4],
    /// The blocks of the expert lines.
    expert: BlockId,
}

impl Worldgen for Map {
    fn init() -> (Self, Vec<Region>) {
        let maze = Maze::new();
        // the box and the course, a region each: only the chunks a player comes near are made
        let regions = maze
            .regions()
            .into_iter()
            .map(|([x0, y0, z0], [x1, y1, z1])| Region {
                min: BlockPos {
                    x: x0,
                    y: y0,
                    z: z0,
                },
                max: BlockPos {
                    x: x1,
                    y: y1,
                    z: z1,
                },
            })
            .collect();
        let map = Self {
            maze,
            glass: block("glass"),
            gold: block("gold_block"),
            checkpoint: block("light_blue_wool"),
            steps: [
                block("lime_wool"),
                block("yellow_wool"),
                block("orange_wool"),
                block("red_wool"),
            ],
            expert: block("purple_concrete"),
        };
        (map, regions)
    }

    fn generate(&mut self, chunk: BlockPos, cells: &mut Cells) -> bool {
        let (x0, y0, z0) = (chunk.x * 16, chunk.y * 16, chunk.z * 16);
        let mut changed = false;
        for x in 0..16 {
            for y in 0..16 {
                for z in 0..16 {
                    let id = match self.maze.cell(x0 + x as i32, y0 + y as i32, z0 + z as i32) {
                        Cell::Air => continue,
                        Cell::Glass => self.glass,
                        Cell::Gold => self.gold,
                        Cell::Checkpoint => self.checkpoint,
                        Cell::Step(level) => self.steps[usize::from(level).min(3)],
                        Cell::Expert => self.expert,
                    };
                    cells[cell_index(x, y, z)] = id;
                    changed = true;
                }
            }
        }
        changed
    }

    fn surface(&self, x: i32, z: i32) -> Option<i32> {
        self.maze.surface(x, z)
    }
}

rustcraft_modapi::worldgen!(Map);
