//! What a vehicle carries (`docs/rfcs/ship-modules.md`, Holds): the containers of its grid, the
//! four of a cargo hold open two by two, opened aboard as a chest of the world is, and what their
//! items weigh.

use bevy::math::{IVec3, Vec3};

use super::{modules, Vehicle, VehicleId};
use crate::players::blocks::INTERACTION_DISTANCE;
use crate::world::{BlockData, BlockId, ChunkMap, Container, Furnace, CHEST_SLOTS};

/// What a full stack weighs, in blocks of water: the 108 of a cargo hold as much as a few engines.
pub const STACK_MASS: f32 = 2.0;

/// How much farther than in the world a container aboard is reached: the grid moves, and its
/// player sees it a little late.
const MOVING_SLACK: f32 = 1.5;

/// The two containers of the side of the cargo hold the cell `at` of `grid` is on, or is: its
/// left, of its core, or its right. None for anything else.
pub fn hold_side(grid: &ChunkMap, at: IVec3) -> Option<(IVec3, IVec3)> {
    let (core, block) = modules::core_at(grid, at).filter(|(_, b)| b.id == BlockId::CargoHold)?;
    let module = modules::Module::of(block.id)?;
    // as `modules::BAYS` lists them: low on the right, high on the left, high on the right
    let &[low_right, high_left, high_right] = module.curtains_at(core, &block).as_slice() else {
        return None;
    };
    let right = modules::axes(&block).x_axis;
    Some(if (at - core).as_vec3().dot(right) > 0.5 {
        (low_right, high_right)
    } else {
        (core, high_left)
    })
}

/// Whether a furnace of the kind `id` is used aboard: one that burns or boils by itself. The
/// devices of the electricity and of the air are their networks'.
pub fn is_stove(id: BlockId) -> bool {
    id.is_furnace() || matches!(id, BlockId::Alembic | BlockId::Still)
}

/// The container or the stove (`is_stove`) a click on the cell `at` of the grid of a vehicle
/// opens.
pub fn opened_at(grid: &ChunkMap, at: IVec3) -> Option<IVec3> {
    hold_side(grid, at).map(|(first, _)| first).or_else(|| {
        let block = grid.get_block(at)?;
        (block.id.is_container() || is_stove(block.id)).then_some(at)
    })
}

/// Whether a player at `position` reaches the container or the stove at `at` of the vehicle `id` of `world`:
/// for a hold, any cell of it.
pub fn in_reach(world: &ChunkMap, position: Vec3, id: VehicleId, at: IVec3) -> bool {
    let Some(vehicle) = world.vehicles().get(id) else {
        return false;
    };
    let opens = |block: &&BlockData| block.id.is_container() || is_stove(block.id);
    if vehicle.block(at).filter(opens).is_none() {
        return false;
    }
    let local = vehicle.pose.to_local(position);
    let reached = |cell: &IVec3| {
        (cell.as_vec3() + 0.5).distance(local) <= INTERACTION_DISTANCE + MOVING_SLACK
    };
    match modules::core_at(&vehicle.grid, at) {
        Some((core, of)) => modules::Module::of(of.id)
            .is_some_and(|module| module.cells_at(core, &of).iter().any(reached)),
        None => reached(&at),
    }
}

/// The cells of the containers aboard, in order.
pub fn stores(vehicle: &Vehicle) -> Vec<IVec3> {
    let mut stores: Vec<IVec3> = vehicle
        .blocks()
        .filter(|(_, block)| block.id.is_container())
        .map(|(cell, _)| cell)
        .collect();
    stores.sort_by_key(|cell| cell.to_array());
    stores
}

/// The contents of the container at `at` of `grid`, to change: made empty when the grid holds
/// none there yet, as of a hold just placed. None where no container stands.
pub fn contents_mut(grid: &mut ChunkMap, at: IVec3) -> Option<&mut Container> {
    if grid.container(at).is_none() {
        grid.insert_container(at, Container::default());
    }
    grid.container_mut(at)
}

/// Every furnace of `grid` that was used, with its cell, in order.
pub fn furnaces(grid: &ChunkMap) -> Vec<(IVec3, &Furnace)> {
    let mut found: Vec<(IVec3, &Furnace)> = grid
        .furnace_positions()
        .filter_map(|cell| Some((cell, grid.furnace(cell)?)))
        .filter(|(_, furnace)| **furnace != Furnace::default())
        .collect();
    found.sort_by_key(|(cell, _)| cell.to_array());
    found
}

/// What the items of `contents` weigh, in blocks of water.
pub fn mass_of(contents: &Container) -> f32 {
    contents
        .stacks()
        .map(|stack| STACK_MASS * stack.nb as f32 / stack.item_id.get_max_stack().max(1) as f32)
        .sum()
}

/// Every container of `grid` that holds something known, with its cell, in order.
pub fn contents(grid: &ChunkMap) -> Vec<(IVec3, &Container)> {
    let mut found: Vec<(IVec3, &Container)> = grid
        .chunk_positions()
        .flat_map(|chunk| grid.containers_of_chunk(chunk))
        .filter(|(_, contents)| !contents.is_empty())
        .collect();
    found.sort_by_key(|(cell, _)| cell.to_array());
    found
}

/// How full the containers of `vehicle` are together, in hundredths of their slots: none when it
/// has none. Anything in them shows.
pub fn stowed(vehicle: &Vehicle) -> Option<u8> {
    let slots = stores(vehicle).len() * CHEST_SLOTS as usize;
    let used: usize = contents(&vehicle.grid)
        .iter()
        .map(|(_, contents)| contents.stacks().count())
        .sum();
    (slots > 0).then(|| (used * 100).div_ceil(slots).min(100) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vehicles::parts::facing_block;
    use crate::vehicles::VehiclePose;
    use crate::world::{BlockData, BlockDirection, ItemId, ItemStack};

    fn stones(nb: u32) -> Container {
        let mut contents = Container::default();
        contents.slots[3] = Some(ItemStack {
            item_id: ItemId::Stone,
            item_type: ItemId::Stone.get_default_type(),
            nb,
        });
        contents
    }

    fn freighter(toward: IVec3) -> Vehicle {
        let core = BlockData::new(BlockId::VehicleCore, BlockDirection::Front);
        Vehicle::from_blocks(
            [
                (-toward, core),
                (IVec3::ZERO, facing_block(BlockId::CargoHold, toward)),
            ],
            VehiclePose::default(),
        )
    }

    /// The bug caught: a hold laid on its side whose two bays are one, or that leaves a container
    /// nobody can open.
    #[test]
    fn the_two_sides_of_a_hold_open_all_its_containers_however_it_is_turned() {
        for toward in super::super::FACES {
            let ship = freighter(toward);
            let mut opened = std::collections::BTreeSet::new();
            for (cell, block) in ship.blocks() {
                if block.id == BlockId::VehicleCore {
                    continue;
                }
                let first = opened_at(&ship.grid, cell).expect("a hold opens by any cell");
                let (a, b) = crate::world::large_chest(&ship.grid, first).expect("two of them");
                assert_eq!(first, a);
                opened.extend([a, b].map(|cell| cell.to_array()));
            }
            let stores: Vec<_> = stores(&ship).iter().map(|cell| cell.to_array()).collect();
            assert_eq!(opened.into_iter().collect::<Vec<_>>(), stores, "{toward}");
        }
    }

    /// The bug caught: a ship cut in two whose hold goes away empty.
    #[test]
    fn a_hold_cut_off_takes_its_items_along() {
        let stone = BlockData::new(BlockId::Stone, BlockDirection::Front);
        let chest = BlockData::new(BlockId::Chest, BlockDirection::Front);
        let mut ship = Vehicle::from_blocks(
            (0..5)
                .map(|x| (IVec3::new(x, 0, 0), stone))
                .chain([(IVec3::new(5, 0, 0), chest)]),
            VehiclePose::default(),
        );
        *contents_mut(&mut ship.grid, IVec3::new(5, 0, 0)).unwrap() = stones(7);
        ship.set_block(IVec3::new(3, 0, 0), None).unwrap();
        let cut = ship.split_off();
        assert_eq!(cut.len(), 1);
        assert_eq!(cut[0].grid.container(IVec3::new(5, 0, 0)), Some(&stones(7)));
        assert!(contents(&ship.grid).is_empty() && ship.take_spilled().is_empty());
    }

    /// The bug caught: a furnace aboard opened as one of the world's, or whose items are lost
    /// when the vehicle is cut in two or breaks.
    #[test]
    fn a_furnace_aboard_is_filled_by_hand_and_keeps_its_items() {
        use crate::messages::PlayerFrameInput;
        use crate::players::{
            blocks::CallerType,
            inventory::{simulate_inventory_actions, InventoryAction, FURNACE_FUEL_SLOT},
            Player,
        };
        let stone = BlockData::new(BlockId::Stone, BlockDirection::Front);
        let furnace = BlockData::new(BlockId::Furnace, BlockDirection::Front);
        let at = IVec3::new(5, 0, 0);
        let mut ship = Vehicle::from_blocks(
            (0..5)
                .map(|x| (IVec3::new(x, 0, 0), stone))
                .chain([(at, furnace)]),
            VehiclePose::default(),
        );
        assert_eq!(opened_at(&ship.grid, at), Some(at));
        ship.grid.insert_furnace(at, Furnace::default());
        let mut world = ChunkMap::default();
        world.vehicles_mut().insert(VehicleId(1), ship);

        let coal = ItemStack {
            item_id: ItemId::Coal,
            item_type: ItemId::Coal.get_default_type(),
            nb: 3,
        };
        let mut player = Player {
            position: at.as_vec3() + Vec3::new(0.5, 1.0, 1.5),
            ..Default::default()
        };
        player.inventory.floating = Some(coal);
        let input = PlayerFrameInput {
            inventory_actions: vec![
                InventoryAction::OpenHold(VehicleId(1), at),
                InventoryAction::LeftClickSlot(FURNACE_FUEL_SLOT),
            ],
            ..Default::default()
        };
        simulate_inventory_actions(&mut player, &mut world, &input, CallerType::Server);
        assert_eq!(player.inventory.open_furnace, Some(at));
        assert_eq!(player.inventory.floating, None);
        let ship = world.vehicles_mut().get_mut(VehicleId(1)).unwrap();
        assert_eq!(ship.grid.furnace(at).unwrap().fuel, Some(coal));

        ship.set_block(IVec3::new(3, 0, 0), None).unwrap();
        let mut cut = ship.split_off();
        assert_eq!(cut[0].grid.furnace(at).unwrap().fuel, Some(coal));
        // broken alone, or burst with others in a crash
        let mut crashed = cut[0].clone();
        cut[0].set_block(at, None).unwrap();
        crashed.take_out(&[at]);
        for broken in [&mut cut[0], &mut crashed] {
            let spilled = broken.take_spilled();
            assert_eq!(spilled.len(), 1);
            assert_eq!(spilled[0].1.stacks().collect::<Vec<_>>(), [coal]);
        }
    }

    /// The bug caught: a hold broken, and its items with it.
    #[test]
    fn what_a_hold_carries_weighs_and_comes_out_when_it_breaks() {
        let mut ship = freighter(IVec3::Y);
        let empty = ship.mass().mass;
        let bay = stores(&ship)[1];
        *contents_mut(&mut ship.grid, bay).unwrap() = stones(64);
        ship.weigh_cargo();
        assert!(ship.mass().mass > empty);
        assert!(stowed(&ship) > Some(0));

        let frame = IVec3::new(2, 3, 2);
        ship.set_block(frame, None).unwrap();
        let spilled = ship.take_spilled();
        assert_eq!(spilled, [(bay, stones(64))]);
        assert!(ship.mass().mass < empty);
    }
}
