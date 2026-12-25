//! Founding a station from an orbital core (`docs/rfcs/orbital-stations.md`, 6): the blocks
//! joined to the core, by a face, an edge or a corner, go to the middle of a free alcove with
//! what they hold, and the players and the vehicles beside them go with them, at the same speed:
//! what was still beside the core is still beside it in the station's frame.

use std::collections::VecDeque;

use bevy::math::{IVec3, Quat, Vec3};
use bevy::platform::collections::{HashMap, HashSet};
use bevy::prelude::*;
use bevy_renet::RenetServer;
use shared::features::FeatureCodec;
use shared::messages::{FeatureMessage, PlayerId};
use shared::vehicles::aboard;
use shared::vehicles::{Vehicle, VehicleId};
use shared::world::solar::station::{
    alcove_cell, OrbitKind, Refusal, StationMsg, MAX_STATION_NAME, MOST_STATION_BLOCKS,
    STATION_BUILD, STATION_DOMAIN,
};
use shared::world::solar::{Crossing, Station};
use shared::world::{global_block_to_chunk_pos, BlockData, BlockDirection, BlockId, SIX_OFFSETS};

use crate::content::server_chat;
use crate::modules::ServerModule;
use crate::network::extensions::SendGameMessageExtension;
use crate::vehicles::VehiclePhysics;
use crate::world::data::ServerWorldMap;
use crate::world::generation::WorldGenerator;
use crate::world::simulation::{load_chunk_now, LoadedGenerator};
use crate::world_edit::{apply::move_cells, forget_sent, RESEND_AT};

/// How far from the middle of the orbital core the eyes of the player who founds a station may
/// be: farther than a click reaches, for the time the name is typed.
const FOUND_REACH: f32 = 8.0;

/// The 26 ways a block touches another: by a face, an edge or a corner. The shapes of the
/// Architect mode, a ring or a dome, step from block to block by their edges.
fn touching() -> impl Iterator<Item = IVec3> {
    (-1..=1)
        .flat_map(|x| (-1..=1).flat_map(move |y| (-1..=1).map(move |z| IVec3::new(x, y, z))))
        .filter(|step| *step != IVec3::ZERO)
}

/// A station to found at the next world tick, as a player asked.
#[derive(Debug, Clone, PartialEq)]
pub struct FoundOrder {
    pub player: PlayerId,
    pub core: IVec3,
    pub name: String,
    pub kind: OrbitKind,
    /// Asked by `/station found`: a core is laid under the player where there is no block, the
    /// player may be anywhere, and the answer is a line of the chat.
    pub by_command: bool,
}

/// The block of the orbital core, while the pack `space` is loaded.
pub fn orbital_core() -> Option<BlockId> {
    BlockId::from_name("orbital_core")
}

/// The name of a station as it is kept: without the spaces around it nor the characters that
/// draw nothing, `MAX_STATION_NAME` characters at most. `None` when nothing is left.
pub fn station_name(name: &str) -> Option<String> {
    let kept: String = name
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_STATION_NAME)
        .collect();
    let kept = kept.trim();
    (!kept.is_empty()).then(|| kept.to_string())
}

/// The blocks joined to the block `core` (`touching`), `core` first, the chunks they reach
/// loaded as they are met. Refused when they are more than `MOST_STATION_BLOCKS` or reach out
/// of the cube one builds in around the core (`STATION_BUILD`), as the alcove holds it.
fn joined_blocks(
    world_map: &mut ServerWorldMap,
    generator: Option<&WorldGenerator>,
    core: IVec3,
) -> Result<Vec<IVec3>, Refusal> {
    let mut seen = HashSet::from([core]);
    let mut queue = VecDeque::from([core]);
    let mut cells = Vec::new();
    while let Some(at) = queue.pop_front() {
        cells.push(at);
        if cells.len() > MOST_STATION_BLOCKS {
            return Err(Refusal::TooLarge);
        }
        for step in touching() {
            let next = at + step;
            if !seen.insert(next) {
                continue;
            }
            load_chunk_now(world_map, generator, global_block_to_chunk_pos(&next));
            if world_map.chunks.get_block(next).is_none() {
                continue;
            }
            let off = next - core;
            if off.min_element() < -STATION_BUILD || off.max_element() >= STATION_BUILD {
                return Err(Refusal::TooLarge);
            }
            queue.push_back(next);
        }
    }
    Ok(cells)
}

/// Whether a block of the anchored `vehicle` lies in or against one of `cells`.
fn touches(vehicle: &Vehicle, cells: &HashSet<IVec3>) -> bool {
    vehicle.blocks().any(|(cell, _)| {
        let at = vehicle
            .pose
            .to_world(cell.as_vec3() + Vec3::splat(0.5))
            .floor()
            .as_ivec3();
        cells.contains(&at) || SIX_OFFSETS.iter().any(|face| cells.contains(&(at + *face)))
    })
}

/// Founds the station `name` on an orbit of `kind` with the block `core` (`OrbitKind`,
/// `Solar::found_station`): in the free alcove nearest to the origin, its orbit through the
/// place of the core. The blocks joined to the core move by the shift that takes the core to
/// the middle of the alcove, with what they hold; so do the anchored vehicles against them, and
/// every player and vehicle within `STATION_DOMAIN` of the core, their velocities kept. Nothing
/// changes when it is refused.
pub fn found(
    world_map: &mut ServerWorldMap,
    mut physics: Option<&mut VehiclePhysics>,
    generator: Option<&WorldGenerator>,
    (name, kind): (&str, OrbitKind),
    core: IVec3,
) -> Result<Station, Refusal> {
    let centre = core.as_vec3() + Vec3::splat(0.5);
    // refused out of the open space or of the orbits before a block is looked at
    let solar = world_map.chunks.solar().ok_or(Refusal::NoSystem)?;
    let time = world_map
        .chunks
        .planet_clock()
        .at(world_map.realtime as f64);
    let mut solar = (**solar).clone();
    solar.stations.clone_from(&world_map.stations.list);
    let planned = solar.found_station((0, name), kind, centre, (time, 0))?;
    let cells = joined_blocks(world_map, generator, core)?;
    // a chunk of the alcove the disk does not give now would swallow the blocks moved into it
    let shift = alcove_cell(planned.alcove) - core;
    let mut laid: HashSet<IVec3> = HashSet::new();
    for cell in &cells {
        let chunk = global_block_to_chunk_pos(&(*cell + shift));
        if laid.insert(chunk) {
            load_chunk_now(world_map, generator, chunk);
            if !world_map.chunks.is_chunk_loaded(chunk) {
                return Err(Refusal::NoAlcove);
            }
        }
    }
    let station = super::found_station(world_map, name, kind, centre)?;
    debug_assert_eq!(station.alcove, planned.alcove);
    let changed = move_cells(&mut world_map.chunks, &cells, shift);
    // the texts of the signs are kept by their place
    let signs: Vec<(IVec3, String)> = cells
        .iter()
        .filter_map(|cell| Some((*cell, world_map.places.signs.remove(cell)?)))
        .collect();
    if !signs.is_empty() {
        for (cell, text) in signs {
            world_map.places.signs.insert(cell + shift, text);
        }
        world_map.home.places_changed = true;
        world_map.home.decorations_changed = true;
    }
    // a chunk changed in many cells is sent again whole
    let mut counts: HashMap<IVec3, usize> = HashMap::new();
    for cell in &changed {
        *counts.entry(global_block_to_chunk_pos(cell)).or_default() += 1;
    }
    let resend: HashSet<IVec3> = counts
        .into_iter()
        .filter(|(_, count)| *count >= RESEND_AT)
        .map(|(chunk, _)| chunk)
        .collect();
    forget_sent(&mut world_map.sent_chunks, &resend);

    let crossing = Crossing {
        from: centre,
        to: centre + shift.as_vec3(),
        turn: Quat::IDENTITY,
        boost: Vec3::ZERO,
    };
    let moved_cells: HashSet<IVec3> = cells.into_iter().collect();
    let mut carried: Vec<VehicleId> = Vec::new();
    for (id, vehicle) in world_map.chunks.vehicles_mut().iter_mut() {
        let near = vehicle.centre_of_mass().distance(centre) <= STATION_DOMAIN;
        if near || (vehicle.anchored && touches(vehicle, &moved_cells)) {
            vehicle.cross(&crossing);
            if let Some(physics) = physics.as_deref_mut() {
                physics.moved(id, vehicle);
            }
            carried.push(id);
        }
    }
    let ServerWorldMap {
        players, chunks, ..
    } = world_map;
    for player in players.values_mut() {
        match player.deck {
            Some(deck) if carried.contains(&deck.vehicle) => aboard::carry(player, chunks),
            Some(_) => {}
            None if player.position.distance(centre) <= STATION_DOMAIN => {
                // taken there at once, as a teleport: its client starts again from the server's
                // state, which keeps how it went
                let velocity = player.velocity;
                let gravity = player.gravity;
                player.teleport(crossing.point(player.position), gravity);
                player.velocity = velocity;
            }
            None => {}
        }
    }
    info!(
        "Station {} founded: {} blocks moved by {shift} into the alcove {}",
        station.name,
        moved_cells.len(),
        station.alcove
    );
    Ok(station)
}

/// The cell under the feet of the player `id`, where `/station found` lays a core when it is
/// empty: the core laid, if it could be, and whether it was laid now.
fn core_under(world_map: &mut ServerWorldMap, id: PlayerId) -> Option<(IVec3, bool)> {
    let player = world_map.players.get(&id)?;
    let feet = player.position - Vec3::Y * player.half_size().y;
    let under = (feet - Vec3::Y * 0.5).floor().as_ivec3();
    let empty = world_map.chunks.get_block(under).is_none();
    if empty {
        let core = orbital_core()?;
        world_map
            .chunks
            .set_block(under, BlockData::new(core, BlockDirection::Front));
    }
    Some((under, empty))
}

/// Whether the player `id` is within reach of an orbital core at `core`.
fn at_core(world_map: &ServerWorldMap, id: PlayerId, core: IVec3) -> bool {
    let is_core = world_map
        .chunks
        .get_block(core)
        .is_some_and(|block| Some(block.id) == orbital_core());
    is_core
        && world_map.players.get(&id).is_some_and(|player| {
            let centre = core.as_vec3() + Vec3::splat(0.5);
            !player.is_dead() && player.eye_position().distance(centre) <= FOUND_REACH
        })
}

/// What `/station` answers of `refusal`.
pub fn refusal_text(refusal: Refusal) -> &'static str {
    match refusal {
        Refusal::NoSystem => "This world has no solar system",
        Refusal::NotInOpenSpace => "A station is founded in the open space, out of the belt",
        Refusal::TooLow => "Too low: the station would reach the ground of the Earth",
        Refusal::TooHigh => "Too high: the station would reach the belt or a planet",
        Refusal::NoAlcove => "Every alcove is taken",
        Refusal::TooLarge => "Too large: the blocks joined to the core do not fit in a station",
    }
}

/// Founds the stations asked for since the last world tick, and answers who asked: a message
/// for the screen of the core, a line of the chat for a command.
pub fn found_stations_system(world: &mut World) {
    let orders = match world.get_resource_mut::<ServerWorldMap>() {
        Some(mut map) if !map.station_orders.is_empty() => std::mem::take(&mut map.station_orders),
        _ => return,
    };
    let generator = world
        .get_resource::<LoadedGenerator>()
        .map(|loaded| loaded.0.clone());
    world.resource_scope(|world, mut world_map: Mut<ServerWorldMap>| {
        for order in orders {
            let world_map = &mut *world_map;
            let core = if order.by_command {
                core_under(world_map, order.player)
            } else {
                at_core(world_map, order.player, order.core).then_some((order.core, false))
            };
            let (Some((core, laid)), Some(name)) = (core, station_name(&order.name)) else {
                debug!(
                    "Client {} asked for a station it cannot found",
                    order.player
                );
                continue;
            };
            let physics = world.get_resource_mut::<VehiclePhysics>();
            let founded = found(
                world_map,
                physics.map(Mut::into_inner),
                generator.as_deref(),
                (&name, order.kind),
                core,
            );
            if laid && founded.is_err() {
                world_map.chunks.remove_block(core);
            }
            let Some(mut server) = world.get_resource_mut::<RenetServer>() else {
                continue;
            };
            if order.by_command {
                let content = match &founded {
                    Ok(station) => format!(
                        "Founded the station {} on a {} orbit",
                        station.name,
                        order.kind.name()
                    ),
                    Err(refusal) => refusal_text(*refusal).to_string(),
                };
                server.send_game_message(order.player, server_chat(content));
            } else {
                let answer = match founded {
                    Ok(station) => StationMsg::Founded { name: station.name },
                    Err(refusal) => StationMsg::Refused(refusal),
                };
                server.send_feature(order.player, &answer);
            }
        }
    });
}

/// The orbital stations: the founding asked for from the screen of an orbital core. Always on:
/// a world without a solar system refuses it.
pub struct StationsModule;

impl ServerModule for StationsModule {
    fn id(&self) -> &'static str {
        "stations"
    }

    fn handle_feature_message(
        &self,
        client_id: u64,
        msg: &FeatureMessage,
        world: &mut World,
    ) -> bool {
        if msg.feature != StationMsg::FEATURE {
            return false;
        }
        match StationMsg::decode(msg) {
            Ok(StationMsg::Found { core, name, kind }) => {
                if let Some(mut map) = world.get_resource_mut::<ServerWorldMap>() {
                    map.station_orders.push(FoundOrder {
                        player: client_id,
                        core,
                        name,
                        kind,
                        by_command: false,
                    });
                }
            }
            Ok(_) => debug!("Client {client_id} sent a station message only the server sends"),
            Err(err) => debug!("Client {client_id}: {err}"),
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::players::Player;
    use shared::world::solar::{test_system, Frame};
    use shared::world::{stack, Bodies, ChunkMap, Container, ItemId};

    /// A world of the solar system of the tests, nothing loaded.
    fn world() -> ServerWorldMap {
        let mut chunks = ChunkMap::default();
        chunks.set_bodies(Bodies::default().with_solar(Some(test_system())));
        ServerWorldMap {
            chunks,
            ..Default::default()
        }
    }

    /// A cell of the open space halfway between the lowest and the highest orbits.
    fn in_open_space(world_map: &ServerWorldMap) -> IVec3 {
        let solar = world_map.chunks.solar().unwrap();
        let (lowest, highest) = solar.station_radii();
        (solar.centre + Vec3::X * (lowest + highest) / 2.0)
            .floor()
            .as_ivec3()
    }

    fn put(world_map: &mut ServerWorldMap, at: IVec3, name: &str) {
        load_chunk_now(world_map, None, global_block_to_chunk_pos(&at));
        let block = BlockId::from_name(name).unwrap();
        world_map
            .chunks
            .set_block(at, BlockData::new(block, BlockDirection::Front));
    }

    fn chest() -> &'static str {
        BlockId::all()
            .find(|id| id.is_container())
            .and_then(|id| id.name())
            .expect("a chest in the content")
    }

    fn contents() -> Container {
        let mut contents = Container::default();
        let item = ItemId::all().next().unwrap();
        contents.slots[2] = Some(stack(item, 9));
        contents
    }

    /// A player standing on `at`, its feet on the top of its block.
    fn stander(id: PlayerId, at: IVec3) -> Player {
        let centre = at.as_vec3() + Vec3::new(0.5, 1.0 + shared::players::PLAYER_HEIGHT / 2.0, 0.5);
        Player::new(id, format!("p{id}"), centre, Transform::default())
    }

    fn found_at(world_map: &mut ServerWorldMap, core: IVec3) -> Result<Station, Refusal> {
        found(world_map, None, None, ("Halo", OrbitKind::Low), core)
    }

    /// The bug caught: the core laid for `/station found` left under the player it is refused to.
    #[test]
    fn a_station_refused_to_a_command_leaves_no_core_behind() {
        let mut world_map = world();
        let under = IVec3::new(8, 80, 8);
        load_chunk_now(&mut world_map, None, global_block_to_chunk_pos(&under));
        world_map.players.insert(1, stander(1, under));
        world_map.station_orders.push(FoundOrder {
            player: 1,
            core: IVec3::ZERO,
            name: "Halo".into(),
            kind: OrbitKind::Low,
            by_command: true,
        });
        let mut ecs = World::new();
        ecs.insert_resource(world_map);
        found_stations_system(&mut ecs);
        let world_map = ecs.resource::<ServerWorldMap>();
        assert!(world_map.stations.list().is_empty());
        assert_eq!(world_map.chunks.get_block(under), None);
    }

    /// The bugs caught: a station whose blocks are left behind, lose what a chest held, or
    /// take a block that was not joined to them.
    #[test]
    fn founding_moves_the_joined_blocks_with_what_they_hold_and_leaves_nothing_behind() {
        let mut world_map = world();
        let core = in_open_space(&world_map);
        let (column, box_at, apart) = (
            [core + IVec3::Y, core + IVec3::Y * 2],
            core + IVec3::X,
            core + IVec3::X * 4,
        );
        put(&mut world_map, core, "stone");
        for at in column {
            put(&mut world_map, at, "oak_planks");
        }
        put(&mut world_map, box_at, chest());
        world_map.chunks.insert_container(box_at, contents());
        put(&mut world_map, apart, "stone");
        let sign_at = core - IVec3::X;
        let sign = BlockId::Sign.name().expect("the sign is named");
        put(&mut world_map, sign_at, sign);
        world_map.places.signs.insert(sign_at, "Dock".into());

        let station = found_at(&mut world_map, core).unwrap();
        let shift = alcove_cell(station.alcove) - core;
        let chunks = &world_map.chunks;
        for at in [core, box_at].into_iter().chain(column) {
            assert!(chunks.get_block(at).is_none(), "left at {at}");
            assert!(
                chunks.get_block(at + shift).is_some(),
                "not laid at {}",
                at + shift
            );
        }
        assert!(chunks.container(box_at).is_none());
        assert_eq!(chunks.container(box_at + shift), Some(&contents()));
        let signs = &world_map.places.signs;
        assert!(chunks.get_block(sign_at).is_none() && !signs.contains_key(&sign_at));
        assert_eq!(
            signs.get(&(sign_at + shift)).map(String::as_str),
            Some("Dock")
        );
        assert!(chunks.get_block(apart).is_some(), "a block apart stays");
        assert!(chunks.get_block(apart + shift).is_none());
        let solar = chunks.solar().unwrap();
        assert_eq!(solar.stations, [station]);
    }

    /// The bug caught: a ring or a dome drawn by the Architect mode, whose blocks step by their
    /// edges, founded with a part of it and the rest left in the open space.
    #[test]
    fn blocks_joined_by_an_edge_or_a_corner_go_with_the_station() {
        let mut world_map = world();
        let core = in_open_space(&world_map);
        let stair: Vec<IVec3> = (0..6)
            .map(|step| core + IVec3::new(step, 0, step))
            .chain((1..4).map(|step| core + IVec3::new(-step, step, -step)))
            .collect();
        for at in &stair {
            put(&mut world_map, *at, "stone");
        }
        let station = found_at(&mut world_map, core).unwrap();
        let shift = alcove_cell(station.alcove) - core;
        for at in &stair {
            assert!(world_map.chunks.get_block(*at).is_none(), "left at {at}");
            assert!(world_map.chunks.get_block(*at + shift).is_some());
        }
    }

    /// The bug caught: a station too large founded with a part of its blocks, or blocks moved
    /// before it is refused.
    #[test]
    fn a_station_too_large_is_refused_and_nothing_moves() {
        let mut world_map = world();
        let core = in_open_space(&world_map);
        // a beam longer than the cube one builds in
        let beam: Vec<IVec3> = (0..=STATION_BUILD)
            .map(|step| core + IVec3::Z * step)
            .collect();
        for at in &beam {
            put(&mut world_map, *at, "stone");
        }
        assert_eq!(found_at(&mut world_map, core), Err(Refusal::TooLarge));
        assert!(beam
            .iter()
            .all(|at| world_map.chunks.get_block(*at).is_some()));
        assert!(world_map.stations.list().is_empty());
        assert!(world_map.chunks.solar().unwrap().stations.is_empty());
    }

    /// The bug caught: a player standing on the build left in the open space, stopped, or
    /// thrown, as the station takes its place.
    #[test]
    fn a_player_on_the_build_goes_with_it_at_the_same_speed_into_the_frame_of_the_station() {
        let mut world_map = world();
        let core = in_open_space(&world_map);
        put(&mut world_map, core, "stone");
        let mut player = stander(1, core);
        let goes = Vec3::new(0.5, -1.0, 2.0);
        player.velocity = goes;
        let (before, epoch) = (player.position, player.teleport_epoch);
        world_map.players.insert(1, player);
        // and one far off, which stays
        let far = core + IVec3::X * (STATION_DOMAIN as i32 + 50);
        put(&mut world_map, far, "stone");
        world_map.players.insert(2, stander(2, far));
        let far_before = world_map.players[&2].position;

        let station = found_at(&mut world_map, core).unwrap();
        let shift = (alcove_cell(station.alcove) - core).as_vec3();
        let player = &world_map.players[&1];
        assert!(player.position.distance(before + shift) < 1e-3);
        assert_eq!(player.velocity, goes);
        assert_ne!(
            player.teleport_epoch, epoch,
            "its client starts again from there"
        );
        let solar = world_map.chunks.solar().unwrap();
        assert_eq!(solar.frame_of(player.position), Frame::Station(0));
        assert_eq!(world_map.players[&2].position, far_before);
    }

    /// The bug caught: a station founded on the ground, or its blocks moved all the same.
    #[test]
    fn a_core_out_of_the_open_space_is_refused_and_nothing_moves() {
        let mut world_map = world();
        let core = IVec3::new(4, 80, -6);
        put(&mut world_map, core, "stone");
        assert_eq!(found_at(&mut world_map, core), Err(Refusal::NotInOpenSpace));
        assert!(world_map.chunks.get_block(core).is_some());
        assert!(world_map.stations.list().is_empty());
    }

    #[test]
    fn a_name_is_kept_trimmed_and_cut_and_an_empty_one_is_none() {
        assert_eq!(station_name("  Halo \n"), Some("Halo".to_string()));
        assert_eq!(station_name(" \t "), None);
        let long = "x".repeat(MAX_STATION_NAME * 2);
        assert_eq!(
            station_name(&long).map(|name| name.chars().count()),
            Some(MAX_STATION_NAME)
        );
    }
}
