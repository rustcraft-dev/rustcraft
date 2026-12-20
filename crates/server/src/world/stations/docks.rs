//! The cargo docks of the threads on the server (`shared::world::solar::station::dock`,
//! `docs/rfcs/orbital-stations.md`, 11, L9): once a second, what the docks against an anchor of
//! a linked thread hold to send goes into the docks against the anchor at its other end, at
//! most `DOCK_ITEMS_PER_SECOND` items each way. The chunks of that end are loaded for it, so
//! that nobody needs to be there; what finds no room there waits. The docks are chests: what
//! they hold is saved with their chunks.

use bevy::platform::collections::HashSet;
use bevy::prelude::*;
use shared::world::global_block_to_chunk_pos;
use shared::world::solar::station::dock::{
    dock_cells, docks_at, ship, DOCK_ITEMS_PER_SECOND, SEND_SLOTS,
};

use crate::world::data::ServerWorldMap;
use crate::world::generation::WorldGenerator;
use crate::world::simulation::{load_chunk_now, LoadedGenerator};

/// Ships the cargo of every linked thread for a second, the far chunks loaded by `generator`
/// (none loaded without it): how many items it moved.
pub fn ship_along_threads(
    world_map: &mut ServerWorldMap,
    generator: Option<&WorldGenerator>,
) -> u32 {
    let threads: Vec<(IVec3, IVec3)> = (world_map.stations.list.iter())
        .filter_map(|station| Some((station.thread.ground?, station.thread.orbital?)))
        .collect();
    let mut moved = 0;
    for (ground, orbital) in threads {
        for (from, to) in [(ground, orbital), (orbital, ground)] {
            let senders: Vec<IVec3> = docks_at(&world_map.chunks, from)
                .into_iter()
                .filter(|&at| {
                    let held = world_map.chunks.container(at);
                    held.is_some_and(|held| held.slots[SEND_SLOTS].iter().any(Option::is_some))
                })
                .collect();
            if senders.is_empty() {
                continue;
            }
            if let Some(generator) = generator {
                let chunks: HashSet<IVec3> = dock_cells(to)
                    .map(|cell| global_block_to_chunk_pos(&cell))
                    .collect();
                for chunk in chunks {
                    load_chunk_now(world_map, Some(generator), chunk);
                }
            }
            let receivers = docks_at(&world_map.chunks, to);
            moved += ship(
                &mut world_map.chunks,
                &senders,
                &receivers,
                DOCK_ITEMS_PER_SECOND,
            );
        }
    }
    moved
}

/// Once a second of world ticks, the cargo of the threads goes along them.
pub fn docks_system(world: &mut World, mut ticks: Local<u64>) {
    *ticks += 1;
    if !ticks.is_multiple_of(shared::WORLD_TICKS_PER_SECOND) {
        return;
    }
    let generator = world
        .get_resource::<LoadedGenerator>()
        .map(|loaded| loaded.0.clone());
    let Some(mut world_map) = world.get_resource_mut::<ServerWorldMap>() else {
        return;
    };
    if world_map
        .stations
        .list
        .iter()
        .all(|station| !station.thread.is_linked())
    {
        return;
    }
    ship_along_threads(&mut world_map, generator.as_deref());
}

#[cfg(test)]
mod tests;
