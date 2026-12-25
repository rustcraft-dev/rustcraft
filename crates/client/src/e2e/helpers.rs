//! Steps shared by the tests of the screens.

use std::net::SocketAddr;

use accesskit::Role;
use bevy::{
    a11y::AccessibilityNode,
    input::keyboard::KeyCode,
    input_focus::InputFocus,
    math::{Rect, Vec3},
    prelude::{ChildOf, Component, Display, Entity, Node, State, Visibility, With, Without, World},
    text::EditableText,
};
use web_time::Instant;

use super::harness::{Harness, Options, SCREEN, SERVER, STARTUP};
use super::locator::Locator as L;
use super::netcode::drawn;
use super::seed::GameFolder;
use crate::camera::CameraController;
use crate::player::PlayerBody;
use crate::state::GameState;
use crate::ui::menus::solo::dialogs::NEW_WORLD_TITLE;
use crate::ui::menus::MenuState;
use crate::world::clouds::Clouds;

/// A client on the main menu, with an empty game folder.
#[track_caller]
pub fn main_menu() -> Harness {
    let mut h = Harness::new();
    h.wait_for(&L::lang("home.singleplayer"), STARTUP);
    h
}

/// A client on the main menu, with the game folder `folder`.
#[track_caller]
pub fn main_menu_with(folder: GameFolder) -> Harness {
    let mut h = Harness::start(folder, Options::default());
    h.wait_for(&L::lang("home.singleplayer"), STARTUP);
    h
}

/// A client with the game folder `folder` in the game on the local server at `addr`, joined from
/// its server list as `name`.
#[track_caller]
pub fn join_server(folder: GameFolder, name: &str, addr: SocketAddr) -> Harness {
    let folder = folder.with_servers(&[(name, &format!("127.0.0.1:{}", addr.port()))]);
    let mut h = Harness::start(folder, Options::default());
    h.wait_for(&L::lang("home.multiplayer"), STARTUP);
    h.click(&L::lang("home.multiplayer"));
    h.join_server_card(name);
    h.wait_for_game_state(GameState::Game, SERVER);
    h
}

/// Presses `key` with Control held.
pub fn ctrl(h: &mut Harness, key: KeyCode) {
    h.key_down(KeyCode::ControlLeft);
    h.press(key);
    h.key_up(KeyCode::ControlLeft);
}

/// Presses Ctrl+N on the world list, and waits for the New world dialog.
#[track_caller]
pub fn ctrl_n(h: &mut Harness) {
    ctrl(h, KeyCode::KeyN);
    h.wait_for(&L::role_lang(Role::Dialog, NEW_WORLD_TITLE), SCREEN);
}

/// The value of the environment variable `name`, `default` when it is not set or is no value.
pub fn env_or<T: std::str::FromStr>(name: &str, default: T) -> T {
    let value = std::env::var(name).ok();
    value.and_then(|v| v.parse().ok()).unwrap_or(default)
}

/// Runs frames for `seconds`, and times each, in milliseconds.
pub fn frame_times_for(h: &mut Harness, seconds: f64) -> Vec<f64> {
    let start = Instant::now();
    let mut frames = Vec::new();
    while start.elapsed().as_secs_f64() < seconds {
        let frame = Instant::now();
        h.frames(1);
        frames.push(frame.elapsed().as_secs_f64() * 1e3);
    }
    frames
}

/// Whether the game is in the state `state`.
pub fn is_in(world: &World, state: GameState) -> bool {
    world
        .get_resource::<State<GameState>>()
        .is_some_and(|current| *current.get() == state)
}

impl Harness {
    /// Hides the whole interface, for a picture of the world alone.
    pub(super) fn hide_the_ui(&mut self) {
        let world = self.world_mut();
        let mut nodes = world.query_filtered::<&mut Node, Without<ChildOf>>();
        for mut node in nodes.iter_mut(world) {
            node.display = Display::None;
        }
    }

    /// Hides the interface, the bodies of the players and the view model, for a picture of the
    /// world alone.
    pub(super) fn hide_the_ui_and_the_players(&mut self) {
        self.hide_the_ui();
        let world = self.world_mut();
        let mut bodies = world.query_filtered::<&mut Visibility, With<PlayerBody>>();
        for mut body in bodies.iter_mut(world) {
            *body = Visibility::Hidden;
        }
        self.hide_the_view_model();
    }

    /// Hides the arm and the item the local player sees in its own hand, for a test that
    /// measures the pixels of the world itself, as it hides the bodies of the players. The
    /// parts of the view model are hidden rather than its root, which `move_the_hand` shows
    /// again on every frame.
    pub fn hide_the_view_model(&mut self) {
        use crate::player::hand::{Grip, ItemHolder, ViewModelArm};
        let world = self.world_mut();
        let mut arms = world.query_filtered::<Entity, With<ViewModelArm>>();
        let mut parts: Vec<Entity> = arms.iter(world).collect();
        let mut holders = world.query::<(Entity, &ItemHolder)>();
        parts.extend(
            holders
                .iter(world)
                .filter(|(_, holder)| holder.grip == Grip::FirstPerson)
                .map(|(entity, _)| entity),
        );
        for part in parts {
            world.entity_mut(part).insert(Visibility::Hidden);
        }
    }

    /// Hides the streaks of the wind rivers drawn, which cross the sky as the clouds do, for a
    /// test that measures the sky itself. They stay hidden until the camera goes far enough for
    /// the rivers around it to be looked up again (`world::wind_rivers`).
    pub fn hide_the_wind_rivers(&mut self) {
        use crate::world::wind_rivers::WindRiverStreaks;
        let world = self.world_mut();
        let mut rivers = world.query_filtered::<Entity, With<WindRiverStreaks>>();
        for river in rivers.iter(world).collect::<Vec<_>>() {
            world.entity_mut(river).insert(Visibility::Hidden);
        }
    }

    /// Takes the camera from the player: it is placed by hand from now on. Once the clouds are
    /// built: they are built around the camera of the player only, and would never come.
    #[track_caller]
    pub fn take_the_camera(&mut self) -> Entity {
        self.wait_until("the clouds", SERVER, |w| {
            w.try_query::<&Clouds>()
                .is_none_or(|mut clouds| clouds.iter(w).all(Clouds::are_built))
        });
        let world = self.world_mut();
        let camera = world
            .query_filtered::<Entity, With<CameraController>>()
            .single(world)
            .unwrap();
        world.entity_mut(camera).remove::<CameraController>();
        camera
    }

    /// Where the local player is drawn.
    pub fn player_position(&self) -> Vec3 {
        drawn(self.world())
    }

    /// Waits for the locator to be visible, then clicks it: a screen takes a few frames to appear.
    #[track_caller]
    pub fn click_when_ready(&mut self, locator: &L) {
        self.wait_for(locator, SCREEN);
        self.click(locator);
    }

    /// Runs frames until the game is in the state `state`, and, in the game, until the world is
    /// shown: the loading card stays over its first frames (`arrival`).
    #[track_caller]
    pub fn wait_for_game_state(&mut self, state: GameState, timeout: web_time::Duration) {
        self.wait_until(&format!("the game state {state:?}"), timeout, |w| {
            is_in(w, state)
        });
        if state == GameState::Game {
            self.wait_until("the world shown", timeout, |w| {
                !w.contains_resource::<crate::world::arrival::Arriving>()
            });
        }
    }

    /// Runs frames until the menu shows the screen `state`.
    #[track_caller]
    pub fn wait_for_menu_state(&mut self, state: MenuState, timeout: web_time::Duration) {
        self.wait_until(&format!("the menu {state:?}"), timeout, |w| {
            *w.resource::<State<MenuState>>().get() == state
        });
    }

    /// What the text field marked with `M` holds.
    #[track_caller]
    pub fn value_of<M: Component>(&mut self) -> String {
        self.world_mut()
            .query_filtered::<&EditableText, With<M>>()
            .single(self.world())
            .unwrap()
            .value()
            .to_string()
    }

    /// The rectangle of the element, in physical pixels.
    #[track_caller]
    pub fn rect_of(&mut self, locator: &L) -> Rect {
        let entity = self.get(locator);
        self.rect_of_entity(entity)
    }

    /// The accessible label of the focused entity.
    pub fn focus_label(&mut self) -> Option<String> {
        let focused = self.world().resource::<InputFocus>().get()?;
        let node = self.world().get::<AccessibilityNode>(focused)?;
        node.label().map(str::to_string)
    }

    /// How many pixels of a fresh screenshot inside the physical rectangle of the element are
    /// bright (a luminance above 128): the glyphs of a text on a dark ground.
    #[track_caller]
    pub fn bright_pixels_in(&mut self, locator: &L) -> usize {
        let Rect { min, max } = self.rect_of(locator);
        let shot = self.screenshot();
        shot.enumerate_pixels()
            .filter(|(x, y, _)| {
                (min.x..max.x).contains(&(*x as f32)) && (min.y..max.y).contains(&(*y as f32))
            })
            .filter(|(_, _, pixel)| {
                let [r, g, b] = pixel.0.map(f32::from);
                0.2126 * r + 0.7152 * g + 0.0722 * b > 128.0
            })
            .count()
    }
}
