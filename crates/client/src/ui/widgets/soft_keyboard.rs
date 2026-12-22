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
//! frame (`mirror`): what the player types goes into the field, what the game writes into the
//! field (a sent message clears it) goes back to the keyboard, the caret and the selection too,
//! and the keyboard's Enter submits, or goes to the next field of a form ([`NextField`]).
//!
//! In landscape the keyboard covers the lower half of the screen: the screen of the field slides
//! up until the field shows above it (`keep_the_field_in_sight`).
//!
//! A finger held on the field brings Android's own menu to paste ([`Held`]): most keyboards hide
//! their clipboard from a password or a code, which are what a player pastes.
//!
//! A field says what it holds with [`Keyboard`]: a password or a name gets a keyboard that
//! neither corrects nor completes it. Under the bullets of a password the player would never
//! see that the keyboard changed a word, and the hub would refuse it.

use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use bevy::text::{EditableText, TextEdit};
use bevy::ui::UiGlobalTransform;
use bevy::ui_widgets::SelectAllOnFocus;
use bevy::window::PrimaryWindow;

use crate::input::touch::ActiveInput;
use crate::ui::theme;

#[cfg(any(test, target_os = "android"))]
mod mirror;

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
    /// A name, a code, an address: no suggestion, no correction, no capital letter added.
    Name,
    /// A whole number: the digits alone.
    Number,
}

impl Keyboard {
    /// The number `MainActivity.keyboardKind` takes for it.
    #[cfg(any(test, target_os = "android"))]
    fn code(self) -> i32 {
        match self {
            Keyboard::Text => 0,
            Keyboard::Secret => 1,
            Keyboard::Name => 2,
            Keyboard::Number => 3,
        }
    }

    /// Whether a field of this kind takes `c`.
    #[cfg(any(test, target_os = "android"))]
    fn takes(self, c: char) -> bool {
        self != Keyboard::Number || c.is_ascii_digit()
    }
}

/// The field that comes after this one in its form: the soft keyboard's Enter goes to it while it
/// shows, instead of submitting a form half filled.
#[derive(Component, Clone, Copy, Debug)]
pub struct NextField(#[cfg_attr(not(target_os = "android"), allow(dead_code))] pub Entity);

/// How long a finger is held on a field for the menu, in seconds, as Android's long press.
#[cfg(any(test, target_os = "android"))]
const HOLD: f32 = 0.5;
/// How far it may slip meanwhile, in logical pixels.
#[cfg(any(test, target_os = "android"))]
const SLIP: f32 = 12.0;

/// A finger held on the field typed in.
#[cfg(any(test, target_os = "android"))]
#[derive(Default)]
struct Held {
    finger: Option<u64>,
    seconds: f32,
    slipped: bool,
}

#[cfg(any(test, target_os = "android"))]
impl Held {
    /// One frame of `seconds`, with the finger on the field and how far it is from where it
    /// landed. Says once a press that it has been held long enough.
    fn update(&mut self, finger: Option<(u64, f32)>, seconds: f32) -> bool {
        let Some((id, slip)) = finger else {
            *self = Self::default();
            return false;
        };
        if self.finger != Some(id) {
            *self = Self {
                finger: Some(id),
                ..Default::default()
            };
        }
        self.slipped |= slip > SLIP;
        let before = self.seconds;
        self.seconds += seconds;
        !self.slipped && before < HOLD && self.seconds >= HOLD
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
    .add_systems(Update, android::offer_to_paste.after(ask_by_touch))
    // after Bevy asked for winit's keyboard at a change of the focus, before winit reads it
    .add_systems(PostUpdate, android::leave_the_keyboard_to_the_mirror);
}

/// The keyboard is asked for by a finger in the field that has the focus, or that takes it. The
/// first finger in a field selected whole as it takes the focus (`SelectAllOnFocus`) leaves it so
/// once it lifts: it only opens the keyboard, and what is typed takes the place of the text. The
/// next ones place the caret.
fn ask_by_touch(
    mut keyboard: ResMut<SoftKeyboard>,
    focus: Res<InputFocus>,
    touches: Option<Res<Touches>>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut fields: Query<(&ChildOf, &mut EditableText, Has<SelectAllOnFocus>)>,
    nodes: Query<(&ComputedNode, &UiGlobalTransform)>,
    mut last: Local<LastTouch>,
    mut to_select: Local<Option<Entity>>,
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
        *to_select = None;
        return;
    };
    if touches.iter().next().is_none() && to_select.take() == Some(field) {
        if let Ok((_, mut text, _)) = fields.get_mut(field) {
            // not over what a finger that slid has selected
            text.queue_edit(TextEdit::SelectAllIfCollapsed);
        }
    }
    // the frame around the text, larger than it
    let frame = fields.get(field).map_or(field, |(of, ..)| of.parent());
    let touched = last.0.is_some_and(|(point, frames)| {
        frames <= FOCUS_FRAMES
            && nodes
                .get(frame)
                .is_ok_and(|(node, transform)| node.contains_point(*transform, point))
    });
    if touched {
        last.0 = None;
        if keyboard.field.is_none() && fields.get(field).is_ok_and(|(.., whole)| whole) {
            *to_select = Some(field);
        }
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
    touches: Option<Res<Touches>>,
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
    // under a finger nothing moves: the press on a button takes the focus of the field, and the
    // screen sliding back would take the button from under it (Send, in the chat)
    if touches.is_some_and(|touches| touches.iter().next().is_some()) {
        return;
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

#[cfg(target_os = "android")]
mod android {
    use bevy::android::android_activity::input::{TextInputState, TextSpan};
    use bevy::android::android_activity::AndroidApp;
    use bevy::ecs::message::MessageCursor;
    use bevy::ecs::system::NonSendMarker;
    use bevy::input::keyboard::{Key, KeyboardInput};
    use bevy::input::ButtonState;
    use bevy::input_focus::{FocusCause, InputFocus};
    use bevy::prelude::*;
    use bevy::text::{EditableText, FontCx, LayoutCx, TextEdit};
    use bevy::ui::UiGlobalTransform;
    use bevy::window::PrimaryWindow;

    use super::mirror::{Mirror, Takes, Typed};
    use super::{Held, Keyboard, NextField, SoftKeyboard};

    /// A real Enter within this many frames of the keyboard's new line already submitted it.
    const ENTER_FRAMES: u32 = 3;
    /// What `MainActivity.keyboardKind` takes when no text field has the focus.
    const NO_FIELD: i32 = -1;
    /// Added to the kind of a field that another follows: the keyboard's Enter reads Next.
    const NEXT: i32 = 16;

    /// What the mirror last saw.
    #[derive(Default)]
    pub(super) struct Mirrored {
        /// The text field mirrored, the focused one.
        field: Option<Entity>,
        mirror: Mirror,
        /// The touches of the field the keyboard was opened for (`SoftKeyboard::asked`).
        asked: u32,
        /// The frames since an Enter key came, a hardware keyboard's.
        since_enter: u32,
        keys: MessageCursor<KeyboardInput>,
    }

    fn read_keyboard(app: &AndroidApp) -> Typed {
        let state = app.text_input_state();
        // no selection is -1, past any text once unsigned
        let selection = (state.selection.start, state.selection.end);
        let units = state.text.encode_utf16().count();
        Typed {
            text: state.text,
            selection: (selection.0.min(units), selection.1.min(units)),
        }
    }

    fn write_keyboard(app: &AndroidApp, typed: &Typed) {
        app.set_text_input_state(TextInputState {
            text: typed.text.clone(),
            selection: TextSpan {
                start: typed.selection.0,
                end: typed.selection.1,
            },
            compose_region: None,
        });
    }

    fn read_field(text: &EditableText) -> Typed {
        let selection = text.editor.raw_selection();
        let (anchor, focus) = (selection.anchor().index(), selection.focus().index());
        // Java's selections go forward
        Typed::from_bytes(
            text.value().to_string(),
            anchor.min(focus),
            anchor.max(focus),
        )
    }

    /// Writes the field at once, not as edits: no edit selects a range, and the field refuses
    /// a text whole.
    fn write_field(
        text: &mut EditableText,
        typed: &Typed,
        fonts: &mut FontCx,
        layouts: &mut LayoutCx,
    ) {
        if text.value().to_string() != typed.text {
            text.editor.set_text(&typed.text);
        }
        let (start, end) = typed.selected_bytes();
        text.editor
            .driver(fonts, &mut layouts.0)
            .select_byte_range(start, end);
        // changes nothing, and scrolls the field to its caret
        text.queue_edit(TextEdit::clear_ime_compose());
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

    /// A finger held on the field typed in brings the menu that pastes: what it pastes comes as
    /// text typed.
    pub(super) fn offer_to_paste(
        (keyboard, time): (Res<SoftKeyboard>, Res<Time<Real>>),
        touches: Option<Res<Touches>>,
        window: Query<&Window, With<PrimaryWindow>>,
        parents: Query<&ChildOf>,
        nodes: Query<(&ComputedNode, &UiGlobalTransform)>,
        mut held: Local<Held>,
    ) {
        let finger = keyboard.field.and_then(|field| {
            let touch = touches.as_ref()?.iter().next()?;
            let point = touch.position() * window.single().ok()?.scale_factor();
            let (node, transform) = nodes.get(parents.get(field).ok()?.parent()).ok()?;
            node.contains_point(*transform, point)
                .then(|| (touch.id(), touch.distance().length()))
        });
        if held.update(finger, time.delta_secs()) {
            crate::platform::activity::tell("pasteMenu", 0);
        }
    }

    /// Mirrors the soft keyboard and the focused text field (see the module). On the main
    /// thread (`NonSendMarker`), the one winit reads the activity's input on. After the focused
    /// keys are dispatched, which queue edits of the field: it is read once they are applied.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn mirror_soft_keyboard(
        _main_thread: NonSendMarker,
        mut focus: ResMut<InputFocus>,
        mut fields: Query<(&mut EditableText, Option<&Keyboard>, Option<&NextField>)>,
        shown: Query<(&ComputedNode, &InheritedVisibility)>,
        window: Query<Entity, With<PrimaryWindow>>,
        mut soft_keyboard: ResMut<SoftKeyboard>,
        mut keys: ResMut<Messages<KeyboardInput>>,
        (mut fonts, mut layouts): (ResMut<FontCx>, ResMut<LayoutCx>),
        mut mirrored: Local<Mirrored>,
    ) {
        let Some(app) = bevy::android::ANDROID_APP.get() else {
            return;
        };
        let Mirrored {
            field: mirrored_field,
            mirror,
            asked,
            since_enter,
            keys: cursor,
        } = &mut *mirrored;
        *since_enter = since_enter.saturating_add(1);
        if cursor
            .read(&keys)
            .any(|key| key.key_code == KeyCode::Enter && key.state == ButtonState::Pressed)
        {
            *since_enter = 0;
        }

        let focused = focus.get().filter(|entity| fields.contains(*entity));
        let Some(field) = focused else {
            if mirrored_field.take().is_some() {
                app.hide_soft_input(false);
                crate::platform::activity::tell("keyboardKind", NO_FIELD);
            }
            return;
        };
        let Ok((mut text, kind, next)) = fields.get_mut(field) else {
            return;
        };
        // about to change: read next frame, with what the edits make of it
        if !text.pending_edits.is_empty() || text.pending_paste.is_some() {
            return;
        }
        let kind = kind.copied().unwrap_or_default();
        let next = next.map(|next| next.0).filter(|next| {
            shown
                .get(*next)
                .is_ok_and(|(node, visible)| visible.get() && node.size().min_element() > 0.0)
        });
        let keyboard = read_keyboard(app);
        let update = if *mirrored_field != Some(field) {
            *mirrored_field = Some(field);
            mirror.open(&keyboard, read_field(&text))
        } else {
            let takes = Takes {
                keyboard: kind,
                max_characters: text.max_characters,
            };
            mirror.update(keyboard, read_field(&text), takes)
        };
        if let Some(typed) = &update.to_keyboard {
            write_keyboard(app, typed);
        }
        if let Some(typed) = &update.to_field {
            write_field(&mut text, typed, &mut fonts, &mut layouts);
        }
        if update.restart {
            let code = kind.code() + if next.is_some() { NEXT } else { 0 };
            crate::platform::activity::tell("keyboardKind", code);
        }
        // each touch of the field opens the keyboard, which Back may have closed, once it holds
        // the field's text
        if soft_keyboard.field == Some(field)
            && soft_keyboard.asked != *asked
            && mirror.is_settled()
        {
            *asked = soft_keyboard.asked;
            app.show_soft_input(false);
        }
        if update.submitted {
            if let Some(next) = next {
                focus.set(next, FocusCause::Navigated);
                soft_keyboard.field = Some(next);
                soft_keyboard.asked = soft_keyboard.asked.wrapping_add(1);
                return;
            }
            // Done closes the keyboard, as in any app; a touch opens it again
            app.hide_soft_input(false);
            if *since_enter > ENTER_FRAMES {
                if let Ok(window) = window.single() {
                    press_enter(&mut keys, window);
                }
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
    fn a_finger_held_still_asks_for_the_menu_once_and_a_slide_never_does() {
        let hold = |slip: f32| {
            let mut held = Held::default();
            let frames = (4.0 * HOLD / 0.1) as usize;
            (0..frames)
                .filter(|_| held.update(Some((7, slip)), 0.1))
                .count()
        };
        assert_eq!(hold(SLIP / 2.0), 1);
        assert_eq!(hold(SLIP * 2.0), 0);
        // two short touches are not a long one
        let mut held = Held::default();
        assert!(!held.update(Some((1, 0.0)), HOLD * 0.8));
        assert!(!held.update(None, 0.1));
        assert!(!held.update(Some((2, 0.0)), HOLD * 0.8));
    }

    #[test]
    fn each_kind_of_keyboard_has_its_own_code_and_text_is_the_activitys_default() {
        let kinds = [
            Keyboard::Text,
            Keyboard::Secret,
            Keyboard::Name,
            Keyboard::Number,
        ];
        for (i, a) in kinds.iter().enumerate() {
            for b in &kinds[i + 1..] {
                assert_ne!(a.code(), b.code(), "{a:?} and {b:?}");
            }
        }
        // MainActivity starts with the keyboard of text, before any field says otherwise
        assert_eq!(Keyboard::default().code(), 0);
    }
}
