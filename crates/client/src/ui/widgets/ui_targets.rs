//! Bevy's `propagate_ui_target_cameras` only in the frames where it would change something.
//!
//! In every frame, Bevy's `propagate_ui_target_cameras` (`bevy_ui` 0.20.1, `update.rs`) inserts
//! again on each root of the UI the `Propagate` of its target camera and of that camera's
//! target (scale factor, size), and takes them off the nodes that have a UI parent. The values
//! are the same as the frame before in all but a few frames, but each insert marks them changed:
//! the eight systems of `bevy_app::propagate` that carry them down (`update_source`,
//! `propagate_inherited`, `propagate_output`, for `ComputedUiTargetCamera` and
//! `ComputedUiRenderTargetInfo`) then insert again the `Inherited` of every root, walk its
//! children to find them equal, and apply the commands of it all: about 0.35 ms of the main
//! thread in each frame of a flight with the ~1,900 nodes of the HUD (2026-12-21).
//!
//! Bevy's system runs here only when a run would change a value or take one off: a root without
//! the `Propagate` a run would give it or with another value, or a node with a UI parent that
//! still has one. The values are computed as Bevy's system computes them. Nothing but
//! `bevy_app::propagate` reads the `Propagate` and `Inherited` of these components, and it
//! leaves every node as it was when a root's values are the same, so a frame skipped leaves the
//! UI as a run would.
//!
//! Those eight systems still looked for changes in every frame, over every node of the UI, in
//! its hundreds of tables. Each chain of four (`PropagateSet<C>`) reads only what is written by
//! an insert or a removal of `Propagate<C>`, `Inherited<C>`, `PropagateOver<C>` or
//! `PropagateStop<C>`: the `Changed` of the first two (nothing else writes them in place), and
//! the removals of all four. Hooks on those components note each such write
//! (`TargetsTouched<C>`), and the chain runs only in the frames after one, which it would have
//! found otherwise: a frame without one leaves it nothing to do. Its change ticks and its
//! readers of removals pick up at the next run where they stood, as removals noted are read in
//! the frame or the next, before they are dropped.

use std::marker::PhantomData;

use bevy::{
    app::{
        update_source, Inherited, Propagate, PropagateOver, PropagateSet, PropagateStop,
        TransformGizmoRenderStep,
    },
    camera::Camera,
    ecs::{lifecycle::HookContext, schedule::ScheduleCleanupPolicy, world::DeferredWorld},
    prelude::*,
    ui::{
        update::propagate_ui_target_cameras, ComputedUiRenderTargetInfo, ComputedUiTargetCamera,
        DefaultUiCamera, UiScale, UiSystems, UiTargetCamera,
    },
};

pub(super) fn plugin(app: &mut App) {
    // an app without Bevy's UI (a test of a menu's logic) has nothing to gate
    if !app.is_plugin_added::<bevy::ui::UiPlugin>() {
        return;
    }
    let removed = app.remove_systems_in_set(
        PostUpdate,
        propagate_ui_target_cameras,
        ScheduleCleanupPolicy::RemoveSystemsOnly,
    );
    assert!(
        matches!(removed, Ok(1)),
        "Bevy's propagate_ui_target_cameras has moved: {removed:?}"
    );
    // as `bevy_ui::UiPlugin` adds it, with a condition
    app.add_systems(
        PostUpdate,
        propagate_ui_target_cameras
            .in_set(UiSystems::Prepare)
            .before(TransformGizmoRenderStep)
            .run_if(a_run_would_change_something),
    );
    gate_propagation::<ComputedUiTargetCamera>(app);
    gate_propagation::<ComputedUiRenderTargetInfo>(app);
}

/// Whether a component that `PropagateSet<C>` reads was inserted or removed since its last run.
#[derive(Resource)]
struct TargetsTouched<C>(bool, PhantomData<fn() -> C>);

/// Runs Bevy's `PropagateSet<C>` only in the frames where something it reads was written.
fn gate_propagation<C: Component + Clone + PartialEq>(app: &mut App) {
    // until its first run
    app.insert_resource(TargetsTouched::<C>(true, PhantomData));
    let world = app.world_mut();
    let note = |hooks: &mut bevy::ecs::lifecycle::ComponentHooks, name: &str| {
        let added = hooks
            .try_on_insert(touched::<C>)
            .and_then(|hooks| hooks.try_on_remove(touched::<C>));
        assert!(
            added.is_some(),
            "{name} has hooks of its own: see ui_targets"
        );
    };
    note(
        world.register_component_hooks::<Propagate<C>>(),
        "Propagate",
    );
    note(
        world.register_component_hooks::<Inherited<C>>(),
        "Inherited",
    );
    note(
        world.register_component_hooks::<PropagateOver<C>>(),
        "PropagateOver",
    );
    note(
        world.register_component_hooks::<PropagateStop<C>>(),
        "PropagateStop",
    );
    app.configure_sets(
        PostUpdate,
        PropagateSet::<C>::default().run_if(|touched: Res<TargetsTouched<C>>| touched.0),
    )
    .add_systems(
        PostUpdate,
        // first in the set: what its own systems write is noted again, for the next frame
        (|mut touched: ResMut<TargetsTouched<C>>| touched.0 = false)
            .in_set(PropagateSet::<C>::default())
            .before(update_source::<C, (), ChildOf>),
    );
}

fn touched<C: Component + Clone + PartialEq>(mut world: DeferredWorld, _: HookContext) {
    if let Some(mut touched) = world.get_resource_mut::<TargetsTouched<C>>() {
        touched.0 = true;
    }
}

/// A root of the UI: what it targets and the values it holds. Without Bevy's `ghost_nodes`
/// feature, which the game does not enable, Bevy's roots (`UiRootNodes`) are the nodes without a
/// parent, and a node's UI parent (`UiChildren::get_parent`) is its parent.
type Root = (
    Option<&'static UiTargetCamera>,
    Option<&'static Propagate<ComputedUiTargetCamera>>,
    Option<&'static Propagate<ComputedUiRenderTargetInfo>>,
);

/// Whether `propagate_ui_target_cameras` would change anything if it ran: the same reads and
/// the same values as that system, compared with those in place. The roots are read in turn,
/// and each camera once (all of them target the default camera, but for a portal's screen).
#[allow(clippy::type_complexity)]
fn a_run_would_change_something(
    default_ui_camera: DefaultUiCamera,
    ui_scale: Res<UiScale>,
    camera_query: Query<&Camera>,
    roots: Query<Root, (With<Node>, Without<ChildOf>)>,
    // a node that is no longer a root loses them
    no_longer_roots: Query<
        (),
        (
            With<ChildOf>,
            Or<(
                With<Propagate<ComputedUiTargetCamera>>,
                With<Propagate<ComputedUiRenderTargetInfo>>,
            )>,
        ),
    >,
) -> bool {
    if !no_longer_roots.is_empty() {
        return true;
    }
    let default_camera_entity = default_ui_camera.get();
    let target_of = |camera: Option<Entity>| {
        camera
            .and_then(|camera| camera_query.get(camera).ok())
            .map(|camera| {
                (
                    camera.target_scaling_factor().unwrap_or(1.) * ui_scale.0,
                    camera.physical_viewport_size().unwrap_or(UVec2::ZERO),
                )
            })
            .unwrap_or((1., UVec2::ZERO))
    };
    let mut looked_up = (default_camera_entity, target_of(default_camera_entity));
    roots.iter().any(|(target_camera, target, info)| {
        let camera = target_camera
            .map(UiTargetCamera::entity)
            .or(default_camera_entity);
        if camera != looked_up.0 {
            looked_up = (camera, target_of(camera));
        }
        let (scale_factor, physical_size) = looked_up.1;
        let (Some(target), Some(info)) = (target, info) else {
            return true;
        };
        target.0.get() != camera
            || info.0.scale_factor() != scale_factor
            || info.0.physical_size() != physical_size
    })
}
