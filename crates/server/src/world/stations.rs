//! The orbital stations of a world (`shared::world::solar::station`,
//! `docs/rfcs/orbital-stations.md`): kept in `stations.ron` beside its files, set into the solar
//! system of its map, and told to the clients, who set them into theirs, so that both find the
//! same frames and the same crossings.

use std::path::Path;

use bevy::platform::collections::HashSet;
use bevy::prelude::*;
use bevy_renet::RenetServer;
use serde::{Deserialize, Serialize};
use shared::messages::{PlayerId, ServerToClientMessage};
use shared::world::meta::write_atomically;
use shared::world::solar::station::{OrbitKind, Refusal};
use shared::world::solar::Station;

use crate::init::ServerLobby;
use crate::network::extensions::SendGameMessageExtension;
use crate::world::data::ServerWorldMap;

/// The file of the folder of a world that keeps its stations; none without one.
pub const STATIONS_FILE: &str = "stations.ron";

/// The stations of a world, as it keeps them.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stations {
    /// The id the next station founded takes: ids are never given again.
    next_id: u32,
    list: Vec<Station>,
}

impl Stations {
    /// The stations kept in the folder of a world `dir`: none without a file, or with one that
    /// cannot be read (set aside as `stations.ron.corrupt`). A station off the grid of the
    /// alcoves, or in an alcove taken before it, is left out.
    pub fn load(dir: &Path) -> Self {
        let path = dir.join(STATIONS_FILE);
        let Ok(text) = std::fs::read_to_string(&path) else {
            return Self::default();
        };
        let mut stations = match ron::de::from_str::<Self>(&text) {
            Ok(stations) => stations,
            Err(err) => {
                error!("Could not read {}: {err}", path.display());
                let _ = std::fs::rename(&path, path.with_extension("ron.corrupt"));
                return Self::default();
            }
        };
        let mut alcoves = HashSet::new();
        stations.list.retain(|station| {
            let kept = station.is_sound() && alcoves.insert(station.alcove);
            if !kept {
                error!(
                    "The station {} of {} is left out",
                    station.name,
                    path.display()
                );
            }
            kept
        });
        let after = stations.list.iter().map(|station| station.id + 1).max();
        stations.next_id = stations.next_id.max(after.unwrap_or(0));
        stations
    }

    /// Writes them into the folder of a world `dir`, if it has one.
    fn save(&self, dir: Option<&Path>) {
        let Some(dir) = dir else {
            return;
        };
        let written = ron::ser::to_string_pretty(self, ron::ser::PrettyConfig::default())
            .map_err(|err| err.to_string())
            .and_then(|text| {
                std::fs::create_dir_all(dir)
                    .and_then(|()| write_atomically(&dir.join(STATIONS_FILE), text.as_bytes()))
                    .map_err(|err| err.to_string())
            });
        if let Err(err) = written {
            error!("Could not save the stations: {err}");
        }
    }

    pub fn list(&self) -> &[Station] {
        &self.list
    }
}

/// Founds the station `name` of `kind` at the point `at` of the map, now: in the free alcove
/// nearest to the origin, on the orbit of `kind` through the place of space `at` is at
/// (`Solar::found_station`). Kept in the folder of the world and set into its map at once; the
/// clients are told at the next tick (`stations_system`). No block is moved.
pub fn found_station(
    world_map: &mut ServerWorldMap,
    name: &str,
    kind: OrbitKind,
    at: Vec3,
) -> Result<Station, Refusal> {
    let solar = world_map.chunks.solar().ok_or(Refusal::NoSystem)?;
    let time = world_map
        .chunks
        .planet_clock()
        .at(world_map.realtime as f64);
    let stations = &mut world_map.stations;
    let mut solar = (**solar).clone();
    solar.stations.clone_from(&stations.list);
    let id = stations.next_id;
    let station = solar.found_station((id, name), kind, at, (time, time as u64))?;
    stations.next_id = id + 1;
    stations.list.push(station.clone());
    stations.save(world_map.saved.as_deref());
    world_map.chunks.set_stations(&world_map.stations.list);
    Ok(station)
}

/// Sets the stations into the solar system of the map where it does not have them (the world
/// was opened, or its worldgen mods were loaded again), and tells them to who does not know
/// them: each player who joins, and everyone once one is founded.
pub fn stations_system(
    mut world_map: ResMut<ServerWorldMap>,
    lobby: Res<ServerLobby>,
    server: Option<ResMut<RenetServer>>,
    mut told: Local<(Vec<Station>, HashSet<PlayerId>)>,
) {
    let world_map = &mut *world_map;
    let Some(solar) = world_map.chunks.solar() else {
        return;
    };
    let list = &world_map.stations.list;
    if solar.stations != *list {
        world_map.chunks.set_stations(list);
    }
    if told.0 != *list {
        told.0.clone_from(list);
        told.1.clear();
    }
    told.1.retain(|id| lobby.players.contains_key(id));
    let Some(mut server) = server else { return };
    for &id in lobby.players.keys() {
        if told.1.insert(id) {
            server.send_game_message(id, ServerToClientMessage::Stations(list.clone()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::world::solar::station::{alcove_middle, Motion};
    use shared::world::solar::test_system;
    use shared::world::{Bodies, ChunkMap};

    fn map_in(dir: &Path) -> ServerWorldMap {
        let mut chunks = ChunkMap::default();
        chunks.set_bodies(Bodies::default().with_solar(Some(test_system())));
        ServerWorldMap {
            saved: Some(dir.to_path_buf()),
            chunks,
            ..Default::default()
        }
    }

    /// The bug caught: stations lost when the world is opened again, their ids given again, or
    /// their frames out of its map until then.
    #[test]
    fn stations_founded_are_saved_and_loaded_back_with_their_ids() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            Stations::load(dir.path()),
            Stations::default(),
            "no file, none"
        );
        let mut world_map = map_in(dir.path());
        let solar = world_map.chunks.solar().unwrap().clone();
        let (lowest, highest) = solar.station_radii();
        let at = |way: Vec3| solar.centre + way.normalize() * (lowest + highest) / 2.0;
        let first = found_station(&mut world_map, "Halo", OrbitKind::Low, at(Vec3::X)).unwrap();
        let second =
            found_station(&mut world_map, "Spire", OrbitKind::Fixed, at(Vec3::NEG_Z)).unwrap();
        assert_ne!(first.id, second.id);
        assert_ne!(first.alcove, second.alcove);
        let in_map = world_map.chunks.solar().unwrap();
        assert_eq!(in_map.stations, [first.clone(), second.clone()]);
        let middle = alcove_middle(second.alcove);
        assert_eq!(
            in_map.frame_of(middle),
            shared::world::solar::Frame::Station(1)
        );

        let loaded = Stations::load(dir.path());
        assert_eq!(loaded, world_map.stations);
        // opened again, the next one takes an id of its own
        let mut world_map = map_in(dir.path());
        world_map.stations = loaded;
        let third = found_station(&mut world_map, "Ring", OrbitKind::Polar, at(Vec3::Y)).unwrap();
        assert!(third.id != first.id && third.id != second.id);
        assert!(matches!(third.motion, Motion::Circle(_)));
    }

    #[test]
    fn a_station_out_of_the_open_space_or_of_a_world_without_a_solar_system_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let mut world_map = map_in(dir.path());
        let ground = Vec3::new(0.0, 80.0, 0.0);
        assert_eq!(
            found_station(&mut world_map, "Low", OrbitKind::Low, ground),
            Err(Refusal::NotInOpenSpace)
        );
        let mut bare = ServerWorldMap::default();
        assert_eq!(
            found_station(&mut bare, "None", OrbitKind::Low, ground),
            Err(Refusal::NoSystem)
        );
        assert!(!dir.path().join(STATIONS_FILE).exists(), "nothing kept");
    }
}
