//! The stages of a rocket (`docs/rfcs/ship-modules.md`, Stages): its solid boosters, which burn
//! their own fuel from the moment they are lit to the last of it, and its decouplers, which cut
//! off what is spent. The pilot has one key for both (`next_stage`): it lights the boosters of
//! the part to be dropped next, then drops it.
//!
//! What a booster burnt is in its `PowerCell` (`work`, in steps of the physics), and whether it
//! burns in the `level` of its block (`LIT`), so that both are saved, sent and split with the
//! grid.

use std::collections::HashSet;

use bevy::math::{IVec3, Vec3};

use super::modules::{self, Module};
use serde::{Deserialize, Serialize};

use super::parts::{facing, parts_of, PartKind};
use super::{joined, Vehicle};
use crate::world::{BlockData, BlockId};

/// The bits of the `level` of a solid booster: it burns, or has burnt.
pub const LIT: u8 = 1 << 3;
pub const SPENT: u8 = 1 << 4;
/// How long a solid booster burns, in steps of the physics.
pub const BOOSTER_STEPS: u64 = 40 * crate::REALTIME_TICKS_PER_SECOND;
/// How fast a part cut off leaves the ship, in blocks a second.
const PARTING_SPEED: f32 = 3.5;

/// What the key of the stages did.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Staged {
    /// Solid boosters were lit.
    Lit,
    /// A part was cut off.
    Dropped,
    /// There is nothing left to light or to drop.
    Nothing,
}

/// Whether `block` is a solid booster that burns.
pub fn is_lit(block: &BlockData) -> bool {
    block.id == BlockId::SolidBooster && block.level & LIT != 0 && !modules::is_faulty(block)
}

/// Changes the `level` of the booster at `cell`, which weighs the same: its vehicle's revision
/// stays.
fn mark(vehicle: &mut Vehicle, cell: IVec3, change: impl FnOnce(u8) -> u8) {
    if let Some(mut block) = vehicle.block(cell).copied() {
        block.level = change(block.level);
        vehicle.grid.set_block(cell, block);
        vehicle.grid.take_changed_blocks();
        vehicle.grid.take_unsent_blocks();
        vehicle.touch(cell);
    }
}

/// Burns a step of the booster at `cell`. Returns whether it burnt: it goes out at the end of
/// its fuel.
pub fn burn(vehicle: &mut Vehicle, cell: IVec3) -> bool {
    let mut state = vehicle.grid.power_cell(cell).copied().unwrap_or_default();
    if state.work >= BOOSTER_STEPS {
        mark(vehicle, cell, |level| (level & !LIT) | SPENT);
        return false;
    }
    state.work += 1;
    vehicle.grid.insert_power_cell(cell, state);
    true
}

/// The cells that go when the decoupler at `at` lets go: its own, and those no face joins to the
/// cockpit any more.
fn dropped_by(blocks: &HashSet<IVec3>, cockpit: IVec3, ring: &HashSet<IVec3>) -> Vec<IVec3> {
    joined(blocks.difference(ring).copied())
        .into_iter()
        .filter(|part| !part.contains(&cockpit))
        .flatten()
        .collect()
}

/// The decouplers of `vehicle` that let go next, with their cells and the cells they drop: those
/// that drop the least, so that the boosters aside go before the stage under them.
fn next_drop(vehicle: &Vehicle) -> Option<(Vec<IVec3>, HashSet<IVec3>, HashSet<IVec3>)> {
    let cockpit = vehicle
        .blocks()
        .find(|(_, block)| PartKind::of(block.id) == Some(PartKind::Helm))?
        .0;
    let blocks: HashSet<IVec3> = vehicle.blocks().map(|(cell, _)| cell).collect();
    let mut drops: Vec<(IVec3, HashSet<IVec3>, Vec<IVec3>)> = Vec::new();
    for (at, block) in vehicle.blocks() {
        if PartKind::of(block.id) != Some(PartKind::Decoupler) {
            continue;
        }
        let module = Module::of(block.id)?;
        let ring: HashSet<IVec3> = module.cells_at(at, &block).into_iter().collect();
        let dropped = dropped_by(&blocks, cockpit, &ring);
        drops.push((at, ring, dropped));
    }
    let least = drops.iter().map(|(_, _, dropped)| dropped.len()).min()?;
    let mut cores = Vec::new();
    let mut rings = HashSet::new();
    let mut cells = HashSet::new();
    for (at, ring, dropped) in drops {
        if dropped.len() == least {
            cores.push(at);
            rings.extend(ring);
            cells.extend(dropped);
        }
    }
    Some((cores, rings, cells))
}

/// Lights the boosters of the part `vehicle` drops next, or drops it if they are lit already:
/// the parts cut off are returned, each a vehicle that leaves the ship, with what the key did.
pub fn next_stage(vehicle: &mut Vehicle) -> (Staged, Vec<Vehicle>) {
    let drop = next_drop(vehicle);
    let ready: Vec<IVec3> = vehicle
        .blocks()
        .filter(|(cell, block)| {
            block.id == BlockId::SolidBooster
                && block.level & (LIT | SPENT) == 0
                && !modules::is_faulty(block)
                && drop
                    .as_ref()
                    .is_none_or(|(_, _, cells)| cells.contains(cell))
        })
        .map(|(cell, _)| cell)
        .collect();
    if !ready.is_empty() {
        for cell in ready {
            mark(vehicle, cell, |level| level | LIT);
        }
        // the anchor of its feet holds no longer
        if vehicle.gear_held {
            vehicle.anchored = false;
            vehicle.gear_held = false;
        }
        return (Staged::Lit, Vec::new());
    }
    let Some((cores, rings, _)) = drop else {
        return (Staged::Nothing, Vec::new());
    };
    let before = vehicle.centre_of_mass();
    let ways: Vec<(Vec3, Vec3)> = cores
        .iter()
        .filter_map(|&at| {
            let out = facing(vehicle.block(at)?).as_vec3();
            Some((
                vehicle.pose.to_world(at.as_vec3() + Vec3::splat(0.5)),
                vehicle.pose.dir_to_world(out),
            ))
        })
        .collect();
    for cell in rings {
        vehicle.grid.remove_block(cell);
    }
    vehicle.take_in_edits();
    let mut cut = vehicle.split_off();
    for part in &mut cut {
        // a booster still burning would push itself back into the ship
        let boosters: Vec<IVec3> = part
            .blocks()
            .filter(|(_, block)| is_lit(block))
            .map(|(cell, _)| cell)
            .collect();
        for cell in boosters {
            mark(part, cell, |level| (level & !LIT) | SPENT);
        }
        let at = part.centre_of_mass();
        let nearest = ways
            .iter()
            .min_by(|a, b| a.0.distance(at).total_cmp(&b.0.distance(at)));
        let Some((_, way)) = nearest else {
            continue;
        };
        // along the ring that held it, away from the ship
        let away = way * (at - before).dot(*way).signum();
        part.velocity += away * PARTING_SPEED;
    }
    (Staged::Dropped, cut)
}

/// How many times the key of the stages still does something, at most: the boosters to light and
/// the parts to drop.
pub fn stages_left(vehicle: &Vehicle) -> usize {
    let found = parts_of(vehicle.blocks());
    let count = |kind: PartKind| found.iter().filter(|part| part.kind == kind).count();
    let unlit = found
        .iter()
        .filter(|part| part.kind == PartKind::Booster)
        .filter_map(|part| vehicle.block(part.cell))
        .any(|block| block.level & (LIT | SPENT) == 0);
    count(PartKind::Decoupler) + usize::from(unlit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vehicles::parts::{facing_block, is_cockpit};
    use crate::vehicles::VehiclePose;

    /// A capsule on a tank, on a decoupler, on a tank with an engine, and a booster hung from
    /// each side of the lower tank.
    fn rocket() -> Vehicle {
        let up = IVec3::Y;
        let blocks = [
            (IVec3::new(0, 0, 0), facing_block(BlockId::Capsule, up)),
            (
                IVec3::new(0, -1, 0),
                facing_block(BlockId::TankSection, -up),
            ),
            (IVec3::new(0, -5, 0), facing_block(BlockId::Decoupler, -up)),
            (
                IVec3::new(0, -6, 0),
                facing_block(BlockId::TankSection, -up),
            ),
            (
                IVec3::new(0, -10, 0),
                facing_block(BlockId::TankSection, -up),
            ),
            (
                IVec3::new(0, -14, 0),
                facing_block(BlockId::HeavyEngine, -up),
            ),
            (
                IVec3::new(3, -9, 0),
                facing_block(BlockId::SlimDecoupler, IVec3::X),
            ),
            (
                IVec3::new(-3, -9, 0),
                facing_block(BlockId::SlimDecoupler, IVec3::NEG_X),
            ),
            (
                IVec3::new(5, -5, 0),
                facing_block(BlockId::SolidBooster, -up),
            ),
            (
                IVec3::new(-5, -5, 0),
                facing_block(BlockId::SolidBooster, -up),
            ),
        ];
        Vehicle::from_blocks(blocks, VehiclePose::default())
    }

    /// The bug caught: a key that drops the stage under the boosters first, or the ship's pilot
    /// with a part cut off, or that loses ergol or blocks as it cuts.
    #[test]
    fn a_rocket_lights_its_boosters_drops_them_then_its_stage_and_keeps_its_capsule() {
        let mut ship = rocket();
        assert!(ship.clone().split_off().is_empty(), "it holds together");
        let whole = ship.len();
        ship.set_ergol(f32::INFINITY);
        let ergol = ship.ergol();
        assert_eq!(next_stage(&mut ship).0, Staged::Lit);
        assert_eq!(ship.blocks().filter(|(_, block)| is_lit(block)).count(), 2);
        let (did, boosters) = next_stage(&mut ship);
        assert_eq!((did, boosters.len()), (Staged::Dropped, 2));
        for booster in &boosters {
            assert!(booster.blocks().all(|(_, block)| !is_cockpit(block.id)));
            assert!(!booster.blocks().any(|(_, block)| is_lit(&block)));
            // each goes aside, on its own
            let side = booster.centre_of_mass().x - ship.centre_of_mass().x;
            assert!(booster.velocity.x * side > 0.0);
        }
        let (did, stage) = next_stage(&mut ship);
        assert_eq!((did, stage.len()), (Staged::Dropped, 1));
        assert!(stage[0].velocity.y < 0.0);
        assert!(ship.blocks().any(|(_, block)| is_cockpit(block.id)));
        let cut: usize = boosters.iter().chain(&stage).map(Vehicle::len).sum();
        assert!(ship.len() + cut < whole, "the rings went");
        assert!((ship.ergol() + stage[0].ergol() - ergol).abs() < 1.0);
        assert_eq!(next_stage(&mut ship).0, Staged::Nothing);
    }

    /// The bug caught: only some of the blocks a pilot flies from known as the part to keep.
    #[test]
    fn a_ship_drops_its_stage_from_any_of_the_helms() {
        let helms = BlockId::ENGINE
            .into_iter()
            .filter(|id| PartKind::of(*id) == Some(PartKind::Helm));
        for helm in helms {
            let core = facing_block(helm, IVec3::NEG_Z);
            let cells = Module::of(helm).map_or(vec![IVec3::ZERO], |module| {
                module.cells_at(IVec3::ZERO, &core)
            });
            let under = *cells.iter().min_by_key(|cell| cell.y).unwrap();
            let plank = facing_block(BlockId::OakPlanks, IVec3::NEG_Z);
            let ring = facing_block(BlockId::SlimDecoupler, IVec3::NEG_Y);
            let blocks = [
                (IVec3::ZERO, core),
                (under - IVec3::Y, plank),
                (under - IVec3::Y * 2, ring),
                (under - IVec3::Y * 3, plank),
            ];
            let mut ship = Vehicle::from_blocks(blocks, VehiclePose::default());
            assert!(ship.clone().split_off().is_empty(), "{helm:?}");
            let (did, dropped) = next_stage(&mut ship);
            assert_eq!((did, dropped.len()), (Staged::Dropped, 1), "{helm:?}");
            assert_eq!(ship.block(IVec3::ZERO).map(|block| block.id), Some(helm));
        }
    }

    #[test]
    fn a_booster_burns_once_and_never_again() {
        let mut ship = rocket();
        next_stage(&mut ship);
        let (cell, _) = ship.blocks().find(|(_, block)| is_lit(block)).unwrap();
        let mut steps = 0;
        while burn(&mut ship, cell) {
            steps += 1;
        }
        assert_eq!(steps, BOOSTER_STEPS);
        assert!(!is_lit(ship.block(cell).unwrap()));
    }
}
