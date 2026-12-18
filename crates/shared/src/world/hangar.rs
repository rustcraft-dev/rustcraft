//! Hangar doors (`docs/rfcs/orbital-stations.md`, 9, L6). Panels joined by their faces make one
//! door: a signal received by any of them retracts them all (`BlockId::HangarPanelOpen`: no
//! collision, the air goes through), and they come back once no panel receives one, unless a
//! player or a vehicle stands where a panel would close: the door then waits until it is clear.
//! The signal moves them (`signal::SignalSim`); here are the door a panel is of and whether it
//! may close.

use std::collections::{HashSet, VecDeque};

use bevy::math::{IVec3, Vec3};

use super::signal::{power_at, SIDES};
use super::{BlockHitbox, BlockId, ChunkMap};

/// The most panels of a door: a flood that reaches more moves nothing.
pub const MAX_DOOR: usize = 1024;
/// The server ticks a door that cannot close waits before it looks again.
pub const CLOSE_RETRY_TICKS: u64 = 10;

/// Whether `id` is a hangar panel, out or retracted.
pub fn is_panel(id: BlockId) -> bool {
    matches!(id, BlockId::HangarPanel | BlockId::HangarPanelOpen)
}

/// A door: its panels, the first one first, with whether each receives the signal.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Door {
    pub panels: Vec<(IVec3, bool)>,
}

impl Door {
    /// Whether any of its panels receives the signal: then it is open.
    pub fn powered(&self) -> bool {
        self.panels.iter().any(|&(_, powered)| powered)
    }
}

/// The door of the panel at `start`: the panels joined to it by their faces, and itself. None
/// when it is not a panel, or when they are more than `MAX_DOOR` or reach a chunk not loaded:
/// such a door does not move.
pub fn door(world: &ChunkMap, start: IVec3) -> Option<Door> {
    let start = world.place_of(start);
    let panel = |pos: IVec3| world.get_block(pos).is_some_and(|b| is_panel(b.id));
    if !panel(start) {
        return None;
    }
    let mut seen = HashSet::from([start]);
    let mut queue = VecDeque::from([start]);
    let mut panels = Vec::new();
    while let Some(cell) = queue.pop_front() {
        panels.push((cell, power_at(world, cell) > 0));
        if panels.len() > MAX_DOOR {
            return None;
        }
        for step in SIDES {
            let next = world.place_of(cell + step);
            if seen.contains(&next) {
                continue;
            }
            if !world.is_chunk_loaded(super::global_block_to_chunk_pos(&next)) {
                return None;
            }
            if panel(next) {
                seen.insert(next);
                queue.push_back(next);
            }
        }
    }
    Some(Door { panels })
}

/// Whether one of the boxes `bodies` (`(min, max)`, the players), or a block of a vehicle that
/// collides, is in one of `cells`: a panel closing there would shut it in.
pub fn blocked(world: &ChunkMap, cells: &[IVec3], bodies: &[(Vec3, Vec3)]) -> bool {
    // a body only touching a face is not in the cell
    const SKIN: f32 = 0.01;
    let overlaps = |cell: IVec3, (min, max): (Vec3, Vec3)| {
        let (lo, hi) = (cell.as_vec3(), cell.as_vec3() + Vec3::ONE);
        min.cmplt(hi - SKIN).all() && max.cmpgt(lo + SKIN).all()
    };
    if cells
        .iter()
        .any(|&cell| bodies.iter().any(|&body| overlaps(cell, body)))
    {
        return true;
    }
    for (_, vehicle) in world.vehicles().iter() {
        let Some(bounds) = vehicle.world_box() else {
            continue;
        };
        for &cell in cells.iter().filter(|&&cell| overlaps(cell, bounds)) {
            // the middle of the cell and its corners, a little inside
            let middle = cell.as_vec3() + Vec3::splat(0.5);
            let points = (0..8).map(|i| {
                let corner = Vec3::new(
                    if i & 1 == 0 { -0.4 } else { 0.4 },
                    if i & 2 == 0 { -0.4 } else { 0.4 },
                    if i & 4 == 0 { -0.4 } else { 0.4 },
                );
                middle + corner
            });
            let solid = std::iter::once(middle).chain(points).any(|at| {
                let local = vehicle.pose.to_local(at).floor().as_ivec3();
                vehicle
                    .block(local)
                    .is_some_and(|block| block.get_hitbox() != BlockHitbox::None)
            });
            if solid {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::rooms::fill;
    use crate::world::signal::{state, SignalContext, SignalSim};
    use crate::world::{BlockData, BlockDirection};

    const MIN: IVec3 = IVec3::new(0, 0, 0);
    const MAX: IVec3 = IVec3::new(8, 5, 8);
    const INSIDE: IVec3 = IVec3::new(4, 2, 4);
    /// Where the lever stands, outside, on the floor beside the door.
    const LEVER: IVec3 = IVec3::new(9, 1, 4);

    fn put(world: &mut ChunkMap, pos: IVec3, id: BlockId) {
        world.set_block(pos, BlockData::new(id, BlockDirection::Front));
    }

    /// A hollow box of stone whose east wall has a door of 3 by 3 panels, with a lever off on
    /// the floor outside it, beside its middle row.
    fn hangar() -> (ChunkMap, SignalSim) {
        let mut world = ChunkMap::with_loaded_region(IVec3::splat(-32), IVec3::splat(32));
        for x in MIN.x..=MAX.x {
            for y in MIN.y..=MAX.y {
                for z in MIN.z..=MAX.z {
                    let pos = IVec3::new(x, y, z);
                    if pos.cmpeq(MIN).any() || pos.cmpeq(MAX).any() {
                        put(&mut world, pos, BlockId::Stone);
                    }
                }
            }
        }
        for pos in panels() {
            put(&mut world, pos, BlockId::HangarPanel);
        }
        put(&mut world, LEVER - IVec3::Y, BlockId::Stone);
        put(&mut world, LEVER, BlockId::Lever);
        world.take_changed_blocks();
        (world, SignalSim::default())
    }

    fn panels() -> impl Iterator<Item = IVec3> {
        (1..=3).flat_map(|y| (3..=5).map(move |z| IVec3::new(MAX.x, y, z)))
    }

    fn pull(world: &mut ChunkMap, sim: &mut SignalSim, on: bool) {
        let level = if on { state::ON } else { 0 };
        world.set_block(
            LEVER,
            BlockData {
                level,
                ..BlockData::new(BlockId::Lever, BlockDirection::Front)
            },
        );
        sim.notify(world, LEVER);
    }

    /// Ticks of the signal, the blocks each changed notified as the server does.
    fn run(world: &mut ChunkMap, sim: &mut SignalSim, context: &SignalContext, ticks: u64) {
        for _ in 0..ticks {
            let changed: Vec<IVec3> = world.take_changed_blocks().into_iter().collect();
            for pos in changed {
                sim.notify(world, pos);
            }
            sim.step(world, context);
        }
    }

    fn ids(world: &ChunkMap) -> Vec<BlockId> {
        panels()
            .map(|pos| world.get_block(pos).unwrap().id)
            .collect()
    }

    #[test]
    fn a_signal_on_one_panel_retracts_its_whole_door_and_opens_the_room() {
        let (mut world, mut sim) = hangar();
        let calm = SignalContext::default();
        run(&mut world, &mut sim, &calm, 4);
        assert!(fill(&world, INSIDE).sealed, "shut, the door seals");

        // the lever touches the middle panel of one side only
        pull(&mut world, &mut sim, true);
        run(&mut world, &mut sim, &calm, 4);
        assert!(
            ids(&world).iter().all(|&id| id == BlockId::HangarPanelOpen),
            "{:?}",
            ids(&world)
        );
        assert!(!fill(&world, INSIDE).sealed, "retracted, the air goes out");
        assert!(world.get_block(LEVER).is_some(), "the lever stays");

        pull(&mut world, &mut sim, false);
        run(&mut world, &mut sim, &calm, 4);
        assert!(ids(&world).iter().all(|&id| id == BlockId::HangarPanel));
        assert!(fill(&world, INSIDE).sealed);
    }

    #[test]
    fn a_door_does_not_close_on_a_player_and_closes_once_the_way_is_clear() {
        let (mut world, mut sim) = hangar();
        let calm = SignalContext::default();
        pull(&mut world, &mut sim, true);
        run(&mut world, &mut sim, &calm, 4);
        assert!(ids(&world).iter().all(|&id| id == BlockId::HangarPanelOpen));

        // a player standing in the doorway, in its lowest row
        let feet = Vec3::new(MAX.x as f32 + 0.5, 1.0, 4.5);
        let standing = SignalContext {
            bodies: vec![(
                feet - Vec3::new(0.3, 0.0, 0.3),
                feet + Vec3::new(0.3, 1.8, 0.3),
            )],
            ..Default::default()
        };
        pull(&mut world, &mut sim, false);
        run(&mut world, &mut sim, &standing, 4 * CLOSE_RETRY_TICKS);
        assert!(
            ids(&world).iter().all(|&id| id == BlockId::HangarPanelOpen),
            "no panel closes while the player stands in the door"
        );

        // gone, the door closes within a wait
        run(&mut world, &mut sim, &calm, CLOSE_RETRY_TICKS + 2);
        assert!(ids(&world).iter().all(|&id| id == BlockId::HangarPanel));
    }
}
