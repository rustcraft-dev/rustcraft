//! The trawl of the fishing boats (`docs/rfcs/ship-modules.md`, Trades of the sea): a gallows at
//! a boat's stern and the winch at its foot. Used, the winch sets its net (`SET` in its core's
//! `level`, saved and sent with the grid) or hauls it in. Set, it fishes while its boat makes way
//! over the open sea: the fish of `ItemTag::SeaFish` go into the boat's containers, the faster
//! the nearer the boat goes to the trawl's best speed and the deeper the water under it. At rest,
//! over shallow water, or on a pond, a lake or a basin cut off from the sea, it takes nothing. The
//! client streams the net out astern while it is set (`client::vehicles::modules`).

use std::collections::HashMap;

use bevy::math::{IVec3, Vec3};

use super::{cargo, modules, swell, Vehicle, VehicleId};
use crate::world::{logistics, BlockData, BlockId, ChunkMap, ItemId, ItemStack, ItemTag};

/// The bit of the `level` of a trawl winch's core that tells its net is set.
pub const SET: u8 = 1 << 3;
/// The speed through the water, in blocks per second, under which the net lies slack and takes
/// nothing, and the one at which it fishes best: a trawler tows slowly.
pub const SLACK_SPEED: f32 = 1.0;
pub const TOWING_SPEED: f32 = 3.5;
/// The depth of water under the stern, in blocks, under which the net drags on the bottom and
/// takes nothing, and the one from which it fishes best.
pub const SHALLOWEST: f32 = 6.0;
pub const DEEP: f32 = 24.0;
/// How open the water must be (`swell::openness`): a lake or a basin is not the sea.
pub const OPEN_SEA: f32 = 0.5;
/// The fish a trawl takes in a minute at its best.
pub const FISH_PER_MINUTE: f32 = 8.0;
/// How far down the water is sounded, in blocks.
const SOUNDING: i32 = 64;

/// Whether `block` is a trawl winch whose net is set.
pub fn is_set(block: &BlockData) -> bool {
    block.id == BlockId::TrawlWinch && block.level & SET != 0
}

/// Why a trawl does not move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrawlRefusal {
    /// It is broken down (`modules::FAULT`).
    Broken,
    /// No such trawl.
    Gone,
}

/// Sets the net of the trawl whose core is at `at` of `vehicle`, or hauls it in: whether it is
/// set now.
pub fn toggle(vehicle: &mut Vehicle, at: IVec3) -> Result<bool, TrawlRefusal> {
    let core = *vehicle
        .block(at)
        .filter(|block| block.id == BlockId::TrawlWinch)
        .ok_or(TrawlRefusal::Gone)?;
    if modules::is_faulty(&core) {
        return Err(TrawlRefusal::Broken);
    }
    let turned = BlockData {
        level: core.level ^ SET,
        ..core
    };
    vehicle
        .set_block(at, Some(turned))
        .map_err(|_| TrawlRefusal::Gone)?;
    Ok(is_set(&turned))
}

/// How many fish a set trawl takes in a second, towed at `speed` through water `depth` blocks
/// deep: none slack or over the shallows, the most at `TOWING_SPEED` over `DEEP` water and more.
pub fn rate(speed: f32, depth: f32) -> f32 {
    if speed < SLACK_SPEED || depth < SHALLOWEST {
        return 0.0;
    }
    let towed = ((speed - SLACK_SPEED) / (TOWING_SPEED - SLACK_SPEED)).clamp(0.0, 1.0);
    let deep = 0.4 + 0.6 * ((depth - SHALLOWEST) / (DEEP - SHALLOWEST)).clamp(0.0, 1.0);
    FISH_PER_MINUTE / 60.0 * towed * deep
}

/// How deep the water is under `at`, in blocks: the cells of water from its top under or around
/// `at` down to the bottom, `SOUNDING` at most; none with no water there.
pub fn depth(world: &ChunkMap, at: Vec3) -> f32 {
    let Some(top) = swell::water_top(world, at, 4) else {
        return 0.0;
    };
    (0..SOUNDING)
        .take_while(|down| {
            world
                .get_block(top - IVec3::Y * *down)
                .is_some_and(|block| block.id.is_watery())
        })
        .count() as f32
}

/// How many fish a second the trawl whose core is at `at` of `vehicle` takes now: none unless
/// its net is set, it works, and its boat makes way over the open sea.
pub fn fishing(world: &ChunkMap, vehicle: &Vehicle, at: IVec3) -> f32 {
    let Some(core) = vehicle.block(at).filter(|block| is_set(block)) else {
        return 0.0;
    };
    if modules::is_faulty(core) {
        return 0.0;
    }
    let stern = vehicle.pose.to_world(at.as_vec3() + Vec3::splat(0.5));
    if swell::openness(world, stern) < OPEN_SEA {
        return 0.0;
    }
    let speed = vehicle.velocity_at(stern).with_y(0.0).length();
    rate(speed, depth(world, stern))
}

/// The fish of the catch `count` of a trawl over water `depth` blocks deep: one of
/// `ItemTag::SeaFish`, the first the commonest, those after them more often the deeper the
/// water. None while the content has no sea fish.
pub fn fish(count: u64, depth: f32) -> Option<ItemId> {
    let fish = ItemTag::SeaFish.members();
    let deep = ((depth - SHALLOWEST) / (DEEP - SHALLOWEST)).clamp(0.0, 1.0);
    let weights: Vec<f32> = (0..fish.len())
        .map(|rank| (fish.len() - rank) as f32 + rank as f32 * 2.0 * deep)
        .collect();
    let total: f32 = weights.iter().sum();
    // the same catch each time: a hash of its count spread over the weights
    let roll = (count.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 40) as f32 / (1u64 << 24) as f32;
    let mut left = roll * total;
    for (item, weight) in fish.iter().zip(weights) {
        if left < weight {
            return Some(*item);
        }
        left -= weight;
    }
    fish.last().copied()
}

/// Puts one `item` into the first container of `vehicle` with room for it: whether it went in.
pub fn stow(vehicle: &mut Vehicle, item: ItemId) -> bool {
    let stack = ItemStack {
        item_id: item,
        item_type: item.get_default_type(),
        nb: 1,
    };
    for cell in cargo::stores(vehicle) {
        cargo::contents_mut(&mut vehicle.grid, cell);
        // weighed again by the server with the other changes of its containers
        if logistics::insert(&mut vehicle.grid, cell, stack, true).is_none() {
            return true;
        }
    }
    false
}

/// The trawls at work, and how far each is toward its next fish.
#[derive(Default)]
pub struct Trawls {
    /// The cells of the set trawls of each vehicle, and the revision of its blocks they were
    /// found at.
    found: HashMap<VehicleId, (u64, Vec<IVec3>)>,
    /// How far each trawl is toward its next fish, and how many it took.
    hauls: HashMap<(VehicleId, IVec3), (f32, u64)>,
}

impl Trawls {
    /// `seconds` of trawling: each set trawl of `world`'s vehicles takes what it fishes in that
    /// time into its boat's containers. A fish with no room aboard goes back to the sea. Returns
    /// each fish taken, by its boat.
    pub fn step(&mut self, world: &mut ChunkMap, seconds: f32) -> Vec<(VehicleId, ItemId)> {
        let mut at_work = Vec::new();
        for (id, vehicle) in world.vehicles().iter() {
            let revision = vehicle.revision();
            let cells = match self.found.get(&id) {
                Some((seen, cells)) if *seen == revision => cells.clone(),
                _ => {
                    let cells: Vec<IVec3> = vehicle
                        .blocks()
                        .filter(|(_, block)| is_set(block))
                        .map(|(cell, _)| cell)
                        .collect();
                    self.found.insert(id, (revision, cells.clone()));
                    cells
                }
            };
            for cell in cells {
                let rate = fishing(world, vehicle, cell);
                let stern = vehicle.pose.to_world(cell.as_vec3() + Vec3::splat(0.5));
                at_work.push((id, cell, rate, depth(world, stern)));
            }
        }
        self.found.retain(|id, _| world.vehicles().contains(*id));
        self.hauls
            .retain(|(id, cell), _| at_work.iter().any(|(v, c, ..)| v == id && c == cell));
        let mut caught = Vec::new();
        for (id, cell, rate, depth) in at_work {
            let (progress, count) = self.hauls.entry((id, cell)).or_default();
            *progress += rate * seconds;
            while *progress >= 1.0 {
                *progress -= 1.0;
                *count += 1;
                let salt = id.0 ^ (cell.x as u64) << 20 ^ (cell.z as u64) << 40;
                let Some(item) = fish(*count ^ salt, depth) else {
                    continue;
                };
                let vehicle = world.vehicles_mut().get_mut(id);
                if vehicle.is_some_and(|vehicle| stow(vehicle, item)) {
                    caught.push((id, item));
                }
            }
        }
        caught
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vehicles::parts::facing_block;
    use crate::vehicles::VehiclePose;
    use crate::world::BlockDirection;

    /// A world of stone under water `deep` blocks deep, its surface at y = 0, over the whole of a
    /// square `wide` blocks across: the open sea when it is wide and deep, a pond when not.
    fn water(deep: i32, wide: i32) -> ChunkMap {
        let mut world =
            ChunkMap::with_loaded_region(IVec3::new(-64, -48, -64), IVec3::new(63, 15, 63));
        world.fill_box(
            IVec3::new(-64, -48, -64),
            IVec3::new(63, 0, 63),
            BlockId::Stone,
        );
        let half = wide / 2;
        world.fill_box(
            IVec3::new(-half, 1 - deep, -half),
            IVec3::new(half, 0, half),
            BlockId::Water,
        );
        world
    }

    /// A small boat afloat at the origin: a hull, a chest in it and a trawl at its stern, its net
    /// set, going ahead at `speed`.
    fn trawler(world: &mut ChunkMap, speed: f32) -> (VehicleId, IVec3) {
        let winch = IVec3::new(0, 1, 2);
        let mut vehicle = Vehicle::from_blocks(
            [
                (IVec3::ZERO, facing_block(BlockId::SmallHull, IVec3::Z)),
                (winch, facing_block(BlockId::TrawlWinch, IVec3::Y)),
                (
                    IVec3::new(0, 1, 0),
                    BlockData::new(BlockId::Chest, BlockDirection::Front),
                ),
            ],
            VehiclePose::at(Vec3::new(0.0, 0.5, 0.0)),
        );
        assert_eq!(toggle(&mut vehicle, winch), Ok(true));
        vehicle.velocity = Vec3::new(0.0, 0.0, -speed);
        let id = VehicleId(7);
        world.vehicles_mut().insert(id, vehicle);
        (id, winch)
    }

    /// The fish in the containers of the vehicle `id`.
    fn fish_aboard(world: &ChunkMap, id: VehicleId) -> u32 {
        let vehicle = world.vehicles().get(id).unwrap();
        cargo::contents(&vehicle.grid)
            .iter()
            .flat_map(|(_, contents)| contents.stacks())
            .filter(|stack| ItemTag::SeaFish.members().contains(&stack.item_id))
            .map(|stack| stack.nb)
            .sum()
    }

    /// Trawls `minutes` of the world's time, a second at a time.
    fn trawl(world: &mut ChunkMap, minutes: u32) {
        let mut trawls = Trawls::default();
        for _ in 0..minutes * 60 {
            trawls.step(world, 1.0);
        }
    }

    /// The bug caught: a trawl that takes nothing under way at sea, or whose catch is not put
    /// in its boat's hold.
    #[test]
    fn a_trawler_under_way_on_the_open_sea_fills_its_hold_with_sea_fish() {
        assert!(!ItemTag::SeaFish.members().is_empty(), "the sea has fish");
        let mut world = water(32, 126);
        let (id, _) = trawler(&mut world, TOWING_SPEED);
        trawl(&mut world, 5);
        assert!(fish_aboard(&world, id) > 0, "fish in the hold");
    }

    /// The bug caught: a trawl that fishes with its boat at rest, its net slack, over the
    /// shallows, on a pond, or hauled in.
    #[test]
    fn a_trawl_takes_nothing_at_rest_in_a_pond_over_the_shallows_or_hauled_in() {
        let mut at_rest = water(32, 126);
        let (resting, _) = trawler(&mut at_rest, 0.0);
        trawl(&mut at_rest, 5);
        assert_eq!(fish_aboard(&at_rest, resting), 0, "at rest");

        let mut pond = water(3, 12);
        let (in_pond, _) = trawler(&mut pond, TOWING_SPEED);
        trawl(&mut pond, 5);
        assert_eq!(fish_aboard(&pond, in_pond), 0, "in a pond");

        let mut shallows = water(SHALLOWEST as i32 - 2, 126);
        let (over_shallows, _) = trawler(&mut shallows, TOWING_SPEED);
        trawl(&mut shallows, 5);
        assert_eq!(
            fish_aboard(&shallows, over_shallows),
            0,
            "over the shallows"
        );

        let mut sea = water(32, 126);
        let (hauled, winch) = trawler(&mut sea, TOWING_SPEED);
        let vehicle = sea.vehicles_mut().get_mut(hauled).unwrap();
        assert_eq!(toggle(vehicle, winch), Ok(false));
        trawl(&mut sea, 5);
        assert_eq!(fish_aboard(&sea, hauled), 0, "hauled in");
    }

    /// The bug caught: a trawl that fishes as well slack as towed, or as well over shallow water
    /// as over deep.
    #[test]
    fn a_trawl_fishes_more_towed_faster_and_over_deeper_water() {
        assert!(rate(TOWING_SPEED, DEEP) > rate((SLACK_SPEED + TOWING_SPEED) / 2.0, DEEP));
        assert!(rate(TOWING_SPEED, DEEP) > rate(TOWING_SPEED, SHALLOWEST));
        assert!(rate(TOWING_SPEED, SHALLOWEST) > 0.0);
        for count in 0..64 {
            let item = fish(count, DEEP).unwrap();
            assert!(ItemTag::SeaFish.members().contains(&item));
        }
    }
}
