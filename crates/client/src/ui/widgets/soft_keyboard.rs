//! The soft keyboard of a phone, for the text fields.
//!
//! It opens when a finger touches the field that has the focus, never by itself: a screen that
//! gives the focus to a field as it opens is read first. Bevy would open it with the focus
//! (`Window::ime_enabled`, which winit turns into a request to show it): `SoftKeyboard` decides
//! instead.
//!
//! On Android the text typed on it reaches the game neither as keys nor as IME events:
//! GameActivity keeps it in the state of its text input (GameTextInput), which winit leaves
//! unread. `mirror_soft_keyboard` mirrors that state and the focused field into one another, each
//! frame: what the player types goes into the field, what the game writes into the field (a sent
//! message clears it) goes back to the keyboard, and the keyboard's Enter submits.
//!
//! In landscape the keyboard covers the lower half of the screen: the screen of the field slides
//! up until the field shows above it (`keep_the_field_in_sight`).
//!
//! A field says what it holds with [`Keyboard`]: a password or a name gets a keyboard that
//! neither corrects nor completes it. Under the bullets of a password the player would never
//! see that the keyboard changed a word, and the hub would refuse it.

use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::ui::UiGlobalTransform;
use bevy::window::PrimaryWindow;

use crate::input::touch::ActiveInput;
use crate::ui::theme;

/// The frames after a finger landed in which the focus it gives counts as asked by it: picking
/// gives it a frame later.
const FOCUS_FRAMES: u32 = 3;
/// How fast the screen slides, a share of what is left of the way a second.
const SLIDE_SPEED: f32 = 16.0;

/// The soft keyboard, as the fingers ask for it.
#[derive(Resource, Default, Debug)]
pub struct SoftKeyboard {
    /// The field a finger touched, while it has the focus.
    field: Option<Entity>,
    /// Counts the touches of the field: each opens the keyboard again, if Back closed it.
    asked: u32,
    /// What the keyboard covers of the foot of the window, in physical pixels.
    pub height: f32,
}

/// What a text field holds, which picks the soft keyboard it opens (`MainActivity.keyboardKind`).
/// A field without it takes text: words, with the keyboard's suggestions and corrections.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Keyboard {
    #[default]
    Text,
    /// A password: no suggestion, no correction, nothing learnt.
    Secret,
    /// A name, a code: no suggestion, no correction, no capital letter added.
    Name,
}

impl Keyboard {
    /// The number `MainActivity.keyboardKind` takes for it.
    #[cfg(any(test, target_os = "android"))]
    fn code(self) -> i32 {
        match self {
            Keyboard::Text => 0,
            Keyboard::Secret => 1,
            Keyboard::Name => 2,
        }
    }
}

/// The last finger that landed, and the frames since.
#[derive(Default)]
struct LastTouch(Option<(Vec2, u32)>);

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<SoftKeyboard>()
        .add_systems(Update, (ask_by_touch, keep_the_field_in_sight).chain());
    #[cfg(target_os = "android")]
    app.add_systems(
        PreUpdate,
        android::mirror_soft_keyboard.after(bevy::input_focus::InputFocusSystems::Dispatch),
    )
    .add_systems(Update, android::read_keyboard_height.before(ask_by_touch))
    // after Bevy asked for winit's keyboard at a change of the focus, before winit reads it
    .add_systems(PostUpdate, android::leave_the_keyboard_to_the_mirror);
}

/// The keyboard is asked for by a finger in the field that has the focus, or that takes it.
fn ask_by_touch(
    mut keyboard: ResMut<SoftKeyboard>,
    focus: Res<InputFocus>,
    touches: Option<Res<Touches>>,
    window: Query<&Window, With<PrimaryWindow>>,
    fields: Query<&ChildOf, With<EditableText>>,
    nodes: Query<(&ComputedNode, &UiGlobalTransform)>,
    mut last: Local<LastTouch>,
) {
    let (Some(touches), Ok(window)) = (touches, window.single()) else {
        return;
    };
    if let Some((_, frames)) = &mut last.0 {
        *frames += 1;
    }
    if let Some(touch) = touches.iter_just_pressed().last() {
        last.0 = Some((touch.position() * window.scale_factor(), 0));
    }
    let focused = focus.get().filter(|entity| fields.contains(*entity));
    if keyboard.field.is_some() && keyboard.field != focused {
        keyboard.field = None;
    }
    let Some(field) = focused else {
        return;
    };
    // the frame around the text, larger than it
    let frame = fields.get(field).map_or(field, ChildOf::parent);
    let touched = last.0.is_some_and(|(point, frames)| {
        frames <= FOCUS_FRAMES
            && nodes
                .get(frame)
                .is_ok_and(|(node, transform)| node.contains_point(*transform, point))
    });
    if touched {
        last.0 = None;
        keyboard.field = Some(field);
        keyboard.asked = keyboard.asked.wrapping_add(1);
    }
}

/// How far up a screen slides for a field whose foot is at `foot` to show above a keyboard of
/// `keyboard` pixels, in a window `window` pixels high: not at all when it already does, and
/// never past the top of the window.
fn slide_for(foot: f32, field_height: f32, window: f32, keyboard: f32, margin: f32) -> f32 {
    let room = window - keyboard - margin;
    (foot - room).clamp(0.0, (foot - field_height).max(0.0))
}

/// Slides the screen of the field typed in above the soft keyboard, and back once it closes.
#[allow(clippy::type_complexity)]
fn keep_the_field_in_sight(
    keyboard: Res<SoftKeyboard>,
    (time, ui_scale, active): (Res<Time<Real>>, Res<UiScale>, Option<Res<ActiveInput>>),
    window: Query<&Window, With<PrimaryWindow>>,
    parents: Query<&ChildOf>,
    nodes: Query<(&ComputedNode, &UiGlobalTransform)>,
    mut transforms: Query<&mut UiTransform>,
    // the root of the screen that slid, and how far, in physical pixels
    mut slid: Local<Option<(Entity, f32)>>,
) {
    let Ok(window) = window.single() else {
        return;
    };
    let typed = keyboard
        .field
        .filter(|_| keyboard.height > 0.0 && active.is_none_or(|active| active.is_touch()));
    let root = typed.map(|field| parents.root_ancestor(field));
    // another screen: the last one back in its place at once
    if let Some((last, _)) = slid.filter(|(last, _)| root.is_some_and(|root| root != *last)) {
        if let Ok(mut transform) = transforms.get_mut(last) {
            transform.translation = Val2::ZERO;
        }
        *slid = None;
    }
    let Some(root) = root.or(slid.map(|(root, _)| root)) else {
        return;
    };
    let now = slid.map_or(0.0, |(_, by)| by);
    let frame = typed.and_then(|field| nodes.get(parents.get(field).ok()?.parent()).ok());
    let wanted = frame.map_or(0.0, |(node, transform)| {
        let foot = transform.translation.y + node.size().y / 2.0 + now;
        let margin = theme::space_m() * window.scale_factor() * ui_scale.0;
        let height = window.physical_height() as f32;
        slide_for(foot, node.size().y, height, keyboard.height, margin)
    });
    let step = (time.delta_secs() * SLIDE_SPEED).min(1.0);
    let mut by = now + (wanted - now) * step;
    if (wanted - by).abs() < 1.0 {
        by = wanted;
    }
    let scale = (window.scale_factor() * ui_scale.0).max(0.01);
    let Ok(mut transform) = transforms.get_mut(root) else {
        *slid = None;
        return;
    };
    let translation = Val2::px(0.0, -by / scale);
    if transform.translation != translation {
        transform.translation = translation;
    }
    *slid = (by > 0.0 || typed.is_some()).then_some((root, by));
}

/// Characters that take no room and that no key types (zero-width spaces and joiners, the word
/// joiner, the byte-order mark, the soft hyphen), which a keyboard's text may carry along.
#[cfg(any(test, target_os = "android"))]
const INVISIBLE: [char; 6] = [
    '\u{200B}', '\u{200C}', '\u{200D}', '\u{2060}', '\u{FEFF}', '\u{00AD}',
];

/// The text of the soft keyboard as a field takes it, and whether it holds a new line, which is
/// the keyboard's Enter. GameTextInput writes into its text the character of every key event it
/// is sent: `\n` for Enter, `\t` for Tab, `\0` for a key that has none (End, Ctrl, Escape...).
/// Control characters and invisible ones are left out: no field shows them, and some refuse
/// them (a world's name), with nothing to see of why.
#[cfg(any(test, target_os = "android"))]
fn from_keyboard(text: &str) -> (String, bool) {
    let submitted = text.contains(['\n', '\r']);
    let value = text
        .chars()
        .filter(|c| !c.is_control() && !INVISIBLE.contains(c))
        .collect();
    (value, submitted)
}

#[cfg(target_os = "android")]
mod android {
    use bevy::android::android_activity::input::{TextInputState, TextSpan};
    use bevy::ecs::message::MessageCursor;
    use bevy::ecs::system::NonSendMarker;
    use bevy::input::keyboard::{Key, KeyboardInput};
    use bevy::input::ButtonState;
    use bevy::input_focus::InputFocus;
    use bevy::prelude::*;
    use bevy::text::EditableText;
    use bevy::window::PrimaryWindow;

    use super::{Keyboard, SoftKeyboard};
    use crate::ui::widgets::text_field::set_text;

    /// A real Enter within this many frames of the keyboard's new line already submitted it.
    const ENTER_FRAMES: u32 = 3;

    /// What the mirror last saw.
    #[derive(Default)]
    pub(super) struct Mirror {
        /// The text field it mirrors, the focused one.
        field: Option<Entity>,
        /// The touches of the field the keyboard was opened for (`SoftKeyboard::asked`).
        asked: u32,
        /// The text the keyboard holds, as last read or written.
        keyboard: String,
        /// The kind of keyboard the activity was last told of.
        kind: Keyboard,
        /// The frames since an Enter key came, a hardware keyboard's.
        since_enter: u32,
        keys: MessageCursor<KeyboardInput>,
    }

    /// The keyboard's state for `text`, the caret at its end.
    fn state_of(text: &str) -> TextInputState {
        TextInputState {
            text: text.to_string(),
            selection: TextSpan {
                start: text.len(),
                end: text.len(),
            },
            compose_region: None,
        }
    }

    /// winit asks for no keyboard of its own.
    pub(super) fn leave_the_keyboard_to_the_mirror(
        mut windows: Query<&mut Window, With<PrimaryWindow>>,
    ) {
        for mut window in &mut windows {
            if window.ime_enabled {
                window.ime_enabled = false;
            }
        }
    }

    /// What the keyboard covers of the screen, which Android says from its version 11 on; before,
    /// half of the screen while it is asked for.
    pub(super) fn read_keyboard_height(
        _main_thread: NonSendMarker,
        mut keyboard: ResMut<SoftKeyboard>,
        window: Query<&Window, With<PrimaryWindow>>,
    ) {
        let height = if keyboard.field.is_none() && keyboard.height == 0.0 {
            0.0
        } else if bevy::android::ANDROID_APP
            .get()
            .is_some_and(|app| app.config().sdk_version() < 30)
        {
            let half = window
                .single()
                .map_or(0.0, |window| window.physical_height() as f32 / 2.0);
            if keyboard.field.is_some() {
                half
            } else {
                0.0
            }
        } else {
            crate::platform::activity::ask("keyboardHeight") as f32
        };
        if keyboard.height != height {
            keyboard.height = height;
        }
    }

    /// Mirrors the soft keyboard and the focused text field (see the module). On the main
    /// thread (`NonSendMarker`), the one winit reads the activity's input on: GameTextInput's
    /// state has no lock. After the focused keys are dispatched, so that an edit Bevy made of a
    /// key this frame (a hardware keyboard's Backspace) comes before the keyboard's text, which
    /// already holds it.
    pub(super) fn mirror_soft_keyboard(
        _main_thread: NonSendMarker,
        focus: Res<InputFocus>,
        mut fields: Query<&mut EditableText>,
        kinds: Query<&Keyboard>,
        window: Query<Entity, With<PrimaryWindow>>,
        soft_keyboard: Res<SoftKeyboard>,
        mut keys: ResMut<Messages<KeyboardInput>>,
        mut mirror: Local<Mirror>,
    ) {
        let Some(app) = bevy::android::ANDROID_APP.get() else {
            return;
        };
        let Mirror {
            keys: cursor,
            since_enter,
            ..
        } = &mut *mirror;
        *since_enter = since_enter.saturating_add(1);
        if cursor
            .read(&keys)
            .any(|key| key.key_code == KeyCode::Enter && key.state == ButtonState::Pressed)
        {
            *since_enter = 0;
        }

        let focused = focus.get().filter(|entity| fields.contains(*entity));
        if focused != mirror.field {
            mirror.field = focused;
            match focused {
                Some(field) => {
                    // before the text, so that the keyboard opens as the field wants it
                    let kind = kinds.get(field).copied().unwrap_or_default();
                    if kind != mirror.kind {
                        mirror.kind = kind;
                        crate::platform::activity::tell("keyboardKind", kind.code());
                    }
                    let value = fields
                        .get(field)
                        .map(|text| text.value().to_string())
                        .unwrap_or_default();
                    app.set_text_input_state(state_of(&value));
                    mirror.keyboard = value;
                }
                None => app.hide_soft_input(false),
            }
            return;
        }
        let Some(field) = focused else {
            return;
        };
        // each touch of the field opens the keyboard, which Back may have closed
        if soft_keyboard.field == Some(field) && soft_keyboard.asked != mirror.asked {
            mirror.asked = soft_keyboard.asked;
            app.show_soft_input(false);
        }
        let Ok(mut text) = fields.get_mut(field) else {
            return;
        };
        let keyboard = app.text_input_state().text;
        if keyboard != mirror.keyboard {
            // the player typed: the field takes the keyboard's text, less what no field holds
            // (`from_keyboard`)
            let (value, submitted) = super::from_keyboard(&keyboard);
            if text.value().to_string() != value {
                set_text(&mut text, &value);
            }
            if value == keyboard {
                mirror.keyboard = keyboard;
            } else {
                // the keyboard drops it too, or its next edit would bring it back
                app.set_text_input_state(state_of(&value));
                mirror.keyboard = value;
            }
            if submitted {
                // Done closes the keyboard, as in any app; a touch opens it again
                app.hide_soft_input(false);
                if mirror.since_enter > ENTER_FRAMES {
                    if let Ok(window) = window.single() {
                        press_enter(&mut keys, window);
                    }
                }
            }
        } else {
            // the game wrote the field (a message sent clears it, a completion fills it): the
            // keyboard takes it, or its next edit would bring the old text back
            let value = text.value().to_string();
            if value != mirror.keyboard {
                app.set_text_input_state(state_of(&value));
                mirror.keyboard = value;
            }
        }
    }

    /// An Enter key pressed and released, as a hardware keyboard sends it: the focused field
    /// submits (`text_field::Submit`), the chat sends.
    fn press_enter(keys: &mut Messages<KeyboardInput>, window: Entity) {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            keys.write(KeyboardInput {
                key_code: KeyCode::Enter,
                logical_key: Key::Enter,
                state,
                text: None,
                repeat: false,
                window,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_screen_slides_no_more_than_its_field_needs() {
        // above the keyboard already
        assert_eq!(slide_for(200.0, 40.0, 1000.0, 500.0, 10.0), 0.0);
        // at the foot of the window: just above the keyboard
        let by = slide_for(900.0, 40.0, 1000.0, 500.0, 10.0);
        assert_eq!(900.0 - by, 490.0);
        // a keyboard over nearly the whole window leaves the field at its top
        assert_eq!(slide_for(900.0, 40.0, 1000.0, 990.0, 10.0), 860.0);
        assert_eq!(slide_for(900.0, 40.0, 1000.0, 0.0, 10.0), 0.0);
    }

    #[test]
    fn what_a_key_writes_into_the_keyboards_text_stays_out_of_the_field() {
        // End or Ctrl before the letters typed, as `adb shell input` or a hardware keyboard sends
        // them: GameTextInput writes a `\0` for a key with no character
        let (value, submitted) = from_keyboard("New world 2\u{0}Rec\t\u{200B}");
        assert_eq!(value, "New world 2Rec");
        assert!(!submitted);
        assert!(crate::ui::menus::worlds::check_world_name(&value, &[]).is_ok());
    }

    #[test]
    fn each_kind_of_keyboard_has_its_own_code_and_text_is_the_activitys_default() {
        let kinds = [Keyboard::Text, Keyboard::Secret, Keyboard::Name];
        for (i, a) in kinds.iter().enumerate() {
            for b in &kinds[i + 1..] {
                assert_ne!(a.code(), b.code(), "{a:?} and {b:?}");
            }
        }
        // MainActivity starts with the keyboard of text, before any field says otherwise
        assert_eq!(Keyboard::default().code(), 0);
    }

    #[test]
    fn the_keyboards_enter_submits_the_text_without_its_new_line() {
        let (value, submitted) = from_keyboard("Alex\n");
        assert_eq!(value, "Alex");
        assert!(submitted);
        // letters of every script stay
        assert_eq!(from_keyboard("Élise 李").0, "Élise 李");
    }
}
