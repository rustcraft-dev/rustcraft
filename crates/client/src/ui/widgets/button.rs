//! The themed button: a `ui_widgets` button with the bevelled, raised look of the UI.
//!
//! Callers observe `On<Activate>` on the entity; disabling it is inserting `InteractionDisabled`.

use bevy::{
    ecs::entity::EntityHashSet,
    input::{keyboard::KeyboardInput, ButtonState},
    input_focus::{tab_navigation::TabIndex, FocusedInput},
    picking::hover::Hovered,
    prelude::*,
    ui::{InteractionDisabled, Pressed},
    ui_widgets::Button as UiButton,
};

use super::focus::FocusRing;
use crate::ui::theme;

/// The look of a button.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum ButtonVariant {
    #[default]
    Default,
    /// The one primary action of a screen, in ember orange (Play, Join).
    Primary,
    /// A destructive action (Delete, Quit), in red.
    Danger,
    /// No surface until the cursor is over it.
    Ghost,
}

/// Marks a button built by `button`, and keeps its look in step with its state. Its bevel, a light
/// strip along the top and a dark one along the bottom inside its border, is added with it.
#[derive(Component)]
#[require(UiTransform)]
pub struct ThemedButton(pub ButtonVariant);

/// A strip of the bevel of a button, inside its border: along the top or along the bottom.
#[derive(Component)]
pub(crate) struct BevelStrip {
    top: bool,
}

/// A themed button showing `label`. Observe `On<Activate>` on it.
pub fn button(label: &str, variant: ButtonVariant, font: Handle<Font>) -> impl Bundle {
    let colors = button_colors(variant, false, false, false);
    (
        // the widget before the label: its `Role::Button` must win over the label's default node
        UiButton,
        AccessibleLabel::new(label),
        TabIndex(0),
        Hovered::default(),
        FocusRing,
        ThemedButton(variant),
        Node {
            border: UiRect::all(px(theme::bevel_width())),
            padding: UiRect::axes(px(theme::space_l()), px(theme::space_s())),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        colors.border,
        BackgroundColor(colors.background),
        children![(
            Text::new(label),
            TextFont {
                font: font.into(),
                font_size: px(theme::font_button()).into(),
                ..default()
            },
            TextColor(colors.text),
        )],
    )
}

/// A themed button for a narrow panel: less room around a smaller label.
pub fn small_button(
    commands: &mut Commands,
    label: &str,
    variant: ButtonVariant,
    font: &Handle<Font>,
) -> Entity {
    let entity = commands.spawn(button(label, variant, font.clone())).id();
    commands.queue(move |world: &mut World| {
        let padding = UiRect::axes(px(theme::space_s()), px(theme::space_xs()));
        shrink(world, entity, padding);
    });
    entity
}

/// Makes `control`, a button or a tab, as small as a narrow panel needs: `padding` around a
/// smaller label.
pub fn shrink(world: &mut World, control: Entity, padding: UiRect) {
    let Ok(mut entity) = world.get_entity_mut(control) else {
        return;
    };
    if let Some(mut node) = entity.get_mut::<Node>() {
        node.padding = padding;
    }
    let children: Vec<Entity> = entity
        .get::<Children>()
        .map(|children| children.to_vec())
        .unwrap_or_default();
    for child in children {
        if let Some(mut font) = world.get_mut::<TextFont>(child) {
            font.font_size = px(theme::font_button_s()).into();
        }
    }
}

/// Draws the label of a button built by `button` at `size`: the wide buttons of the home screen,
/// the one primary action of a detail pane.
pub fn label_size(size: f32) -> impl EntityCommand {
    move |mut button: EntityWorldMut| {
        let children: Vec<Entity> = button
            .get::<Children>()
            .map(|children| children.to_vec())
            .unwrap_or_default();
        button.world_scope(|world| {
            for child in children {
                if let Some(mut font) = world.get_mut::<TextFont>(child) {
                    font.font_size = px(size).into();
                }
            }
        });
    }
}

/// Shows `label` on a button built by `button`: its text and its accessible label.
pub fn set_label(label: &str) -> impl EntityCommand {
    let label = label.to_string();
    move |mut button: EntityWorldMut| {
        button.insert(AccessibleLabel::new(label.clone()));
        let children: Vec<Entity> = button
            .get::<Children>()
            .map(|children| children.to_vec())
            .unwrap_or_default();
        button.world_scope(|world| {
            for child in children {
                if let Some(mut text) = world.get_mut::<Text>(child) {
                    text.0.clone_from(&label);
                }
            }
        });
    }
}

/// Disables or enables the button `entity`, `was` or not disabled, when `wanted` is not `was`.
pub fn set_disabled(commands: &mut Commands, entity: Entity, was: bool, wanted: bool) {
    if wanted && !was {
        commands.entity(entity).insert(InteractionDisabled);
    } else if was && !wanted {
        commands.entity(entity).remove::<InteractionDisabled>();
    }
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, (style_buttons, style_released_buttons))
        .add_observer(add_bevel)
        .add_observer(forward_keypad_enter);
}

/// Gives a new themed button its bevel: two strips inside its border, which take no click.
fn add_bevel(event: On<Add<ThemedButton>>, mut commands: Commands) {
    let button = event.event_target();
    for top in [true, false] {
        let mut node = Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            ..default()
        };
        if top {
            node.top = px(0);
        } else {
            node.bottom = px(0);
        }
        commands.spawn((
            BevelStrip { top },
            node,
            BackgroundColor(Color::NONE),
            Pickable::IGNORE,
            ChildOf(button),
        ));
    }
}

/// Bevy's button matches the physical Enter key. Forward keypad Enter through its
/// activation path while preserving the original key in the input state.
fn forward_keypad_enter(
    mut event: On<FocusedInput<KeyboardInput>>,
    buttons: Query<(), With<UiButton>>,
    mut commands: Commands,
) {
    let input = &event.input;
    if input.key_code == KeyCode::NumpadEnter
        && input.state == ButtonState::Pressed
        && !input.repeat
        && buttons.contains(event.focused_entity)
    {
        event.propagate(false);
        let mut enter = event.event().clone();
        enter.input.key_code = KeyCode::Enter;
        commands.trigger(enter);
    }
}

/// The colours of a button in a given state.
struct ButtonColors {
    background: Color,
    border: BorderColor,
    text: Color,
    /// The strip along the top inside the border, and its height.
    top: (Color, f32),
    /// The strip along the bottom inside the border, and its height.
    bottom: (Color, f32),
    /// How far up the button rises under the cursor, in logical pixels; down when pressed.
    lift: f32,
    /// The glow around the primary action under the cursor.
    glow: Option<Color>,
}

fn button_colors(
    variant: ButtonVariant,
    hovered: bool,
    pressed: bool,
    disabled: bool,
) -> ButtonColors {
    // a disabled button ignores the cursor
    let (hovered, pressed) = (hovered && !disabled, pressed && !disabled);
    // at rest a light top and a dark bottom; pressed, the bevel turns over
    let (top_height, bottom_height) = if pressed { (3.0, 1.0) } else { (2.0, 3.0) };
    let lift = if pressed {
        -1.0
    } else if hovered {
        1.0
    } else {
        0.0
    };
    let mut glow = None;
    let (background, border, text, top, bottom) = match variant {
        ButtonVariant::Default if pressed => (
            theme::raise_hover(),
            theme::accent_lo(),
            theme::strong(),
            theme::bevel_lo(),
            theme::bevel_hi(),
        ),
        ButtonVariant::Default if hovered => (
            theme::raise_hover(),
            theme::line_hover(),
            theme::strong(),
            theme::line(),
            theme::bevel_lo(),
        ),
        ButtonVariant::Default => (
            theme::raise(),
            theme::line_strong(),
            theme::text(),
            theme::bevel_hi(),
            theme::bevel_lo(),
        ),
        ButtonVariant::Primary => {
            if hovered && !pressed {
                glow = Some(theme::accent().with_alpha(0.45));
            }
            let (light, dark) = if pressed {
                (theme::accent_lo(), theme::accent_hi())
            } else {
                (theme::accent_hi(), theme::accent_lo())
            };
            (
                if hovered || pressed {
                    theme::accent_hover()
                } else {
                    theme::accent()
                },
                theme::accent_lo(),
                theme::accent_text(),
                light,
                dark,
            )
        }
        ButtonVariant::Danger if hovered || pressed => (
            theme::danger_ground_hover(),
            theme::danger_line_hover(),
            theme::danger_text_hover(),
            if pressed {
                theme::danger_lo()
            } else {
                Color::NONE
            },
            if pressed {
                Color::NONE
            } else {
                theme::danger_lo()
            },
        ),
        ButtonVariant::Danger => (
            theme::danger_ground(),
            theme::danger_line(),
            theme::danger_text(),
            Color::NONE,
            theme::danger_lo(),
        ),
        ButtonVariant::Ghost if hovered || pressed => (
            theme::raise_hover(),
            theme::line_hover(),
            theme::strong(),
            Color::NONE,
            Color::NONE,
        ),
        ButtonVariant::Ghost => (
            Color::NONE,
            Color::NONE,
            theme::text(),
            Color::NONE,
            Color::NONE,
        ),
    };
    let fade = |color: Color| {
        if disabled {
            color.with_alpha(color.alpha() * theme::disabled_alpha())
        } else {
            color
        }
    };
    ButtonColors {
        background: fade(background),
        border: BorderColor::all(fade(border)),
        text: fade(text),
        top: (fade(top), top_height),
        bottom: (fade(bottom), bottom_height),
        lift,
        glow,
    }
}

type StateChanged = Or<(
    Changed<Hovered>,
    Added<Pressed>,
    Added<InteractionDisabled>,
    Added<ThemedButton>,
)>;

type Buttons<'w, 's> = Query<
    'w,
    's,
    (
        &'static ThemedButton,
        &'static Hovered,
        Has<Pressed>,
        Has<InteractionDisabled>,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
        &'static mut UiTransform,
        Option<&'static mut BoxShadow>,
        &'static Children,
    ),
>;

/// The parts of a button its look reaches: the colour of its label, and its bevel.
type ButtonParts<'w, 's> = Query<
    'w,
    's,
    (
        Option<&'static mut TextColor>,
        Option<(
            &'static BevelStrip,
            &'static mut Node,
            &'static mut BackgroundColor,
        )>,
    ),
    Without<ThemedButton>,
>;

/// Applies the look of a button to itself, to its label and to its bevel.
fn apply_style(
    button: Entity,
    buttons: &mut Buttons,
    parts: &mut ButtonParts,
    commands: &mut Commands,
) {
    let Ok((
        variant,
        hovered,
        pressed,
        disabled,
        mut background,
        mut border,
        mut transform,
        shadow,
        children,
    )) = buttons.get_mut(button)
    else {
        return;
    };
    let colors = button_colors(variant.0, hovered.0, pressed, disabled);
    background.0 = colors.background;
    *border = colors.border;
    let translation = Val2::px(0.0, -colors.lift);
    if transform.translation != translation {
        transform.translation = translation;
    }
    match (colors.glow, shadow) {
        (Some(color), Some(mut shadow)) => *shadow = glow(color),
        (Some(color), None) => {
            commands.entity(button).insert(glow(color));
        }
        (None, Some(mut shadow)) if !shadow.0.is_empty() => shadow.0.clear(),
        (None, _) => {}
    }
    for child in children {
        let Ok((text, strip)) = parts.get_mut(*child) else {
            continue;
        };
        if let Some(mut text) = text {
            text.0 = colors.text;
        }
        if let Some((strip, mut node, mut strip_background)) = strip {
            let (color, height) = if strip.top { colors.top } else { colors.bottom };
            strip_background.0 = color;
            node.height = px(height);
        }
    }
}

/// The glow of the primary action under the cursor.
fn glow(color: Color) -> BoxShadow {
    BoxShadow(vec![ShadowStyle {
        color,
        x_offset: px(0),
        y_offset: px(0),
        spread_radius: px(0),
        blur_radius: px(18),
    }])
}

pub(crate) fn style_buttons(
    changed: Query<Entity, (With<ThemedButton>, StateChanged)>,
    new_strips: Query<&ChildOf, Added<BevelStrip>>,
    mut buttons: Buttons,
    mut parts: ButtonParts,
    mut commands: Commands,
) {
    let entities: EntityHashSet = changed
        .iter()
        .chain(new_strips.iter().map(ChildOf::parent))
        .collect();
    for button in entities {
        apply_style(button, &mut buttons, &mut parts, &mut commands);
    }
}

/// Restyles the buttons that stopped being pressed or disabled.
fn style_released_buttons(
    mut released: RemovedComponents<Pressed>,
    mut enabled: RemovedComponents<InteractionDisabled>,
    mut buttons: Buttons,
    mut parts: ButtonParts,
    mut commands: Commands,
) {
    let entities: EntityHashSet = released.read().chain(enabled.read()).collect();
    for button in entities {
        apply_style(button, &mut buttons, &mut parts, &mut commands);
    }
}

#[cfg(test)]
mod tests {
    use accesskit::Role;
    use bevy::a11y::AccessibilityNode;

    use super::*;

    fn edges(border: &BorderColor) -> [Color; 4] {
        [border.top, border.left, border.bottom, border.right]
    }

    const VARIANTS: [ButtonVariant; 4] = [
        ButtonVariant::Default,
        ButtonVariant::Primary,
        ButtonVariant::Danger,
        ButtonVariant::Ghost,
    ];

    #[test]
    fn a_button_rises_under_the_cursor_and_sinks_when_pressed() {
        for variant in VARIANTS {
            let rest = button_colors(variant, false, false, false);
            let hover = button_colors(variant, true, false, false);
            let pressed = button_colors(variant, true, true, false);
            assert!(
                pressed.lift < rest.lift && rest.lift < hover.lift,
                "{variant:?}"
            );
            // pressed, the bevel turns over: the thick strip goes to the top
            assert!(pressed.top.1 > pressed.bottom.1, "{variant:?}");
            assert!(rest.top.1 < rest.bottom.1, "{variant:?}");
        }
    }

    #[test]
    fn every_variant_changes_on_hover() {
        for variant in VARIANTS {
            let rest = button_colors(variant, false, false, false);
            let hover = button_colors(variant, true, false, false);
            assert_ne!(rest.background, hover.background, "{variant:?}");
        }
    }

    #[test]
    fn a_disabled_button_fades_and_ignores_the_cursor() {
        for variant in VARIANTS {
            let normal = button_colors(variant, false, false, false);
            let disabled = button_colors(variant, false, false, true);
            let fades = |normal: Color, faded: Color| {
                assert_eq!(faded.alpha(), normal.alpha() * theme::disabled_alpha());
            };
            fades(normal.background, disabled.background);
            fades(normal.text, disabled.text);
            fades(normal.top.0, disabled.top.0);
            fades(normal.bottom.0, disabled.bottom.0);
            for (n, d) in edges(&normal.border)
                .into_iter()
                .zip(edges(&disabled.border))
            {
                fades(n, d);
            }
            // the cursor changes nothing
            let touched = button_colors(variant, true, true, true);
            assert_eq!(touched.background, disabled.background);
            assert_eq!(edges(&touched.border), edges(&disabled.border));
            assert_eq!(touched.text, disabled.text);
            assert_eq!(touched.lift, disabled.lift);
            assert!(touched.glow.is_none());
        }
    }

    #[test]
    fn the_variants_differ_and_a_ghost_has_no_surface_at_rest() {
        let rest = |variant| button_colors(variant, false, false, false);
        let grounds: Vec<Color> = VARIANTS.iter().map(|&v| rest(v).background).collect();
        for (i, a) in grounds.iter().enumerate() {
            for b in &grounds[i + 1..] {
                assert_ne!(a, b);
            }
        }
        let ghost = rest(ButtonVariant::Ghost);
        assert_eq!(ghost.background.alpha(), 0.0);
        assert!(edges(&ghost.border).iter().all(|edge| edge.alpha() == 0.0));
        // only the primary action glows
        for variant in VARIANTS {
            let glows = button_colors(variant, true, false, false).glow.is_some();
            assert_eq!(glows, variant == ButtonVariant::Primary, "{variant:?}");
        }
    }

    #[test]
    fn a_new_button_gets_its_bevel_styled() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_plugins(plugin);
        let id = app
            .world_mut()
            .spawn(button("Play", ButtonVariant::Primary, Handle::default()))
            .id();
        app.update();
        app.update();
        let strips: Vec<_> = app
            .world()
            .get::<Children>(id)
            .unwrap()
            .iter()
            .filter_map(|child| app.world().get::<BevelStrip>(child).map(|_| child))
            .collect();
        assert_eq!(strips.len(), 2);
        for strip in strips {
            let node = app.world().get::<Node>(strip).unwrap();
            assert_ne!(node.height, Val::Auto, "a styled strip has its height");
        }
    }

    #[test]
    fn a_button_has_the_button_role_and_its_label() {
        let mut world = World::new();
        let id = world
            .spawn(button("Play", ButtonVariant::Default, Handle::default()))
            .id();
        let node = world.get::<AccessibilityNode>(id).unwrap();
        assert_eq!(node.role(), Role::Button);
        assert_eq!(node.label(), Some("Play"));
    }
}
