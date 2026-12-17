//! The deck crane of the big ships (`docs/rfcs/ship-modules.md`, Big ships): a post on the deck,
//! a jib that slews over it and a hook on a trolley along the jib. Used, it lifts what a
//! container ashore holds into a container of its ship, the nearest of each within its reach;
//! used sneaking, the other way. The items go at once, as many as the container they go to takes;
//! the crane is busy for `LIFT_SECONDS` after (`BUSY` in its core's `level`, which the server
//! clears), while the client draws the jib swinging out, the hook going down for its load and
//! bringing it over to the other side (`client::vehicles::modules`).

use bevy::math::{IVec3, Vec3};

use super::modules;
use super::{cargo, Vehicle, VehicleId};
use crate::world::logistics;
use crate::world::{BlockData, BlockId, ChunkMap, ItemStack};

/// The bit of the `level` of a crane's core that tells it is lifting, and the one that tells it
/// lifts from its ship to the shore.
pub const BUSY: u8 = 1 << 3;
pub const UNLOADING: u8 = 1 << 4;
/// How far from its post a crane reaches, across, in blocks: the length of its jib.
pub const REACH: f32 = 10.0;
/// How far under the foot of its post its hook goes down, and over it, in blocks.
const DEPTH: f32 = 9.0;
const RISE: f32 = 3.0;
/// How long a lift takes, in seconds.
pub const LIFT_SECONDS: f32 = 8.0;

/// Whether `block` is a crane at work.
pub fn is_busy(block: &BlockData) -> bool {
    block.id == BlockId::DeckCrane && block.level & BUSY != 0
}

/// Whether the crane `block` at work lifts from its ship to the shore.
pub fn is_unloading(block: &BlockData) -> bool {
    block.level & UNLOADING != 0
}

/// Whether a point `at` is within the reach of a crane whose post stands on `foot`, both in the
/// same frame, its up `Y`.
fn reaches(foot: Vec3, at: Vec3) -> bool {
    let across = (at - foot).with_y(0.0).length();
    let height = at.y - foot.y;
    across <= REACH && (-DEPTH..=RISE).contains(&height)
}

/// The foot of the post of the crane whose core is at `at`, in its grid: the middle of the
/// bottom of its cell.
fn foot(at: IVec3) -> Vec3 {
    at.as_vec3() + Vec3::new(0.5, 0.0, 0.5)
}

/// The container of the world nearest to the crane whose core is at `at` of `vehicle`, within
/// its reach: its cell in the world.
pub fn ashore(world: &ChunkMap, vehicle: &Vehicle, at: IVec3) -> Option<IVec3> {
    let foot = vehicle.pose.to_world(foot(at));
    let lo = (foot - Vec3::new(REACH, DEPTH, REACH)).floor().as_ivec3();
    let hi = (foot + Vec3::new(REACH, RISE, REACH)).floor().as_ivec3();
    let mut best: Option<(f32, IVec3)> = None;
    for x in lo.x..=hi.x {
        for z in lo.z..=hi.z {
            for y in lo.y..=hi.y {
                let cell = IVec3::new(x, y, z);
                let centre = cell.as_vec3() + Vec3::splat(0.5);
                let holds = world
                    .get_block(cell)
                    .is_some_and(|block| block.id.is_container());
                if !holds || !reaches(foot, centre) {
                    continue;
                }
                let far = centre.distance_squared(foot);
                if best.is_none_or(|(nearest, _)| far < nearest) {
                    best = Some((far, cell));
                }
            }
        }
    }
    best.map(|(_, cell)| cell)
}

/// The container of `vehicle` nearest to its crane whose core is at `at`, within its reach: its
/// cell in the grid.
pub fn aboard(vehicle: &Vehicle, at: IVec3) -> Option<IVec3> {
    let foot = foot(at);
    cargo::stores(vehicle)
        .into_iter()
        .map(|cell| (cell.as_vec3() + Vec3::splat(0.5), cell))
        .filter(|(centre, _)| reaches(foot, *centre))
        .min_by(|(a, _), (b, _)| {
            a.distance_squared(foot)
                .total_cmp(&b.distance_squared(foot))
        })
        .map(|(_, cell)| cell)
}

/// Why a crane does not lift.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CraneRefusal {
    /// It is lifting already.
    Busy,
    /// It is broken down (`modules::FAULT`).
    Broken,
    /// No container ashore within its reach.
    NoneAshore,
    /// No container aboard within its reach.
    NoneAboard,
    /// Nothing to lift, or no room for any of it where it goes.
    Nothing,
    /// No such crane.
    Gone,
}

/// Works the crane whose core is at `at` of the vehicle `id` of `world`: it lifts what the
/// nearest container ashore holds into the nearest of its ship, or the other way when it
/// `unload`s. Returns how many items it lifted, and leaves the crane busy (`finish`).
pub fn lift(
    world: &mut ChunkMap,
    id: VehicleId,
    at: IVec3,
    unload: bool,
) -> Result<u32, CraneRefusal> {
    let vehicle = world.vehicles().get(id).ok_or(CraneRefusal::Gone)?;
    let core = *vehicle
        .block(at)
        .filter(|block| block.id == BlockId::DeckCrane)
        .ok_or(CraneRefusal::Gone)?;
    if modules::is_faulty(&core) {
        return Err(CraneRefusal::Broken);
    }
    if is_busy(&core) {
        return Err(CraneRefusal::Busy);
    }
    let shore = ashore(world, vehicle, at).ok_or(CraneRefusal::NoneAshore)?;
    let hold = aboard(vehicle, at).ok_or(CraneRefusal::NoneAboard)?;
    let moved = if unload {
        let grid = &mut world
            .vehicles_mut()
            .get_mut(id)
            .ok_or(CraneRefusal::Gone)?
            .grid;
        let load = take_all(grid, hold);
        let (left, moved) = put_all(world, shore, load);
        let grid = &mut world
            .vehicles_mut()
            .get_mut(id)
            .ok_or(CraneRefusal::Gone)?
            .grid;
        put_all(grid, hold, left);
        moved
    } else {
        let load = take_all(world, shore);
        let grid = &mut world
            .vehicles_mut()
            .get_mut(id)
            .ok_or(CraneRefusal::Gone)?
            .grid;
        let (left, moved) = put_all(grid, hold, load);
        put_all(world, shore, left);
        moved
    };
    if moved == 0 {
        return Err(CraneRefusal::Nothing);
    }
    let vehicle = world.vehicles_mut().get_mut(id).ok_or(CraneRefusal::Gone)?;
    let busy = BlockData {
        level: (core.level & !UNLOADING) | BUSY | if unload { UNLOADING } else { 0 },
        ..core
    };
    vehicle
        .set_block(at, Some(busy))
        .map_err(|_| CraneRefusal::Gone)?;
    Ok(moved)
}

/// Sets the crane whose core is at `at` of `vehicle` free again, at the end of its lift.
pub fn finish(vehicle: &mut Vehicle, at: IVec3) {
    if let Some(core) = vehicle.block(at).copied().filter(is_busy) {
        let free = BlockData {
            level: core.level & !(BUSY | UNLOADING),
            ..core
        };
        // the same cells: nothing to refuse
        let _ = vehicle.set_block(at, Some(free));
    }
}

/// Takes every stack out of the container at `at` of `map`.
fn take_all(map: &mut ChunkMap, at: IVec3) -> Vec<ItemStack> {
    let Some(contents) = map.container_mut(at) else {
        return Vec::new();
    };
    contents.slots.iter_mut().filter_map(Option::take).collect()
}

/// Puts what of `load` fits into the container at `at` of `map`: what is left, and how many
/// items went in.
fn put_all(map: &mut ChunkMap, at: IVec3, load: Vec<ItemStack>) -> (Vec<ItemStack>, u32) {
    cargo::contents_mut(map, at);
    let mut moved = 0;
    let mut left = Vec::new();
    for stack in load {
        let rest = logistics::insert(map, at, stack, true);
        moved += stack.nb - rest.map_or(0, |rest| rest.nb);
        left.extend(rest);
    }
    (left, moved)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vehicles::parts::facing_block;
    use crate::vehicles::VehiclePose;
    use crate::world::{BlockDirection, Container, ItemId};

    fn stones(nb: u32) -> ItemStack {
        ItemStack {
            item_id: ItemId::Stone,
            item_type: ItemId::Stone.get_default_type(),
            nb,
        }
    }

    fn held(map: &ChunkMap, at: IVec3) -> u32 {
        map.container(at)
            .map_or(0, |contents| contents.stacks().map(|stack| stack.nb).sum())
    }

    /// A hull section with a crane on its deck and a chest in its hold under it, at the origin of
    /// a world, and a chest of stones on a quay `away` blocks from the crane's post.
    fn quay(away: i32) -> (ChunkMap, VehicleId, IVec3, IVec3, IVec3) {
        let mut world =
            ChunkMap::with_loaded_region(IVec3::new(-32, -16, -32), IVec3::new(31, 15, 31));
        let crane = IVec3::new(0, 1, 1);
        let chest = IVec3::new(1, -1, 1);
        let vehicle = Vehicle::from_blocks(
            [
                (
                    IVec3::ZERO,
                    facing_block(BlockId::GreatHollowHull, IVec3::Z),
                ),
                (crane, facing_block(BlockId::DeckCrane, IVec3::Y)),
                (chest, BlockData::new(BlockId::Chest, BlockDirection::Front)),
            ],
            VehiclePose::at(Vec3::ZERO),
        );
        let id = VehicleId(1);
        world.vehicles_mut().insert(id, vehicle);
        let shore = IVec3::new(away, 0, 1);
        world.set_block(shore, BlockData::new(BlockId::Chest, BlockDirection::Front));
        let mut contents = Container::default();
        contents.slots[0] = Some(stones(40));
        contents.slots[3] = Some(stones(64));
        world.insert_container(shore, contents);
        (world, id, crane, chest, shore)
    }

    /// The bugs caught: a crane that loses or makes items, that does not take them into its
    /// hold or back ashore, or that lifts again while it is busy.
    #[test]
    fn the_crane_lifts_the_cargo_from_the_quay_into_the_hold_and_back() {
        let (mut world, id, crane, chest, shore) = quay(REACH as i32 - 2);
        let ashore = held(&world, shore);
        assert_eq!(lift(&mut world, id, crane, false), Ok(ashore));
        let grid = &world.vehicles().get(id).unwrap().grid;
        assert_eq!(held(grid, chest), ashore, "all in the hold");
        assert_eq!(held(&world, shore), 0, "none left ashore");
        assert_eq!(lift(&mut world, id, crane, true), Err(CraneRefusal::Busy));

        let vehicle = world.vehicles_mut().get_mut(id).unwrap();
        finish(vehicle, crane);
        assert!(!is_busy(vehicle.block(crane).unwrap()));
        assert_eq!(lift(&mut world, id, crane, true), Ok(ashore));
        assert_eq!(held(&world, shore), ashore, "back ashore");
        assert_eq!(held(&world.vehicles().get(id).unwrap().grid, chest), 0);
    }

    /// The bug caught: a crane that reaches a container beyond its jib, or that is busy after
    /// lifting nothing.
    #[test]
    fn the_crane_refuses_a_container_beyond_its_reach() {
        let (mut world, id, crane, chest, shore) = quay(REACH as i32 + 2);
        let ashore = held(&world, shore);
        assert_eq!(
            lift(&mut world, id, crane, false),
            Err(CraneRefusal::NoneAshore)
        );
        assert_eq!(held(&world, shore), ashore, "nothing taken");
        let vehicle = world.vehicles().get(id).unwrap();
        assert_eq!(held(&vehicle.grid, chest), 0);
        assert!(!is_busy(vehicle.block(crane).unwrap()), "and not busy");
    }
}
