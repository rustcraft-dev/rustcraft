//! The state of the soft keyboard and that of the focused field, mirrored into one another: what
//! `soft_keyboard` does on Android, without Android.
//!
//! What the game writes reaches the keyboard later, on another thread: until then the keyboard
//! still says the text it held before, that of the field left or of the message just sent. Taking
//! it for typed would put it into the field. So after each write the mirror waits for the
//! keyboard to hold it (`Mirror::writing`).

use super::{Keyboard, INVISIBLE};

/// The updates a write is waited for. A keyboard that says something else for longer has taken
/// the write and was typed on since.
const WAIT: u32 = 30;

/// A text and what is selected of it, or its caret when the two ends are the same, in UTF-16
/// units, as Java counts them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Typed {
    pub text: String,
    pub selection: (usize, usize),
}

impl Typed {
    /// `text` with the bytes `anchor` to `focus` selected.
    pub fn from_bytes(text: String, anchor: usize, focus: usize) -> Self {
        let units = |end: usize| {
            text.char_indices()
                .take_while(|(at, _)| *at < end)
                .map(|(_, c)| c.len_utf16())
                .sum()
        };
        let selection = (units(anchor), units(focus));
        Self { text, selection }
    }

    /// The bytes selected, always on the bounds of characters.
    pub fn selected_bytes(&self) -> (usize, usize) {
        let byte = |units: usize| {
            let mut before = 0;
            for (at, c) in self.text.char_indices() {
                if before >= units {
                    return at;
                }
                before += c.len_utf16();
            }
            self.text.len()
        };
        (byte(self.selection.0), byte(self.selection.1))
    }
}

/// What a field takes.
#[derive(Clone, Copy, Debug, Default)]
pub struct Takes {
    pub keyboard: Keyboard,
    pub max_characters: Option<usize>,
}

/// What an update of the mirror asks for.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Update {
    /// What the keyboard is to hold.
    pub to_keyboard: Option<Typed>,
    /// What the field is to hold.
    pub to_field: Option<Typed>,
    /// The keyboard took a text the game wrote: it reads its text again, or it would go on with
    /// the word it was at.
    pub restart: bool,
    /// The keyboard's Enter was pressed.
    pub submitted: bool,
}

struct Writing {
    /// What the keyboard may still say: what it held before the write, and the earlier writes it
    /// had not said yet (Next takes the new line out of a field, then writes the next field).
    stale: Vec<String>,
    /// Whether the stale texts are those of another field, which this one never takes.
    of_another_field: bool,
    /// Whether the keyboard reads its text again once it holds the write.
    restart: bool,
    updates: u32,
}

impl Writing {
    /// Whether `keyboard` holds the write of `known`, or what was typed on it since: of the texts
    /// it may start from, the longest that it does start with tells.
    fn is_taken(&self, keyboard: &Typed, known: &Typed) -> bool {
        let text = keyboard.text.as_str();
        let stale = || self.stale.iter().filter(|stale| **stale != known.text);
        if stale().next().is_none() && text == known.text {
            // the caret alone was written
            return keyboard.selection == known.selection;
        }
        let from_stale = stale()
            .filter(|stale| text.starts_with(stale.as_str()))
            .map(String::len)
            .max();
        let from_known = text.starts_with(&known.text).then_some(known.text.len());
        // from none of them: it was typed over a selection
        from_stale.is_none() || from_known > from_stale
    }
}

/// The mirror of one field.
#[derive(Default)]
pub struct Mirror {
    /// What both sides hold, as last agreed.
    known: Typed,
    writing: Option<Writing>,
}

impl Mirror {
    /// Another field takes the keyboard, which held `keyboard`: it is to hold `field`.
    pub fn open(&mut self, keyboard: &Typed, field: Typed) -> Update {
        let unsaid = self.writing.take().map(|mut writing| {
            writing.stale.push(self.known.text.clone());
            writing.stale
        });
        // even when the texts are the same: the new field may want another kind of keyboard
        self.write(keyboard, field.clone(), true);
        if let Some(writing) = &mut self.writing {
            writing.stale.extend(unsaid.into_iter().flatten());
            writing.of_another_field = true;
        }
        Update {
            to_keyboard: Some(field),
            ..Default::default()
        }
    }

    /// Whether the keyboard holds the text of the field, as far as it says.
    pub fn is_settled(&self) -> bool {
        self.writing.is_none()
    }

    fn write(&mut self, keyboard: &Typed, text: Typed, restart: bool) {
        self.writing = Some(Writing {
            stale: vec![keyboard.text.clone()],
            of_another_field: false,
            restart,
            updates: 0,
        });
        self.known = text;
    }

    /// One update: what the keyboard says it holds, and what the field holds.
    pub fn update(&mut self, keyboard: Typed, field: Typed, takes: Takes) -> Update {
        let mut update = Update::default();
        if let Some(writing) = &mut self.writing {
            writing.updates += 1;
            if !writing.is_taken(&keyboard, &self.known) {
                if writing.updates < WAIT {
                    return update;
                }
                if writing.of_another_field {
                    // written again rather than heard: a password would show in the next field
                    writing.updates = 0;
                    update.to_keyboard = Some(self.known.clone());
                    return update;
                }
            }
            update.restart = writing.restart;
            self.writing = None;
        }
        if keyboard != self.known {
            let (value, submitted) = clean(&keyboard, takes);
            update.submitted = submitted;
            if value.text != keyboard.text {
                // the keyboard drops it too, or its next edit would bring it back
                self.write(&keyboard, value.clone(), true);
                update.to_keyboard = Some(value.clone());
            } else {
                self.known = value.clone();
            }
            if value != field {
                update.to_field = Some(value);
            }
        } else if field != self.known {
            // the game wrote the field (a message sent clears it), or a finger moved its caret
            let restart = field.text != self.known.text;
            self.write(&keyboard, field.clone(), restart);
            update.to_keyboard = Some(field);
        }
        update
    }
}

/// The text of the keyboard as a field takes it, and whether it holds a new line, which is the
/// keyboard's Enter. GameTextInput writes into its text the character of every key event it is
/// sent: `\n` for Enter, `\t` for Tab, `\0` for a key that has none (End, Ctrl, Escape...).
/// Control characters and invisible ones are left out: no field shows them, and some refuse them
/// (a world's name), with nothing to see of why. So is what the field would refuse: it refuses a
/// text whole.
fn clean(keyboard: &Typed, takes: Takes) -> (Typed, bool) {
    let submitted = keyboard.text.contains(['\n', '\r']);
    let mut value = Typed::default();
    let (mut units, mut characters) = (0, 0);
    for c in keyboard.text.chars() {
        let kept = !c.is_control()
            && !INVISIBLE.contains(&c)
            && takes.keyboard.takes(c)
            && takes.max_characters.is_none_or(|max| characters < max);
        if kept {
            value.text.push(c);
            characters += 1;
            // each end moves past what is kept before it
            if units < keyboard.selection.0 {
                value.selection.0 += c.len_utf16();
            }
            if units < keyboard.selection.1 {
                value.selection.1 += c.len_utf16();
            }
        }
        units += c.len_utf16();
    }
    (value, submitted)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `text`, the caret at its end.
    fn typed(text: &str) -> Typed {
        Typed::from_bytes(text.to_string(), text.len(), text.len())
    }

    /// A mirror whose two sides hold `text`.
    fn settled(text: &str) -> Mirror {
        let mut mirror = Mirror::default();
        mirror.open(&typed(""), typed(text));
        mirror.update(typed(text), typed(text), Takes::default());
        assert!(mirror.is_settled());
        mirror
    }

    #[test]
    fn what_the_player_types_goes_into_the_field() {
        let mut mirror = settled("Al");
        let update = mirror.update(typed("Alex"), typed("Al"), Takes::default());
        assert_eq!(update.to_field, Some(typed("Alex")));
        assert_eq!(update.to_keyboard, None);
        // both sides agree: nothing goes back and forth
        let update = mirror.update(typed("Alex"), typed("Alex"), Takes::default());
        assert_eq!(update, Update::default());
    }

    #[test]
    fn the_text_of_the_field_left_never_enters_the_next_one() {
        let mut mirror = settled("a password");
        let update = mirror.open(&typed("a password"), typed("Alex"));
        assert_eq!(update.to_keyboard, Some(typed("Alex")));
        // the keyboard is late, and even typed on
        for late in ["a password", "a password!"] {
            let update = mirror.update(typed(late), typed("Alex"), Takes::default());
            assert_eq!(update, Update::default());
        }
        let update = mirror.update(typed("Alex"), typed("Alex"), Takes::default());
        assert!(update.restart);
        assert_eq!(update.to_field, None);
    }

    #[test]
    fn next_leaves_the_text_of_a_field_out_of_the_next_one() {
        // the keyboard says each of the two writes late, one after the other
        let mut mirror = settled("Alex");
        let update = mirror.update(typed("Alex\n"), typed("Alex"), Takes::default());
        assert!(update.submitted);
        mirror.open(&typed("Alex\n"), typed(""));
        for late in ["Alex\n", "Alex"] {
            let update = mirror.update(typed(late), typed(""), Takes::default());
            assert_eq!(update, Update::default(), "{late:?}");
        }
        let update = mirror.update(typed("p"), typed(""), Takes::default());
        assert_eq!(update.to_field, Some(typed("p")));
    }

    #[test]
    fn a_keyboard_stuck_on_another_fields_text_is_written_again() {
        let mut mirror = settled("a password");
        mirror.open(&typed("a password"), typed(""));
        let updates: Vec<_> = (0..3 * WAIT)
            .map(|_| mirror.update(typed("a password"), typed(""), Takes::default()))
            .collect();
        assert!(updates.iter().all(|update| update.to_field.is_none()));
        assert!(updates
            .iter()
            .any(|update| update.to_keyboard == Some(typed(""))));
    }

    #[test]
    fn a_message_sent_stays_out_of_the_cleared_field() {
        let mut mirror = settled("hello");
        let update = mirror.update(typed("hello"), typed(""), Takes::default());
        assert_eq!(update.to_keyboard, Some(typed("")));
        let update = mirror.update(typed("hello"), typed(""), Takes::default());
        assert_eq!(update.to_field, None);
        // the first letter of the next message, seen along with the write
        let update = mirror.update(typed("w"), typed(""), Takes::default());
        assert_eq!(update.to_field, Some(typed("w")));
    }

    #[test]
    fn a_keyboard_that_never_says_the_write_is_heard_again() {
        let mut mirror = settled("ab");
        mirror.update(typed("ab"), typed("abc"), Takes::default());
        // the write was taken and its last letter erased in one update
        let heard = (0..=WAIT)
            .find_map(|_| {
                mirror
                    .update(typed("ab"), typed("abc"), Takes::default())
                    .to_field
            })
            .expect("the field follows the keyboard in the end");
        assert_eq!(heard, typed("ab"));
    }

    #[test]
    fn a_name_selected_in_the_field_is_selected_on_the_keyboard() {
        // or the first letter typed would add to it instead of taking its place
        let mut mirror = settled("New world");
        let selected = Typed::from_bytes("New world".into(), 0, 9);
        let update = mirror.update(typed("New world"), selected.clone(), Takes::default());
        assert_eq!(update.to_keyboard, Some(selected.clone()));
        // the keyboard is late: its caret does not undo the selection
        let update = mirror.update(typed("New world"), selected.clone(), Takes::default());
        assert_eq!(update, Update::default());
        let update = mirror.update(typed("w"), selected, Takes::default());
        assert_eq!(update.to_field, Some(typed("w")));
    }

    #[test]
    fn the_caret_moved_on_the_keyboard_moves_in_the_field() {
        let mut mirror = settled("Élise 李😀");
        let moved = Typed::from_bytes("Élise 李😀".into(), 2, 2);
        let update = mirror.update(moved.clone(), typed("Élise 李😀"), Takes::default());
        assert_eq!(update.to_field, Some(moved));
    }

    #[test]
    fn selections_go_from_bytes_to_utf16_and_back() {
        let text = "é李😀a";
        let bounds: Vec<usize> = text
            .char_indices()
            .map(|(at, _)| at)
            .chain([text.len()])
            .collect();
        for &start in &bounds {
            for &end in &bounds {
                let typed = Typed::from_bytes(text.into(), start, end);
                assert_eq!(typed.selected_bytes(), (start, end));
            }
        }
        // a keyboard may say anything
        let wild = Typed {
            text: text.into(),
            selection: (usize::MAX, 3),
        };
        let (start, end) = wild.selected_bytes();
        assert!(text.is_char_boundary(start) && text.is_char_boundary(end));
    }

    #[test]
    fn the_keyboards_enter_submits_the_text_without_its_new_line() {
        let mut mirror = settled("Élise 李");
        let update = mirror.update(typed("Élise 李\n"), typed("Élise 李"), Takes::default());
        assert!(update.submitted);
        assert_eq!(update.to_field, None);
        assert_eq!(update.to_keyboard, Some(typed("Élise 李")));
        // once
        let update = mirror.update(typed("Élise 李\n"), typed("Élise 李"), Takes::default());
        assert!(!update.submitted);
    }

    #[test]
    fn what_a_key_writes_into_the_keyboards_text_stays_out_of_the_field() {
        // End or Ctrl before the letters typed, as `adb shell input` or a hardware keyboard sends
        // them: GameTextInput writes a `\0` for a key with no character
        let (value, submitted) = clean(&typed("New world 2\u{0}Rec\t\u{200B}"), Takes::default());
        assert_eq!(value, typed("New world 2Rec"));
        assert!(!submitted);
        assert!(crate::ui::menus::worlds::check_world_name(&value.text, &[]).is_ok());
    }

    #[test]
    fn a_text_too_long_or_with_letters_among_digits_is_cut_not_refused_whole() {
        let takes = Takes {
            keyboard: Keyboard::Number,
            max_characters: Some(4),
        };
        assert_eq!(clean(&typed("12a 3456"), takes).0, typed("1234"));
    }
}
