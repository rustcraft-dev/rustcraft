use std::collections::{HashMap, HashSet};

use shared::world::Biomes;

use super::super::{flat_classic, WorldGenerator};
use super::*;

/// The flat world of the Atlas of seed 42.
fn atlas() -> WorldGenerator {
    WorldGenerator::flat(42)
}

/// The wonders of `kind` of `generator` in the squares within `reach` of the middle.
fn sites(generator: &WorldGenerator, kind: WonderKind, reach: i32) -> Vec<(IVec2, IVec3)> {
    let mut found = Vec::new();
    for cz in -reach..reach {
        for cx in -reach..reach {
            let cell = IVec2::new(cx, cz);
            if let Some(at) = generator.wonders().site(generator.terrain(), kind, cell) {
                found.push((cell, at));
            }
        }
    }
    found
}

/// The block at `at` in the world of `generator`.
fn block_at(generator: &WorldGenerator, at: IVec3) -> Option<BlockId> {
    let chunk_pos = at.div_euclid(IVec3::splat(CHUNK_SIZE));
    let chunk = generator.generate_chunk(chunk_pos);
    chunk.get(at - chunk_pos * CHUNK_SIZE).map(|block| block.id)
}

/// The bug caught: a kind of wonder never made, or made in the worlds that keep the seas of
/// before (D2 of the Living Sea).
#[test]
fn every_wonder_is_somewhere_in_the_atlas_and_none_in_the_classic_seas() {
    let generator = atlas();
    for kind in WonderKind::ALL {
        let reach = 12_288 / kind.cell();
        assert!(
            !sites(&generator, kind, reach).is_empty(),
            "no {}",
            kind.name()
        );
    }
    let classic = WorldGenerator::with(42, &flat_classic(), Biomes::classic());
    for kind in WonderKind::ALL {
        assert!(
            sites(&classic, kind, 4).is_empty(),
            "a {} in a Classic world",
            kind.name()
        );
        assert_eq!(WonderKind::from_name(kind.name()), Some(kind));
    }
}

/// The chests of `placed` that lie in the chunks around its middle, read from the generated
/// chunks: (where, what it holds).
fn chests(generator: &WorldGenerator, placed: &Placed) -> Vec<(IVec3, Container)> {
    let mut chunks = HashSet::new();
    for (at, block) in placed.blocks.all() {
        if block.is_some_and(|block| block.id == BlockId::Chest) {
            chunks.insert(at.div_euclid(IVec3::splat(CHUNK_SIZE)));
        }
    }
    let mut found = Vec::new();
    for chunk_pos in chunks {
        let chunk = generator.generate_chunk(chunk_pos);
        for (local, container) in generator.chunk_containers(chunk_pos) {
            assert_eq!(
                chunk.get(local).map(|block| block.id),
                Some(BlockId::Chest),
                "{chunk_pos} {local}"
            );
            found.push((chunk_pos * CHUNK_SIZE + local, container));
        }
    }
    found
}

/// The bug caught: a town built out of the water, or whose chests are lost (a chest block
/// without its contents, or contents without a chest), or a town without its temple's glow.
#[test]
fn a_drowned_town_lies_under_the_sea_with_its_chests_and_its_lights() {
    let generator = atlas();
    let (cell, _) = sites(&generator, WonderKind::DrownedTown, 4)[0];
    let town = generator.wonders().town(generator.terrain(), cell).unwrap();
    let glow = named_block("glowcrystal", BlockId::Lantern);
    let mut lights = 0;
    for (at, block) in town.blocks.all() {
        assert!(at.y < SEA_LEVEL, "{at}: {block:?}");
        lights += usize::from(block.is_some_and(|block| block.id == glow));
    }
    assert!(lights > 0);
    let chests = chests(&generator, &town);
    assert!(chests.len() > 1, "{chests:?}");
    assert!(chests
        .iter()
        .all(|(_, chest)| chest.slots.iter().any(Option::is_some)));
}

/// The bug caught: a graveyard of one wreck, or whose treasure maps lead nowhere.
#[test]
fn a_ship_graveyard_heaps_wrecks_with_maps_to_buried_treasure() {
    let generator = atlas();
    let (cell, _) = sites(&generator, WonderKind::ShipGraveyard, 4)[0];
    let yard = generator
        .wonders()
        .graveyard(generator.terrain(), cell)
        .unwrap();
    let chests = chests(&generator, &yard);
    let maps: Vec<IVec3> = chests
        .iter()
        .flat_map(|(_, chest)| chest.slots.iter().flatten())
        .filter_map(|stack| match stack.item_type {
            ItemType::Treasure { at } => Some(at),
            _ => None,
        })
        .collect();
    assert!(chests.len() - maps.len() > 2, "{} chests", chests.len());
    assert!(!maps.is_empty());
    for treasure in maps {
        assert_eq!(
            block_at(&generator, treasure),
            Some(BlockId::Chest),
            "{treasure}"
        );
    }
}

/// The bug caught: a wreck of a graveyard, or its wreckage, over the chest of another, whose map
/// is lost with it.
#[test]
fn nothing_of_a_ship_graveyard_lies_over_its_chests() {
    let generator = atlas();
    for (cell, _) in sites(&generator, WonderKind::ShipGraveyard, 12) {
        let yard = generator
            .wonders()
            .graveyard(generator.terrain(), cell)
            .unwrap();
        // the last of the blocks laid out on a cell stays there
        let blocks: HashMap<IVec3, Option<BlockData>> = yard.blocks.all().collect();
        let chunks: HashSet<IVec3> = blocks
            .keys()
            .map(|at| at.div_euclid(IVec3::splat(CHUNK_SIZE)))
            .collect();
        for chunk_pos in chunks {
            for (local, _) in yard.blocks.chunk_containers(chunk_pos) {
                let at = chunk_pos * CHUNK_SIZE + local;
                assert_eq!(blocks[&at].map(|b| b.id), Some(BlockId::Chest), "{at}");
            }
        }
    }
}

/// The bug caught: a sargasso sea with no mat, mats floating anywhere but on the open water of
/// the surface, or no fish under them.
#[test]
fn a_sargasso_sea_floats_mats_on_the_open_water_with_fish_under_them() {
    let generator = atlas();
    let sargassum = named_block("sargassum", BlockId::Seagrass);
    let (_, middle) = sites(&generator, WonderKind::SargassoSea, 4)[0];
    let surface = SEA_LEVEL.div_euclid(CHUNK_SIZE);
    let (mut mats, mut fish) = (0, 0);
    for dz in -4..4 {
        for dx in -4..4 {
            let column = middle.xz().div_euclid(IVec2::splat(CHUNK_SIZE)) + IVec2::new(dx, dz);
            for cy in surface - 1..=surface {
                let chunk_pos = column.extend(cy).xzy();
                let chunk = generator.generate_chunk(chunk_pos);
                for (local, block) in chunk.iter() {
                    if block.id != sargassum {
                        continue;
                    }
                    let at = chunk_pos * CHUNK_SIZE + local;
                    assert_eq!(at.y, SEA_LEVEL + 1, "{at}");
                    let below = chunk.get(local - IVec3::Y).map(|block| block.id);
                    assert!(
                        matches!(below, Some(BlockId::Water | BlockId::Kelp)),
                        "{at}: {below:?}"
                    );
                    mats += 1;
                }
                fish += generator.chunk_animals(chunk_pos).len();
            }
        }
    }
    assert!(mats > 0 && fish > 0, "{mats} mats, {fish} fish");
}

/// The bug caught: a barrier reef or a blue hole whose rim grows nothing, or a coral out of
/// the water.
#[test]
fn corals_grow_in_the_water_on_the_crest_of_a_barrier_reef() {
    let generator = atlas();
    let terrain = generator.terrain();
    let corals: Vec<BlockId> = ["tube_coral", "branching_coral", "fan_coral", "soft_coral"]
        .map(|name| named_block(name, BlockId::Seagrass))
        .into();
    let (_, anchor) = sites(&generator, WonderKind::BarrierReef, 4)[0];
    let crest = generator
        .wonders()
        .reef_crest_near(terrain, anchor.xz())
        .unwrap();
    let chunk_pos = crest.div_euclid(IVec3::splat(CHUNK_SIZE));
    let mut grown = 0;
    for cy in chunk_pos.y - 1..=chunk_pos.y {
        let chunk_pos = chunk_pos.xz().extend(cy).xzy();
        for (local, block) in generator.generate_chunk(chunk_pos).iter() {
            if corals.contains(&block.id) {
                assert!((chunk_pos * CHUNK_SIZE + local).y < SEA_LEVEL);
                grown += 1;
            }
        }
    }
    assert!(grown > 0);
}
