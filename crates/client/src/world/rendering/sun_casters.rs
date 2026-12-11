//! The meshes each shadow cascade of the sun draws, found as Bevy 0.19 finds them
//! (`bevy::light::check_dir_light_mesh_visibility`), but each caster marked seen in place.
//!
//! Bevy's system collects every caster a cascade sees into a list, then queues a command that
//! looks each of them up again to mark it seen (`ViewVisibility`), so that it may run beside the
//! one of the point lights. Around a player of a large world that is thousands of chunk meshes
//! looked up one by one in every frame, after the system: 0.4 to 0.45 ms of the main thread per
//! frame in the owner's reports. This one marks them as it goes through them, and runs after the
//! point lights' instead of beside it, which have little to do.

use bevy::camera::primitives::{Aabb, CascadesFrusta};
use bevy::camera::visibility::{
    CascadesVisibleEntities, NoCpuCulling, NoFrustumCulling, RenderLayers, SetViewVisibility,
    VisibilityRange, VisibleEntityRanges, VisibleMeshEntities,
};
use bevy::ecs::schedule::ScheduleCleanupPolicy;
use bevy::light::{
    check_dir_light_mesh_visibility, check_point_light_mesh_visibility, NotShadowCaster,
    SimulationLightSystems,
};
use bevy::prelude::*;
use bevy::utils::Parallel;

/// What a cascade may draw: what casts shadows, is a mesh, and is culled on the CPU.
type Caster = (
    Without<NotShadowCaster>,
    Without<DirectionalLight>,
    Without<NoCpuCulling>,
    With<Mesh3d>,
);

/// Lists for each view of each directional light the meshes each of its shadow cascades draws,
/// and marks them seen (`ViewVisibility`): what Bevy's `check_dir_light_mesh_visibility` does,
/// in the same set, without a command.
#[allow(clippy::type_complexity)]
pub fn mark_sun_casters(
    mut directional_lights: Query<
        (
            &DirectionalLight,
            &CascadesFrusta,
            &mut CascadesVisibleEntities,
            Option<&RenderLayers>,
            &ViewVisibility,
        ),
        Without<SpotLight>,
    >,
    mut casters: Query<
        (
            Entity,
            &InheritedVisibility,
            &mut ViewVisibility,
            Option<&RenderLayers>,
            Option<&Aabb>,
            Option<&GlobalTransform>,
            Has<VisibilityRange>,
            Has<NoFrustumCulling>,
        ),
        Caster,
    >,
    visible_entity_ranges: Option<Res<VisibleEntityRanges>>,
    mut queues: Local<Parallel<Vec<Vec<Entity>>>>,
) {
    let visible_entity_ranges = visible_entity_ranges.as_deref();

    for (light, frusta, mut visible_entities, light_layers, light_visibility) in
        &mut directional_lights
    {
        // (the lists of the views gone are dropped, those of new ones made)
        let mut views_to_remove = Vec::new();
        for (view, cascades) in &mut visible_entities.entities {
            match frusta.frusta.get(view) {
                Some(view_frusta) => cascades.resize(view_frusta.len(), default()),
                None => views_to_remove.push(*view),
            }
        }
        for (view, frusta) in &frusta.frusta {
            visible_entities
                .entities
                .entry(*view)
                .or_insert_with(|| vec![VisibleMeshEntities::default(); frusta.len()]);
        }
        for view in views_to_remove {
            visible_entities.entities.remove(&view);
        }

        // a light that casts no shadow, or is not seen, has nothing in its cascades
        if !light.shadow_maps_enabled || !light_visibility.get() {
            visible_entities.entities.clear();
            continue;
        }

        let light_layers = light_layers.unwrap_or_default();
        for (view, view_frusta) in &frusta.frusta {
            // (a thread given no work in this frame keeps lists of the last one)
            for queue in queues.iter_mut() {
                queue.resize(view_frusta.len(), Vec::new());
            }
            casters.par_iter_mut().for_each_init(
                || {
                    let mut lists = queues.borrow_local_mut();
                    lists.resize(view_frusta.len(), Vec::new());
                    lists
                },
                |lists,
                 (
                    entity,
                    inherited_visibility,
                    mut view_visibility,
                    layers,
                    aabb,
                    transform,
                    has_visibility_range,
                    no_frustum_culling,
                )| {
                    if !inherited_visibility.get() {
                        return;
                    }
                    if !light_layers.intersects(layers.unwrap_or_default()) {
                        return;
                    }
                    if has_visibility_range
                        && visible_entity_ranges
                            .is_some_and(|ranges| !ranges.entity_is_in_range_of_view(entity, *view))
                    {
                        return;
                    }
                    if let (Some(aabb), Some(transform)) = (aabb, transform) {
                        let mut seen = false;
                        for (frustum, list) in view_frusta.iter().zip(lists.iter_mut()) {
                            // (a caster may lie before the near plane)
                            if !no_frustum_culling
                                && !frustum.intersects_obb(aabb, &transform.affine(), false, true)
                            {
                                continue;
                            }
                            seen = true;
                            list.push(entity);
                        }
                        if seen {
                            view_visibility.set_visible();
                        }
                    } else {
                        view_visibility.set_visible();
                        for list in lists.iter_mut() {
                            list.push(entity);
                        }
                    }
                },
            );
            let cascades = visible_entities.entities.get_mut(view).unwrap();
            for (index, cascade) in cascades.iter_mut().enumerate() {
                cascade.entities.clear();
                for queue in queues.iter_mut() {
                    cascade.entities.append(&mut queue[index]);
                }
                cascade.shrink();
                cascade.entities.sort_unstable();
            }
        }
    }
}

/// Puts `mark_sun_casters` in the place of Bevy's `check_dir_light_mesh_visibility`, in an app
/// that has Bevy's lights.
pub fn sun_casters_plugin(app: &mut App) {
    use bevy::camera::visibility::VisibilitySystems;
    use bevy::transform::TransformSystems;
    let removed = app.remove_systems_in_set(
        PostUpdate,
        check_dir_light_mesh_visibility,
        ScheduleCleanupPolicy::RemoveSystemsOnly,
    );
    if !removed.is_ok_and(|removed| removed > 0) {
        return;
    }
    app.add_systems(
        PostUpdate,
        mark_sun_casters
            .in_set(SimulationLightSystems::CheckLightVisibility)
            .after(VisibilitySystems::CalculateBounds)
            .after(TransformSystems::Propagate)
            .after(SimulationLightSystems::UpdateLightFrusta)
            .after(VisibilitySystems::CheckVisibility)
            .after(check_point_light_mesh_visibility)
            .before(VisibilitySystems::MarkNewlyHiddenEntitiesInvisible),
    );
}

#[cfg(test)]
mod tests {
    use bevy::camera::primitives::Frustum;
    use bevy::ecs::system::RunSystemOnce;
    use bevy::shape::ViewFrustum;

    use super::*;

    /// A world with a sun, the two cascades of a view of it, and meshes in, across and out of
    /// them, hidden, casting no shadow, on another layer, without a box: what each cascade
    /// draws, as `system` lists it, and which meshes are marked seen.
    fn cascades_by(system: fn(&mut World)) -> (Vec<Vec<Entity>>, Vec<bool>) {
        // both systems walk the meshes on the pool, which no app has set up in a unit test
        bevy::tasks::ComputeTaskPool::get_or_init(bevy::tasks::TaskPool::default);
        let mut world = World::new();
        let view = world.spawn_empty().id();
        // two boxes side by side, seen from the sun above
        let cascade = |x: f32| {
            let clip =
                bevy::math::proj::orthographic(x - 10.0, x + 10.0, -10.0, 10.0, -100.0, 100.0);
            Frustum(ViewFrustum::from_clip_from_world(&clip))
        };
        let mut frusta = CascadesFrusta::default();
        frusta
            .frusta
            .insert(view, vec![cascade(0.0), cascade(20.0)]);
        let sun = world
            .spawn((
                DirectionalLight {
                    shadow_maps_enabled: true,
                    ..default()
                },
                frusta,
                CascadesVisibleEntities::default(),
                ViewVisibility::VISIBLE,
            ))
            .id();
        let mesh = |world: &mut World, x: f32| {
            world
                .spawn((
                    Mesh3d::default(),
                    Aabb::from_min_max(Vec3::splat(-1.0), Vec3::splat(1.0)),
                    GlobalTransform::from_translation(Vec3::new(x, 0.0, 0.0)),
                    InheritedVisibility::VISIBLE,
                    ViewVisibility::HIDDEN,
                ))
                .id()
        };
        let meshes = [
            mesh(&mut world, 0.0),
            mesh(&mut world, 10.0),
            mesh(&mut world, 25.0),
            mesh(&mut world, 80.0),
            {
                let hidden = mesh(&mut world, 1.0);
                world.entity_mut(hidden).insert(InheritedVisibility::HIDDEN);
                hidden
            },
            {
                let no_shadow = mesh(&mut world, 2.0);
                world.entity_mut(no_shadow).insert(NotShadowCaster);
                no_shadow
            },
            {
                let elsewhere = mesh(&mut world, 3.0);
                world.entity_mut(elsewhere).insert(RenderLayers::layer(3));
                elsewhere
            },
            {
                let boxless = mesh(&mut world, 300.0);
                world.entity_mut(boxless).remove::<Aabb>();
                boxless
            },
        ];
        system(&mut world);
        let lists = world.get::<CascadesVisibleEntities>(sun).unwrap().entities[&view]
            .iter()
            .map(|cascade| cascade.entities.clone())
            .collect();
        let seen = meshes
            .iter()
            .map(|mesh| world.get::<ViewVisibility>(*mesh).unwrap().get())
            .collect();
        (lists, seen)
    }

    /// The bug caught: the cascades of the sun drawing other meshes than Bevy's own system
    /// lists, or a caster they draw left unseen, so not drawn into the shadows.
    #[test]
    fn the_cascades_list_and_mark_the_casters_as_bevys_own_system() {
        let ours = cascades_by(|world| world.run_system_once(mark_sun_casters).unwrap());
        let bevys = cascades_by(|world| {
            world
                .run_system_once(check_dir_light_mesh_visibility)
                .unwrap();
        });
        assert_eq!(ours, bevys);
        // (the scene does have casters in each cascade, and meshes left out)
        assert!(ours.0.iter().all(|cascade| !cascade.is_empty()));
        assert!(ours.1.contains(&false));
    }
}
