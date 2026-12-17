//! The lifeboat of the ships (`docs/rfcs/ship-modules.md`, Trades of the sea): stowed on its
//! chocks, it is a module of its ship; used, it is lowered into the sea beside her and becomes a
//! boat of its own, a launch of three small hulls with an outboard motor and a helm seat, which a
//! player drives away. Its chocks stay aboard, empty (`LAUNCHED` in their core's `level`), and the
//! launch brought back alongside is hoisted onto them again when they are used.
//!
//! What the launch is made of is what the lifeboat is crafted from: broken up, it gives its
//! modules back, and the empty chocks give nothing, so that no launch is had for free.

use bevy::math::{IVec3, Quat, Vec3};

use super::blueprint::Blueprint;
use super::naval::Livery;
use super::{modules, swell, Vehicle, VehicleId, VehiclePose, MAX_VEHICLES};
use crate::world::{BlockData, BlockId, ChunkMap, ItemId};

/// The bit of the `level` of a lifeboat's core that tells it was lowered: its chocks are empty.
pub const LAUNCHED: u8 = 1 << 3;
/// How near its chocks a launch is taken back aboard, from its centre, in blocks.
pub const ALONGSIDE: f32 = 12.0;
/// How far out from its ship's side a lifeboat may be lowered, in blocks.
const MOST_OUT: i32 = 12;
/// How many coals' worth of fuel a launch is lowered with: its can of petrol.
const FUEL_COALS: f32 = 3.0;

/// The launch, its bow north (-Z), its hulls on the row `y = 0`, the middle of its hull at the
/// cell `(0, 0, 0)`.
const LAUNCH: &str = r#"(
    palette: {
        'B': "helm_seat@up@north",
        'C': "outboard_motor@south",
        'D': "small_bow@north",
        'E': "small_hull@south",
        'F': "small_stern@south",
    },
    layers: [
        [".", "D", "E", ".", "F", "C"],
        [".", ".", "B", ".", ".", "."],
    ],
    origin: (0, 0, 2),
)"#;

/// Whether `block` is a lifeboat lowered from its chocks.
pub fn is_launched(block: &BlockData) -> bool {
    block.id == BlockId::Lifeboat && block.level & LAUNCHED != 0
}

/// The blocks of the launch a lifeboat painted in `livery` becomes: its hulls in that livery,
/// red as built.
pub fn launch_blocks(livery: Option<Livery>) -> Vec<(IVec3, BlockData)> {
    let blocks = Blueprint::parse(LAUNCH)
        .and_then(|blueprint| blueprint.blocks())
        .expect("the launch is a blueprint");
    let livery = livery.unwrap_or(Livery::Red);
    blocks
        .into_iter()
        .map(|(cell, block)| match block.id {
            BlockId::SmallBow | BlockId::SmallHull | BlockId::SmallStern => {
                (cell, livery.on(block))
            }
            _ => (cell, block),
        })
        .collect()
}

/// The cores of the modules of `blocks`, sorted.
fn sorted_cores(blocks: impl IntoIterator<Item = (IVec3, BlockData)>) -> Vec<BlockId> {
    let mut cores: Vec<BlockId> = modules::cores(blocks)
        .into_iter()
        .map(|(_, block)| block.id)
        .collect();
    cores.sort();
    cores
}

/// How many blocks a launch has, and the cores of its modules, sorted.
fn launch_shape() -> (usize, Vec<BlockId>) {
    let launch = Vehicle::from_blocks(launch_blocks(None), VehiclePose::default());
    (launch.len(), sorted_cores(launch.blocks()))
}

/// Whether `vehicle` is a launch of the shape `shape` (`launch_shape`): its modules and nothing
/// else, none taken away.
fn is_of_shape(vehicle: &Vehicle, shape: &(usize, Vec<BlockId>)) -> bool {
    vehicle.len() == shape.0 && sorted_cores(vehicle.blocks()) == shape.1
}

/// Whether `vehicle` is a launch as lowered: its modules and nothing else, none taken away.
pub fn is_launch(vehicle: &Vehicle) -> bool {
    is_of_shape(vehicle, &launch_shape())
}

/// Why a lifeboat is not lowered or taken back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifeboatRefusal {
    /// It is broken down (`modules::FAULT`).
    Broken,
    /// No water beside its ship to lower it into, or something in the way there.
    NoWater,
    /// The world holds as many vehicles as it may.
    TooMany,
    /// No launch alongside to take back.
    NoLaunch,
    /// No such lifeboat.
    Gone,
}

/// The lifeboat whose core is at `at` of the vehicle `id` of `world`, working.
fn lifeboat(world: &ChunkMap, id: VehicleId, at: IVec3) -> Result<BlockData, LifeboatRefusal> {
    let vehicle = world.vehicles().get(id).ok_or(LifeboatRefusal::Gone)?;
    let core = *vehicle
        .block(at)
        .filter(|block| block.id == BlockId::Lifeboat)
        .ok_or(LifeboatRefusal::Gone)?;
    if modules::is_faulty(&core) {
        return Err(LifeboatRefusal::Broken);
    }
    Ok(core)
}

/// Where the launch of the lifeboat `core` at `at` of `ship` goes into the water: its pose, from
/// beside the ship's side the lifeboat is on, its bow the way the lifeboat's bow goes. None with
/// no water there, or with land in the way.
fn launching_pose(
    world: &ChunkMap,
    ship: &Vehicle,
    at: IVec3,
    core: &BlockData,
) -> Option<VehiclePose> {
    let axes = modules::axes(core);
    let flat = |v: Vec3| {
        let v = v.with_y(0.0);
        (v.length_squared() > 0.25).then(|| v.normalize())
    };
    let ahead = flat(axes * Vec3::Z).or_else(|| flat(axes * Vec3::Y))?;
    let across = Vec3::new(-ahead.z, 0.0, ahead.x);
    // out toward the side of the ship the lifeboat is on
    let centre = ship.pose.to_local(ship.centre_of_mass());
    let side = if (at.as_vec3() + 0.5 - centre).dot(across) < 0.0 {
        -across
    } else {
        across
    };
    let step = side.round().as_ivec3();
    let clear = |k: i32| {
        let column = at + step * k;
        (-16..=4).all(|dy| ship.block(column + IVec3::Y * dy).is_none())
    };
    let out = (1..=MOST_OUT).find(|&k| clear(k) && clear(k + 1))? + 2;
    let beside = ship
        .pose
        .to_world((at + step * out).as_vec3() + Vec3::splat(0.5));
    let top = swell::water_top(world, beside, 16)?;
    // its bow the way the lifeboat's goes in the world, upright whatever the ship's heel
    let bow = flat(ship.pose.dir_to_world(ahead))?;
    let rotation = Quat::from_rotation_y(f32::atan2(-bow.x, -bow.z));
    let middle = Vec3::new(beside.x, top.y as f32 + 0.4, beside.z);
    Some(VehiclePose {
        translation: middle - rotation * Vec3::new(0.5, 0.0, 0.5),
        rotation,
    })
}

/// Lowers the lifeboat whose core is at `at` of the vehicle `id` of `world` into the water beside
/// its ship: its launch is a vehicle of its own there, `launch`, and its chocks are empty.
pub fn lower(
    world: &mut ChunkMap,
    id: VehicleId,
    at: IVec3,
    launch: VehicleId,
) -> Result<(), LifeboatRefusal> {
    let core = lifeboat(world, id, at)?;
    if is_launched(&core) {
        return Err(LifeboatRefusal::Gone);
    }
    if world.vehicles().len() >= MAX_VEHICLES {
        return Err(LifeboatRefusal::TooMany);
    }
    let ship = world.vehicles().get(id).ok_or(LifeboatRefusal::Gone)?;
    let pose = launching_pose(world, ship, at, &core).ok_or(LifeboatRefusal::NoWater)?;
    let mut boat = Vehicle::from_blocks(launch_blocks(Livery::of(&core)), pose);
    let in_the_way = boat.blocks().any(|(cell, _)| {
        let there = pose.to_world(cell.as_vec3() + Vec3::splat(0.5)).floor();
        world
            .get_block(there.as_ivec3())
            .is_some_and(|block| !block.id.is_watery())
    });
    if in_the_way {
        return Err(LifeboatRefusal::NoWater);
    }
    let coal = crate::world::furnace::fuel_ticks(ItemId::Coal).unwrap_or(1600);
    boat.fuel = f32::from(coal) * FUEL_COALS;
    boat.velocity = ship.velocity_at(pose.translation).with_y(0.0);
    boat.sky_anchor = ship.sky_anchor;
    let ship = world
        .vehicles_mut()
        .get_mut(id)
        .ok_or(LifeboatRefusal::Gone)?;
    let empty = BlockData {
        level: core.level | LAUNCHED,
        ..core
    };
    ship.set_block(at, Some(empty))
        .map_err(|_| LifeboatRefusal::Gone)?;
    world.vehicles_mut().insert(launch, boat);
    Ok(())
}

/// Takes the launch alongside the empty chocks whose core is at `at` of the vehicle `id` of
/// `world` back onto them, the nearest within `ALONGSIDE`: the launch is gone, the lifeboat on
/// its chocks again. Returns the launch taken.
pub fn hoist(world: &mut ChunkMap, id: VehicleId, at: IVec3) -> Result<VehicleId, LifeboatRefusal> {
    let core = lifeboat(world, id, at)?;
    if !is_launched(&core) {
        return Err(LifeboatRefusal::Gone);
    }
    let ship = world.vehicles().get(id).ok_or(LifeboatRefusal::Gone)?;
    let chocks = ship.pose.to_world(at.as_vec3() + Vec3::splat(0.5));
    let shape = launch_shape();
    let alongside = world
        .vehicles()
        .iter()
        .filter(|(other, vehicle)| *other != id && is_of_shape(vehicle, &shape))
        .map(|(other, vehicle)| (vehicle.centre_of_mass().distance(chocks), other))
        .filter(|(far, _)| *far <= ALONGSIDE)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, other)| other)
        .ok_or(LifeboatRefusal::NoLaunch)?;
    world.vehicles_mut().remove(alongside);
    let ship = world
        .vehicles_mut()
        .get_mut(id)
        .ok_or(LifeboatRefusal::Gone)?;
    let stowed = BlockData {
        level: core.level & !LAUNCHED,
        ..core
    };
    ship.set_block(at, Some(stowed))
        .map_err(|_| LifeboatRefusal::Gone)?;
    Ok(alongside)
}
