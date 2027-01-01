//! What a quarter makes in the generated chunks, and the quarters as the worldgen runs them.

use common::{Box3, Site};
use rustcraft_modapi::{BlockId, BlockPos, Cells, Region, Zone};

use crate::canvas::chunk_box;
use crate::{meet, Canvas, Volume, World};

/// The numbers of the blocks of the game and of the packs, by name; a name no block has stops
/// the worldgen, and so the whole pack.
pub type Blocks<'a> = &'a dyn Fn(&str) -> BlockId;

/// What a quarter makes in the generated chunks. It is a pure function of the world and of the
/// chunk, as a `rustcraft_modapi::Worldgen`: several threads have one each, and ask it for the
/// chunks in any order.
///
/// Planning it is its own affair, at the first chunk that needs the plan (`std::cell::OnceCell`)
/// and never when it is made: the whole pack has 2 s to load, with the abyss.
pub trait Quarter {
    /// The boxes it fills, in its volume: none, nothing built, by default. They hold no more
    /// than what it fills: the lowest is the floor of the world.
    fn regions(&self) -> Vec<Box3> {
        Vec::new()
    }

    /// Writes its cells of a chunk that meets its regions.
    fn fill(&mut self, world: &World, canvas: &mut Canvas) {
        let _ = (world, canvas);
    }

    /// The height of the highest cell that hides the sky in the column `(x, z)`, where it opens
    /// the ground; none where it leaves it.
    fn surface(&self, world: &World, x: i32, z: i32) -> Option<i32> {
        let _ = (world, x, z);
        None
    }

    /// Its zones (`rustcraft_modapi::Zone`), around the abyss. For each of what a zone gives,
    /// the first that has it wins, and those of the quarters come before the abyss's.
    fn zones(&self, world: &World) -> Vec<Zone> {
        let _ = world;
        Vec::new()
    }
}

/// The quarters, as the worldgen runs them.
pub struct Quarters {
    world: World,
    quarters: Vec<Built>,
}

struct Built {
    volume: &'static Volume,
    regions: Vec<Box3>,
    quarter: Box<dyn Quarter>,
}

impl Quarters {
    /// The quarters `quarters`, each with its name, in `world`.
    pub fn new(world: World, quarters: Vec<(&str, Box<dyn Quarter>)>) -> Self {
        let quarters = quarters
            .into_iter()
            .map(|(name, quarter)| Built {
                volume: Volume::of(name),
                regions: quarter.regions(),
                quarter,
            })
            .collect();
        Self { world, quarters }
    }

    /// The regions of the quarters in the world.
    pub fn regions(&self) -> Vec<Region> {
        let Site { x, z, .. } = self.world.site();
        let at = |p: [i32; 3]| BlockPos {
            x: p[0] + x,
            y: p[1],
            z: p[2] + z,
        };
        self.quarters
            .iter()
            .flat_map(|built| &built.regions)
            .map(|&(min, max)| Region {
                min: at(min),
                max: at(max),
            })
            .collect()
    }

    /// Writes the quarters in the chunk at `chunk` (in chunks); whether one wrote a cell.
    pub fn fill(&mut self, chunk: BlockPos, cells: &mut Cells) -> bool {
        let site = self.world.site();
        let bounds = chunk_box(site, chunk);
        let mut changed = false;
        for built in &mut self.quarters {
            if built.regions.iter().any(|region| meet(region, &bounds)) {
                let mut canvas = Canvas::new(site, built.volume, chunk, cells);
                built.quarter.fill(&self.world, &mut canvas);
                changed |= canvas.changed();
            }
        }
        changed
    }

    /// The surface of the column `(x, z)` of the world, where a quarter opens the ground.
    pub fn surface(&self, x: i32, z: i32) -> Option<i32> {
        let site = self.world.site();
        let (x, z) = (x - site.x, z - site.z);
        let over =
            |(min, max): &Box3| (min[0]..=max[0]).contains(&x) && (min[2]..=max[2]).contains(&z);
        self.quarters
            .iter()
            .filter(|built| built.regions.iter().any(over))
            .find_map(|built| built.quarter.surface(&self.world, x, z))
    }

    /// The zones of the quarters in the world.
    pub fn zones(&self) -> Vec<Zone> {
        let site = self.world.site();
        self.quarters
            .iter()
            .flat_map(|built| built.quarter.zones(&self.world))
            .map(|zone| Zone {
                x: zone.x + site.x,
                z: zone.z + site.z,
                ..zone
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use common::{Shape, TEST_SITE};
    use rustcraft_modapi::{cell_index, AIR, CHUNK_CELLS};

    use super::*;

    const ROCK: BlockId = 1;
    const GLASS: BlockId = 2;

    /// A quarter that fills a box of glass in the volume of the glass organs, and a cell out
    /// of it.
    struct Pane;

    const PANE: Box3 = ([400, -200, 0], [420, -190, 3]);

    impl Quarter for Pane {
        fn regions(&self) -> Vec<Box3> {
            vec![PANE]
        }

        fn fill(&mut self, _: &World, canvas: &mut Canvas) {
            let (min, max) = PANE;
            for x in min[0]..=max[0] {
                for y in min[1]..=max[1] {
                    for z in min[2]..=max[2] {
                        canvas.set([x, y, z], GLASS);
                    }
                }
            }
            canvas.set([420, -190, 200], GLASS);
        }

        fn surface(&self, _: &World, x: i32, _: i32) -> Option<i32> {
            (x == 410).then_some(-189)
        }
    }

    /// The abyss centred at `(1000, -700)`, with the pane.
    fn quarters() -> Quarters {
        let site = Site {
            x: 1000,
            z: -700,
            ..TEST_SITE
        };
        let shape = Box::leak(Box::new(Shape::for_life(site, &|_, _| 76)));
        let world = World::new(shape, &|_, _| 76);
        Quarters::new(world, vec![("glass_organs", Box::new(Pane))])
    }

    #[test]
    fn a_quarter_is_written_around_the_abyss_in_its_regions_and_its_volume_only() {
        let mut quarters = quarters();
        let [region] = quarters.regions()[..] else {
            panic!("one region");
        };
        assert_eq!(
            (region.min.x, region.min.y, region.min.z),
            (1400, -200, -700)
        );
        // the chunks around the pane, and the one of the cell written out of the volume
        let mut glass = 0;
        for x in 85..=90 {
            for y in -14..=-10 {
                for z in -46..=-30 {
                    let mut cells = Cells::new(Box::new([ROCK; CHUNK_CELLS]));
                    let changed = quarters.fill(BlockPos { x, y, z }, &mut cells);
                    let count = cells.iter().filter(|&&block| block == GLASS).count();
                    assert_eq!(changed, count > 0, "({x}, {y}, {z})");
                    glass += count;
                }
            }
        }
        assert_eq!(glass, 21 * 11 * 4);
    }

    #[test]
    fn a_surface_is_asked_over_the_regions_only() {
        let quarters = quarters();
        assert_eq!(quarters.surface(1410, -699), Some(-189));
        assert_eq!(quarters.surface(1411, -699), None);
        assert_eq!(quarters.surface(1410, -500), None);
    }

    #[test]
    fn a_canvas_tells_the_cell_written_out_of_the_volume() {
        let mut cells = Cells::new(Box::new([ROCK; CHUNK_CELLS]));
        let volume = Volume::of("glass_organs");
        let chunk = BlockPos {
            x: 19,
            y: -13,
            z: 0,
        };
        let mut canvas = Canvas::new(TEST_SITE, volume, chunk, &mut cells);
        // the next chunk's, then its own
        canvas.set([320, -200, 0], GLASS);
        assert_eq!((canvas.changed(), canvas.stray()), (false, None));
        canvas.clear([312, -200, 0]);
        assert_eq!((canvas.changed(), canvas.stray()), (true, None));
        assert_eq!(canvas.get([312, -200, 0]), Some(AIR));
        assert_eq!(cells[cell_index(8, 8, 0)], AIR);
        // over its top
        let chunk = BlockPos { x: 20, y: -7, z: 0 };
        let mut canvas = Canvas::new(TEST_SITE, volume, chunk, &mut cells);
        canvas.set([325, -99, 0], GLASS);
        assert_eq!(
            (canvas.changed(), canvas.stray()),
            (false, Some([325, -99, 0]))
        );
    }

    #[test]
    fn a_block_written_over_a_flowing_liquid_has_no_level() {
        let mut cells = Cells::new(Box::new([ROCK; CHUNK_CELLS]));
        let index = cell_index(0, 0, 0);
        cells.set_level(index, 8);
        let chunk = BlockPos {
            x: 20,
            y: -13,
            z: 0,
        };
        let volume = Volume::of("glass_organs");
        Canvas::new(TEST_SITE, volume, chunk, &mut cells).set([320, -208, 0], GLASS);
        assert_eq!((cells[index], cells.level(index)), (GLASS, 0));
    }
}
