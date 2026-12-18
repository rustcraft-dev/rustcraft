//! The gravity generators as the client predicts them (`shared::world::gravity_generator`,
//! `docs/rfcs/orbital-stations.md`, 9, L5): the rooms of the generators of its chunks, filled
//! from each generator by `rooms::fill` at once and kept in its map until a block of a room or of
//! its walls changes, and the weight each gives, read from how fed its block says it is. The
//! movement of the local player reads it from the map (`crystals::select_pull`), as the server's
//! does from its own, by the same rule: a client finds the weight its server gives.
//!
//! The generators are told by the blocks changed, and looked for in each chunk inserted into the
//! map (`ChunkMap::take_loaded_chunks`): among all its chunks when the map did not keep them.

use bevy::prelude::*;
use shared::world::gravity_generator::is_gravity_generator;
use shared::world::ChunkMap;
use shared::CHUNK_SIZE;

use super::{BlockChanged, ClientWorldMap};
use crate::state::{GameSet, GameState};

pub fn gravity_rooms_plugin(app: &mut App) {
    app.add_systems(
        Update,
        update_gravity_rooms
            .before(GameSet::Simulation)
            .run_if(in_state(GameState::Game)),
    );
}

/// The gravity generators of the chunks of `chunks`, in no order: only the chunks whose palette
/// may hold one are looked at.
pub fn find_generators(chunks: &ChunkMap) -> Vec<IVec3> {
    find_generators_in(chunks, chunks.chunk_positions())
}

/// The gravity generators of the chunks of `chunks` at `positions`, in no order: only the chunks
/// loaded whose palette may hold one are looked at.
fn find_generators_in(chunks: &ChunkMap, positions: impl IntoIterator<Item = IVec3>) -> Vec<IVec3> {
    let generator = |block: Option<&shared::world::BlockData>| {
        block.is_some_and(|block| is_gravity_generator(block.id))
    };
    let mut found = Vec::new();
    for chunk_pos in positions {
        let Some(chunk) = chunks
            .chunk(chunk_pos)
            .filter(|chunk| chunk.may_hold(generator))
        else {
            continue;
        };
        let base = chunk_pos * CHUNK_SIZE;
        found.extend(
            chunk
                .iter()
                .filter(|(_, block)| is_gravity_generator(block.id))
                .map(|(local, _)| base + local),
        );
    }
    found
}

/// Brings the rooms of the generators up to date with the blocks changed, all fills at once.
fn update_gravity_rooms(
    mut world: ResMut<ClientWorldMap>,
    mut changes: MessageReader<BlockChanged>,
) {
    let changed: Vec<IVec3> = changes.read().map(|change| change.position).collect();
    // the map changes no block: what is drawn of it waits for nothing
    let blocks = &mut world.bypass_change_detection().blocks;
    // a map new since the last frame (a world joined) logged none of its chunks yet
    let kept = blocks.keeps_loaded_chunks();
    blocks.keep_loaded_chunks();
    let loaded = blocks.take_loaded_chunks();
    let found = if kept {
        (!loaded.is_empty()).then(|| find_generators_in(blocks, loaded))
    } else {
        Some(find_generators(blocks))
    };
    // a generator waiting for a chunk gets it among those inserted
    if changed.is_empty() && found.is_none() {
        return;
    }
    blocks.update_gravity_rooms(changed, found, usize::MAX);
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::gravity::Gravity;
    use shared::world::crystals::select_pull;
    use shared::world::gravity_generator::{CELLS_PER_TICK, FED};
    use shared::world::solar::station::{alcove_cell, OrbitKind};
    use shared::world::solar::test_system;
    use shared::world::{BlockData, BlockDirection, BlockId, Bodies, Vault};

    /// The side of the hall inside: more cells than a server fills in a tick.
    const HALL: i32 = 22;

    /// A station's hall of stone with a gravity generator fed `fed` in a wall, a stone pillar in
    /// it and a hole in its roof when `open`; its blocks changed since none was.
    fn station_hall(fed: u8, open: bool) -> (ChunkMap, IVec3) {
        let mut solar = test_system();
        let (lowest, highest) = solar.station_radii();
        let at = solar.centre + Vec3::X * (lowest + highest) / 2.0;
        let station = solar
            .found_station((0, "Halo"), OrbitKind::Fixed, at, (1000.0, 1000))
            .expect("founded");
        let min = alcove_cell(station.alcove) - IVec3::splat(HALL / 2);
        solar.stations.push(station);
        let max = min + IVec3::splat(HALL + 1);
        let mut chunks =
            ChunkMap::with_loaded_region(min - IVec3::splat(48), max + IVec3::splat(48));
        chunks.set_bodies(Bodies::default().with_solar(Some(solar)));
        chunks.set_vault(Vault::new(400, 1500));
        let stone = BlockData::new(BlockId::Stone, BlockDirection::Front);
        for x in min.x..=max.x {
            for y in min.y..=max.y {
                for z in min.z..=max.z {
                    let pos = IVec3::new(x, y, z);
                    let wall = pos.cmpeq(min).any() || pos.cmpeq(max).any();
                    let pillar = x == min.x + 5 && z == min.z + 7;
                    if wall || pillar {
                        chunks.set_block(pos, stone);
                    }
                }
            }
        }
        if open {
            chunks.remove_block(max - IVec3::new(3, 0, 3));
        }
        let generator = BlockId::from_name("gravity_generator").unwrap();
        chunks.set_block(
            min + IVec3::new(HALL / 2, 1, 0),
            BlockData {
                level: fed,
                ..BlockData::new(generator, BlockDirection::Back)
            },
        );
        (chunks, min)
    }

    /// The bug caught: a client that predicts another weight than its server gives, in a room
    /// the server fills over several ticks and the client at once, fed whole or half, sealed or
    /// open.
    #[test]
    fn the_pull_a_client_predicts_in_a_generators_room_is_the_servers() {
        for (fed, open) in [(FED, false), (FED / 2, false), (FED, true)] {
            let (map, min) = station_hall(fed, open);
            let changed = map.changed_blocks().collect::<Vec<_>>();
            // the server: told of the blocks changed, a budget of cells a tick
            let mut server = map.clone();
            server.update_gravity_rooms(changed, None, CELLS_PER_TICK);
            let mut ticks = 1;
            while server
                .gravity_rooms()
                .generators()
                .iter()
                .any(|&at| server.gravity_rooms().filling(at))
            {
                server.update_gravity_rooms([], None, CELLS_PER_TICK);
                ticks += 1;
            }
            assert!(ticks > 1 || open, "the server fills the hall over ticks");
            // the client: the generators looked for, all at once
            let mut client = map;
            let found = find_generators(&client);
            assert_eq!(found.len(), 1);
            client.update_gravity_rooms([], Some(found), usize::MAX);

            let mut weighed = false;
            for x in (min.x..=min.x + HALL + 1).step_by(3) {
                for y in min.y..=min.y + HALL + 1 {
                    for z in (min.z..=min.z + HALL + 1).step_by(3) {
                        let point = IVec3::new(x, y, z).as_vec3() + 0.5;
                        let predicted = select_pull(&client, point, Gravity::Down);
                        assert_eq!(predicted, select_pull(&server, point, Gravity::Down));
                        weighed |= predicted.weight > 0.0;
                    }
                }
            }
            assert_eq!(weighed, !open, "fed {fed}, open {open}");
        }
    }

    /// The bug caught: a generator in a chunk that arrives after the client last looked is never
    /// found, or only when the whole map is looked through again.
    #[test]
    fn a_generator_in_a_chunk_that_arrives_later_is_found_the_next_frame() {
        use bevy::ecs::system::RunSystemOnce;
        let mut app = World::new();
        app.init_resource::<ClientWorldMap>();
        app.init_resource::<Messages<BlockChanged>>();
        app.run_system_once(update_gravity_rooms).unwrap();
        let (hall, _) = station_hall(FED, false);
        let map = &mut app.resource_mut::<ClientWorldMap>().blocks;
        for pos in hall.chunk_positions() {
            map.insert_chunk(pos, hall.chunk(pos).unwrap().clone());
        }
        app.run_system_once(update_gravity_rooms).unwrap();

        let rooms = app.resource::<ClientWorldMap>().blocks.gravity_rooms();
        assert_eq!(rooms.generators(), find_generators(&hall));
    }
}
