//! Panels parked while hidden: out of the walks Bevy's UI makes over every node in each frame.
//!
//! Bevy lays out, clips and stacks the UI by walking its trees from their roots in each frame
//! (`ui_layout_system`, `update_clipping_system`, `ui_stack_system`), and a node hidden or out
//! of the layout (`Display::None`) is walked with all its descendants all the same, about a
//! microsecond a node for the three. The HUD keeps large panels spawned while hidden, so that
//! they open at once: the inventory with its chests, furnaces and trades, the item browser with
//! its catalog once opened, the debug overlay, the card of the multimeter; closed, they were most
//! of the nodes of the HUD.
//!
//! A panel marked `ParkWhileHidden` gives up its `ComputedNode` and `ComputedStackIndex` while
//! it is hidden (`Visibility::Hidden`): each walk stops at a node that lacks them, before its
//! descendants. Taffy still lays it out as before; only the sizes and places
//! of its nodes are not copied back to them, nor are they stacked and clipped, while nothing
//! draws them. None of its descendants may be `Visibility::Visible`, which would show it while
//! the panel is hidden.
//!
//! It is parked after the layout of the frame that hid it, so that its descendants were laid out
//! once at the window's scale: Bevy measures a text again in every frame while its node's scale
//! differs from its window's, which a text never laid out (spawned hidden) would. It is given
//! back, before the layout, in the frame the panel is shown, which lays it out and stacks it in
//! that frame as before.

use bevy::{prelude::*, ui::ComputedStackIndex, ui::UiSystems};

/// A panel taken out of Bevy's walks of the UI while it is hidden.
#[derive(Component, Default)]
pub struct ParkWhileHidden;

/// The system that unparks the panels shown, before the layout: a system that shows or hides a
/// panel in `PostUpdate` runs before it.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ParkSystems;

pub(super) fn plugin(app: &mut App) {
    app.configure_sets(
        PostUpdate,
        ParkSystems
            .after(UiSystems::Content)
            .before(UiSystems::Layout),
    )
    .add_systems(
        PostUpdate,
        (
            unpark_shown_panels.in_set(ParkSystems),
            park_hidden_panels.after(UiSystems::Layout),
        ),
    );
}

fn unpark_shown_panels(
    panels: Query<(Entity, &Visibility), (With<ParkWhileHidden>, Without<ComputedNode>)>,
    mut commands: Commands,
) {
    for (entity, visibility) in &panels {
        if *visibility != Visibility::Hidden {
            commands
                .entity(entity)
                .insert((ComputedNode::default(), ComputedStackIndex::default()));
        }
    }
}

fn park_hidden_panels(
    panels: Query<(Entity, &Visibility), (With<ParkWhileHidden>, With<ComputedNode>)>,
    mut commands: Commands,
) {
    for (entity, visibility) in &panels {
        if *visibility == Visibility::Hidden {
            commands
                .entity(entity)
                .remove::<(ComputedNode, ComputedStackIndex)>();
        }
    }
}
