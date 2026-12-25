//! The pots of the sea floor (`docs/rfcs/ship-modules.md`, Trades of the sea). A crab pot used on
//! the water sinks to the bottom under it, and a buoy marks it at the surface. On the sea floor,
//! under `SEA_DEPTH` blocks of water at least, it fills slowly on its random ticks
//! (`growth::growth_tick`), its catch counted in its `level`, up to `FULL`. A player who uses its
//! buoy, or the pot itself, hauls it: its catch, of `ItemTag::Shellfish`, goes into the player's
//! inventory, and the pot, baited again, stays where it lies.

use bevy::math::IVec3;
use rand::Rng;

use crate::world::{
    stack, BlockData, BlockDirection, BlockId, ChunkMap, ItemId, ItemStack, ItemTag,
};

/// The most a pot holds before it is hauled.
pub const FULL: u8 = 6;
/// One random tick of a pot in this many adds one to its catch.
pub const FILL_ODDS: u32 = 2;
/// The cells of water a pot needs over it to fill: the sea, not a puddle.
pub const SEA_DEPTH: i32 = 3;
/// How far down a pot sinks at most, in blocks.
pub const MOST_SINK: i32 = 64;
/// The bits of a pot's `level` that count its catch (up to `FULL`); those above count its hauls,
/// so that each haul draws another catch.
const CATCH: u8 = 0b111;
const HAULS: u32 = 3;

/// The catch of the pot `block`.
pub fn catch(block: &BlockData) -> u8 {
    block.level & CATCH
}

/// Whether the cell `at` holds water, or what lies in it.
fn watery(world: &ChunkMap, at: IVec3) -> bool {
    world
        .get_block(at)
        .is_some_and(|block| block.id.is_watery())
}

/// Whether the pot at `at` lies under `SEA_DEPTH` cells of water at least.
pub fn is_at_sea(world: &ChunkMap, at: IVec3) -> bool {
    (1..=SEA_DEPTH).all(|up| watery(world, at + IVec3::Y * up))
}

/// What a random tick does to the pot `block` at `at`: one more in its catch, now and then,
/// while it lies at sea and is not full.
pub fn fill_tick(
    world: &ChunkMap,
    at: IVec3,
    block: &BlockData,
    rng: &mut impl Rng,
) -> Option<BlockData> {
    if block.id != BlockId::CrabPot || catch(block) >= FULL || !is_at_sea(world, at) {
        return None;
    }
    rng.gen_ratio(1, FILL_ODDS).then_some(BlockData {
        level: block.level + 1,
        ..*block
    })
}

/// Where a pot dropped into the water at `at` comes to rest, and where its buoy floats: the
/// lowest cell of water under `at`, on the bottom, and the top one over it. None where there is
/// not `SEA_DEPTH` of water over the bottom, or no bottom within `MOST_SINK`.
pub fn sinking(world: &ChunkMap, at: IVec3) -> Option<(IVec3, IVec3)> {
    if world.get_block(at)?.id != BlockId::Water {
        return None;
    }
    let mut top = at;
    while world
        .get_block(top + IVec3::Y)
        .is_some_and(|b| b.id == BlockId::Water)
    {
        top += IVec3::Y;
    }
    let mut bottom = at;
    for _ in 0..MOST_SINK {
        match world.get_block(bottom - IVec3::Y) {
            Some(below) if below.id == BlockId::Water => bottom -= IVec3::Y,
            Some(_) => {
                return (top.y - bottom.y >= SEA_DEPTH).then_some((bottom, top));
            }
            // the void, or a chunk not loaded
            None => return None,
        }
    }
    None
}

/// Drops a pot into the water at `at`: the pot on the bottom, its buoy at the surface. Returns
/// both cells, none where it cannot lie (`sinking`).
pub fn drop_pot(world: &mut ChunkMap, at: IVec3, facing: BlockDirection) -> Option<(IVec3, IVec3)> {
    let (pot, buoy) = sinking(world, at)?;
    world.set_block(pot, BlockData::new(BlockId::CrabPot, facing));
    world.set_block(buoy, BlockData::new(BlockId::PotBuoy, facing));
    Some((pot, buoy))
}

/// The pot a use of the cell `at` hauls: the pot itself, or the one under its buoy.
pub fn pot_of(world: &ChunkMap, at: IVec3) -> Option<IVec3> {
    match world.get_block(at)?.id {
        BlockId::CrabPot => Some(at),
        BlockId::PotBuoy => (1..)
            .map(|down| at - IVec3::Y * down)
            .take_while(|cell| watery(world, *cell))
            .find(|cell| {
                world
                    .get_block(*cell)
                    .is_some_and(|b| b.id == BlockId::CrabPot)
            }),
        _ => None,
    }
}

/// The `rank`th of the catch of the `haul`th haul of a pot at `at`: one of `ItemTag::Shellfish`,
/// the first the commonest. None while the content has no shellfish.
pub fn shellfish(at: IVec3, haul: u32, rank: u32) -> Option<ItemId> {
    let kinds = ItemTag::Shellfish.members();
    let weights: Vec<u64> = (0..kinds.len() as u64)
        .map(|i| kinds.len() as u64 - i)
        .collect();
    let total: u64 = weights.iter().sum();
    let seed = (at.x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (at.y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ (at.z as u64).wrapping_mul(0x1656_67B1_9E37_79F9)
        ^ u64::from(rank).wrapping_mul(0x27D4_EB2F_1656_67C5)
        ^ u64::from(haul).wrapping_mul(0x85EB_CA77_C2B2_AE63);
    let mut left = (seed >> 17) % total.max(1);
    for (item, weight) in kinds.iter().zip(weights) {
        if left < weight {
            return Some(*item);
        }
        left -= weight;
    }
    kinds.last().copied()
}

/// Hauls the pot used at `at` (its buoy or itself): its catch, as stacks, and the pot empty
/// again. None with no pot there.
pub fn haul(world: &mut ChunkMap, at: IVec3) -> Option<Vec<ItemStack>> {
    let pot = pot_of(world, at)?;
    let block = *world.get_block(pot)?;
    let hauls = u32::from(block.level) >> HAULS;
    let caught = catch(&block).min(FULL);
    let mut catch: Vec<ItemStack> = Vec::new();
    for rank in 0..u32::from(caught) {
        let Some(item) = shellfish(pot, hauls, rank) else {
            continue;
        };
        match catch.iter_mut().find(|stack| stack.item_id == item) {
            Some(stack) => stack.nb += 1,
            None => catch.push(stack(item, 1)),
        }
    }
    if caught > 0 {
        let level = (((hauls + 1) << HAULS) as u8) & !CATCH;
        world.set_block(pot, BlockData { level, ..block });
    }
    Some(catch)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{rngs::StdRng, SeedableRng};

    /// Stone under water `deep` blocks deep, its surface at y = 0.
    fn sea(deep: i32) -> ChunkMap {
        let mut world = ChunkMap::with_loaded_region(IVec3::splat(-16), IVec3::splat(15));
        world.fill_box(IVec3::splat(-16), IVec3::new(15, -deep, 15), BlockId::Stone);
        world.fill_box(
            IVec3::new(-16, 1 - deep, -16),
            IVec3::new(15, 0, 15),
            BlockId::Water,
        );
        world
    }

    /// Random ticks of the pot at `at`, `ticks` of them.
    fn soak(world: &mut ChunkMap, at: IVec3, ticks: u32) {
        let mut rng = StdRng::seed_from_u64(3);
        for _ in 0..ticks {
            let block = *world.get_block(at).unwrap();
            if let Some(filled) = fill_tick(world, at, &block, &mut rng) {
                world.set_block(at, filled);
            }
        }
    }

    /// The bug caught: a buoy too far over its pot to find it, once a diver had dropped the pot from
    /// deep in the water.
    #[test]
    fn a_pot_dropped_by_a_diver_over_the_deepest_sea_is_hauled_by_its_buoy() {
        let (low, high) = (IVec3::new(0, -2 * MOST_SINK, 0), IVec3::new(0, 0, 0));
        let mut world = ChunkMap::with_loaded_region(low, high);
        world.fill_box(low + IVec3::Y, high, BlockId::Water);
        world.fill_box(low, low, BlockId::Stone);
        let diver = low + IVec3::Y * MOST_SINK / 2;
        let (pot, buoy) = drop_pot(&mut world, diver, BlockDirection::Front).expect("a bottom");
        assert!(buoy.y - pot.y > MOST_SINK, "deeper than a pot sinks");
        assert_eq!(pot_of(&world, buoy), Some(pot));
    }

    /// The bugs caught: a pot that never fills, that fills past full, whose catch is not given
    /// when it is hauled, or that is not emptied by it.
    #[test]
    fn a_pot_dropped_at_sea_fills_over_time_and_is_emptied_when_hauled() {
        assert!(
            !ItemTag::Shellfish.members().is_empty(),
            "the sea has shellfish"
        );
        let mut world = sea(8);
        let (pot, buoy) =
            drop_pot(&mut world, IVec3::new(2, -1, 3), BlockDirection::Front).expect("deep enough");
        assert!(pot.y < buoy.y);
        assert_eq!(world.get_block(buoy).unwrap().id, BlockId::PotBuoy);
        // empty when dropped: a haul at once gives nothing
        assert_eq!(haul(&mut world, buoy).map(|catch| catch.len()), Some(0));
        soak(&mut world, pot, 400);
        let late = catch(world.get_block(pot).unwrap());
        assert!(late > 0 && late <= FULL, "{late}");
        let hauled = haul(&mut world, buoy).expect("the buoy hauls its pot");
        let caught: u32 = hauled.iter().map(|stack| stack.nb).sum();
        assert_eq!(caught, u32::from(late));
        assert!(hauled
            .iter()
            .all(|stack| ItemTag::Shellfish.members().contains(&stack.item_id)));
        assert_eq!(catch(world.get_block(pot).unwrap()), 0, "emptied");
        // and it fills again
        soak(&mut world, pot, 400);
        assert!(catch(world.get_block(pot).unwrap()) > 0, "baited again");
        assert_eq!(
            world.get_block(pot).unwrap().id,
            BlockId::CrabPot,
            "and still there"
        );
    }

    /// The bug caught: a pot that fills in a puddle, or one dropped where it cannot lie.
    #[test]
    fn a_pot_needs_the_sea_over_it() {
        let mut puddle = sea(2);
        assert_eq!(
            drop_pot(&mut puddle, IVec3::ZERO, BlockDirection::Front),
            None
        );
        let pot = IVec3::new(0, -1, 0);
        puddle.set_block(pot, BlockData::new(BlockId::CrabPot, BlockDirection::Front));
        soak(&mut puddle, pot, 400);
        assert_eq!(catch(puddle.get_block(pot).unwrap()), 0);
    }
}
