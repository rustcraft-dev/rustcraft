//! Bevy's layout and stacking of the UI, only in the frames where something they read changed.
//!
//! Bevy lays out the UI (`ui_layout_system`) and stacks it (`ui_stack_system`) by walking every
//! node of every tree in each frame, about 1.2 and 0.3 ms for the ~1,900 nodes of the HUD,
//! although a still frame changes none: the walks then write back what they found the frame
//! before. Each runs here only when one of its inputs changed since it last looked, and its
//! output (the nodes' `ComputedNode` and `UiGlobalTransform`, the `UiStack`) stays as the last run
//! left it otherwise, which is what a run would have written again.
//!
//! The inputs are those the systems read, from `bevy_ui` 0.19.1 (`layout/mod.rs`, `stack.rs`):
//! check them again on an update of Bevy. One scan of the nodes, just before the layout, notes for
//! both whether they have to run (`note_ui_changes`). Bevy does not allow a condition on a system
//! once added: `ui_layout_system` is taken out of `PostUpdate` and added back, at the same place,
//! with one; `ui_stack_system`, private to Bevy, is alone in its set `UiSystems::Stack`, which
//! takes the condition, and runs after the scan.

use bevy::{
    ecs::schedule::ScheduleCleanupPolicy,
    prelude::*,
    ui::{
        ui_layout_system, ComputedStackIndex, ComputedUiRenderTargetInfo, ContentSize,
        IgnoreScroll, LayoutConfig, UiSystems,
    },
};

pub(super) fn plugin(app: &mut App) {
    // an app without Bevy's UI (a test of a menu's logic) has nothing to gate
    if !app.is_plugin_added::<bevy::ui::UiPlugin>() {
        return;
    }
    let removed = app.remove_systems_in_set(
        PostUpdate,
        ui_layout_system,
        ScheduleCleanupPolicy::RemoveSystemsOnly,
    );
    assert!(
        matches!(removed, Ok(1)),
        "Bevy's ui_layout_system has moved: {removed:?}"
    );
    // `ui_layout_system` as `bevy_ui::UiPlugin` adds it, with a condition; the scan in the same
    // set runs after every system ordered before the layout, as a condition would
    app.init_resource::<UiChanges>()
        .add_systems(
            PostUpdate,
            (
                note_ui_changes
                    .in_set(UiSystems::Layout)
                    .before(ui_layout_system),
                ui_layout_system
                    .in_set(UiSystems::Layout)
                    .run_if(|changes: Res<UiChanges>| changes.layout),
            ),
        )
        .configure_sets(
            PostUpdate,
            UiSystems::Stack
                .after(note_ui_changes)
                .run_if(|changes: Res<UiChanges>| changes.stack),
        );
}

/// Whether the layout and the stack have to run in this frame: something each reads changed since
/// the last scan.
#[derive(Resource, Default)]
struct UiChanges {
    layout: bool,
    stack: bool,
}

// The scan looks at every node of the UI, and its ~1,900 nodes lie in ~1,300 archetypes
// (2026-12-18): a query costs mostly per archetype and per term of its filter, about 0.1 ms for
// the terms below. The components every node has (`Node` requires them) are tested in queries over
// all nodes, each term once for both; those few nodes have in queries of their own, which visit
// their few archetypes only.

/// Notes what changed since the last scan. The layout reads a node's style, measure, scroll or
/// target (window size, scale), its transform, outline or rounding, its children, its parent, a
/// node added, given back its `ComputedNode` (`ParkWhileHidden`) or removed. The stack reads the
/// z-indices and the trees: a node added, parked or removed, moved, its children changed.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn note_ui_changes(
    mut changes: ResMut<UiChanges>,
    // read by both
    trees: Query<(), (With<Node>, Or<(Changed<ChildOf>, Added<ComputedNode>)>)>,
    parents: Query<(), (With<Node>, Changed<Children>)>,
    // by the layout
    laid_out: Query<
        (),
        (
            With<Node>,
            Or<(
                Changed<Node>,
                Changed<ContentSize>,
                Changed<ScrollPosition>,
                Changed<UiTransform>,
                Changed<ComputedUiRenderTargetInfo>,
            )>,
        ),
    >,
    styled: Query<
        (),
        (
            With<Node>,
            Or<(
                Changed<Outline>,
                Changed<LayoutConfig>,
                Changed<IgnoreScroll>,
            )>,
        ),
    >,
    // by the stack
    stacked: Query<(), (With<Node>, Changed<ZIndex>)>,
    global: Query<(), Changed<GlobalZIndex>>,
    ui_nodes: Query<(), With<Node>>,
    mut removed_nodes: RemovedComponents<Node>,
    mut removed_stacked: RemovedComponents<ComputedStackIndex>,
    mut removed_z: RemovedComponents<ZIndex>,
    mut removed_global_z: RemovedComponents<GlobalZIndex>,
    mut removed_parents: RemovedComponents<ChildOf>,
    mut removed_children: RemovedComponents<Children>,
) {
    // The readers are read to the end, so that a removal counts in one frame only. A node
    // despawned is a `Node` removed, and a node despawned or parked a `ComputedStackIndex`;
    // `ChildOf` and `Children` removed count on a node that stays (a new root, a node left
    // without children).
    let moved = removed_parents
        .read()
        .chain(removed_children.read())
        .filter(|e| ui_nodes.contains(*e))
        .count()
        > 0;
    let both = moved || !trees.is_empty() || !parents.is_empty();
    let removed_node = removed_nodes.read().count() > 0;
    let removed_stacked =
        removed_stacked.read().count() + removed_z.read().count() + removed_global_z.read().count()
            > 0;
    changes.layout = both || removed_node || !laid_out.is_empty() || !styled.is_empty();
    changes.stack = both || removed_stacked || !stacked.is_empty() || !global.is_empty();
}
