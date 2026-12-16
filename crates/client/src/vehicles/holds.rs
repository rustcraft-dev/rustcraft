//! The holds of the vehicles as drawn (`shared::vehicles::holds`): the water of the world is not
//! drawn in them. A boat floats over the world's water, which fills the cells its hull takes; in
//! its hold, under the waterline, that water would show, as if it flooded it. The chunk shader
//! drops the faces of the liquids inside the boxes of the holds nearest the camera
//! (`HeldLights::holds` in `chunk.wgsl`), as the vehicles are posed.

use bevy::math::Affine3A;
use bevy::prelude::*;
use shared::vehicles::VehiclePose;

use crate::portal::PortalCamera;
use crate::world::ClientWorldMap;

/// How many holds the shader keeps the water out of: those nearest the camera. Keep it in sync
/// with `MAX_HOLDS` in `chunk.wgsl`.
pub const MAX_HOLDS: usize = 8;

/// A hold as the shader reads it: the three rows of the turn and the move that take a point of
/// the world into the grid of its vehicle, then the lowest and the highest corner of its box, in
/// the grid.
pub type DryHold = [Vec4; 5];

/// The holds of the vehicles near the camera, the nearest first: no water is drawn in them.
#[derive(Resource, Default, Debug, PartialEq)]
pub struct DryHolds(pub Vec<DryHold>);

/// The shader's form of the box from `lo` to `hi` (corners of cells, in the grid) of a vehicle
/// posed at `pose`.
fn dry_hold(pose: &VehiclePose, lo: Vec3, hi: Vec3) -> DryHold {
    let to_world = Affine3A::from_rotation_translation(pose.rotation, pose.translation);
    let to_local = Mat4::from(to_world.inverse());
    let rows = [0, 1, 2].map(|row| to_local.row(row));
    [rows[0], rows[1], rows[2], lo.extend(0.0), hi.extend(0.0)]
}

/// Finds the holds of the vehicles, as they are posed, the nearest the camera first.
pub fn find_dry_holds(
    world: Res<ClientWorldMap>,
    cameras: Query<&GlobalTransform, (With<Camera3d>, Without<PortalCamera>)>,
    mut holds: ResMut<DryHolds>,
) {
    let eye = cameras
        .iter()
        .next()
        .map_or(Vec3::ZERO, GlobalTransform::translation);
    let mut found: Vec<(f32, DryHold)> = Vec::new();
    for (_, vehicle) in world.blocks.vehicles().iter() {
        for (lo, hi) in vehicle.holds().boxes() {
            // with the cells of the hull around it, but for its deck: the water that fills them
            // shows through the seams of the planking
            let (lo, hi) = (
                (*lo - IVec3::ONE).as_vec3(),
                (*hi + IVec3::new(2, 1, 2)).as_vec3(),
            );
            let away = vehicle.pose.to_world((lo + hi) / 2.0).distance_squared(eye);
            found.push((away, dry_hold(&vehicle.pose, lo, hi)));
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    let now: Vec<DryHold> = found
        .into_iter()
        .take(MAX_HOLDS)
        .map(|(_, hold)| hold)
        .collect();
    if holds.0 != now {
        holds.0 = now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the shader does: the point `at` of the world, in the grid, inside the box or not.
    fn holds(hold: &DryHold, at: Vec3) -> bool {
        let at = at.extend(1.0);
        let local = Vec3::new(hold[0].dot(at), hold[1].dot(at), hold[2].dot(at));
        local.cmpge(hold[3].truncate()).all() && local.cmplt(hold[4].truncate()).all()
    }

    /// The bug caught: the water kept out of the wrong place of a vehicle turned and moved, as
    /// the box was taken the wrong way round, from the grid into the world.
    #[test]
    fn a_hold_turned_with_its_vehicle_keeps_the_water_out_of_its_box_only() {
        let pose = VehiclePose {
            translation: Vec3::new(10.0, 60.0, -4.0),
            rotation: Quat::from_rotation_y(0.7) * Quat::from_rotation_x(0.2),
        };
        let (lo, hi) = (Vec3::new(-1.0, -3.0, 0.0), Vec3::new(2.0, -1.0, 6.0));
        let hold = dry_hold(&pose, lo, hi);
        let inside = pose.to_world(Vec3::new(0.5, -2.0, 3.0));
        assert!(holds(&hold, inside));
        for outside in [
            Vec3::new(2.5, -2.0, 3.0),
            Vec3::new(0.5, -0.5, 3.0),
            Vec3::new(0.5, -2.0, -0.5),
        ] {
            assert!(!holds(&hold, pose.to_world(outside)), "{outside}");
        }
    }
}
