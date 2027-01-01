//! The bench of the quarters: what each must keep to (`keeps_the_contract`, a test of its
//! crate), and pictures of it (`preview`, its example). It runs natively, without the game.

mod memory;
#[path = "../../common/examples/png/mod.rs"]
mod png;
mod preview;

use std::cell::RefCell;
use std::collections::BTreeMap;

use common::{Shape, SITES};
use contract::{holds, Blocks, Box3, Canvas, Quarter, Volume, World};
use rustcraft_modapi::{BlockId, BlockPos, Cells, CHUNK_CELLS};

pub use preview::preview;

#[global_allocator]
static MEMORY: memory::Counted = memory::Counted;

/// What makes a quarter from the numbers of its blocks.
pub type Make = fn(Blocks) -> Box<dyn Quarter>;

/// The most a quarter may hold, its plan and its caches: an instance of the worldgen has 64 MiB,
/// of which the abyss takes 30, for the 8 of them.
const MOST_HELD: usize = 3 << 20;

/// The height of the ground of the worlds of the bench.
const GROUND: i32 = 76;

/// The numbers of the blocks met, by name, in the order they are asked for: no game gives them.
#[derive(Default)]
struct Names(RefCell<BTreeMap<String, BlockId>>);

impl Names {
    /// The number of the block `name`; a panic for one of the pack that it does not have.
    fn number(&self, name: &str) -> BlockId {
        let mut names = self.0.borrow_mut();
        let next = names.len() as BlockId;
        *names.entry(name.to_string()).or_insert_with(|| {
            assert!(is_a_block(name), "no block is named {name}");
            next
        })
    }

    /// The name of the block `number`.
    fn name(&self, number: BlockId) -> String {
        let names = self.0.borrow();
        let known = names.iter().find(|(_, &known)| known == number);
        known.map_or("air", |(name, _)| name).to_string()
    }
}

/// Whether a content file of the pack has an entry `name`, for a name of the pack (`abyss_`).
/// Those of the game are taken as they are: it makes many of them from families, which only the
/// game reads.
fn is_a_block(name: &str) -> bool {
    let entry = format!("\"{name}\": (");
    !name.starts_with("abyss_")
        || std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
            .expect("the folder of the pack")
            .map(|file| file.expect("a file of the pack").path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "ron"))
            .any(|path| {
                std::fs::read_to_string(path)
                    .expect("a content file")
                    .contains(&entry)
            })
}

/// The chunks of the world that meet `regions`, which are around the site of `world`.
fn chunks(world: &World, regions: &[Box3]) -> Vec<BlockPos> {
    let site = world.site();
    let mut chunks: Vec<[i32; 3]> = Vec::new();
    for (min, max) in regions {
        let low = [min[0] + site.x, min[1], min[2] + site.z].map(|v| v.div_euclid(16));
        let high = [max[0] + site.x, max[1], max[2] + site.z].map(|v| v.div_euclid(16));
        for x in low[0]..=high[0] {
            for y in low[1]..=high[1] {
                for z in low[2]..=high[2] {
                    chunks.push([x, y, z]);
                }
            }
        }
    }
    chunks.sort_unstable();
    chunks.dedup();
    chunks
        .into_iter()
        .map(|[x, y, z]| BlockPos { x, y, z })
        .collect()
}

/// Checks that the quarter `name` keeps to its contract, on the 6 sites of `common`:
/// - its regions are in its volume, and it writes no cell out of it;
/// - a chunk is the same whichever were asked for before it;
/// - it holds 3 MiB at most.
///
/// The blocks of the pack it names are in the content files of the pack, too.
pub fn keeps_the_contract(name: &str, make: Make) {
    let volume = Volume::of(name);
    std::thread::scope(|scope| {
        for site in SITES {
            scope.spawn(move || {
                let shape = Box::leak(Box::new(Shape::for_life(site, &|_, _| GROUND)));
                let world = World::new(shape, &|_, _| GROUND);
                let names = Names::default();
                let rock = names.number("bedrock");
                let block = |name: &str| names.number(name);

                let start = memory::start();
                let mut quarter = make(&block);
                let made = memory::most_since(start);
                let regions = quarter.regions();
                for &(min, max) in &regions {
                    let within = volume.boxes().any(|b| holds(b, min) && holds(b, max));
                    assert!(
                        within,
                        "{name}: the region {min:?} {max:?} is out of its volume"
                    );
                }
                let chunks = chunks(&world, &regions);
                let fill = |quarter: &mut dyn Quarter, chunk: BlockPos| {
                    let mut cells = Cells::new(Box::new([rock; CHUNK_CELLS]));
                    let mut canvas = Canvas::new(site, volume, chunk, &mut cells);
                    quarter.fill(&world, &mut canvas);
                    let stray = canvas.stray();
                    assert_eq!(stray, None, "{name}: a cell out of its volume, {site:?}");
                    digest(&cells)
                };
                let mut first: Vec<u64> = Vec::with_capacity(chunks.len());
                let start = memory::start();
                first.extend(chunks.iter().map(|&c| fill(&mut *quarter, c)));
                let held = made + memory::most_since(start);
                assert!(
                    held <= MOST_HELD,
                    "{name}: {held} bytes held, over {MOST_HELD}"
                );
                let mut other = make(&block);
                for (&chunk, &before) in chunks.iter().zip(&first).rev() {
                    let again = fill(&mut *other, chunk);
                    assert_eq!(
                        again, before,
                        "{name}: the chunk {chunk:?} changed, {site:?}"
                    );
                }
            });
        }
    });
}

/// A number that two chunks of the same blocks and levels have alike.
fn digest(cells: &Cells) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    cells[..].hash(&mut hasher);
    for index in 0..CHUNK_CELLS {
        cells.level(index).hash(&mut hasher);
    }
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, OnceCell};

    use super::*;

    const HALL: Box3 = ([312, -200, -20], [360, -180, 20]);

    /// A quarter of a hall of air in the volume of the glass organs, with one fault, or none.
    struct Hall {
        fault: Fault,
        asked: Cell<u32>,
        plan: OnceCell<Vec<u8>>,
    }

    #[derive(Clone, Copy, PartialEq)]
    enum Fault {
        None,
        Region,
        Stray,
        Order,
        Memory,
    }

    impl Hall {
        fn with(fault: Fault) -> Box<dyn Quarter> {
            Box::new(Hall {
                fault,
                asked: Cell::new(0),
                plan: OnceCell::new(),
            })
        }
    }

    impl Quarter for Hall {
        fn regions(&self) -> Vec<Box3> {
            let (min, mut max) = HALL;
            if self.fault == Fault::Region {
                max[1] = -90;
            }
            vec![(min, max)]
        }

        fn fill(&mut self, _: &World, canvas: &mut Canvas) {
            let size = if self.fault == Fault::Memory {
                2 * MOST_HELD
            } else {
                0
            };
            self.plan.get_or_init(|| vec![1; size]);
            self.asked.set(self.asked.get() + 1);
            let (min, max) = canvas.bounds();
            for x in min[0]..=max[0] {
                for y in min[1]..=max[1] {
                    for z in min[2]..=max[2] {
                        if holds(&HALL, [x, y, z]) {
                            canvas.clear([x, y, z]);
                        }
                    }
                }
            }
            match self.fault {
                // the chunks of its west side reach past its volume, but for the gate
                Fault::Stray => canvas.clear(min),
                Fault::Order if self.asked.get() == 1 => canvas.set(max, 7),
                _ => {}
            }
        }
    }

    fn fails(make: Make) -> bool {
        std::panic::catch_unwind(|| keeps_the_contract("glass_organs", make)).is_err()
    }

    #[test]
    fn a_quarter_that_keeps_to_its_contract_passes() {
        keeps_the_contract("glass_organs", |_| Hall::with(Fault::None));
    }

    #[test]
    fn each_fault_is_found() {
        assert!(
            fails(|_| Hall::with(Fault::Region)),
            "a region out of the volume"
        );
        assert!(
            fails(|_| Hall::with(Fault::Stray)),
            "a cell out of the volume"
        );
        assert!(
            fails(|_| Hall::with(Fault::Order)),
            "a chunk that depends on the others"
        );
        assert!(fails(|_| Hall::with(Fault::Memory)), "too much held");
        assert!(
            fails(|block| {
                block("abyss_no_such_block");
                Hall::with(Fault::None)
            }),
            "a block no pack has"
        );
    }
}
