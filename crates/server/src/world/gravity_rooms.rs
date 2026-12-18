//! The gravity generators on the server (`shared::world::gravity_generator`,
//! `docs/rfcs/orbital-stations.md`, 9, L5): once a world tick, after every block change of the
//! tick, the rooms of the generators are brought up to date in the map
//! (`ChunkMap::update_gravity_rooms`), `CELLS_PER_TICK` cells of fill at most, so that a hangar
//! is filled over a few ticks; and each generator notes in its power cell the cells of its sealed
//! room, which its next power step asks for (`gravity_generator::demand`). The players, the mobs
//! and the dropped items read the weight from the map (`crystals::select_pull`).
//!
//! The generators are found among the power cells of the loaded chunks once a second, as nothing
//! tells of a chunk loaded, and among the blocks changed at each tick.

use bevy::prelude::*;
use shared::world::gravity_generator::{
    is_gravity_generator, keep_room, room_cells, CELLS_PER_TICK,
};
use shared::world::ChunkMap;
use shared::TICKS_PER_SECOND;

use super::data::ServerWorldMap;

/// A world tick of the gravity generators: see the module.
pub fn gravity_rooms_system(
    mut world_map: ResMut<ServerWorldMap>,
    time: Res<crate::init::ServerTime>,
) {
    shared::perf_scope!("server.gravity_rooms");
    let look = time.0.is_multiple_of(TICKS_PER_SECOND);
    tick_gravity_rooms(&mut world_map.chunks, look);
}

/// One world tick of the gravity generators of `chunks`, looking for them among the power cells
/// when `look`.
pub fn tick_gravity_rooms(chunks: &mut ChunkMap, look: bool) {
    let found = look.then(|| {
        chunks
            .power_cell_positions()
            .filter(|&pos| {
                chunks
                    .get_block(pos)
                    .is_some_and(|b| is_gravity_generator(b.id))
            })
            .collect::<Vec<_>>()
    });
    let changed: Vec<IVec3> = chunks.changed_blocks().collect();
    if changed.is_empty() && found.is_none() && chunks.gravity_rooms().generators().is_empty() {
        return;
    }
    chunks.update_gravity_rooms(changed, found, CELLS_PER_TICK);
    for pos in chunks.gravity_rooms().generators() {
        // a room not known yet keeps what it asked for
        if chunks.gravity_rooms().filling(pos) {
            continue;
        }
        let cells = chunks.gravity_rooms().sealed_cells(pos).unwrap_or(0);
        if chunks.power_cell(pos).map(room_cells) != Some(cells) {
            if let Some(cell) = chunks.power_cell_mut(pos) {
                keep_room(cell, cells);
            }
        }
    }
}
