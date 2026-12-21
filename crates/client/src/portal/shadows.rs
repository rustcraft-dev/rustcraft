//! The meshes each cascade of the sun's shadows draws for a portal camera: only those that can
//! shade what the camera draws.
//!
//! Bevy fits each cascade to a slice of the camera's whole view, and draws into it every mesh
//! between the sun and the slice. A portal camera draws only the part of its view its opening
//! covers on the screen (`camera::draw_only`), and only beyond its near plane, the plane of the
//! twin: the rest of its slices, behind the twin in the wall and the ground the camera stands
//! in, or off the opening, is never drawn, yet its meshes were drawn into the shadow maps, four
//! cascades of 2048 pixels a camera, every frame. The cascades keep their place and size, those
//! of the whole view (`camera::fit_portal_views`): each texel of a shadow map a pixel of the
//! view reads holds what it held, and the view looks the same. Only the meshes that can fall on
//! no texel such a pixel reads are left out: those whose box lies, seen from the sun, off the
//! part drawn of the slice (with a margin for the filtering of the shadows and their biases),
//! or wholly beyond it, further from the sun than anything drawn, where they shade nothing
//! drawn and are never nearer the sun in a texel than what they would shade.

use bevy::camera::primitives::{CascadesFrusta, Frustum};
use bevy::camera::SubCameraView;
use bevy::light::{CascadeShadowConfig, Cascades, DirectionalLightShadowMap};
use bevy::prelude::*;
use bevy::shape::{HalfSpace, ViewFrustum};

use super::PortalCamera;

/// How many texels of a cascade past the part drawn a caster still counts: the shadows are
/// filtered over a few texels around the one a pixel reads, which the normal bias also moves.
const MARGIN_TEXELS: f32 = 8.0;
/// How many blocks past the part drawn a caster still counts, across the sun's rays and along
/// them: the biases move the point a pixel reads its shadow at by a fraction of a block.
const MARGIN_BLOCKS: f32 = 2.0;

/// Leaves out of the cascades of each portal camera the meshes that shade nothing it draws
/// (the module's doc), once Bevy made the frusta of the cascades
/// (`SimulationLightSystems::UpdateLightFrusta`) and before the casters in them are found
/// (`sun_casters::mark_sun_casters`).
#[allow(clippy::type_complexity)]
pub(super) fn cull_portal_cascades(
    shadow_map: Option<Res<DirectionalLightShadowMap>>,
    cameras: Query<(Entity, &Camera, &GlobalTransform, &Projection), With<PortalCamera>>,
    mut lights: Query<(&Cascades, &CascadeShadowConfig, &mut CascadesFrusta)>,
) {
    // (an app without Bevy's lights, as the tests of the portals, has no shadows to cull)
    let Some(shadow_map) = shadow_map else {
        return;
    };
    for (cascades, config, mut frusta) in &mut lights {
        for (entity, camera, transform, projection) in &cameras {
            let Projection::Perspective(perspective) = projection else {
                continue;
            };
            let (Some(view_cascades), Some(view_frusta)) = (
                cascades.cascades.get(&entity),
                frusta.bypass_change_detection().frusta.get_mut(&entity),
            ) else {
                continue;
            };
            let rect = drawn_ndc(camera.sub_camera_view.as_ref());
            let world_from_view = transform.affine();
            let near_bounds = std::iter::once(config.minimum_distance).chain(
                config
                    .bounds
                    .iter()
                    .map(|bound| bound * (1.0 - config.overlap_proportion)),
            );
            for (((near, far), cascade), frustum) in near_bounds
                .zip(config.bounds.iter().copied())
                .zip(view_cascades)
                .zip(view_frusta.iter_mut())
            {
                let points = drawn_slice(perspective, rect, near, far).map(|points| {
                    points
                        .into_iter()
                        .map(|p| world_from_view.transform_point3(p))
                        .collect::<Vec<_>>()
                });
                *frustum = casters_frustum(
                    frustum,
                    &cascade.clip_from_world,
                    shadow_map.size as f32,
                    points.as_deref(),
                );
            }
        }
        frusta.set_changed();
    }
}

/// The part of the image a camera with `sub_view` draws, in normalized device coordinates:
/// left, right, bottom, top.
fn drawn_ndc(sub_view: Option<&SubCameraView>) -> [f32; 4] {
    let Some(sub_view) = sub_view else {
        return [-1.0, 1.0, -1.0, 1.0];
    };
    let full = sub_view.full_size.as_vec2();
    let low = sub_view.offset / full;
    let high = (sub_view.offset + sub_view.size.as_vec2()) / full;
    // Pixels from the top left
    [
        low.x * 2.0 - 1.0,
        high.x * 2.0 - 1.0,
        1.0 - high.y * 2.0,
        1.0 - low.y * 2.0,
    ]
}

/// The corners, in view space, of the part of the slice of the view of `perspective` from
/// `near` to `far` (distances along the view, as Bevy cuts its cascades) that lies within the
/// part `rect` of the image (`drawn_ndc`) and beyond the near clip plane of the projection: the
/// vertices of that convex solid, of which the solid is the hull. `None` when nothing of the
/// slice is drawn.
fn drawn_slice(
    perspective: &PerspectiveProjection,
    [left, right, bottom, top]: [f32; 4],
    near: f32,
    far: f32,
) -> Option<Vec<Vec3>> {
    let tan = (perspective.fov / 2.0).tan();
    let corner = |x: f32, y: f32, depth: f32| {
        Vec3::new(
            x * tan * perspective.aspect_ratio * depth,
            y * tan * depth,
            -depth,
        )
    };
    let rect = [(right, bottom), (right, top), (left, top), (left, bottom)];
    let corners: Vec<Vec3> = [near, far]
        .into_iter()
        .flat_map(|depth| rect.map(|(x, y)| corner(x, y, depth)))
        .collect();
    // The edges of the box: around the near face, around the far one, and from one to the other
    let edges = (0..4).flat_map(|i| [(i, (i + 1) % 4), (i + 4, (i + 1) % 4 + 4), (i, i + 4)]);
    let plane = perspective.near_clip_plane;
    let side = |p: Vec3| plane.dot(p.extend(1.0));
    let mut points: Vec<Vec3> = corners
        .iter()
        .copied()
        .filter(|&p| side(p) >= 0.0)
        .collect();
    for (a, b) in edges {
        let (a, b) = (corners[a], corners[b]);
        let (sa, sb) = (side(a), side(b));
        if (sa < 0.0) != (sb < 0.0) {
            points.push(a + (b - a) * (sa / (sa - sb)));
        }
    }
    (!points.is_empty()).then_some(points)
}

/// The frustum of a cascade of the sun, `bevy` as Bevy made it, of matrix `clip_from_world`
/// into a shadow map `size` texels wide, cut down to the casters that can shade the `points`
/// drawn (`drawn_slice`, in world space): those whose box lies, seen from the sun, over the
/// points (with `MARGIN_TEXELS` and `MARGIN_BLOCKS` around), and no further from it than the
/// furthest point. Toward the sun it stays open, as Bevy's (`mark_sun_casters` tests no near
/// plane). With no point, it holds nothing.
fn casters_frustum(
    bevy: &Frustum,
    clip_from_world: &Mat4,
    size: f32,
    points: Option<&[Vec3]>,
) -> Frustum {
    let Some(points) = points else {
        // Nothing lies past a plane this far out
        let none = HalfSpace::new(Vec4::new(1.0, 0.0, 0.0, -1e9));
        let mut frustum = *bevy;
        for (index, half_space) in frustum.half_spaces.iter_mut().enumerate() {
            if index != ViewFrustum::NEAR_PLANE_IDX {
                *half_space = none;
            }
        }
        return frustum;
    };
    // In the cascade's clip space, x and y across the sun's rays from -1 to 1 over the map, and
    // z along them, from 1 nearest the sun to 0 furthest
    let mut low = Vec3::INFINITY;
    let mut high = Vec3::NEG_INFINITY;
    for point in points {
        let clip = clip_from_world.project_point3(*point);
        low = low.min(clip);
        high = high.max(clip);
    }
    let scale = |row: Vec4| row.xyz().length();
    let (across_x, across_y, along) = (
        scale(clip_from_world.row(0)),
        scale(clip_from_world.row(1)),
        scale(clip_from_world.row(2)),
    );
    let texels = MARGIN_TEXELS * 2.0 / size;
    let margin_x = texels + MARGIN_BLOCKS * across_x;
    let margin_y = texels + MARGIN_BLOCKS * across_y;
    let left = (low.x - margin_x).max(-1.0);
    let right = (high.x + margin_x).min(1.0);
    let bottom = (low.y - margin_y).max(-1.0);
    let top = (high.y + margin_y).min(1.0);
    let furthest = (low.z - MARGIN_BLOCKS * along).max(0.0);
    // A plane `a` of clip space, a · clip >= 0, is `clip_from_world^T a` in world space
    let world = |a: Vec4| HalfSpace::new(clip_from_world.transpose() * a);
    let mut frustum = *bevy;
    frustum.half_spaces[0] = world(Vec4::new(1.0, 0.0, 0.0, -left));
    frustum.half_spaces[1] = world(Vec4::new(-1.0, 0.0, 0.0, right));
    frustum.half_spaces[2] = world(Vec4::new(0.0, 1.0, 0.0, -bottom));
    frustum.half_spaces[3] = world(Vec4::new(0.0, -1.0, 0.0, top));
    frustum.half_spaces[ViewFrustum::FAR_PLANE_IDX] = world(Vec4::new(0.0, 0.0, 1.0, -furthest));
    frustum
}

#[cfg(test)]
mod tests {
    use bevy::camera::primitives::Aabb;
    use bevy::camera::CameraProjection;
    use bevy::light::CascadeShadowConfigBuilder;
    use bevy::math::{Affine3A, Vec3A};

    use super::*;

    /// A camera 6 blocks under a floor at y = 0 it looks up out of, tilted, with the floor as its
    /// near plane; and a sun low in the south-west.
    fn scene() -> (Transform, PerspectiveProjection, Transform) {
        let camera =
            Transform::from_xyz(0.0, -6.0, 0.0).looking_to(Vec3::new(0.3, 1.0, -0.6), Vec3::Z);
        let mut perspective = PerspectiveProjection {
            fov: 70f32.to_radians(),
            aspect_ratio: 16.0 / 9.0,
            ..default()
        };
        let view_from_world = camera.compute_affine().inverse();
        let normal = view_from_world.transform_vector3(Vec3::Y).normalize();
        let point = view_from_world.transform_point3(Vec3::ZERO);
        perspective.near_clip_plane = normal.extend(-normal.dot(point));
        let sun = Transform::default().looking_to(Vec3::new(0.5, -0.6, 0.4), Vec3::Y);
        (camera, perspective, sun)
    }

    /// The matrix of the cascade of the sun `sun` for the slice of the view of `perspective` at
    /// `camera` from `near` to `far`, as Bevy makes it (`calculate_cascade`): an orthographic
    /// box around the slice, seen from the sun, its depth reversed.
    fn bevy_cascade(
        perspective: &PerspectiveProjection,
        camera: &Transform,
        sun: &Transform,
        near: f32,
        far: f32,
    ) -> Mat4 {
        let light_from_world = Mat4::from_quat(sun.rotation).transpose();
        let light_from_camera = light_from_world * camera.to_matrix();
        let corners = perspective.get_frustum_corners(-near, -far);
        let (mut low, mut high) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        for corner in corners {
            let p = light_from_camera.transform_point3(corner.into());
            low = low.min(p);
            high = high.max(p);
        }
        let diameter = (corners[0] - corners[6])
            .length()
            .max((corners[4] - corners[6]).length())
            .ceil();
        let centre = Vec3::new((low.x + high.x) / 2.0, (low.y + high.y) / 2.0, high.z);
        let cascade_from_world = Mat4::from_translation(-centre) * light_from_world;
        let clip_from_cascade = Mat4::from_cols(
            Vec4::new(2.0 / diameter, 0.0, 0.0, 0.0),
            Vec4::new(0.0, 2.0 / diameter, 0.0, 0.0),
            Vec4::new(0.0, 0.0, (high.z - low.z).recip(), 0.0),
            Vec4::new(0.0, 0.0, 1.0, 1.0),
        );
        clip_from_cascade * cascade_from_world
    }

    /// Whether a small box at `at` is in `frustum`, as `mark_sun_casters` tests a caster.
    fn holds(frustum: &Frustum, at: Vec3) -> bool {
        let aabb = Aabb {
            center: Vec3A::ZERO,
            half_extents: Vec3A::splat(0.25),
        };
        frustum.intersects_obb(&aabb, &Affine3A::from_translation(at), false, true)
    }

    /// The point of the view of `perspective` at `camera` at normalized device coordinates
    /// `(x, y)` and distance `depth` along the view.
    fn on_screen(
        perspective: &PerspectiveProjection,
        camera: &Transform,
        x: f32,
        y: f32,
        depth: f32,
    ) -> Vec3 {
        let tan = (perspective.fov / 2.0).tan();
        let view = Vec3::new(
            x * tan * perspective.aspect_ratio * depth,
            y * tan * depth,
            -depth,
        );
        camera.transform_point(view)
    }

    #[test]
    fn every_caster_between_the_sun_and_a_point_drawn_stays_in_its_cascade() {
        let sub_view = SubCameraView {
            full_size: UVec2::new(1600, 900),
            offset: Vec2::new(640.0, 300.0),
            size: UVec2::new(320, 240),
        };
        let (camera, perspective, sun) = scene();
        let config: CascadeShadowConfig = CascadeShadowConfigBuilder {
            num_cascades: 4,
            maximum_distance: 192.0,
            first_cascade_far_bound: 12.0,
            ..default()
        }
        .build();
        let rect = drawn_ndc(Some(&sub_view));
        let toward_sun = -sun.forward().as_vec3();
        let mut culled_somewhere = false;
        let mut near = config.minimum_distance;
        for &far in &config.bounds {
            // The cascade as Bevy fits it to the whole view: an orthographic box around the
            // slice, seen from the sun
            let clip_from_world = bevy_cascade(&perspective, &camera, &sun, near, far);
            let bevy = Frustum(ViewFrustum::from_clip_from_world(&clip_from_world));
            let points = drawn_slice(&perspective, rect, near, far).map(|p| {
                p.into_iter()
                    .map(|p| camera.transform_point(p))
                    .collect::<Vec<_>>()
            });
            let frustum = casters_frustum(&bevy, &clip_from_world, 2048.0, points.as_deref());
            // Points drawn: within the part of the image, past the floor, in the slice, and every
            // point on the way from each to the sun
            for i in 0..=8 {
                for j in 0..=8 {
                    for k in 0..=8 {
                        let x = rect[0] + (rect[1] - rect[0]) * i as f32 / 8.0;
                        let y = rect[2] + (rect[3] - rect[2]) * j as f32 / 8.0;
                        let depth = near + (far - near) * k as f32 / 8.0;
                        let point = on_screen(&perspective, &camera, x, y, depth);
                        if point.y < 0.0 {
                            continue;
                        }
                        for step in [0.0, 1.0, 5.0, 30.0] {
                            let caster = point + toward_sun * step;
                            if holds(&bevy, caster) {
                                assert!(
                                    holds(&frustum, caster),
                                    "a caster at {caster} over {point} drawn was left out"
                                );
                            }
                        }
                    }
                }
            }
            // At the edge of the whole view, far off the part drawn, nothing shades what it draws
            let aside = on_screen(&perspective, &camera, -0.95, 0.0, (near + far) / 2.0);
            culled_somewhere |= holds(&bevy, aside) && !holds(&frustum, aside);
            near = far * (1.0 - config.overlap_proportion);
        }
        assert!(culled_somewhere, "nothing of the cascades was left out");
    }

    #[test]
    fn a_slice_wholly_behind_the_near_plane_draws_no_caster() {
        let (_, perspective, _) = scene();
        // The camera is 6 blocks under the floor: the first metre of its view is all behind it
        assert!(drawn_slice(&perspective, drawn_ndc(None), 0.1, 1.0).is_none());
    }
}
