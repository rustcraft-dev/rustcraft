use std::path::Path;

use bevy::math::IVec3;
use shared::world::solar::station::dock::{DOCK, RECEIVED_SLOTS, SEND_SLOTS};
use shared::world::solar::station::{alcove_cell, End, OrbitKind};
use shared::world::solar::test_system;
use shared::world::{
    BlockData, BlockDirection, BlockId, Bodies, ChunkMap, Container, ItemId, ItemStack,
};

use super::*;
use crate::world::stations::found_station;

/// The cell of the ground anchor of the tests.
const GROUND: IVec3 = IVec3::new(37, 70, -21);

fn dirt(nb: u32) -> ItemStack {
    ItemStack {
        item_id: ItemId::Dirt,
        item_type: ItemId::Dirt.get_default_type(),
        nb,
    }
}

/// A world kept in `dir` with a fixed station over `GROUND`, its thread linked, a dock laid on
/// each anchor: the map and the cells of the docks on the ground and in the station.
fn world(dir: &Path) -> (ServerWorldMap, IVec3, IVec3) {
    let mut chunks =
        ChunkMap::with_loaded_region(GROUND - IVec3::splat(16), GROUND + IVec3::splat(16));
    let solar = test_system();
    let (lowest, highest) = solar.station_radii();
    let way = (solar.earth_point(GROUND.as_vec3() + 0.5, 0.0) - solar.centre).normalize();
    chunks.set_bodies(Bodies::default().with_solar(Some(solar.clone())));
    let mut world_map = ServerWorldMap {
        saved: Some(dir.to_path_buf()),
        chunks,
        ..Default::default()
    };
    let at = solar.centre + way * (lowest + highest) / 2.0;
    let station = found_station(&mut world_map, "Spire", OrbitKind::Fixed, at).expect("founded");
    let orbital = alcove_cell(station.alcove) + IVec3::new(5, -9, 2);
    world_map
        .chunks
        .load_region(orbital - IVec3::splat(4), orbital + IVec3::splat(4));
    let dock = BlockId::from_name(DOCK).expect("the dock of the pack space");
    for (end, cell) in [(End::Ground, GROUND), (End::Orbital, orbital)] {
        let block = end.block().expect("the anchors of the pack space");
        let chunks = &mut world_map.chunks;
        chunks.set_block(cell, BlockData::new(block, BlockDirection::Front));
        chunks.set_block(cell + IVec3::Y, BlockData::new(dock, BlockDirection::Front));
        chunks.insert_container(cell + IVec3::Y, Container::default());
        world_map.stations.list[0].thread.set(end, Some(cell));
    }
    world_map.chunks.set_stations(&world_map.stations.list);
    (world_map, GROUND + IVec3::Y, orbital + IVec3::Y)
}

fn count(world_map: &ServerWorldMap, at: IVec3, slots: std::ops::Range<usize>) -> u32 {
    let held = world_map.chunks.container(at).expect("a dock");
    held.slots[slots]
        .iter()
        .flatten()
        .map(|stack| stack.nb)
        .sum()
}

/// The bugs caught: cargo put in a dock that does not reach the dock at the other end of the
/// thread, that comes back down, that is lost or doubled on the way, or that is not kept when
/// the world is saved and opened again.
#[test]
fn cargo_goes_up_the_thread_into_the_far_dock_stays_there_and_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let (mut world_map, down, up) = world(dir.path());
    world_map.chunks.container_mut(down).unwrap().slots[0] = Some(dirt(40));
    world_map.chunks.container_mut(up).unwrap().slots[SEND_SLOTS.start + 1] = Some(dirt(3));
    for _ in 0..5 {
        ship_along_threads(&mut world_map, None);
    }
    assert_eq!(count(&world_map, up, RECEIVED_SLOTS), 40);
    assert_eq!(count(&world_map, down, RECEIVED_SLOTS), 3, "and down");
    assert_eq!(count(&world_map, down, SEND_SLOTS), 0);
    assert_eq!(count(&world_map, up, SEND_SLOTS), 0, "nothing sent back");

    // saved with their chunk and read back
    use crate::world::container_files::{
        insert_with_contents, read_chunk_contents, write_containers, CONTAINERS_DIR,
    };
    let chunk_pos = global_block_to_chunk_pos(&up);
    let held: Vec<_> = (world_map.chunks.containers_of_chunk(chunk_pos))
        .map(|(at, held)| (shared::world::to_local_pos(&at), held.clone()))
        .collect();
    let containers = dir.path().join(CONTAINERS_DIR);
    std::fs::create_dir_all(&containers).unwrap();
    write_containers(&containers, chunk_pos, &held).unwrap();
    let chunk = world_map.chunks.remove_chunk(chunk_pos).expect("loaded");
    let mut read = ChunkMap::default();
    insert_with_contents(
        &mut read,
        chunk_pos,
        chunk,
        read_chunk_contents(dir.path(), chunk_pos).unwrap(),
    );
    let kept: u32 = read.container(up).expect("the far dock").slots[RECEIVED_SLOTS]
        .iter()
        .flatten()
        .map(|stack| stack.nb)
        .sum();
    assert_eq!(kept, 40);
}

/// The bugs caught: cargo lost or doubled when the far dock is full, or sent to an end that has
/// no dock, rather than waiting there.
#[test]
fn cargo_waits_while_the_far_dock_is_full_or_missing() {
    let dir = tempfile::tempdir().unwrap();
    let (mut world_map, down, up) = world(dir.path());
    for slot in RECEIVED_SLOTS {
        world_map.chunks.container_mut(up).unwrap().slots[slot] = Some(ItemStack {
            item_id: ItemId::Cobblestone,
            item_type: ItemId::Cobblestone.get_default_type(),
            nb: 64,
        });
    }
    world_map.chunks.container_mut(down).unwrap().slots[0] = Some(dirt(10));
    assert_eq!(ship_along_threads(&mut world_map, None), 0);
    assert_eq!(count(&world_map, down, SEND_SLOTS), 10, "held back");
    // room made, it goes
    world_map.chunks.container_mut(up).unwrap().slots[RECEIVED_SLOTS.start] = None;
    assert_eq!(ship_along_threads(&mut world_map, None), 10);
    // with no dock at the far end, it waits
    world_map.chunks.container_mut(down).unwrap().slots[0] = Some(dirt(5));
    world_map.chunks.remove_block(up);
    assert_eq!(ship_along_threads(&mut world_map, None), 0);
    assert_eq!(count(&world_map, down, SEND_SLOTS), 5);
}
