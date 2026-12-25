//! Dumps generated terrain for `tools/dev/worldgen_preview.py`, which draws it. Run it in release:
//!
//! ```text
//! cargo run -p server --release --example worldgen_dump -- map <seed> <x0> <z0> <size> <out> [type]
//! cargo run -p server --release --example worldgen_dump -- climate <seed> <x0> <z0> <size> <step> <out> [type]
//! cargo run -p server --release --example worldgen_dump -- slice <seed> <z> <x0> <width> <out>
//! cargo run -p server --release --example worldgen_dump -- layer <seed> <y> <x0> <z0> <size> <out>
//! cargo run -p server --release --example worldgen_dump -- shapes <seed> <x0> <z0> <size> <step> <out> [type]
//! ```
//!
//! In a round world (a new one; a flat one with `WORLDGEN_FLAT=1`) what lies past an edge of a
//! sheet is what it is an alias of: an area over an edge shows the two sheets unfolded.
//!
//! The biomes are those of a new world (the Atlas set), or the Classic set of the worlds saved before
//! it with `WORLDGEN_BIOMES=classic`. `just biome-map` draws a climate dump of either.
//!
//! `type` is a world type as `WorldPreset::from_name` reads it: `large_biomes`, `archipelago`,
//! `single_biome:desert`; the default one when it is left out.
//!
//! Every file starts with its width and height as two little-endian `u32`. A `map` then holds,
//! per column, row by row: the height of its top block (`i16`), that block (`u16`), the height of
//! its highest ground block, not water nor anything growing (`i16`) and its biome (`u16`). A
//! `climate` holds, for one column every `step` blocks, row by row: its temperature, humidity,
//! continentalness, erosion and weirdness (`i8` each, the parameter times 127) and its biome
//! (`u16`). Both come with `<out>.biomes`, a line per biome by id: its key, its name and its
//! map colour as `r,g,b`, separated by tabs. `shapes` holds, for one column every `step` blocks,
//! its height (`i16`) and its biome (`u16`), before any block (`worldgen_preview.py depth` draws
//! it). A `slice` (the blocks of the plane `z`, from the bottom of the world, `WORLD_BOTTOM`,
//! up) and a `layer` (the blocks at height `y`) hold one `u16` per cell: the number of the block, or
//! 65535 for air. A `map`, a `slice` and a `layer` come with `<out>.blocks`, the name of the textures
//! of each block, a line per block by number.

use std::collections::{HashMap, HashSet};
use std::io::Write;

use bevy::prelude::*;
use server::WorldGenerator;
use shared::content::content;
use shared::world::{
    BiomeSet, Biomes, BlockId, Chunk, TerrainNoises, WorldGenSettings, WorldPreset,
};
use shared::CHUNK_SIZE;

const AIR: u16 = u16::MAX;
/// Slices go from the bottom of the world to this height, over all that is generated.
const SLICE_TOP: i32 = 384;
const SLICE_BOTTOM: i32 = shared::world::depths::WORLD_BOTTOM;

/// Whether `block` is part of the ground: not water nor the ice on it, and not something
/// growing on it.
fn is_ground(block: BlockId) -> bool {
    !matches!(
        block,
        BlockId::Water
            | BlockId::Ice
            | BlockId::OakLeaves
            | BlockId::OakLog
            | BlockId::Cactus
            | BlockId::Dandelion
            | BlockId::Poppy
            | BlockId::TallGrass
            | BlockId::Fern
            | BlockId::Vine
            | BlockId::Cocoa
    ) && !content()
        .trees
        .iter()
        .any(|tree| tree.log == block || tree.leaves == block)
}

fn block_at(chunk: &Chunk, local: IVec3) -> Option<BlockId> {
    chunk.get(local).map(|b| b.id)
}

fn arg<T: std::str::FromStr>(args: &[String], i: usize) -> T {
    args.get(i)
        .and_then(|a| a.parse().ok())
        .unwrap_or_else(|| panic!("argument {i} is missing or invalid, see the doc comment"))
}

/// The settings of the world type named by the argument `i`, the default one when there is none.
fn settings(args: &[String], i: usize) -> WorldGenSettings {
    let preset = args.get(i).map_or(Some(WorldPreset::Default), |name| {
        WorldPreset::from_name(name)
    });
    let biomes = match std::env::var("WORLDGEN_BIOMES").as_deref() {
        Ok("classic") => BiomeSet::Classic,
        Ok("atlas") | Err(_) => BiomeSet::Atlas,
        Ok(other) => panic!("WORLDGEN_BIOMES is classic or atlas, not {other:?}"),
    };
    WorldGenSettings {
        preset: preset.unwrap_or_else(|| panic!("unknown world type {:?}", args[i])),
        biomes,
        round: std::env::var_os("WORLDGEN_FLAT").is_none(),
        ..Default::default()
    }
}

/// Writes the biomes of `terrain` next to the dump `path`, as `<path>.biomes`.
fn write_biomes(path: &str, terrain: &TerrainNoises) {
    let lines: String = terrain
        .biomes()
        .defs()
        .iter()
        .map(|def| {
            let [r, g, b] = def.look.map_colour;
            format!("{}\t{}\t{r},{g},{b}\n", def.key, def.name)
        })
        .collect();
    std::fs::write(format!("{path}.biomes"), lines).unwrap();
}

/// Writes the names of the blocks next to the dump `path`, as `<path>.blocks`.
fn write_blocks(path: &str) {
    let lines: String = BlockId::all().map(|block| format!("{block:?}\n")).collect();
    std::fs::write(format!("{path}.blocks"), lines).unwrap();
}

fn write(path: &str, width: usize, height: usize, data: &[u8]) {
    let mut file = std::fs::File::create(path).unwrap();
    file.write_all(&(width as u32).to_le_bytes()).unwrap();
    file.write_all(&(height as u32).to_le_bytes()).unwrap();
    file.write_all(data).unwrap();
}

/// Runs `f` on every item, on every core, and gathers the results in order.
fn parallel<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    std::thread::scope(|scope| {
        let f = &f;
        let workers: Vec<_> = items
            .chunks(items.len().div_ceil(threads).max(1))
            .map(|part| scope.spawn(move || part.iter().map(f).collect::<Vec<_>>()))
            .collect();
        workers
            .into_iter()
            .flat_map(|w| w.join().unwrap())
            .collect()
    })
}

/// The one place of the cell `cell`, which may be past an edge of a round world.
fn on_land(generator: &WorldGenerator, cell: IVec3) -> IVec3 {
    match generator.terrain().land() {
        Some(land) => {
            let column = land.column(cell.xz());
            IVec3::new(column.x, cell.y, column.y)
        }
        None => cell,
    }
}

/// The chunks that hold `cells`, by their position.
fn chunks_of(
    generator: &WorldGenerator,
    cells: impl Iterator<Item = IVec3>,
) -> HashMap<IVec3, Chunk> {
    let positions: HashSet<IVec3> = cells
        .map(|cell| on_land(generator, cell).div_euclid(IVec3::splat(CHUNK_SIZE)))
        .collect();
    let positions: Vec<IVec3> = positions.into_iter().collect();
    let chunks = parallel(&positions, |&pos| generator.generate_chunk(pos));
    positions.into_iter().zip(chunks).collect()
}

/// The top block and the top ground block of every column of the chunk column `(cx, cz)`,
/// generating the chunks from above the highest ground down.
fn chunk_column_tops(
    generator: &WorldGenerator,
    terrain: &TerrainNoises,
    cx: i32,
    cz: i32,
) -> Vec<(i16, u16, i16, u16)> {
    let size = CHUNK_SIZE as usize;
    let top_chunk = (SLICE_TOP - 1).div_euclid(CHUNK_SIZE);
    let mut tops: Vec<Option<(i16, u16)>> = vec![None; size * size];
    let mut floors: Vec<Option<i16>> = vec![None; size * size];
    for cy in (SLICE_BOTTOM.div_euclid(CHUNK_SIZE)..=top_chunk).rev() {
        let chunk = generator.generate_chunk(IVec3::new(cx, cy, cz));
        for dx in 0..CHUNK_SIZE {
            for dz in 0..CHUNK_SIZE {
                let i = dz as usize * size + dx as usize;
                for dy in (0..CHUNK_SIZE).rev() {
                    let Some(block) = block_at(&chunk, IVec3::new(dx, dy, dz)) else {
                        continue;
                    };
                    let y = (cy * CHUNK_SIZE + dy) as i16;
                    if tops[i].is_none() {
                        tops[i] = Some((y, block.index() as u16));
                    }
                    if floors[i].is_none() && is_ground(block) {
                        floors[i] = Some(y);
                    }
                }
            }
        }
        if floors.iter().all(Option::is_some) {
            break;
        }
    }
    (0..size * size)
        .map(|i| {
            let x = cx * CHUNK_SIZE + (i % size) as i32;
            let z = cz * CHUNK_SIZE + (i / size) as i32;
            let (top, block) = tops[i].unwrap_or((-1, AIR));
            let biome = terrain.column_shape(x, z).biome.0;
            (top, block, floors[i].unwrap_or(-1), biome)
        })
        .collect()
}

fn map(seed: u32, x0: i32, z0: i32, size: i32, out: &str, settings: &WorldGenSettings) {
    let generator = WorldGenerator::with(seed, settings, Biomes::of(settings.biomes));
    let terrain = TerrainNoises::with(seed, settings, Biomes::of(settings.biomes));
    let chunks = size.div_euclid(CHUNK_SIZE);
    let (cx0, cz0) = (x0.div_euclid(CHUNK_SIZE), z0.div_euclid(CHUNK_SIZE));
    let place = |x: i32, z: i32| {
        on_land(
            &generator,
            IVec3::new(cx0 * CHUNK_SIZE + x, 0, cz0 * CHUNK_SIZE + z),
        )
    };
    let positions: HashSet<(i32, i32)> = (0..chunks * chunks)
        .map(|i| {
            let chunk = place(i % chunks * CHUNK_SIZE, i / chunks * CHUNK_SIZE)
                .div_euclid(IVec3::splat(CHUNK_SIZE));
            (chunk.x, chunk.z)
        })
        .collect();
    let positions: Vec<(i32, i32)> = positions.into_iter().collect();
    let columns: HashMap<(i32, i32), Vec<_>> = positions
        .iter()
        .copied()
        .zip(parallel(&positions, |&(cx, cz)| {
            chunk_column_tops(&generator, &terrain, cx, cz)
        }))
        .collect();

    let width = (chunks * CHUNK_SIZE) as usize;
    let mut data = Vec::with_capacity(width * width * 8);
    for z in 0..width as i32 {
        for x in 0..width as i32 {
            let at = place(x, z);
            let chunk = at.div_euclid(IVec3::splat(CHUNK_SIZE));
            let local = at.rem_euclid(IVec3::splat(CHUNK_SIZE));
            let column = &columns[&(chunk.x, chunk.z)];
            let (top, block, floor, biome) = column[(local.z * CHUNK_SIZE + local.x) as usize];
            data.extend(top.to_le_bytes());
            data.extend(block.to_le_bytes());
            data.extend(floor.to_le_bytes());
            data.extend(biome.to_le_bytes());
        }
    }
    write(out, width, width, &data);
    write_biomes(out, &terrain);
    write_blocks(out);
}

/// The climate of one column every `step` blocks of the square of `size` from `(x0, z0)`.
fn climate(
    seed: u32,
    (x0, z0): (i32, i32),
    size: i32,
    step: i32,
    out: &str,
    settings: &WorldGenSettings,
) {
    let terrain = TerrainNoises::with(seed, settings, Biomes::of(settings.biomes));
    let side = (size / step) as usize;
    let rows: Vec<i32> = (0..side as i32).map(|j| z0 + j * step).collect();
    let data: Vec<u8> = parallel(&rows, |&z| {
        let mut row = Vec::with_capacity(side * 7);
        for i in 0..side as i32 {
            let x = x0 + i * step;
            let climate = terrain.climate_at(x, z);
            let parameters = [
                climate.temperature,
                climate.humidity,
                climate.continentalness,
                climate.erosion,
                climate.weirdness,
            ];
            row.extend(
                parameters.map(|value| (value.clamp(-1.0, 1.0) * 127.0).round() as i8 as u8),
            );
            row.extend(terrain.column_shape(x, z).biome.0.to_le_bytes());
        }
        row
    })
    .concat();
    write(out, side, side, &data);
    write_biomes(out, &terrain);
}

/// The blocks of `cells`, two bytes each.
fn blocks_of(generator: &WorldGenerator, cells: &[IVec3]) -> Vec<u8> {
    let chunks = chunks_of(generator, cells.iter().copied());
    cells
        .iter()
        .flat_map(|&cell| {
            let at = on_land(generator, cell);
            let chunk = &chunks[&at.div_euclid(IVec3::splat(CHUNK_SIZE))];
            let local = at.rem_euclid(IVec3::splat(CHUNK_SIZE));
            block_at(chunk, local)
                .map_or(AIR, |b| b.index() as u16)
                .to_le_bytes()
        })
        .collect()
}

fn slice(seed: u32, z: i32, x0: i32, width: i32, out: &str) {
    let generator = generator(seed);
    let cells: Vec<IVec3> = (SLICE_BOTTOM..SLICE_TOP)
        .rev()
        .flat_map(|y| (x0..x0 + width).map(move |x| IVec3::new(x, y, z)))
        .collect();
    let data = blocks_of(&generator, &cells);
    write(
        out,
        width as usize,
        (SLICE_TOP - SLICE_BOTTOM) as usize,
        &data,
    );
    write_blocks(out);
}

fn layer(seed: u32, y: i32, x0: i32, z0: i32, size: i32, out: &str) {
    let generator = generator(seed);
    let cells: Vec<IVec3> = (z0..z0 + size)
        .flat_map(|z| (x0..x0 + size).map(move |x| IVec3::new(x, y, z)))
        .collect();
    let data = blocks_of(&generator, &cells);
    write(out, size as usize, size as usize, &data);
    write_blocks(out);
}

fn generator(seed: u32) -> WorldGenerator {
    let settings = settings(&[], 0);
    WorldGenerator::with(seed, &settings, Biomes::of(settings.biomes))
}

/// The height and the biome of one column every `step` blocks of the square of `size` from
/// `(x0, z0)`.
fn shapes(
    seed: u32,
    (x0, z0): (i32, i32),
    size: i32,
    step: i32,
    out: &str,
    settings: &WorldGenSettings,
) {
    let terrain = TerrainNoises::with(seed, settings, Biomes::of(settings.biomes));
    let side = size / step;
    let rows: Vec<i32> = (0..side).map(|j| z0 + j * step).collect();
    let data = parallel(&rows, |&z| {
        (0..side)
            .flat_map(|i| {
                let shape = terrain.column_shape(x0 + i * step, z);
                let [a, b] = (shape.height as i16).to_le_bytes();
                let [c, d] = shape.biome.0.to_le_bytes();
                [a, b, c, d]
            })
            .collect::<Vec<u8>>()
    })
    .concat();
    write(out, side as usize, side as usize, &data);
    write_biomes(out, &terrain);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let start = std::time::Instant::now();
    match args.first().map(String::as_str) {
        Some("map") => map(
            arg(&args, 1),
            arg(&args, 2),
            arg(&args, 3),
            arg(&args, 4),
            &args[5],
            &settings(&args, 6),
        ),
        Some("climate") => climate(
            arg(&args, 1),
            (arg(&args, 2), arg(&args, 3)),
            arg(&args, 4),
            arg(&args, 5),
            &args[6],
            &settings(&args, 7),
        ),
        Some("shapes") => shapes(
            arg(&args, 1),
            (arg(&args, 2), arg(&args, 3)),
            arg(&args, 4),
            arg(&args, 5),
            &args[6],
            &settings(&args, 7),
        ),
        Some("slice") => slice(
            arg(&args, 1),
            arg(&args, 2),
            arg(&args, 3),
            arg(&args, 4),
            &args[5],
        ),
        Some("layer") => layer(
            arg(&args, 1),
            arg(&args, 2),
            arg(&args, 3),
            arg(&args, 4),
            arg(&args, 5),
            &args[6],
        ),
        _ => panic!("expected map, climate, slice or layer, see the doc comment"),
    }
    eprintln!("dumped in {:?}", start.elapsed());
}
