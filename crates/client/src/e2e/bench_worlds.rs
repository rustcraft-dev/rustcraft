//! The bench's menu (`ui::menus::bench`): the games of the network and the packs of the
//! content in a category each, the Abyss, opened on a new world in Creative at the edge of its
//! shaft (`server::bench`), and the world of the vehicles. The data folder of the tests is the checkout's: it has the
//! sources of the network's games and of the Abyss.

use accesskit::Role;
use bevy::prelude::*;

use super::harness::{Harness, SCREEN, SERVER};
use super::helpers::main_menu_with;
use super::locator::Locator as L;
use super::seed::GameFolder;
use crate::bench::{BENCH_VEHICLES, VEHICLES_PACK};
use crate::camera::CameraController;
use crate::constants::{INTERFACE_SETTINGS_PATH, VIDEO_SETTINGS_PATH};
use crate::i18n::tr;
use crate::player::CurrentPlayerMarker;
use crate::state::GameState;
use crate::ui::menus::bench::{BenchGameButton, BENCH_TITLE};
use crate::ui::menus::home::BENCH_LABEL;
use crate::world::ClientWorldMap;
use shared::players::game_mode::GameMode;
use shared::players::Player;

/// The bench's screen, opened from the home menu, where the developer mode shows it.
fn bench_menu() -> Harness {
    bench_menu_in(GameFolder::new())
}

/// The bench's screen of the game folder `folder`.
fn bench_menu_in(folder: GameFolder) -> Harness {
    let folder = folder.with_file(INTERFACE_SETTINGS_PATH, "(developer_mode: true)");
    let mut h = main_menu_with(folder);
    h.click_when_ready(&L::role(Role::Button, tr(BENCH_LABEL)));
    h.wait_for(&L::text(tr(BENCH_TITLE)), SCREEN);
    h.frames(2);
    h
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn the_bench_lists_the_network_and_the_content_packs_apart() {
    let mut h = bench_menu();
    for title in ["bench.network", "bench.worlds"] {
        assert!(h.is_visible(&L::text(tr(title))), "{title}");
    }
    // the lobby first
    assert!(
        h.focus_label()
            .is_some_and(|label| label.starts_with("Lobby")),
        "{:?}",
        h.focus_label()
    );
    assert_eq!(h.find(&L::text_containing("The Abyss · ")).len(), 1);
    h.hover_at(Vec2::ZERO);
    h.snapshot("bench");
}

/// The Abyss's mods are those of the data folder, built by `just build-mods`.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn the_abyss_opens_from_the_bench_in_creative_looking_into_the_shaft() {
    let abyss = shared::paths::source_assets().join("content/abyss");
    server::mods::testing::assert_built(&abyss);
    let mut h = bench_menu();
    h.click(&L::text_containing("The Abyss · "));
    h.wait_for_game_state(GameState::Game, SERVER);
    // turned to the shaft at its first input: the pitch of the rim, down
    h.wait_until("the look into the shaft", SERVER, |w| {
        let mut cameras = w.try_query::<&CameraController>();
        cameras.as_mut().is_some_and(|cameras| {
            cameras
                .iter(w)
                .any(|camera| (camera.angle_y - 0.35).abs() < 1e-3)
        })
    });
    h.wait_until("the game mode", SERVER, |w| {
        let mut players = w.try_query_filtered::<&Player, With<CurrentPlayerMarker>>();
        players.as_mut().is_some_and(|players| {
            players
                .iter(w)
                .any(|player| player.game_mode == GameMode::Creative)
        })
    });
    h.frames(120);
    h.snapshot("abyss_rim");
}

/// The world of the vehicles opens from the bench, its player in Creative before the vehicles,
/// which the client is sent. The Space's mods are those of the data folder, built by `just
/// build-mods`.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn the_vehicles_open_from_the_bench_in_creative_before_them() {
    let space = shared::paths::source_assets()
        .join("content")
        .join(VEHICLES_PACK);
    server::mods::testing::assert_built(&space);
    // far enough for the whole row in the snapshot
    let folder = GameFolder::new().with_file(VIDEO_SETTINGS_PATH, "(render_distance: 8)");
    let mut h = bench_menu_in(folder);
    let world = h.world_mut();
    let mut buttons = world.query::<(Entity, &BenchGameButton)>();
    let vehicles = buttons
        .iter(world)
        .find(|(_, button)| button.0 == BENCH_VEHICLES)
        .map(|(entity, _)| entity)
        .expect("the button of the vehicles");
    h.click_entity(vehicles, MouseButton::Left);
    h.wait_for_game_state(GameState::Game, SERVER);
    // turned to the vehicles at its first input
    let pitch = server::vehicles::showground::LOOK_PITCH;
    h.wait_until("the look at the vehicles", SERVER, |w| {
        let mut cameras = w.try_query::<&CameraController>();
        cameras.as_mut().is_some_and(|cameras| {
            cameras
                .iter(w)
                .any(|camera| (camera.angle_y - pitch).abs() < 1e-3)
        })
    });
    h.wait_until("the vehicles", SERVER, |w| {
        w.get_resource::<ClientWorldMap>()
            .is_some_and(|world| !world.blocks.vehicles().is_empty())
    });
    // the Space's mods ran: the Moon and the planets for the ships to reach
    h.wait_until("the planets", SERVER, |w| {
        w.get_resource::<ClientWorldMap>()
            .and_then(|world| world.blocks.solar().map(|solar| !solar.planets.is_empty()))
            .unwrap_or(false)
    });
    h.wait_until("the game mode", SERVER, |w| {
        let mut players = w.try_query_filtered::<&Player, With<CurrentPlayerMarker>>();
        players.as_mut().is_some_and(|players| {
            players
                .iter(w)
                .any(|player| player.game_mode == GameMode::Creative)
        })
    });
    h.frames(120);
    h.snapshot("vehicles");
}
