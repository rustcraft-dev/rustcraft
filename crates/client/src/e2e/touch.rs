//! The game played with the fingers (`crate::input::touch`): the look, the joystick, the taps and
//! long presses on the world, the buttons over the game, the inventory, and nothing left pressed.

use accesskit::Role;
use bevy::prelude::*;
use bevy::ui::{ScrollPosition, UiGlobalTransform};
use shared::players::inventory::CHEST_SLOT_START;
use shared::world::{FaceDirectionExt, ItemId};

use super::game::{aimed_cells, enter_world, floating, hold_click, is_block, place_ahead, slot};
use super::harness::{Harness, SCREEN, SERVER, STARTUP};
use super::helpers::main_menu_with;
use super::locator::Locator as L;
use super::seed::GameFolder;
use crate::camera::CameraController;
use crate::input::data::GameAction;
use crate::input::touch::settings::TouchScheme;
use crate::player::CurrentPlayerMarker;
use crate::state::KeyMap;
use crate::ui::credits::{Credits, CreditsSkip};
use crate::ui::hud::chat::{ChatInput, ChatRoot};
use crate::ui::hud::hotbar::Hotbar;
use crate::ui::hud::{InventoryRoot, CHEST_TITLE};
use crate::ui::menus::home::current_build_label;
use crate::ui::menus::multi::dialogs::ServerNameInput;
use crate::ui::menus::settings::about::CREDITS_LABEL;
use crate::ui::menus::settings::controls::{KeySlot, PRESS_A_KEY};
use crate::ui::menus::settings::touch::{TouchSlider, TouchSwitch};
use crate::ui::settings::InterfaceSettings;
use crate::ui::widgets::slot::SlotNumber;
use crate::ui::widgets::soft_keyboard::SoftKeyboard;
use crate::world::ClientWorldMap;

/// Where a finger looks: right of the middle, clear of the HUD.
fn look_point(h: &mut Harness) -> Vec2 {
    let window = h.window_size();
    Vec2::new(window.x * 0.7, window.y * 0.45)
}

/// Where the left thumb lands for the joystick.
fn stick_point(h: &mut Harness) -> Vec2 {
    let window = h.window_size();
    Vec2::new(window.x * 0.15, window.y * 0.7)
}

impl Harness {
    /// The size of the window, in physical pixels.
    fn window_size(&mut self) -> Vec2 {
        let world = self.world_mut();
        world
            .query_filtered::<&Window, With<bevy::window::PrimaryWindow>>()
            .single(world)
            .unwrap()
            .physical_size()
            .as_vec2()
    }

    /// The camera and the local player.
    fn camera_and_player(&mut self) -> (Entity, Entity) {
        let world = self.world_mut();
        let camera = world
            .query_filtered::<Entity, With<CameraController>>()
            .single(world)
            .unwrap();
        let player = world
            .query_filtered::<Entity, With<CurrentPlayerMarker>>()
            .single(world)
            .unwrap();
        (camera, player)
    }
}

/// The key the player bound `action` to first.
fn key_of(w: &World, action: GameAction) -> KeyCode {
    w.resource::<KeyMap>().map[&action][0]
}

/// Whether a key or a mouse button is down.
fn anything_pressed(w: &World) -> bool {
    w.resource::<ButtonInput<KeyCode>>()
        .get_pressed()
        .next()
        .is_some()
        || w.resource::<ButtonInput<MouseButton>>()
            .get_pressed()
            .next()
            .is_some()
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn a_drag_looks_the_joystick_walks_and_nothing_stays_pressed() {
    let folder = GameFolder::new().with_peaceful_world("Fingers");
    let mut h = enter_world(folder, "Fingers");
    let (camera, player) = h.camera_and_player();
    h.use_touch();
    // settled on the ground
    h.frames(30);

    // A drag across the look side turns the camera
    let angle = |h: &Harness| h.world().get::<CameraController>(camera).unwrap().angle_x;
    let before = angle(&h);
    let from = look_point(&mut h);
    h.touch_drag(1, from, from + Vec2::new(from.x * 0.2, 0.0), 4);
    assert_ne!(angle(&h), before, "a drag of a finger turns the camera");
    assert!(!anything_pressed(h.world()), "a drag presses nothing");

    // The thumb pushed up walks forward, and lets go of the key when it lifts
    let forward = key_of(h.world(), GameAction::MoveForward);
    let start = h.world().get::<Transform>(player).unwrap().translation;
    let thumb = stick_point(&mut h);
    let pushed = thumb - Vec2::new(0.0, h.window_size().y * 0.06);
    h.touch_down(2, thumb);
    h.touch_move(2, pushed);
    assert!(h
        .world()
        .resource::<ButtonInput<KeyCode>>()
        .pressed(forward));
    h.wait_until("the player walked", SERVER, |w| {
        let at = w.get::<Transform>(player).unwrap().translation;
        at.xz().distance(start.xz()) > 1.0
    });
    h.touch_up(2, pushed);
    assert!(
        !anything_pressed(h.world()),
        "the thumb lifted, nothing stays pressed"
    );

    // A thumb lost by the system lets go too
    h.touch_down(2, thumb);
    h.touch_move(2, pushed);
    assert!(h
        .world()
        .resource::<ButtonInput<KeyCode>>()
        .pressed(forward));
    h.touch_cancel(2, pushed);
    assert!(
        !anything_pressed(h.world()),
        "the thumb lost, nothing stays pressed"
    );

    // A dialog opened while the thumb walks lets go of everything
    h.touch_down(2, thumb);
    h.touch_move(2, pushed);
    assert!(h
        .world()
        .resource::<ButtonInput<KeyCode>>()
        .pressed(forward));
    // for review (`UI_SNAPSHOTS=1`): the thumb on the joystick, the group of More open, on a
    // screen and on a phone held sideways
    h.tap(&L::role_lang(Role::Button, "touch.more"));
    assert!(h.is_visible(&L::role_lang(Role::Button, "touch.drop")));
    h.snapshot("touch-controls");
    h.resize(1333, 600);
    h.frames(2);
    h.snapshot("touch-controls-phone");
    assert!(h
        .world()
        .resource::<ButtonInput<KeyCode>>()
        .pressed(forward));
    h.tap(&L::role_lang(Role::Button, "touch.pause"));
    h.wait_for(&L::role_lang(Role::Button, "pause.back"), SCREEN);
    h.frames(1);
    assert!(
        !anything_pressed(h.world()),
        "a dialog open, nothing stays pressed"
    );
    h.touch_up(2, pushed);
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn a_tap_places_a_block_and_a_long_press_breaks_it() {
    let folder = GameFolder::new().with_peaceful_world("Taps").with_items(
        "Taps",
        "Tester",
        &[(0, ItemId::Dirt, 1)],
    );
    let mut h = enter_world(folder, "Taps");
    h.wait_until("the saved inventory", SERVER, |w| {
        slot(w, 0) == Some((ItemId::Dirt, 1))
    });
    let (camera, player) = h.camera_and_player();
    h.use_touch();

    // Look down at the ground ahead, once settled on it
    h.world_mut()
        .get_mut::<CameraController>(camera)
        .unwrap()
        .angle_y = 0.9;
    h.wait_until("the ground within reach", SERVER, |w| {
        aimed_cells(w, camera, player).is_some_and(|(target, _)| {
            let centre = w.get::<Transform>(player).unwrap().translation;
            target.as_vec3().distance(centre) < 3.
        })
    });
    h.frames(30);

    // A tap uses the dirt in hand: it is placed
    let (_, placed) = aimed_cells(h.world(), camera, player).unwrap();
    let at = look_point(&mut h);
    h.tap_at(at);
    h.wait_until("the placed dirt", SERVER, |w| {
        is_block(w, placed) && slot(w, 0).is_none()
    });
    h.frames(5);
    assert_eq!(aimed_cells(h.world(), camera, player).unwrap().0, placed);
    assert!(!anything_pressed(h.world()), "a tap leaves nothing pressed");

    // A finger held still on it mines it
    h.touch_down(1, at);
    h.wait_until("the mined dirt to break", SERVER, |w| !is_block(w, placed));
    h.touch_up(1, at);
    assert!(
        !anything_pressed(h.world()),
        "the finger lifted, nothing stays pressed"
    );
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn the_inventory_button_opens_it_taps_move_a_stack_and_the_key_hints_hide() {
    let folder = GameFolder::new().with_peaceful_world("Pockets").with_items(
        "Pockets",
        "Tester",
        &[(10, ItemId::Dirt, 5)],
    );
    let mut h = enter_world(folder, "Pockets");
    h.wait_until("the saved inventory", SERVER, |w| {
        slot(w, 10) == Some((ItemId::Dirt, 5))
    });

    // The digits of the hotbar name keys: hidden while the fingers play, back with a key
    assert!(h.is_visible(&L::marker::<SlotNumber>()));
    h.use_touch();
    assert!(!h.is_visible(&L::marker::<SlotNumber>()));
    h.press(KeyCode::ShiftLeft);
    assert!(h.is_visible(&L::marker::<SlotNumber>()));
    assert!(!h.is_visible(&L::role_lang(Role::Button, "touch.inventory")));
    h.use_touch();
    assert!(!h.is_visible(&L::marker::<SlotNumber>()));

    // A tap on a slot of the hotbar selects it
    h.tap(&L::cell(2));
    h.wait_until("the third slot selected", SCREEN, |w| {
        w.try_query::<&Hotbar>()
            .and_then(|mut hotbar| hotbar.single(w).ok().map(|hotbar| hotbar.selected))
            == Some(2)
    });

    // Its button opens the inventory
    h.wait_for(&L::role_lang(Role::Button, "touch.inventory"), SCREEN);
    h.tap(&L::role_lang(Role::Button, "touch.inventory"));
    h.wait_for(&L::marker::<InventoryRoot>(), SCREEN);
    h.snapshot("touch-inventory");

    // A tap takes a stack, another puts it down
    h.tap(&L::cell(10));
    h.wait_until("the dirt held", SERVER, |w| {
        floating(w) == Some((ItemId::Dirt, 5))
    });
    h.tap(&L::cell(20));
    h.wait_until("the dirt in slot 20", SERVER, |w| {
        slot(w, 20) == Some((ItemId::Dirt, 5)) && slot(w, 10).is_none()
    });
    assert!(!anything_pressed(h.world()), "a tap leaves nothing pressed");

    // The close button closes it
    h.wait_for(&L::role_lang(Role::Button, "touch.close"), SCREEN);
    h.tap(&L::role_lang(Role::Button, "touch.close"));
    h.frames(1);
    assert!(!h.is_visible(&L::marker::<InventoryRoot>()));
    assert!(!h.is_visible(&L::role_lang(Role::Button, "pause.back")));
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn a_tap_shorter_than_a_frame_presses_its_button_once() {
    use bevy::ui::Pressed;
    let mut h = Harness::new();
    let settings = L::role_lang(Role::Button, "home.settings");
    h.wait_for(&settings, STARTUP);
    h.use_touch();
    h.tap_within_a_frame(&settings);
    h.wait_for(&L::marker::<TouchSwitch>(), SCREEN);
    h.frames(2);
    let world = h.world_mut();
    let mut held = world.query_filtered::<(), With<Pressed>>();
    assert!(held.iter(world).next().is_none(), "a button stays pressed");
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn a_drag_scrolls_a_list_of_the_menus_without_clicking_the_button_it_began_on() {
    let mut h = Harness::new();
    h.wait_for(&L::lang("home.settings"), STARTUP);
    // with the mouse: the keys, where the fingers have the touch controls
    h.click(&L::lang("home.settings"));
    h.wait_for(&L::marker::<KeySlot>(), SCREEN);
    h.use_touch();
    let scrolled = |w: &mut World| {
        w.query_filtered::<&ScrollPosition, With<bevy::ui_widgets::ScrollArea>>()
            .iter(w)
            .map(|position| position.y)
            .fold(0.0, f32::max)
    };
    assert_eq!(scrolled(h.world_mut()), 0.0);

    // Up from a key in the middle of the list: the list follows the finger, which lifts over
    // the same key
    let height = h.window_size().y;
    let centre = |h: &Harness, slot: Entity| {
        h.world()
            .get::<UiGlobalTransform>(slot)
            .unwrap()
            .translation
    };
    let slot = h
        .find(&L::marker::<KeySlot>())
        .into_iter()
        .min_by(|&a, &b| {
            let off = |slot| (centre(&h, slot).y - height / 2.0).abs();
            off(a).total_cmp(&off(b))
        })
        .unwrap();
    let from = centre(&h, slot);
    let to = from - Vec2::new(0.0, height * 0.15);
    h.touch_down(1, from);
    for step in 1..=4 {
        h.touch_move(1, from.lerp(to, step as f32 / 4.0));
    }
    // still for a moment, as a finger is before it lifts
    h.frames(3);
    h.touch_up(1, to);
    h.frames(2);
    assert!(scrolled(h.world_mut()) > 0.0, "the list scrolled");
    assert!(
        !h.is_visible(&L::lang(PRESS_A_KEY)),
        "the key the drag began on waits for no key"
    );

    // A tap on it does click it
    let at = centre(&h, slot);
    h.tap_at(at);
    h.wait_for(&L::lang(PRESS_A_KEY), SCREEN);
}

/// In the Finger scheme a press acts on the block under the finger, the server agreeing, while the
/// crosshair and the view stay; and the joystick walks up that block with no jump.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn a_finger_places_and_breaks_where_it_points_and_the_joystick_climbs_the_block() {
    let folder = GameFolder::new().with_peaceful_world("Points").with_items(
        "Points",
        "Tester",
        &[(0, ItemId::Dirt, 2)],
    );
    let mut h = enter_world(folder, "Points");
    h.wait_until("the saved inventory", SERVER, |w| {
        slot(w, 0) == Some((ItemId::Dirt, 2))
    });
    let (camera, player) = h.camera_and_player();
    h.use_touch();
    h.world_mut()
        .resource_mut::<InterfaceSettings>()
        .touch
        .scheme = TouchScheme::Finger;
    h.world_mut()
        .get_mut::<CameraController>(camera)
        .unwrap()
        .angle_y = 0.9;
    h.wait_until("the ground within reach", SERVER, |w| {
        aimed_cells(w, camera, player).is_some_and(|(target, _)| {
            let centre = w.get::<Transform>(player).unwrap().translation;
            target.as_vec3().distance(centre) < 3.
        })
    });
    h.frames(30);

    // Over the crosshair, the finger points further ahead
    let window = h.window_size();
    let finger = Vec2::new(window.x / 2.0, window.y * 0.3);
    let cells = |h: &Harness| {
        let w = h.world();
        let Some(Projection::Perspective(lens)) = w.get::<Projection>(camera) else {
            panic!("a perspective camera");
        };
        let way = crate::input::touch::gesture::pointed(finger, window, lens.fov);
        let target = shared::world::raycast(
            &w.resource::<ClientWorldMap>().blocks,
            &shared::players::blocks::turned_to(w.get::<Transform>(camera).unwrap(), Some(way)),
            &w.get::<Transform>(player).unwrap().translation,
            shared::players::ViewMode::FirstPerson,
        )
        .expect("a block under the finger");
        (target.position, target.position + target.face.to_ivec3())
    };
    let angle = |h: &Harness| h.world().get::<CameraController>(camera).unwrap().angle_y;
    let before = angle(&h);
    let (_, crosshair) = aimed_cells(h.world(), camera, player).unwrap();
    let (_, under_the_finger) = cells(&h);
    assert_ne!(under_the_finger, crosshair);

    h.tap_at(finger);
    h.wait_until("the dirt under the finger", SERVER, |w| {
        is_block(w, under_the_finger) && slot(w, 0) == Some((ItemId::Dirt, 1))
    });
    assert!(!is_block(h.world(), crosshair));
    h.frames(5);
    assert_eq!(cells(&h).0, under_the_finger);

    h.touch_down(1, finger);
    h.wait_until("the dirt under the finger broken", SERVER, |w| {
        !is_block(w, under_the_finger)
    });
    h.touch_up(1, finger);
    assert!(is_block(h.world(), crosshair - IVec3::Y));
    assert_eq!(angle(&h), before, "the view stays");

    h.frames(5);
    h.tap_at(finger);
    h.wait_until("the dirt placed again", SERVER, |w| {
        is_block(w, under_the_finger)
    });
    let start = h.world().get::<Transform>(player).unwrap().translation.y;
    let thumb = stick_point(&mut h);
    let pushed = thumb - Vec2::new(0.0, window.y * 0.08);
    h.touch_down(2, thumb);
    h.touch_move(2, pushed);
    let jump = key_of(h.world(), GameAction::Jump);
    h.wait_until("the player on the dirt", SERVER, |w| {
        assert!(!w.resource::<ButtonInput<KeyCode>>().pressed(jump));
        w.get::<Transform>(player).unwrap().translation.y > start + 0.9
    });
    h.touch_up(2, pushed);
}

/// The thumb that breaks aims too, the stack leaves by a long press only, whatever the joystick
/// does: the sprint holds Ctrl, which made of a drop the whole stack.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn one_thumb_breaks_and_aims_and_a_drop_while_sprinting_throws_one_item() {
    let folder = GameFolder::new().with_peaceful_world("Thumbs").with_items(
        "Thumbs",
        "Tester",
        &[(0, ItemId::Dirt, 5)],
    );
    let mut h = enter_world(folder, "Thumbs");
    h.wait_until("the saved inventory", SERVER, |w| {
        slot(w, 0) == Some((ItemId::Dirt, 5))
    });
    let (camera, _) = h.camera_and_player();
    h.use_touch();
    h.frames(30);

    // A finger down on Break holds the left button, and turns the view as it goes on
    let angle = |h: &Harness| h.world().get::<CameraController>(camera).unwrap().angle_x;
    let strike = h.center_of(&L::role_lang(Role::Button, "touch.break"));
    let before = angle(&h);
    h.touch_down(1, strike);
    let held = |h: &Harness| {
        h.world()
            .resource::<ButtonInput<MouseButton>>()
            .pressed(MouseButton::Left)
    };
    assert!(held(&h));
    assert_eq!(angle(&h), before);
    let away = strike - Vec2::new(h.window_size().x * 0.2, 0.0);
    h.touch_move(1, away);
    assert_ne!(angle(&h), before, "the thumb on Break aims");
    assert!(held(&h), "and breaks on");
    h.touch_up(1, away);
    assert!(!anything_pressed(h.world()));

    // Two fingers that spread on the look side zoom
    let at = look_point(&mut h);
    let zoom = key_of(h.world(), GameAction::Zoom);
    let zooms = |h: &Harness| h.world().resource::<ButtonInput<KeyCode>>().pressed(zoom);
    let apart = Vec2::new(h.window_size().x * 0.04, 0.0);
    h.touch_down(1, at);
    h.touch_down(2, at - apart);
    assert!(!zooms(&h));
    h.touch_move(2, at - apart * 3.0);
    assert!(zooms(&h), "two fingers apart zoom");
    h.touch_up(2, at - apart * 3.0);
    h.touch_up(1, at);
    assert!(!anything_pressed(h.world()));

    // Sprinting, a tap on Drop throws one item, a long press the rest
    let thumb = stick_point(&mut h);
    let far = thumb - Vec2::new(0.0, h.window_size().y * 0.25);
    h.touch_down(3, thumb);
    h.touch_move(3, far);
    let sprint = key_of(h.world(), GameAction::Sprint);
    assert!(h.world().resource::<ButtonInput<KeyCode>>().pressed(sprint));
    h.tap(&L::role_lang(Role::Button, "touch.more"));
    let drop = h.center_of(&L::role_lang(Role::Button, "touch.drop"));
    h.tap_at(drop);
    h.wait_until("one item thrown", SERVER, |w| {
        slot(w, 0) == Some((ItemId::Dirt, 4))
    });
    h.touch_down(4, drop);
    h.wait_until("the stack thrown", SERVER, |w| slot(w, 0).is_none());
    h.touch_up(4, drop);
    h.touch_up(3, far);
    assert!(!anything_pressed(h.world()));
}

/// A tap on a quick reply sends it, with no keyboard; a tap in the field asks for the keyboard,
/// and the chat slides up to stay in sight over it.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn the_chat_is_used_without_a_keyboard_and_stays_in_sight_over_it() {
    let folder = GameFolder::new().with_peaceful_world("Talk");
    let mut h = enter_world(folder, "Talk");
    h.use_touch();
    let field = L::marker::<ChatInput>();
    h.tap(&L::role_lang(Role::Button, "touch.chat"));
    h.wait_for(&field, SCREEN);
    // laid out open: a quick reply is tapped where it stands, not where it was laid out hidden
    h.frames(3);
    h.snapshot("touch-chat");
    h.tap(&L::role_lang(Role::Button, "chat.quick.hello"));
    h.wait_until("the chat closed", SCREEN, |w| {
        w.try_query_filtered::<&Visibility, With<ChatRoot>>()
            .and_then(|mut root| root.single(w).ok())
            == Some(&Visibility::Hidden)
    });
    // the replies left with the chat: the one seen now is the line of the log
    h.wait_for(
        &L::text_containing(crate::i18n::tr("chat.quick.hello")),
        SERVER,
    );

    h.tap(&L::role_lang(Role::Button, "touch.chat"));
    h.wait_for(&field, SCREEN);
    // laid out open, no longer over the joystick
    h.frames(3);
    let window = h.window_size();
    let rest = h.center_of(&field).y;
    h.tap(&field);
    h.world_mut().resource_mut::<SoftKeyboard>().height = window.y * 0.6;
    h.wait_until("the field over the keyboard", SCREEN, move |w| {
        let mut fields = w
            .try_query_filtered::<&UiGlobalTransform, With<ChatInput>>()
            .unwrap();
        fields.single(w).unwrap().translation.y < window.y * 0.4
    });
    h.snapshot("touch-chat-keyboard");
    h.world_mut().resource_mut::<SoftKeyboard>().height = 0.0;
    h.wait_until("the chat back in its place", SCREEN, move |w| {
        let mut fields = w
            .try_query_filtered::<&UiGlobalTransform, With<ChatInput>>()
            .unwrap();
        (fields.single(w).unwrap().translation.y - rest).abs() < 1.0
    });

    // A press on Send takes the focus of the field, and the screen waits for the finger to leave
    // before it slides back: Send stays under it
    h.tap(&field);
    h.world_mut().resource_mut::<SoftKeyboard>().height = window.y * 0.6;
    h.frames(30);
    let send = L::role_lang(Role::Button, "chat.send");
    let at = h.center_of(&send);
    h.touch_down(1, at);
    h.frames(10);
    // a pixel is the rounding of the layout; the screen slides by a good part of its height
    let moved = (h.center_of(&send) - at).length();
    assert!(moved < window.y * 0.01, "Send went {moved} px away");
    h.touch_up(1, at);
    h.wait_until("the chat sent and closed", SCREEN, |w| {
        w.try_query_filtered::<&Visibility, With<ChatRoot>>()
            .and_then(|mut root| root.single(w).ok())
            == Some(&Visibility::Hidden)
    });
    h.world_mut().resource_mut::<SoftKeyboard>().height = 0.0;
    h.wait_for(&L::role_lang(Role::Button, "touch.chat"), SCREEN);
    h.tap(&L::role_lang(Role::Button, "touch.chat"));
    h.wait_for(&field, SCREEN);
    h.frames(3);
    h.tap(&L::role_lang(Role::Button, "touch.close"));
    h.frames(2);
    assert!(!h.is_visible(&field));
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn a_stack_goes_into_the_chest_by_a_tap_with_move_on() {
    let folder = GameFolder::new().with_peaceful_world("Store").with_items(
        "Store",
        "Tester",
        &[(0, ItemId::Chest, 1), (9, ItemId::Dirt, 5)],
    );
    let mut h = enter_world(folder, "Store");
    h.wait_until("the saved inventory", SERVER, |w| {
        slot(w, 9) == Some((ItemId::Dirt, 5))
    });
    let chest = place_ahead(&mut h);
    hold_click(&mut h, &L::marker::<Hotbar>(), MouseButton::Right, 1);
    h.wait_for(&L::lang(CHEST_TITLE), SCREEN);
    h.wait_for(&L::cell(CHEST_SLOT_START), SERVER);
    h.use_touch();
    h.resize(1333, 600);
    h.frames(2);
    h.tap(&L::role_lang(Role::Button, "touch.quick_move"));
    h.snapshot("touch-chest");
    h.tap(&L::cell(9));
    h.wait_until("the dirt in the chest", SERVER, |w| {
        slot(w, 9).is_none()
            && w.resource::<ClientWorldMap>()
                .blocks
                .container(chest)
                .is_some_and(|chest| chest.slots.iter().flatten().any(|stack| stack.nb == 5))
    });
    h.tap(&L::role_lang(Role::Button, "touch.close"));
    h.frames(2);
    assert!(!h.is_visible(&L::marker::<InventoryRoot>()));
    assert!(!anything_pressed(h.world()), "Move lets go of its key");
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn the_settings_hold_the_touch_controls_while_the_fingers_play() {
    let mut h = Harness::new();
    h.use_touch();
    h.resize(1333, 600);
    h.wait_for(&L::lang("home.settings"), STARTUP);
    h.snapshot("touch-home");
    h.tap(&L::lang("home.settings"));
    h.wait_for(&L::marker::<TouchSlider>(), SCREEN);
    assert!(!h.is_visible(&L::marker::<KeySlot>()));
    assert!(h.is_visible(&L::marker::<TouchSwitch>()));
    h.assert_layout_sane();
    h.snapshot("touch-settings");
    let before = h.world().resource::<InterfaceSettings>().touch;
    let off = L::role_lang(Role::RadioButton, "touch.scheme.finger");
    h.tap(&off);
    h.frames(2);
    assert_ne!(h.world().resource::<InterfaceSettings>().touch, before);
    h.tap(&L::lang("settings.interface"));
    h.wait_for(&L::lang("interface.ui_scale"), SCREEN);
    h.snapshot("touch-settings-interface");
}

/// The bug caught: the empty lists of the worlds and of the servers told a player with no
/// keyboard to press Ctrl+N.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn the_empty_lists_name_no_key_while_the_fingers_play() {
    for (button, empty, with_key, without) in [
        (
            "home.singleplayer",
            "worlds.empty",
            "worlds.empty_hint",
            "worlds.empty_hint.touch",
        ),
        (
            "home.multiplayer",
            "servers.empty",
            "servers.empty_hint",
            "servers.empty_hint.touch",
        ),
    ] {
        let mut h = main_menu_with(GameFolder::new().with_servers(&[]));
        h.use_touch();
        h.tap(&L::lang(button));
        h.wait_for(&L::lang(empty), SCREEN);
        assert!(h.is_visible(&L::lang(without)));
        assert!(!h.is_visible(&L::lang(with_key)));
    }
}

/// The bug caught: the credits left by Escape alone, a key a phone has not. The hint names it to
/// the keyboard only, and a tap on it skips them.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn a_tap_skips_the_credits() {
    let mut h = main_menu_with(GameFolder::new());
    h.click_when_ready(&L::role(Role::Button, &current_build_label()));
    h.wait_for(&L::role_lang(Role::Button, CREDITS_LABEL), SCREEN);
    h.click(&L::role_lang(Role::Button, CREDITS_LABEL));
    h.wait_for(&L::marker::<CreditsSkip>(), SCREEN);
    let hint = h.text_of(&L::marker::<CreditsSkip>());
    h.use_touch();
    h.frames(2);
    assert_ne!(h.text_of(&L::marker::<CreditsSkip>()), hint);
    h.tap(&L::marker::<CreditsSkip>());
    h.wait_until("the credits gone", SCREEN, |w| {
        w.try_query::<&Credits>()
            .is_none_or(|mut credits| credits.iter(w).next().is_none())
    });
}

/// The bug caught: the finger that opens the keyboard drops the selection of a name offered, and
/// what is typed adds to it instead of taking its place.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn the_first_touch_of_a_name_offered_leaves_it_selected() {
    let mut h = main_menu_with(GameFolder::new().with_servers(&[]));
    h.use_touch();
    h.tap(&L::lang("home.multiplayer"));
    let add = L::role_lang(Role::Button, "servers.add");
    h.wait_for(&add, SCREEN);
    h.tap(&add);
    let name = L::role_lang(Role::TextInput, "servers.field.name");
    h.wait_for(&name, SCREEN);
    h.frames(3);
    let offered = h.value_of::<ServerNameInput>();
    assert!(!offered.is_empty());
    h.tap(&name);
    h.frames(5);
    h.type_text("ab");
    h.frames(2);
    assert_eq!(h.value_of::<ServerNameInput>(), "ab");
}
