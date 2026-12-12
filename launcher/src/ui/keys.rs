//! The keys of the window as a whole: Enter plays from the Play tab, Escape goes back. A window
//! over the page, an open menu, a field being typed in and the installation form take their keys
//! first.

use egui::{Context, Key};

use super::{App, Page, Tab};

/// What a key does where the player is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Play,
    /// Back to the list of the patch notes.
    CloseNotes,
    /// Back to the Play tab.
    Home,
}

/// Where the player is, as far as the keys care.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub page: Page,
    pub tab: Tab,
    pub notes_open: bool,
    /// A window, a menu, the sign-in screen or the update screen covers the page.
    pub covered: bool,
    /// The installation form, which reads Enter and Escape itself.
    pub form: bool,
    /// A widget has the keyboard: a field, or a button Enter would press.
    pub focused: bool,
}

/// What Escape (`escape`) or Enter does at `place`, if anything.
pub fn command(place: Place, escape: bool) -> Option<Command> {
    if place.covered || place.focused {
        return None;
    }
    let game = place.page == Page::Game;
    if game && place.tab == Tab::Installations && place.form {
        return None;
    }
    let home = game && place.tab == Tab::Play;
    match escape {
        false => home.then_some(Command::Play),
        true if home => None,
        true if game && place.tab == Tab::PatchNotes && place.notes_open => {
            Some(Command::CloseNotes)
        }
        true => Some(Command::Home),
    }
}

pub fn handle(app: &mut App, ctx: &Context) {
    let (escape, enter) = ctx.input(|i| {
        (
            i.key_pressed(Key::Escape),
            i.key_pressed(Key::Enter) && i.modifiers.is_none(),
        )
    });
    if !escape && !enter {
        return;
    }
    let place = Place {
        page: app.page,
        tab: app.tab,
        notes_open: app.notes_open.is_some(),
        covered: app.dialog.is_some()
            || app.startup.is_some()
            || app.sign_in.is_some()
            || egui::Popup::is_any_open(ctx),
        form: app.form.is_some(),
        focused: ctx.memory(|m| m.focused().is_some()),
    };
    match command(place, escape) {
        Some(Command::Play) => {
            let id = app.selected();
            app.play(ctx, &id);
        }
        Some(Command::CloseNotes) => app.notes_open = None,
        Some(Command::Home) => {
            app.page = Page::Game;
            app.tab = Tab::Play;
        }
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(page: Page, tab: Tab) -> Place {
        Place {
            page,
            tab,
            notes_open: false,
            covered: false,
            form: false,
            focused: false,
        }
    }

    #[test]
    fn enter_plays_from_the_play_tab_only() {
        assert_eq!(
            command(at(Page::Game, Tab::Play), false),
            Some(Command::Play)
        );
        for tab in [Tab::Installations, Tab::PatchNotes] {
            assert_eq!(command(at(Page::Game, tab), false), None);
        }
        for page in [Page::News, Page::Settings, Page::Account] {
            assert_eq!(command(at(page, Tab::Play), false), None);
        }
    }

    #[test]
    fn escape_goes_back_and_never_leaves_the_play_tab() {
        assert_eq!(command(at(Page::Game, Tab::Play), true), None);
        for page in [Page::News, Page::Settings, Page::Account] {
            assert_eq!(command(at(page, Tab::Play), true), Some(Command::Home));
        }
        assert_eq!(
            command(at(Page::Game, Tab::Installations), true),
            Some(Command::Home)
        );
        let notes = Place {
            notes_open: true,
            ..at(Page::Game, Tab::PatchNotes)
        };
        assert_eq!(command(notes, true), Some(Command::CloseNotes));
    }

    #[test]
    fn a_window_a_menu_a_field_or_the_form_keeps_its_keys() {
        let play = at(Page::Game, Tab::Play);
        for place in [
            Place {
                covered: true,
                ..play
            },
            Place {
                focused: true,
                ..play
            },
        ] {
            assert_eq!(command(place, false), None);
            assert_eq!(
                command(
                    Place {
                        page: Page::Settings,
                        ..place
                    },
                    true
                ),
                None
            );
        }
        let form = Place {
            form: true,
            ..at(Page::Game, Tab::Installations)
        };
        assert_eq!(command(form, true), None);
        assert_eq!(command(form, false), None);
    }
}
