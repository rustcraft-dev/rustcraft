//! The threads of the stations on the server (`shared::world::solar::station::thread`,
//! `docs/rfcs/orbital-stations.md`, 11): an anchor a player placed holds its end of the thread of
//! its station, one broken lets it go, and the stations are saved and told again at each change.
//! Where an anchor may be laid is judged as it is placed (`players::blocks`), on the client as on
//! the server: what is refused there is told to its player from here.

use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy_renet::RenetServer;
use shared::features::FeatureCodec;
use shared::messages::{PlayerId, ServerToClientMessage};
use shared::world::global_block_to_chunk_pos;
use shared::world::solar::station::thread::{self, End};
use shared::world::solar::station::StationMsg;

use crate::network::extensions::SendGameMessageExtension;
use crate::world::data::ServerWorldMap;

/// How many real-time ticks a refusal is not told again to the player it was told, 20 world
/// ticks: an anchor held against the ground is placed again at every input.
const SAID_AGAIN_AFTER: u64 = 20 * shared::WORLD_TICK_RATIO;

/// Sets the stations of `world_map` into the solar system of its map, as they are now.
fn set_into_map(world_map: &mut ServerWorldMap) {
    world_map.chunks.set_stations(&world_map.stations.list);
}

/// Each anchor placed since the last tick holds its end of the thread of its station
/// (`thread::may_lay`, judged again: another may have taken it in the tick): what each player is
/// told. The stations are saved and set into the map when one held.
pub fn lay_anchors(world_map: &mut ServerWorldMap) -> Vec<(PlayerId, StationMsg)> {
    let laid = std::mem::take(&mut world_map.anchors_laid);
    let mut notes = Vec::new();
    for (player, at) in laid {
        let Some(end) = world_map
            .chunks
            .get_block(at)
            .and_then(|block| End::of(block.id))
        else {
            continue;
        };
        if world_map.chunks.solar().map(|solar| &solar.stations) != Some(&world_map.stations.list) {
            set_into_map(world_map);
        }
        match thread::may_lay(&world_map.chunks, end, at) {
            Ok(rank) => {
                let station = &mut world_map.stations.list[rank];
                station.thread.set(end, Some(at));
                info!(
                    "The {end:?} anchor of the station {} is at {at}",
                    station.name
                );
                notes.push((
                    player,
                    StationMsg::Anchored {
                        name: station.name.clone(),
                        linked: station.thread.is_linked(),
                    },
                ));
                world_map.stations.save(world_map.saved.as_deref());
                set_into_map(world_map);
            }
            Err(refusal) => notes.push((player, StationMsg::ThreadRefused(refusal))),
        }
    }
    notes
}

/// Lets go of each end of a thread whose anchor is no longer in its cell, where its chunk is
/// loaded (one not loaded keeps it): whether one was let go. The stations are then saved and set
/// into the map.
pub fn cut_threads(world_map: &mut ServerWorldMap) -> bool {
    let ServerWorldMap {
        chunks, stations, ..
    } = world_map;
    let mut cut = false;
    for station in &mut stations.list {
        for end in End::ALL {
            let Some(at) = station.thread.end(end) else {
                continue;
            };
            let loaded = chunks.is_chunk_loaded(global_block_to_chunk_pos(&at));
            let held = chunks
                .get_block(at)
                .is_some_and(|block| End::of(block.id) == Some(end));
            if loaded && !held {
                info!("The {end:?} anchor of the station {} is gone", station.name);
                station.thread.set(end, None);
                cut = true;
            }
        }
    }
    if cut {
        world_map.stations.save(world_map.saved.as_deref());
        set_into_map(world_map);
    }
    cut
}

/// Clears both ends of the thread of the station named `name`, its anchors left as blocks:
/// what `/station unlink` answers.
pub fn unlink(world_map: &mut ServerWorldMap, name: &str) -> String {
    let station = (world_map.stations.list.iter_mut())
        .find(|station| station.name.eq_ignore_ascii_case(name));
    let Some(station) = station else {
        return format!("No station is named {name}");
    };
    if station.thread == thread::Thread::default() {
        return format!("The station {} has no anchor", station.name);
    }
    station.thread = thread::Thread::default();
    let answer = format!("The thread of the station {} is unlinked", station.name);
    world_map.stations.save(world_map.saved.as_deref());
    set_into_map(world_map);
    answer
}

/// The anchors laid and broken since the last tick, and what their players are told: a refusal
/// not again within `SAID_AGAIN_AFTER` ticks of the same one.
pub fn threads_system(
    mut world_map: ResMut<ServerWorldMap>,
    server: Option<ResMut<RenetServer>>,
    mut said: Local<(u64, HashMap<PlayerId, (StationMsg, u64)>)>,
) {
    let (tick, said) = &mut *said;
    *tick += 1;
    let world_map = &mut *world_map;
    if world_map.anchors_laid.is_empty()
        && world_map.thread_notes.is_empty()
        && world_map
            .stations
            .list
            .iter()
            .all(|station| station.thread == thread::Thread::default())
    {
        return;
    }
    let mut notes = std::mem::take(&mut world_map.thread_notes);
    notes.extend(lay_anchors(world_map));
    cut_threads(world_map);
    let Some(mut server) = server else { return };
    for (player, note) in notes {
        if let StationMsg::ThreadRefused(_) = note {
            let again = said
                .get(&player)
                .is_some_and(|(before, at)| *before == note && *tick - *at < SAID_AGAIN_AFTER);
            said.insert(player, (note.clone(), *tick));
            if again {
                continue;
            }
        }
        match note.encode() {
            Ok(msg) => server.send_game_message(player, ServerToClientMessage::Feature(msg)),
            Err(err) => error!("{err}"),
        }
    }
}

#[cfg(test)]
mod tests;
