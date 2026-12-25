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
use crate::world::format::read_ron_or_set_aside;

mod cabin;
mod docks;
mod found;
mod thread;

pub use cabin::board_companions;
pub use docks::{docks_system, ship_along_threads};
pub use found::{
    found, found_stations_system, orbital_core, refusal_text, station_name, FoundOrder,
    StationsModule,
};
pub use thread::{cut_threads, lay_anchors, threads_system, unlink};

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
        let mut stations: Self = read_ron_or_set_aside(&path);
        // a thread a station may not keep is let go, the station kept
        for station in &mut stations.list {
            if !station.thread.fits(station) {
                error!("The thread of the station {} is let go", station.name);
                station.thread = Default::default();
            }
        }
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

/// A `/station` command of an operator.
#[derive(Debug, Clone, PartialEq)]
pub enum StationCommand {
    /// `/station list`: the stations of the world.
    List,
    /// `/station tp <name>`: the author is taken to the middle of the station.
    Teleport(String),
    /// `/station found <name> <low|polar|fixed>`: founds a station at the author's place, with a
    /// core laid under its feet where there is no block (`FoundOrder::by_command`).
    Found { name: String, kind: OrbitKind },
    /// `/station unlink <name>`: clears both ends of the thread of the station, its anchors left
    /// as blocks (`thread::unlink`).
    Unlink(String),
}

/// Runs `command` for the player `id`, and what it answers: a founding answers at the next
/// world tick, once it is done.
pub fn run_command(
    world_map: &mut ServerWorldMap,
    id: PlayerId,
    command: StationCommand,
) -> String {
    match command {
        StationCommand::List if world_map.stations.list.is_empty() => {
            "No station has been founded".to_string()
        }
        StationCommand::List => {
            let solar = world_map.chunks.solar();
            let names: Vec<String> = world_map
                .stations
                .list
                .iter()
                .map(|station| describe(station, solar.map(|solar| &**solar)))
                .collect();
            format!("Stations:\n{}", names.join("\n"))
        }
        StationCommand::Teleport(name) => {
            let station = world_map
                .stations
                .list
                .iter()
                .find(|station| station.name.eq_ignore_ascii_case(&name));
            let Some(station) = station else {
                return format!("No station is named {name}");
            };
            let middle = shared::world::solar::station::alcove_cell(station.alcove);
            let name = station.name.clone();
            let Some(player) = world_map.players.get_mut(&id) else {
                return String::new();
            };
            // its feet on the middle block, still
            let feet = middle.as_vec3() + Vec3::new(0.5, 1.0, 0.5);
            player.teleport(
                feet + Vec3::Y * shared::players::PLAYER_HEIGHT / 2.0,
                shared::gravity::Gravity::Down,
            );
            format!("Teleported to the station {name}")
        }
        StationCommand::Unlink(name) => unlink(world_map, &name),
        StationCommand::Found { name, kind } => {
            world_map.station_orders.push(FoundOrder {
                player: id,
                core: IVec3::ZERO,
                name,
                kind,
                by_command: true,
            });
            String::new()
        }
    }
}

/// How `/station list` tells `station`: its motion, and for a fixed one the column it hangs
/// over (from that of its ground anchor, or the origin's, on a flat Earth) and the ends of its
/// thread.
fn describe(station: &Station, solar: Option<&shared::world::solar::Solar>) -> String {
    use shared::world::solar::station::Motion;
    let Motion::Fixed { .. } = station.motion else {
        return format!("{} (on its orbit)", station.name);
    };
    let thread = station.thread;
    let near = thread
        .ground
        .map_or(Vec2::ZERO, |at| Vec2::new(at.x as f32, at.z as f32));
    let over = solar
        .and_then(|solar| solar.ground_under(station, near))
        .map(|column| column.floor().as_ivec2())
        .map_or(String::new(), |column| {
            format!(", over x {} z {}", column.x, column.y)
        });
    let end = |at: Option<IVec3>| at.map_or("none".to_string(), |at| format!("{at}"));
    let state = if thread.is_linked() {
        "linked"
    } else {
        "unlinked"
    };
    format!(
        "{} (fixed{over}, thread {state}: ground {}, station {})",
        station.name,
        end(thread.ground),
        end(thread.orbital)
    )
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
    use shared::world::solar::station::{alcove_cell, alcove_middle, Motion};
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

    /// The cell of the ground the station of `with_a_station` hangs over.
    pub(super) const GROUND: IVec3 = IVec3::new(37, 70, -21);

    /// A world, kept in the folder `saved` if any, its chunks loaded around `GROUND`, with a
    /// station of `kind` founded over it: the map and a cell of the station's alcove, off its
    /// middle, whose chunks are not loaded.
    pub(super) fn with_a_station(saved: Option<&Path>, kind: OrbitKind) -> (ServerWorldMap, IVec3) {
        let mut chunks =
            ChunkMap::with_loaded_region(GROUND - IVec3::splat(32), GROUND + IVec3::splat(32));
        let solar = test_system();
        let (lowest, highest) = solar.station_radii();
        let way = (solar.earth_point(GROUND.as_vec3() + 0.5, 0.0) - solar.centre).normalize();
        chunks.set_bodies(Bodies::default().with_solar(Some(solar.clone())));
        let mut world_map = ServerWorldMap {
            saved: saved.map(Path::to_path_buf),
            chunks,
            ..Default::default()
        };
        let at = solar.centre + way * (lowest + highest) / 2.0;
        let station = found_station(&mut world_map, "Spire", kind, at).expect("founded");
        (
            world_map,
            alcove_cell(station.alcove) + IVec3::new(5, -9, 2),
        )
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
