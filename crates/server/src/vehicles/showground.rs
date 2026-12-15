//! The showground of the vehicles, a world of the bench (`crate::bench`, `BENCH_VEHICLES`): a
//! flat field of grass in the Void with every prefab of `/vehicle` on it, ready to go, for the
//! developers to look at them and try them. The land vehicles stand in a row, their noses to the
//! north, before a long field to take off from; the boats float in a basin at the east end of the
//! row; a train of every ready car stands on a loop of track to the south.
//!
//! The ground is a set of saved maps placed in the world (`world::saved_map`): the world is
//! never saved, and a map goes back into its chunks each time they load again.

use std::sync::Arc;

use bevy::math::{IVec2, IVec3, Vec3, Vec3Swizzles};
use shared::trains::READY_CARS;
use shared::vehicles::blueprint::Blueprint;
use shared::vehicles::{Vehicle, VehiclePose};
use shared::world::{BlockData, BlockDirection, BlockId};

use super::command::{make_ready, new_id, PREFABS};
use crate::trains::place::ready_car;
use crate::world::data::ServerWorldMap;
use crate::world::saved_map::{Placement, SavedMap};
use crate::world::tracks::{lay_from, Stretch};

/// The height of the top of the ground: the grass, and the water of the basin.
pub const GROUND: i32 = 64;
/// How deep the ground is under its top, the floor of the basin at the bottom.
const DEPTH: i32 = 4;
/// The prefabs that float: they are put in the basin, not in the row.
const BOATS: &[&str] = &["raft", "motorboat"];
/// The blocks between two vehicles side by side.
const GAP: f32 = 6.0;
/// How far the field goes north of the noses of the row, for the aircraft to take off.
const RUNWAY: i32 = 256;
/// The ground left around everything else.
const MARGIN: i32 = 32;
/// The water around the boats in the basin, on each side.
const BASIN_ROOM: i32 = 24;
/// How far north of the row a new player stands, looking at it.
const VIEW: i32 = 28;
/// How far south of the row the loop of track starts, and the radius of its two bends.
const TRACK_AWAY: i32 = 16;
const TRACK_RADIUS: i32 = 32;
/// How far down a new player looks, in radians: at the row, the tops of the rockets in view.
pub const LOOK_PITCH: f32 = 0.05;
/// The side of the square tiles the ground is placed in: a saved map holds at most
/// `MAP_CELLS` cells.
const TILE: i32 = 128;
/// The pack the placements of the ground are made for.
const PACK: &str = "showground";

/// Where everything of the showground stands.
pub struct Layout {
    /// Each vehicle by its prefab, at its pose.
    pub vehicles: Vec<(&'static str, Vehicle)>,
    /// The columns of the ground, lowest and highest corners, both included.
    pub ground: (IVec2, IVec2),
    /// The columns of the basin, lowest and highest corners, both included.
    pub basin: (IVec2, IVec2),
    /// Where a new player stands (the block under its feet), and the column it looks at.
    pub stand: IVec3,
    pub looks_at: IVec2,
    /// Where the loop of track starts, on the ground, going east, and how long its straights
    /// are.
    pub track: (Vec3, f32),
}

/// The vehicle of the prefab `text`, unturned, at the origin, its fuel and power full, and held
/// where it is put as by its landing gear: a plane does not roll away, nor an airship drift, by
/// itself, and the first throttle of its pilot frees it (`physics::land_on_gear`).
fn prefab(name: &str, text: &str) -> Vehicle {
    let blocks = Blueprint::parse(text)
        .and_then(|blueprint| blueprint.blocks())
        .unwrap_or_else(|err| panic!("the prefab {name} cannot be read: {err}"));
    let mut vehicle = Vehicle::from_blocks(blocks, VehiclePose::default());
    make_ready(&mut vehicle);
    // a station is anchored for good
    if !vehicle.anchored {
        vehicle.anchored = true;
        vehicle.gear_held = true;
    }
    vehicle
}

/// Puts `vehicle` with the lowest corner of its box at `corner`, on whole blocks.
fn put(vehicle: &mut Vehicle, corner: Vec3) {
    let (lo, _) = vehicle.world_box().expect("a prefab has blocks");
    vehicle.pose.translation = (vehicle.pose.translation + corner - lo).round();
}

/// The width (x) and the length (z) of the box of `vehicle`.
fn footprint(vehicle: &Vehicle) -> Vec3 {
    let (lo, hi) = vehicle.world_box().expect("a prefab has blocks");
    hi - lo
}

/// Lays out the showground: the row of the land vehicles centred on x = 0 with their noses at
/// z = 0, the basin of the boats east of it, the field around them, the loop of track south.
pub fn layout() -> Layout {
    let (boats, land): (Vec<_>, Vec<_>) = PREFABS
        .iter()
        .map(|(name, text)| (*name, prefab(name, text)))
        .partition(|(name, _)| BOATS.contains(name));
    let row_width = |vehicles: &[(&str, Vehicle)]| {
        let widths: f32 = vehicles.iter().map(|(_, v)| footprint(v).x).sum();
        widths + GAP * vehicles.len().saturating_sub(1) as f32
    };
    let deepest = |vehicles: &[(&str, Vehicle)]| {
        vehicles
            .iter()
            .map(|(_, v)| footprint(v).z.ceil() as i32)
            .max()
            .unwrap_or(0)
    };
    let mut vehicles = Vec::new();
    // the land vehicles on the grass
    let mut x = -(row_width(&land) / 2.0).round();
    let row_west = x as i32;
    for (name, mut vehicle) in land.clone() {
        put(&mut vehicle, Vec3::new(x, (GROUND + 1) as f32, 0.0));
        x += footprint(&vehicle).x + GAP;
        vehicles.push((name, vehicle));
    }
    let row_east = (x - GAP).ceil() as i32;
    let row_back = deepest(&land);
    // the boats on the water, a block over it
    let basin_west = row_east + MARGIN / 2;
    let mut x = (basin_west + BASIN_ROOM) as f32;
    for (name, mut vehicle) in boats.clone() {
        put(&mut vehicle, Vec3::new(x, (GROUND + 1) as f32, 0.0));
        x += footprint(&vehicle).x + GAP;
        vehicles.push((name, vehicle));
    }
    let basin = (
        IVec2::new(basin_west, -BASIN_ROOM),
        IVec2::new(
            (x - GAP).ceil() as i32 + BASIN_ROOM,
            deepest(&boats) + BASIN_ROOM,
        ),
    );
    let track_north = row_back.max(basin.1.y) + TRACK_AWAY;
    let track = (
        Vec3::new(row_west as f32, (GROUND + 1) as f32, track_north as f32),
        (row_east - row_west) as f32,
    );
    let south = track_north + 2 * TRACK_RADIUS;
    let ground = (
        IVec2::new(row_west - MARGIN, -RUNWAY),
        IVec2::new(basin.1.x + MARGIN, south + MARGIN),
    );
    Layout {
        vehicles,
        ground,
        basin,
        stand: IVec3::new(0, GROUND, -VIEW),
        looks_at: IVec2::new(0, 0),
        track,
    }
}

impl Layout {
    /// The block of the ground at `at`: the floor of the basin under its water, grass over dirt
    /// over stone elsewhere. None out of the ground's columns, above it or under it.
    pub fn block(&self, at: IVec3) -> Option<BlockData> {
        let column = IVec2::new(at.x, at.z);
        let within = |(lo, hi): (IVec2, IVec2)| column.cmpge(lo).all() && column.cmple(hi).all();
        if !within(self.ground) || at.y > GROUND || at.y < GROUND - DEPTH {
            return None;
        }
        let id = match GROUND - at.y {
            DEPTH => BlockId::Stone,
            _ if within(self.basin) => BlockId::Water,
            0 => BlockId::Grass,
            1 | 2 => BlockId::Dirt,
            _ => BlockId::Stone,
        };
        Some(BlockData::new(id, BlockDirection::Front))
    }

    /// The tiles of the ground, each a saved map and where it stands.
    pub fn tiles(&self) -> Vec<(SavedMap, Placement)> {
        let (lo, hi) = self.ground;
        let mut tiles = Vec::new();
        for x in (lo.x..=hi.x).step_by(TILE as usize) {
            for z in (lo.y..=hi.y).step_by(TILE as usize) {
                let size = IVec3::new(TILE.min(hi.x - x + 1), DEPTH + 1, TILE.min(hi.y - z + 1));
                let origin = IVec3::new(x, GROUND - DEPTH, z);
                let map = SavedMap::from_fn(size, |local| Ok(self.block(origin + local)))
                    .expect("a tile holds fewer cells than a saved map");
                tiles.push((map, Placement::new(origin, 0, size)));
            }
        }
        tiles
    }
}

/// Makes the world of `world_map` the showground: its ground placed, its vehicles and its train
/// put, its spawn before the row. The look a new player is turned to: yaw and pitch.
pub fn build(world_map: &mut ServerWorldMap) -> (f32, f32) {
    let layout = layout();
    for (map, placement) in layout.tiles() {
        let world = &mut *world_map;
        world
            .placed_maps
            .place(PACK, Arc::new(map), placement, &mut world.chunks)
            .expect("fewer tiles than placements of a pack");
    }
    for (_, vehicle) in &layout.vehicles {
        let id = new_id(&world_map.chunks);
        world_map.chunks.vehicles_mut().insert(id, vehicle.clone());
    }
    let (start, straight) = layout.track;
    let half_turn = Stretch::Bend {
        radius: TRACK_RADIUS as f32,
        angle: std::f32::consts::PI,
    };
    let stretches = [
        Stretch::Straight(straight),
        half_turn,
        Stretch::Straight(straight),
        half_turn,
    ];
    let answer = lay_from(world_map, start, Vec3::X, true, &stretches);
    bevy::log::info!("The track of the showground: {answer}");
    let ahead = start + Vec3::X * (TRACK_RADIUS as f32);
    for (car, _) in READY_CARS {
        let Some(blocks) = ready_car(car) else {
            continue;
        };
        let (chunks, trains) = (&mut world_map.chunks, &mut world_map.trains);
        if trains.found(chunks, blocks, ahead, Vec3::X).is_none() {
            bevy::log::warn!("The {car} found no room on the track of the showground");
        }
    }
    let stand = layout.stand;
    world_map.spawn = crate::world::generation::standing_on(stand.x, stand.y, stand.z);
    let (yaw, _) = crate::bench::look_to(stand.xz(), layout.looks_at);
    (yaw, LOOK_PITCH)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vehicles::physics::{step, VehiclePhysics};
    use shared::vehicles::VehicleId;
    use shared::world::ChunkMap;

    /// The ids of the vehicles of `world_map`.
    fn ids(world_map: &ServerWorldMap) -> Vec<VehicleId> {
        world_map
            .chunks
            .vehicles()
            .iter()
            .map(|(id, _)| id)
            .collect()
    }

    /// The bug caught: a prefab left out of the showground, or two put into each other (thrown
    /// apart and torn as the world starts).
    #[test]
    fn every_prefab_is_on_the_showground_apart_from_the_others() {
        let layout = layout();
        for (name, _) in PREFABS {
            assert!(
                layout.vehicles.iter().any(|(shown, _)| shown == name),
                "{name}"
            );
        }
        let boxes: Vec<(Vec3, Vec3)> = layout
            .vehicles
            .iter()
            .map(|(_, v)| v.world_box().unwrap())
            .collect();
        for (i, a) in boxes.iter().enumerate() {
            for b in &boxes[i + 1..] {
                let apart = a.0.cmpge(b.1).any() || b.0.cmpge(a.1).any();
                assert!(apart, "{a:?} and {b:?} meet");
            }
        }
    }

    /// The bug caught: a vehicle out of the ground, or a boat out of the water, falling into the
    /// Void or stranded.
    #[test]
    fn the_land_vehicles_stand_on_the_grass_and_the_boats_over_the_water() {
        let layout = layout();
        for (name, vehicle) in &layout.vehicles {
            let (lo, hi) = vehicle.world_box().unwrap();
            let under = (lo + hi) / 2.0;
            let below = IVec3::new(under.x.floor() as i32, GROUND, under.z.floor() as i32);
            let block = layout.block(below).map(|block| block.id);
            let wanted = if BOATS.contains(name) {
                BlockId::Water
            } else {
                BlockId::Grass
            };
            assert_eq!(block, Some(wanted), "{name}");
            assert!(
                (lo.y - (GROUND + 1) as f32).abs() < 1e-3,
                "{name} is not on the ground: {lo}"
            );
        }
        let stand = layout.stand;
        assert_eq!(
            layout.block(stand).map(|block| block.id),
            Some(BlockId::Grass)
        );
    }

    /// The bug caught: the showground's vehicles roll, slide, sink or fly away by themselves
    /// once the world runs, no one at their controls; or stay held once a pilot opens the
    /// throttle.
    #[test]
    fn the_vehicles_of_the_showground_stay_where_they_are_put() {
        let layout = layout();
        let (lo, hi) = layout.ground;
        let mut world_map = ServerWorldMap {
            chunks: ChunkMap::with_loaded_region(
                IVec3::new(lo.x, GROUND - 16, lo.y),
                IVec3::new(hi.x, GROUND + 112, hi.y),
            ),
            ephemeral: true,
            ..Default::default()
        };
        build(&mut world_map);
        world_map.placed_maps.lay_loaded(&mut world_map.chunks);
        // as the broadcast of a tick does: the physics looks at the blocks changed since
        world_map.chunks.take_changed_blocks();
        // each vehicle by its prefab, found by where the layout put it
        let before: Vec<(&str, VehicleId, Vec3)> = layout
            .vehicles
            .iter()
            .filter_map(|(name, put)| {
                let at = put.pose.translation;
                let (id, _) = world_map
                    .chunks
                    .vehicles()
                    .iter()
                    .find(|(_, vehicle)| vehicle.pose.translation == at)?;
                Some((*name, id, at))
            })
            .collect();
        assert_eq!(before.len(), layout.vehicles.len());
        let mut physics = VehiclePhysics::default();
        for tick in 0..10 * shared::REALTIME_TICKS_PER_SECOND {
            step(&mut physics, &mut world_map.chunks, tick);
        }
        let moved: Vec<String> = before
            .iter()
            .filter_map(|&(name, id, at)| {
                let Some(vehicle) = world_map.chunks.vehicles().get(id) else {
                    return Some(format!("{name} is gone"));
                };
                let moved = vehicle.pose.translation - at;
                (moved.length() >= 1.5).then(|| format!("{name} went {moved}"))
            })
            .collect();
        assert!(moved.is_empty(), "{moved:?}");

        // a throttle frees all but the stations, which no one steers
        let steered: Vec<VehicleId> = before
            .iter()
            .map(|&(_, id, _)| id)
            .filter(|&id| world_map.chunks.vehicles().get(id).unwrap().gear_held)
            .collect();
        assert!(!steered.is_empty());
        for (_, vehicle) in world_map.chunks.vehicles_mut().iter_mut() {
            vehicle.controls.forward = 1.0;
        }
        let tick = 10 * shared::REALTIME_TICKS_PER_SECOND;
        step(&mut physics, &mut world_map.chunks, tick);
        for &(name, id, _) in &before {
            let anchored = world_map.chunks.vehicles().get(id).unwrap().anchored;
            assert_eq!(anchored, !steered.contains(&id), "{name}");
        }
    }

    /// The bug caught: the train of the showground missing a car, in pieces, or off its track.
    #[test]
    fn the_train_of_the_showground_holds_every_ready_car() {
        let layout = layout();
        let (lo, hi) = layout.ground;
        let mut world_map = ServerWorldMap {
            chunks: ChunkMap::with_loaded_region(
                IVec3::new(lo.x, GROUND - 16, lo.y),
                IVec3::new(hi.x, GROUND + 32, hi.y),
            ),
            ephemeral: true,
            ..Default::default()
        };
        build(&mut world_map);
        assert_eq!(world_map.trains.trains.len(), 1);
        let held = ids(&world_map)
            .into_iter()
            .filter(|id| world_map.trains.trains[0].holds(*id))
            .count();
        assert_eq!(held, READY_CARS.len());
    }
}
