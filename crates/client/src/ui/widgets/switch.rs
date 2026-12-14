//! The toggle switch: a sunken track with a raised knob, at the left when off and at the right,
//! on a green track, when on. It is a `ui_widgets` checkbox with the switch role: a click, or
//! Space or Enter while it has the focus, flips it.
//!
//! Callers observe `On<SwitchChange>` on it; setting `Switch::value` moves it without one, and
//! disabling it is inserting `InteractionDisabled`.

use accesskit::Role;
use bevy::{
    a11y::AccessibilityNode,
    ecs::entity::EntityHashSet,
    input_focus::tab_navigation::TabIndex,
    picking::hover::Hovered,
    prelude::*,
    ui::{Checked, InteractionDisabled, Pressed},
    ui_widgets::{Checkbox, ValueChange},
};

use super::{focus::FocusRing, sunken_bevel};
use crate::ui::theme;

/// A toggle switch built by `switch`, and its state. The `Checked` of the checkbox follows it.
#[derive(Component, Clone, Copy, Debug)]
pub struct Switch {
    pub value: bool,
}

/// The knob of a switch, its only child.
#[derive(Component)]
pub struct SwitchKnob;

/// Triggered on a switch when the player flips it.
#[derive(EntityEvent)]
pub struct SwitchChange {
    pub entity: Entity,
    pub value: bool,
}

/// The side of the square knob.
fn knob_size() -> f32 {
    theme::space_l()
}

/// A toggle switch at `value`, named `label` for the screen readers: the visible label is the
/// caller's, beside it. Observe `On<SwitchChange>` on it.
pub fn switch(label: &str, value: bool) -> impl Bundle {
    let look = switch_look(value, false, false, false);
    let inset = theme::bevel_width();
    (
        // the widget before the label: its `Role::Switch` must win over the label's default node
        Checkbox,
        AccessibilityNode(accesskit::Node::new(Role::Switch)),
        AccessibleLabel::new(label),
        Switch { value },
        TabIndex(0),
        Hovered::default(),
        FocusRing,
        Node {
            align_self: AlignSelf::Center,
            width: px(2.0 * knob_size() + 2.0 * inset + 2.0 * theme::bevel_width()),
            border: UiRect::all(px(theme::bevel_width())),
            padding: UiRect::all(px(inset)),
            justify_content: knob_side(value),
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(look.track),
        look.track_border,
        children![(
            SwitchKnob,
            Node {
                width: px(knob_size()),
                height: px(knob_size()),
                border: UiRect::all(px(theme::bevel_width())),
                ..default()
            },
            BackgroundColor(look.knob),
            look.knob_border,
        )],
    )
}

/// Spawns a switch under `parent`, disabled or not, and returns it.
pub fn spawn_switch(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    value: bool,
    disabled: bool,
) -> Entity {
    let mut entity = parent.spawn(switch(label, value));
    if value {
        entity.insert(Checked);
    }
    if disabled {
        entity.insert(InteractionDisabled);
    }
    entity.id()
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, (style_switches, style_released_switches))
        .add_observer(flip_switch);
}

/// Takes the value the checkbox of a switch asks for, and tells the callers.
fn flip_switch(
    change: On<ValueChange<bool>>,
    mut switches: Query<&mut Switch>,
    mut commands: Commands,
) {
    let Ok(mut switch) = switches.get_mut(change.source) else {
        return;
    };
    if switch.value == change.value {
        return;
    }
    switch.value = change.value;
    commands.trigger(SwitchChange {
        entity: change.source,
        value: change.value,
    });
}

/// Where the knob of a switch at `value` sits in its track.
fn knob_side(value: bool) -> JustifyContent {
    if value {
        JustifyContent::FlexEnd
    } else {
        JustifyContent::FlexStart
    }
}

/// The colours of a switch in a given state.
struct SwitchLook {
    track: Color,
    track_border: BorderColor,
    knob: Color,
    knob_border: BorderColor,
}

fn switch_look(value: bool, hovered: bool, pressed: bool, disabled: bool) -> SwitchLook {
    // a disabled switch ignores the cursor
    let (hovered, pressed) = (hovered && !disabled, pressed && !disabled);
    let track = match (value, hovered) {
        (true, true) => theme::accent_hover(),
        (true, false) => theme::accent(),
        (false, _) => theme::slot(),
    };
    let track_line = match (value, hovered) {
        (true, _) => theme::accent_lo(),
        (false, true) => theme::line_hover(),
        (false, false) => theme::line_strong(),
    };
    // a plain square, light when on, which the cursor lights too
    let knob = if value || hovered {
        theme::strong()
    } else {
        theme::muted()
    };
    // a pressed knob sinks
    let knob_border = if pressed {
        sunken_bevel()
    } else {
        BorderColor::all(knob)
    };
    let fade = |color: Color| {
        if disabled {
            color.with_alpha(color.alpha() * theme::disabled_alpha())
        } else {
            color
        }
    };
    let fade_border = |border: BorderColor| BorderColor {
        top: fade(border.top),
        right: fade(border.right),
        bottom: fade(border.bottom),
        left: fade(border.left),
    };
    SwitchLook {
        track: fade(track),
        track_border: fade_border(BorderColor::all(track_line)),
        knob: fade(knob),
        knob_border: fade_border(knob_border),
    }
}

type StateChanged = Or<(
    Changed<Switch>,
    Changed<Hovered>,
    Added<Pressed>,
    Added<InteractionDisabled>,
)>;

type Tracks<'w, 's> = Query<
    'w,
    's,
    (
        &'static Switch,
        &'static Hovered,
        Has<Pressed>,
        Has<InteractionDisabled>,
        Has<Checked>,
        &'static mut Node,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
        &'static Children,
    ),
>;

type Knobs<'w, 's> = Query<
    'w,
    's,
    (&'static mut BackgroundColor, &'static mut BorderColor),
    (With<SwitchKnob>, Without<Switch>),
>;

/// Applies the look of a switch to its track and its knob, and keeps its `Checked` in step.
fn apply_style(switch: Entity, tracks: &mut Tracks, knobs: &mut Knobs, commands: &mut Commands) {
    let Ok((state, hovered, pressed, disabled, checked, mut node, mut track, mut border, children)) =
        tracks.get_mut(switch)
    else {
        return;
    };
    if state.value != checked {
        if state.value {
            commands.entity(switch).insert(Checked);
        } else {
            commands.entity(switch).remove::<Checked>();
        }
    }
    let look = switch_look(state.value, hovered.0, pressed, disabled);
    let side = knob_side(state.value);
    if node.justify_content != side {
        node.justify_content = side;
    }
    track.0 = look.track;
    *border = look.track_border;
    for child in children {
        if let Ok((mut knob, mut knob_border)) = knobs.get_mut(*child) {
            knob.0 = look.knob;
            *knob_border = look.knob_border;
        }
    }
}

fn style_switches(
    changed: Query<Entity, (With<Switch>, StateChanged)>,
    mut tracks: Tracks,
    mut knobs: Knobs,
    mut commands: Commands,
) {
    for switch in &changed {
        apply_style(switch, &mut tracks, &mut knobs, &mut commands);
    }
}

/// Restyles the switches that stopped being pressed or disabled.
fn style_released_switches(
    mut released: RemovedComponents<Pressed>,
    mut enabled: RemovedComponents<InteractionDisabled>,
    mut tracks: Tracks,
    mut knobs: Knobs,
    mut commands: Commands,
) {
    let entities: EntityHashSet = released.read().chain(enabled.read()).collect();
    for switch in entities {
        apply_style(switch, &mut tracks, &mut knobs, &mut commands);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_switch_on_takes_the_accent_and_the_cursor_lights_it() {
        let on = switch_look(true, false, false, false);
        assert_eq!(on.track, theme::accent());
        let off = switch_look(false, false, false, false);
        assert_ne!(off.track, on.track);
        assert_ne!(off.knob, on.knob);
        assert_eq!(knob_side(true), JustifyContent::FlexEnd);
        assert_eq!(knob_side(false), JustifyContent::FlexStart);
        // the cursor lights the knob of a switch off, and the track of a switch on
        let hover = switch_look(false, true, false, false);
        assert_ne!(hover.knob, off.knob);
        assert_ne!(switch_look(true, true, false, false).track, on.track);
    }

    #[test]
    fn a_disabled_switch_is_faded_and_ignores_the_cursor() {
        for value in [false, true] {
            let normal = switch_look(value, false, false, false);
            let disabled = switch_look(value, false, false, true);
            assert_eq!(
                disabled.track.alpha(),
                normal.track.alpha() * theme::disabled_alpha()
            );
            assert_eq!(
                disabled.knob.alpha(),
                normal.knob.alpha() * theme::disabled_alpha()
            );
            let touched = switch_look(value, true, true, true);
            assert_eq!(touched.track, disabled.track);
            assert_eq!(touched.knob, disabled.knob);
            assert_eq!(touched.knob_border.top, disabled.knob_border.top);
        }
    }

    #[test]
    fn a_switch_has_the_switch_role_its_label_and_its_state() {
        let mut world = World::new();
        let mut spawned = Vec::new();
        world
            .commands()
            .spawn(Node::default())
            .with_children(|parent| {
                spawned.push(spawn_switch(parent, "PvP", true, false));
                spawned.push(spawn_switch(parent, "Hunger", false, true));
            });
        world.flush();
        let (on, off) = (spawned[0], spawned[1]);
        let node = world.get::<AccessibilityNode>(on).unwrap();
        assert_eq!(node.role(), Role::Switch);
        assert_eq!(node.label(), Some("PvP"));
        assert!(world.get::<Checked>(on).is_some());
        assert!(world.get::<Checked>(off).is_none());
        assert!(world.get::<InteractionDisabled>(off).is_some());
        let knob = world.get::<Children>(on).unwrap()[0];
        assert!(world.get::<SwitchKnob>(knob).is_some());
    }

    #[test]
    fn flipping_the_checkbox_flips_the_switch_and_tells_the_callers() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_observer(flip_switch);
        let switch = app.world_mut().spawn(Switch { value: false }).id();
        let told = app.world_mut().spawn(Switch { value: false }).id();
        app.world_mut().entity_mut(switch).observe(
            move |change: On<SwitchChange>, mut commands: Commands| {
                commands.entity(told).insert(Switch {
                    value: change.value,
                });
            },
        );
        app.world_mut().trigger(ValueChange {
            source: switch,
            value: true,
            is_final: true,
        });
        app.world_mut().flush();
        assert!(app.world().get::<Switch>(switch).unwrap().value);
        assert!(app.world().get::<Switch>(told).unwrap().value);
    }
}
