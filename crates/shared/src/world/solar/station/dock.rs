//! The cargo docks of the thread (`docs/rfcs/orbital-stations.md`, 11, L9): a `thread_dock`
//! laid against an anchor is a chest of two parts. What is put in its first two rows, the part
//! to send, goes along the thread into the last row, the part received, of a dock against the
//! anchor at its other end: never sent back from there, and held where no dock there has room.
//! The server ships it (`server::world::stations::docks`), at most `DOCK_ITEMS_PER_SECOND`
//! items a second each way.

use std::ops::Range;

use bevy::math::IVec3;

use crate::world::logistics::{add_to, room_in};
use crate::world::{BlockId, ChunkMap};

/// The name of the dock's block in the pack `space`.
pub const DOCK: &str = "thread_dock";
/// The slots of a dock whose items go along the thread: its first two rows.
pub const SEND_SLOTS: Range<usize> = 0..18;
/// The slots of a dock the items of the other end come into: its last row.
pub const RECEIVED_SLOTS: Range<usize> = 18..27;
/// The most items a thread carries each way in a second.
pub const DOCK_ITEMS_PER_SECOND: u32 = 64;

/// The six cells touching a cell, in the order the docks around an anchor are taken in.
const SIDES: [IVec3; 6] = [
    IVec3::Y,
    IVec3::NEG_Y,
    IVec3::X,
    IVec3::NEG_X,
    IVec3::Z,
    IVec3::NEG_Z,
];

/// Whether `id` is the block of a dock.
pub fn is_dock(id: BlockId) -> bool {
    id.name() == Some(DOCK)
}

/// The cells of the docks laid against the anchor at `anchor`, where their chunks are loaded.
pub fn docks_at(chunks: &ChunkMap, anchor: IVec3) -> Vec<IVec3> {
    SIDES
        .iter()
        .map(|side| anchor + *side)
        .filter(|&at| {
            chunks.get_block(at).is_some_and(|block| is_dock(block.id))
                && chunks.container(at).is_some()
        })
        .collect()
}

/// The cells around the anchor at `anchor` a dock may hold: those whose chunks the server loads
/// to ship to it.
pub fn dock_cells(anchor: IVec3) -> impl Iterator<Item = IVec3> {
    SIDES.into_iter().map(move |side| anchor + side)
}

/// Moves at most `most` items from the parts to send of the docks `from` into the parts received
/// of the docks `to`, each item to the first that has room, and returns how many it moved. What
/// finds no room stays where it was.
pub fn ship(chunks: &mut ChunkMap, from: &[IVec3], to: &[IVec3], most: u32) -> u32 {
    let mut moved = 0;
    for &sender in from {
        for slot in SEND_SLOTS {
            let Some(stack) = chunks.container(sender).and_then(|held| held.slots[slot]) else {
                continue;
            };
            let mut left = stack.nb.min(most - moved);
            for &receiver in to {
                if left == 0 {
                    break;
                }
                let Some(held) = chunks.container(receiver) else {
                    continue;
                };
                let room = room_in(&held.slots[RECEIVED_SLOTS], &stack).min(left);
                if room == 0 {
                    continue;
                }
                let Some(held) = chunks.container_mut(receiver) else {
                    continue;
                };
                let mut going = Some(crate::world::ItemStack { nb: room, ..stack });
                for received in &mut held.slots[RECEIVED_SLOTS] {
                    let Some(rest) = going else { break };
                    going = add_to(received, rest);
                }
                left -= room;
                moved += room;
                if let Some(held) = chunks.container_mut(sender) {
                    let taken = &mut held.slots[slot];
                    if let Some(kept) = taken {
                        kept.nb -= room;
                        if kept.nb == 0 {
                            *taken = None;
                        }
                    }
                }
            }
            if moved == most {
                return moved;
            }
        }
    }
    moved
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{BlockData, BlockDirection, Container, ItemId, ItemStack};

    fn dirt(nb: u32) -> ItemStack {
        ItemStack {
            item_id: ItemId::Dirt,
            item_type: ItemId::Dirt.get_default_type(),
            nb,
        }
    }

    /// Two docks of the pack `space`, at the origin and far over it, and an anchor beside each.
    fn docks() -> Option<(ChunkMap, IVec3, IVec3)> {
        let dock = BlockId::from_name(DOCK)?;
        let (near, far) = (IVec3::new(1, 2, 3), IVec3::new(5, 40, 7));
        let mut chunks = ChunkMap::with_loaded_region(IVec3::ZERO, IVec3::splat(47));
        for at in [near, far] {
            chunks.set_block(at, BlockData::new(dock, BlockDirection::Front));
            chunks.insert_container(at, Container::default());
        }
        Some((chunks, near, far))
    }

    fn count(chunks: &ChunkMap, at: IVec3, slots: Range<usize>) -> u32 {
        let held = chunks.container(at).expect("a dock");
        held.slots[slots]
            .iter()
            .flatten()
            .map(|stack| stack.nb)
            .sum()
    }

    /// The bugs caught: items shipped beyond the most a second, items lost or made on the way,
    /// items that land where they would be sent back, or a full dock that takes more.
    #[test]
    fn a_dock_ships_its_part_to_send_into_the_part_received_of_the_far_one_and_holds_what_finds_no_room(
    ) {
        let (mut chunks, near, far) = docks().expect("the dock of the pack space");
        for slot in SEND_SLOTS {
            chunks.container_mut(near).unwrap().slots[slot] = Some(dirt(64));
        }
        let put = count(&chunks, near, SEND_SLOTS);
        let moved = ship(&mut chunks, &[near], &[far], DOCK_ITEMS_PER_SECOND);
        assert_eq!(moved, DOCK_ITEMS_PER_SECOND);
        assert_eq!(count(&chunks, far, RECEIVED_SLOTS), moved);
        assert_eq!(count(&chunks, far, SEND_SLOTS), 0, "nothing to send back");
        assert_eq!(count(&chunks, near, SEND_SLOTS), put - moved);
        // what arrived is never sent back
        assert_eq!(ship(&mut chunks, &[far], &[near], DOCK_ITEMS_PER_SECOND), 0);

        // a far dock whose part received is full holds the rest back where it was
        let full = RECEIVED_SLOTS.len() as u32 * 64;
        while ship(&mut chunks, &[near], &[far], DOCK_ITEMS_PER_SECOND) > 0 {}
        assert_eq!(count(&chunks, far, RECEIVED_SLOTS), full.min(put));
        assert_eq!(count(&chunks, near, SEND_SLOTS), put - full.min(put));
        assert!(put > full, "the test fills the far dock");
    }
}
