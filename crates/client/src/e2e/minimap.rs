//! The minimap in the game: drawn from the world around the player at the top-right, above the
//! FPS counter and the toasts, hidden under the pause menu, and zoomed. Its key opens the world
//! map in the Journal, which drags, zooms and closes.

use bevy::{ecs::system::RunSystemOnce, prelude::*, ui::UiGlobalTransform, window::PrimaryWindow};
use shared::messages::ClientToServerMessage;

use super::game::enter_world;
use super::harness::{Harness, SCREEN, SERVER};
use super::locator::Locator as L;
use super::seed::GameFolder;
use crate::network::pump::NetworkPump;
use crate::network::SendGameMessageExtension;
use crate::player::CurrentPlayerMarker;
use crate::ui::hud::chat::ChatRoot;
use crate::ui::hud::fps_counter::FpsCounter;
use crate::ui::hud::minimap::cartography::{MarkKind, MarkerEditor, WorldMapMark};
use crate::ui::hud::minimap::compose::{MAP_SIZE, UNLOADED};
use crate::ui::hud::minimap::world_map::{
    WorldMap, WorldMapArrow, WorldMapRoot, WorldMapView, SCALES,
};
use crate::ui::hud::minimap::{column_of, MinimapAxis, MinimapImage, MinimapRoot};
use crate::ui::menus::pause::PauseMenu;
use crate::ui::settings::{FpsCounterChoice, InterfaceSettings};
use crate::ui::widgets::toast::{show_toast, ToastKind};

/// The colour of the pixel at the centre of the map, under the player.
fn center_pixel(w: &World) -> [u8; 3] {
    let image = w.resource::<MinimapImage>();
    let data = w
        .resource::<Assets<Image>>()
        .get(&image.handle)
        .and_then(|image| image.data.clone())
        .unwrap_or_default();
    let index = ((MAP_SIZE / 2) * MAP_SIZE + MAP_SIZE / 2) as usize * 4;
    data.get(index..index + 3)
        .map(|pixel| [pixel[0], pixel[1], pixel[2]])
        .unwrap_or(UNLOADED)
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn the_minimap_draws_the_world_top_right_and_its_key_opens_the_world_map() {
    let mut h = enter_world(GameFolder::new().with_world("Map"), "Map");
    let minimap = L::marker::<MinimapRoot>();
    h.wait_for(&minimap, SCREEN);
    h.wait_until("the ground under the player on the map", SERVER, |w| {
        center_pixel(w) != UNLOADED
    });

    // at the top-right of the window, the coordinates of the player under the map
    let window = h
        .world_mut()
        .query_filtered::<&Window, With<PrimaryWindow>>()
        .single(h.world())
        .unwrap()
        .physical_width() as f32;
    let map = h.rect_of(&minimap);
    assert!(map.max.x > window * 0.97, "{map:?} in {window} px");
    assert!(map.min.y < 20.0, "{map:?}");
    let player = h
        .world_mut()
        .query_filtered::<&Transform, With<CurrentPlayerMarker>>()
        .single(h.world())
        .unwrap()
        .translation;
    let coords: Vec<(usize, String)> = h
        .world_mut()
        .query::<(&MinimapAxis, &Text)>()
        .iter(h.world())
        .map(|(axis, text)| (axis.0, text.0.clone()))
        .collect();
    let column = column_of(player);
    for (axis, expected) in [(0, column.x), (2, column.y)] {
        assert!(
            coords.contains(&(axis, expected.to_string())),
            "{coords:?} for {player}"
        );
    }

    // the FPS counter goes under the map, and a toast under both
    for _ in FpsCounterChoice::ALL {
        if h.world().resource::<InterfaceSettings>().fps_counter == FpsCounterChoice::Number {
            break;
        }
        h.press(KeyCode::F8);
    }
    h.frames(2);
    let counter = h.rect_of(&L::marker::<FpsCounter>());
    assert!(counter.min.y > map.max.y, "{counter:?} under {map:?}");
    let font = h
        .world()
        .resource::<AssetServer>()
        .load(crate::ui::assets::FONT_PATH);
    h.world_mut()
        .run_system_once(move |mut commands: Commands| {
            show_toast(&mut commands, "World saved", ToastKind::Info, font.clone());
        })
        .unwrap();
    h.frames(3);
    let toast = h.rect_of(&L::text("World saved"));
    assert!(toast.min.y > counter.max.y, "{toast:?} under {counter:?}");

    // the zoom keys go from one block a pixel to four, and no further
    let zoom = |h: &mut Harness| h.world().resource::<MinimapImage>().blocks_per_pixel();
    for expected in [2, 4, 4] {
        h.press(KeyCode::Minus);
        assert_eq!(zoom(&mut h), expected);
    }
    for expected in [2, 1, 1] {
        h.press(KeyCode::Equal);
        assert_eq!(zoom(&mut h), expected);
    }

    // hidden under the pause menu, keeping its room: the FPS counter does not move
    h.press(KeyCode::Escape);
    h.frames(2);
    assert!(!h.is_visible(&minimap));
    assert_eq!(h.rect_of(&L::marker::<FpsCounter>()), counter);
    h.press(KeyCode::Escape);
    h.frames(2);
    assert!(h.is_visible(&minimap));

    // its key is a letter of the chat while the player types
    let world_map = L::marker::<WorldMapRoot>();
    h.press(KeyCode::KeyT);
    h.wait_for(&L::marker::<ChatRoot>(), SCREEN);
    h.press(KeyCode::KeyM);
    h.frames(2);
    assert!(!h.is_visible(&world_map));
    h.press(KeyCode::Escape);
    h.frames(2);

    // its key opens the world map in the Journal, within the window, the HUD hidden under it
    h.press(KeyCode::KeyM);
    h.wait_for(&world_map, SCREEN);
    h.frames(2);
    let screen = h.rect_of(&world_map);
    assert!(
        screen.min.cmpge(Vec2::ZERO).all() && screen.max.x <= window && !screen.is_empty(),
        "{screen:?}"
    );
    assert!(!h.is_visible(&minimap));
    h.wait_until("the world drawn on the map", SERVER, |w| {
        let map = w.resource::<WorldMap>();
        let column = column_of(player) - map.corner;
        column.cmpge(IVec2::ZERO).all() && column.cmplt(map.size.as_ivec2()).all()
    });
    // the arrow of the player at the centre of the view, across
    h.frames(2);
    let view = h.rect_of(&L::marker::<WorldMapView>());
    let arrow = h.rect_of(&L::marker::<WorldMapArrow>());
    assert!(
        (arrow.center() - view.center()).abs().max_element() < 2.0,
        "{arrow:?} in {view:?}"
    );

    // the wheel zooms around the cursor, which is at the centre: the map still follows
    let scale = |h: &mut Harness| h.world().resource::<WorldMap>().scale;
    let first = scale(&mut h);
    h.hover_at(view.center());
    h.scroll(1.0);
    assert_eq!(scale(&mut h), first + 1);
    h.press(KeyCode::Minus);
    assert_eq!(scale(&mut h), first);
    for _ in 0..SCALES.len() {
        h.scroll(-1.0);
    }
    assert_eq!(scale(&mut h), 0);
    assert_eq!(h.world().resource::<WorldMap>().focus, None);

    // a drag moves the map: the arrow with it; Space centres it on the player again. Back at
    // the first scale, where the drag stays within the land loaded around the player: at the
    // farthest, a block is a fraction of a px and the map stops at the edge of the world
    for _ in 0..first {
        h.scroll(1.0);
    }
    assert_eq!(scale(&mut h), first);
    let focus = |h: &mut Harness| h.world().resource::<WorldMap>().focus;
    h.mouse_down(&L::marker::<WorldMapView>());
    h.hover_at(view.center() + Vec2::new(40.0, 0.0));
    h.mouse_up();
    h.frames(2);
    let dragged = focus(&mut h).expect("a map dragged away from the player");
    assert!(dragged.x < player.x - 1.0, "{dragged} for {player}");
    let moved = h.rect_of(&L::marker::<WorldMapArrow>());
    assert!(moved.center().x > arrow.center().x + 20.0, "{moved:?}");
    h.press(KeyCode::Space);
    assert_eq!(focus(&mut h), None);

    // its key closes it, as Escape does, without opening the pause menu
    h.press(KeyCode::KeyM);
    h.frames(2);
    assert!(!h.is_visible(&world_map));
    assert!(h.is_visible(&minimap));
    h.press(KeyCode::KeyM);
    h.frames(2);
    assert!(h.is_visible(&world_map));
    h.press(KeyCode::Escape);
    h.frames(2);
    assert!(!h.is_visible(&world_map));
    assert!(!h.is_visible(&L::marker::<PauseMenu>()));
    assert!(h.is_visible(&minimap));
}

/// The bug caught: on a phone, a marker of the world map that no finger takes away, as its
/// removal asked for the right button of a mouse. A tap on it leaves it, a long press beside it,
/// within a finger's width, takes it away, and the finger that lifts names no other place.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn a_long_press_of_a_finger_takes_a_marker_off_the_world_map() {
    let mut h = enter_world(GameFolder::new().with_world("Marks"), "Marks");
    let player = h
        .world_mut()
        .query_filtered::<&Transform, With<CurrentPlayerMarker>>()
        .single(h.world())
        .unwrap()
        .translation;
    h.press(KeyCode::KeyM);
    h.wait_for(&L::marker::<WorldMapView>(), SCREEN);
    let marks = |w: &World| {
        w.try_query::<&WorldMapMark>()
            .map_or(0, |mut marks| marks.iter(w).count())
    };
    h.frames(10);
    // home, and what the player found
    let others = marks(h.world());
    let at = player.floor().as_ivec3() + IVec3::new(24, 0, 24);
    // between two frames, the connection is lent to the pump
    h.world().resource::<NetworkPump>().with_lent(|client| {
        let client = client.expect("connected");
        client.send_game_message(ClientToServerMessage::PlaceMarker {
            at,
            name: "Mine".into(),
            color: 0,
        });
    });
    h.wait_until("the marker on the map", SERVER, |w| marks(w) == others + 1);
    h.use_touch();
    h.frames(3);
    let marker = h
        .world_mut()
        .query::<(&WorldMapMark, &UiGlobalTransform)>()
        .iter(h.world())
        .find(|(mark, _)| matches!(mark.kind, MarkKind::Named(_)))
        .map(|(_, place)| place.translation)
        .unwrap();

    h.tap_at(marker);
    h.frames(20);
    assert_eq!(marks(h.world()), others + 1, "a tap takes nothing away");

    // under the diamond, off its drawing
    let finger = marker + Vec2::new(0.0, 14.0);
    h.touch_down(1, finger);
    h.wait_until("the marker gone", SERVER, |w| marks(w) == others);
    h.touch_up(1, finger);
    h.frames(5);
    assert_eq!(h.count::<MarkerEditor>(), 0, "no other place is named");
}
