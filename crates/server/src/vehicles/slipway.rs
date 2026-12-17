//! The slipways (`docs/rfcs/ship-modules.md`, Harbour): greased timber ways down into the water.
//! The physics makes them slippery (`physics::terrain_colliders`: no friction against a hull) and
//! pushes a boat that rests on them along their direction as a slope would (`slide`), so that it
//! slides off into the water. A ship gantry at the head of one (`head_of`) builds boats on it, and
//! lets them go once built: they slide down (`gantry`).

use bevy::math::{IVec3, Vec3};
use shared::vehicles::{gravity_at, Vehicle, VehiclePose};
use shared::world::{BlockId, ChunkMap};

/// How hard a slipway pushes a boat that rests all on it, as a share of its weight: as a slope
/// of about seven degrees would, with no friction.
const SLOPE: f32 = 0.12;
/// How far under the bottom of a hull a slipway still carries it, in blocks.
const CARRIES: f32 = 0.6;

/// The direction a boat slides on the slipway at `cell`, if there is one: along its
/// `BlockDirection`, flat.
fn way_at(chunks: &ChunkMap, cell: IVec3) -> Option<Vec3> {
    let block = chunks.get_block(cell)?;
    (block.id == BlockId::Slipway).then(|| block.direction.offset().as_vec3())
}

/// The slipway the bottom of a hull at the world point `foot` rests on, and the way it slides.
fn under(chunks: &ChunkMap, foot: Vec3) -> Option<Vec3> {
    way_at(chunks, (foot - Vec3::Y * CARRIES).floor().as_ivec3())
}

/// The push of the slipways under `vehicle`, at `pose` and of `mass`, its centre of mass at
/// `centre`: along their way, as much as the share of the bottom of its hull that rests on them.
/// Zero off a slipway.
pub fn slide(
    vehicle: &Vehicle,
    chunks: &ChunkMap,
    pose: VehiclePose,
    centre: Vec3,
    mass: f32,
) -> Vec3 {
    let Some((lo, hi)) = vehicle.bounds() else {
        return Vec3::ZERO;
    };
    // first a look at the corners and the middle of its bottom, which most often find none
    let (lo, hi) = (lo.as_vec3(), (hi + IVec3::ONE).as_vec3());
    let corners = [
        Vec3::new(lo.x, lo.y, lo.z),
        Vec3::new(hi.x, lo.y, lo.z),
        Vec3::new(lo.x, lo.y, hi.z),
        Vec3::new(hi.x, lo.y, hi.z),
        Vec3::new((lo.x + hi.x) / 2.0, lo.y, (lo.z + hi.z) / 2.0),
    ];
    let inset = |at: Vec3| at.clamp(lo + 0.5, hi - 0.5).with_y(lo.y);
    if !corners
        .iter()
        .any(|corner| under(chunks, pose.to_world(inset(*corner))).is_some())
    {
        return Vec3::ZERO;
    }
    // then each cell of the bottom of the hull: those with no block under them
    let mut bottom = 0.0;
    let mut way = Vec3::ZERO;
    for (cell, _) in vehicle.blocks() {
        if vehicle.block(cell - IVec3::Y).is_some() {
            continue;
        }
        bottom += 1.0;
        let foot = pose.to_world(cell.as_vec3() + Vec3::new(0.5, 0.0, 0.5));
        if let Some(down) = under(chunks, foot) {
            way += down;
        }
    }
    if bottom == 0.0 {
        return Vec3::ZERO;
    }
    let g = gravity_at(chunks, centre).length();
    way / bottom * mass * g * SLOPE
}

/// The way down the slipway at whose head the gantry at `gantry` stands: a slipway beside it, or
/// beside and a block under it, that runs away from it. None for a gantry by no slipway.
pub fn head_of(chunks: &ChunkMap, gantry: IVec3) -> Option<IVec3> {
    let sides = [IVec3::NEG_Z, IVec3::X, IVec3::Z, IVec3::NEG_X];
    sides.into_iter().find(|side| {
        [gantry + *side, gantry + *side - IVec3::Y]
            .into_iter()
            .any(|cell| way_at(chunks, cell) == Some(side.as_vec3()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::world::{BlockData, BlockDirection};

    fn slipway(chunks: &mut ChunkMap, cell: IVec3, direction: BlockDirection) {
        chunks.set_block(cell, BlockData::new(BlockId::Slipway, direction));
    }

    /// The bug caught: a gantry by a slipway that builds off it, or one taken for the head of a
    /// slipway that runs toward it or past it.
    #[test]
    fn a_gantry_heads_the_slipway_that_runs_away_from_it() {
        let mut chunks = ChunkMap::with_loaded_region(IVec3::splat(-16), IVec3::splat(15));
        let gantry = IVec3::new(0, 1, 0);
        assert_eq!(head_of(&chunks, gantry), None);
        // beside it a block lower, running toward it: not its slipway
        slipway(&mut chunks, IVec3::new(1, 0, 0), BlockDirection::Left);
        assert_eq!(head_of(&chunks, gantry), None);
        // running away from it
        slipway(&mut chunks, IVec3::new(1, 0, 0), BlockDirection::Right);
        assert_eq!(head_of(&chunks, gantry), Some(IVec3::X));
    }

    /// Where the motorboat is after twenty seconds left at rest on a stone ground whose strip
    /// `x` from 0 to 30 is of `strip`, heading east, down to a basin of water past it.
    fn left_on(strip: BlockData) -> (Vec3, Vec3, Vec3) {
        use crate::vehicles::command::PREFABS;
        use crate::vehicles::physics::{step, VehiclePhysics};
        use shared::vehicles::blueprint::Blueprint;
        use shared::vehicles::{Vehicle, VehicleId};
        let mut chunks =
            ChunkMap::with_loaded_region(IVec3::new(-64, -24, -64), IVec3::new(63, 47, 63));
        chunks.fill_box(
            IVec3::new(-64, -12, -64),
            IVec3::new(63, -1, 63),
            BlockId::Stone,
        );
        for x in 0..=30 {
            for z in -10..=10 {
                chunks.set_block(IVec3::new(x, -1, z), strip);
            }
        }
        chunks.fill_box(
            IVec3::new(31, -6, -64),
            IVec3::new(63, -1, 63),
            BlockId::Water,
        );
        chunks.take_changed_blocks();
        let (_, text) = PREFABS
            .iter()
            .find(|(name, _)| *name == "motorboat")
            .unwrap();
        let blocks = Blueprint::parse(text).unwrap().blocks().unwrap();
        let mut boat = Vehicle::from_blocks(blocks, VehiclePose::default());
        let (lo, hi) = boat.world_box().unwrap();
        boat.pose.translation =
            Vec3::new(8.0, 0.0, 0.0) - Vec3::new((lo.x + hi.x) / 2.0, lo.y, (lo.z + hi.z) / 2.0);
        chunks.vehicles_mut().insert(VehicleId(1), boat);
        let from = chunks
            .vehicles()
            .get(VehicleId(1))
            .unwrap()
            .centre_of_mass();
        let mut physics = VehiclePhysics::default();
        for tick in 0..1200 {
            step(&mut physics, &mut chunks, tick);
        }
        let (lo, hi) = chunks
            .vehicles()
            .get(VehicleId(1))
            .unwrap()
            .world_box()
            .unwrap();
        (from, lo, hi)
    }

    /// The bugs caught: a slipway that holds a boat as stone does, or one that throws it the
    /// wrong way; a boat that slides on stone.
    #[test]
    fn a_boat_on_a_slipway_slides_down_into_the_water_and_one_on_stone_stays() {
        let (from, lo, hi) = left_on(BlockData::new(BlockId::Slipway, BlockDirection::Right));
        assert!(lo.x > 30.0, "slid off its end into the water: {lo}");
        let surface = -1.0 + shared::world::liquid::surface_height(0);
        assert!(lo.y < surface && hi.y > surface, "afloat: {lo}..{hi}");
        let (from_stone, lo, hi) = left_on(BlockData::new(BlockId::Stone, BlockDirection::Front));
        let stayed = (lo + hi) / 2.0;
        assert!(
            (stayed.x - from_stone.x).abs() < 1.0,
            "on stone it stays: {stayed} from {from}"
        );
    }
}
