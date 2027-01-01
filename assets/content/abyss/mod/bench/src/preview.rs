//! Pictures of a quarter, drawn without the game: a plan and two sections through a point.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use common::{fill_chunk, Palette, Shape, GALLERY_TOP, SITES};
use contract::{holds, Canvas, Quarter, Quarters, Volume, World};
use rustcraft_modapi::{cell_index, BlockId, BlockPos, Cells, AIR, CHUNK_CELLS};

use crate::{chunks, memory, png, Make, Names, GROUND};

/// How far around the volume the pictures go.
const MARGIN: i32 = 24;
/// The pixels of a block, across and down.
const SCALE: usize = 3;
/// The sides of the volumes, and the air.
const EDGE: [u8; 3] = [255, 70, 150];
const EMPTY: [u8; 3] = [14, 18, 26];

/// Draws the quarter `name` with the abyss around it, on a test site, to
/// `$ABYSS_PREVIEW` (`target/mods/abyss/preview-<name>/` by default): `plan.png` (x to the right,
/// z down), `along_x.png` and `along_z.png` (y up), through the point `x y z` of the command
/// line, around the centre of the abyss, or the middle of the quarter's first hall. Prints the
/// colour of each block, and what the quarter costs.
pub fn preview(name: &str, make: Make) {
    let volume = Volume::of(name);
    let site = SITES[1];
    let shape = Box::leak(Box::new(Shape::new(site, &|_, _| GROUND)));
    let world = World::new(shape, &|_, _| GROUND);
    let names = Names::default();
    let block = |name: &str| names.number(name);

    cost(&world, volume, make(&block), names.number("bedrock"));

    let asked: Vec<i32> = std::env::args()
        .skip(1)
        .map(|word| word.parse().expect("a point is three whole numbers: x y z"))
        .collect();
    let (min, max) = volume.halls[0];
    let point = match asked[..] {
        [] => [0, 1, 2].map(|k| (min[k] + max[k]) / 2),
        [x, y, z] => [x, y, z],
        _ => panic!("a point is three numbers: x y z"),
    };
    let side = |k: usize| {
        let low = volume.boxes().map(|b| b.0[k]).min().expect("a box");
        let high = volume.boxes().map(|b| b.1[k]).max().expect("a box");
        (low - MARGIN, high + MARGIN)
    };

    let palette = Palette::named(AIR, &block);
    let (rock, stone) = (names.number("bedrock"), names.number("stone"));
    let mut quarters = Quarters::new(world, vec![(name, make(&block))]);
    let mut made: HashMap<[i32; 3], Cells> = HashMap::new();
    let mut block_at = |at: [i32; 3]| {
        let cell = [at[0] + site.x, at[1], at[2] + site.z];
        let chunk = cell.map(|v| v.div_euclid(16));
        let cells = made.entry(chunk).or_insert_with(|| {
            let engine =
                std::array::from_fn(|index| match chunk[1] * 16 + (index / 16 % 16) as i32 {
                    y if y > GROUND => AIR,
                    y if y > GALLERY_TOP => stone,
                    _ => rock,
                });
            let mut cells = Cells::new(Box::new(engine));
            fill_chunk(shape, chunk, &mut cells, &palette, &|_, _| GROUND);
            let [x, y, z] = chunk;
            quarters.fill(BlockPos { x, y, z }, &mut cells);
            cells
        });
        let [x, y, z] = cell.map(|v| v.rem_euclid(16) as usize);
        cells[cell_index(x, y, z)]
    };

    let folder = PathBuf::from(
        std::env::var("ABYSS_PREVIEW").unwrap_or(format!("target/mods/abyss/preview-{name}")),
    );
    std::fs::create_dir_all(&folder).expect("the folder of the pictures");
    let mut colours: HashMap<BlockId, [u8; 3]> = HashMap::new();
    // across and down the picture; the heights go up it
    for (file, across, down) in [("plan", 0, 2), ("along_x", 0, 1), ("along_z", 2, 1)] {
        let ((left, right), (low, high)) = (side(across), side(down));
        let mut rows: Vec<i32> = (low..=high).collect();
        if down == 1 {
            rows.reverse();
        }
        let mut pixels = Vec::new();
        for &row in &rows {
            for column in left..=right {
                let mut at = point;
                (at[across], at[down]) = (column, row);
                let edge = volume.boxes().any(|(min, max)| {
                    holds(&(*min, *max), at)
                        && [across, down]
                            .iter()
                            .any(|&k| at[k] == min[k] || at[k] == max[k])
                });
                let found = block_at(at);
                let colour = *colours
                    .entry(found)
                    .or_insert_with(|| colour(&names.name(found)));
                pixels.extend(if edge { EDGE } else { colour });
            }
        }
        let path = folder.join(format!("{file}.png"));
        let width = (right - left + 1) as usize;
        let pixels = png::scaled(&pixels, width, SCALE);
        png::write(&path, width * SCALE, rows.len() * SCALE, &pixels);
        println!(
            "{}: from {left} to {right}, from {low} to {high}",
            path.display()
        );
    }
    println!("through {point:?}, the edges of the volume in pink:");
    for (block, [r, g, b]) in colours {
        println!("  #{r:02x}{g:02x}{b:02x} {}", names.name(block));
    }
}

/// Prints what filling every chunk of the quarter takes, natively: the game allows a chunk
/// 100 ms with the abyss's part, in wasm.
fn cost(world: &World, volume: &'static Volume, mut quarter: Box<dyn Quarter>, rock: BlockId) {
    let chunks = chunks(world, &quarter.regions());
    let start = memory::start();
    let (mut total, mut worst) = (Duration::ZERO, (Duration::ZERO, None));
    for &chunk in &chunks {
        let mut cells = Cells::new(Box::new([rock; CHUNK_CELLS]));
        let from = Instant::now();
        quarter.fill(
            world,
            &mut Canvas::new(world.site(), volume, chunk, &mut cells),
        );
        let took = from.elapsed();
        total += took;
        if took > worst.0 {
            worst = (took, Some(chunk));
        }
    }
    println!(
        "{} chunks in {total:?}, the worst {:?} at {:?}, {} KiB held",
        chunks.len(),
        worst.0,
        worst.1,
        memory::most_since(start) / 1024
    );
}

/// The colour of a block in the pictures: one of its family, a shade of its name.
fn colour(name: &str) -> [u8; 3] {
    let families: [(&[&str], [u8; 3]); 8] = [
        (&["air"], EMPTY),
        (&["water"], [40, 110, 190]),
        (&["lava", "ember", "fire", "magma"], [255, 110, 30]),
        (
            &["lantern", "light", "glow", "lamp", "amber", "torch"],
            [255, 214, 90],
        ),
        (&["glass", "crystal", "ice"], [120, 220, 230]),
        (
            &["leaves", "grass", "moss", "fern", "liana", "turf", "vine"],
            [60, 150, 70],
        ),
        (
            &["log", "planks", "root", "dirt", "wood", "chest"],
            [130, 90, 55],
        ),
        (&["bedrock"], [44, 42, 46]),
    ];
    let family = families
        .iter()
        .find(|(words, _)| words.iter().any(|word| name.contains(word)))
        .map_or([150, 145, 138], |&(_, colour)| colour);
    if name == "air" || name == "bedrock" {
        return family;
    }
    let mut hasher = DefaultHasher::new();
    name.hash(&mut hasher);
    let [a, b, c, ..] = hasher.finish().to_le_bytes();
    let shade = |v: u8, by: u8| (i32::from(v) + i32::from(by % 48) - 24).clamp(0, 255) as u8;
    [
        shade(family[0], a),
        shade(family[1], b),
        shade(family[2], c),
    ]
}
