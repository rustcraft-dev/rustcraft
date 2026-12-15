//! Flying a ship in space from its cockpit (`docs/rfcs/solar-system.md`): its instruments laid out
//! at every size of the window, and review pictures of a flight beside the Earth and a planet.

use bevy::input::keyboard::KeyCode;
use bevy::input::mouse::MouseMotion;
use bevy::prelude::*;
use shared::players::game_mode::GameMode;
use shared::players::ViewMode;
use shared::vehicles::flight::{Lock, Way};
use shared::vehicles::VehicleId;
use shared::world::BiomeSet;

use super::harness::{Harness, SERVER};
use super::locator::Locator as L;
use super::mobs::{look_at, right_click};
use super::places::{enter_as_with, settle_frames};
use super::space_living::{
    cockpit, launch_sparrow, local_player, packs, quiet_chat, until_within, IN_FRENCH, SEED,
};
use crate::camera::{CameraController, ViewSettings};
use crate::input::data::GameAction;
use crate::state::KeyMap;
use crate::ui::hud::corner::TopRightColumn;
use crate::ui::hud::flight::ribbon::{AltitudeTape, FlightRibbon};
use crate::ui::hud::flight::FlightPanel;
use crate::vehicles::pilot::{targets, Pilot};
use crate::world::solar::SolarSight;
use crate::world::ClientWorldMap;

/// The Earth seen whole, from aside: a place of space, over its ball.
const BESIDE_THE_EARTH: Vec3 = Vec3::new(2600.0, 11400.0, 1800.0);

/// A survival player at the helm of a Sparrow in space, in a game of these `files`.
fn pilot_in_space(name: &str, files: &[(&str, &str)]) -> (Harness, VehicleId) {
    pilot_at(name, files, BESIDE_THE_EARTH)
}

/// A survival player at the helm of a Sparrow launched at `at`, in a game of these `files`.
fn pilot_at(name: &str, files: &[(&str, &str)], at: Vec3) -> (Harness, VehicleId) {
    let mut h = enter_as_with(
        name,
        SEED,
        &packs(),
        BiomeSet::Classic,
        6,
        None,
        files,
        |player| {
            player.position = at;
            player.game_mode = GameMode::Creative;
            player.is_flying = true;
        },
    );
    h.frames(60);
    let id = launch_sparrow(&mut h);
    for _ in 0..5 {
        let (top, forward) = cockpit(h.world(), id);
        let at = top + Vec3::Y * 1.6 - forward * 0.5;
        h.command(&format!("/tp {:.3} {:.3} {:.3}", at.x, at.y, at.z));
        h.frames(30);
        look_at(&mut h, top - Vec3::Y * 0.2);
        h.frames(3);
        right_click(&mut h);
        if until_within(&mut h, 10, |w| w.resource::<Pilot>().steering().is_some()) {
            h.command("/gamemode survival");
            settle_frames(&mut h, 2.0);
            quiet_chat(&mut h);
            h.hide_the_view_model();
            return (h, id);
        }
        let player = local_player(h.world());
        eprintln!(
            "not at the helm: at {}, the cockpit at {top}, sitting {:?}",
            player.position, player.sitting
        );
    }
    panic!("never at the helm");
}

/// Turns the ship with the mouse until `lock` is in the middle of the view, or a minute went by.
fn aim_at(h: &mut Harness, ship: VehicleId, lock: Lock) -> bool {
    for _ in 0..600 {
        let w = h.world_mut();
        let eye = *w
            .query_filtered::<&Transform, With<CameraController>>()
            .single(w)
            .unwrap();
        let world = w.resource::<ClientWorldMap>();
        let sight = w.resource::<SolarSight>();
        let body = targets(&world.blocks, sight, eye.translation, ship)
            .into_iter()
            .find(|target| target.lock == lock)
            .expect("the body to aim at");
        let way = eye.rotation.inverse() * (body.at - eye.translation).normalize();
        if way.z < -0.9995 {
            return true;
        }
        let step = Vec2::new(way.x, -way.y).normalize_or(Vec2::X) * (1.0 + way.z).clamp(0.02, 0.4);
        w.write_message(MouseMotion {
            delta: step * 100.0,
        });
        h.frames(1);
    }
    false
}

/// The rectangle the element marked `M` and what it holds take on the screen, in physical pixels:
/// the labels of the marks of the tape stand out of it.
fn drawn_rect<M: Component>(h: &mut Harness) -> Rect {
    let w = h.world_mut();
    let root = w
        .query_filtered::<Entity, With<M>>()
        .single(w)
        .expect("the element");
    let mut rect = Rect::default();
    let mut todo = vec![root];
    while let Some(entity) = todo.pop() {
        let shown = w
            .get::<InheritedVisibility>(entity)
            .is_some_and(|visibility| visibility.get());
        if let (true, Some(node), Some(at)) = (
            shown,
            w.get::<ComputedNode>(entity),
            w.get::<bevy::ui::UiGlobalTransform>(entity),
        ) {
            if node.size().min_element() > 0.0 {
                let own = Rect::from_center_size(at.translation, node.size());
                rect = if rect.is_empty() {
                    own
                } else {
                    rect.union(own)
                };
            }
        }
        if let Some(children) = w.get::<Children>(entity) {
            todo.extend(children.iter());
        }
    }
    rect
}

/// Checks that the instruments shown and the column of the minimap do not cover one another.
#[track_caller]
fn assert_instruments_apart(h: &mut Harness, panel: bool) {
    let mut shown = vec![
        ("ribbon", drawn_rect::<FlightRibbon>(h)),
        ("tape", drawn_rect::<AltitudeTape>(h)),
        ("minimap column", drawn_rect::<TopRightColumn>(h)),
    ];
    if panel {
        shown.push(("panel", drawn_rect::<FlightPanel>(h)));
    }
    for (i, (a, one)) in shown.iter().enumerate() {
        for (b, other) in &shown[i + 1..] {
            let common = one.intersect(*other);
            assert!(
                common.width() <= 1.0 || common.height() <= 1.0,
                "the {a} at {one:?} covers the {b} at {other:?}"
            );
        }
    }
}

/// Whether the camera sees with the field of view of the settings at the helm, `piloting`, or
/// with the one on foot.
fn sees_with_the_fov_of(w: &World, piloting: bool) -> bool {
    let settings = w.resource::<ViewSettings>();
    let mut projections = w
        .try_query_filtered::<&Projection, With<CameraController>>()
        .unwrap();
    projections.iter(w).any(|projection| match projection {
        Projection::Perspective(lens) => {
            (lens.fov - settings.view_fov_radians(piloting)).abs() < 1e-3
        }
        _ => false,
    })
}

fn velocity(w: &World, id: VehicleId) -> Vec3 {
    let world = w.resource::<ClientWorldMap>();
    world.blocks.vehicles().get(id).expect("the ship").velocity
}

fn throttle(w: &World, id: VehicleId, way: Way) -> f32 {
    let world = w.resource::<ClientWorldMap>();
    let vehicle = world.blocks.vehicles().get(id).expect("the ship");
    vehicle.throttles[way.index()]
}

/// The bugs caught: a helm in space whose instruments (the ribbon, the tape of the altitude, and
/// the detailed panel on its key) do not show, or cover one another or the minimap, or leave the
/// window at one of its sizes; a panel that cannot be shown or hidden; keys that push nothing, and
/// dampeners that stop nothing; a pilot thrown out of its seat as it goes down, or who cannot
/// leave it; a helm that does not see with its own field of view, or one that stays after it.
#[test]
fn a_pilot_in_space_flies_by_its_instruments() {
    let (mut h, id) = pilot_in_space("SpaceFlight", &[]);
    {
        let mut settings = h.world_mut().resource_mut::<ViewSettings>();
        let (on_foot, at_the_helm) = (settings.fov, settings.ship_fov);
        // apart, whatever the defaults are
        settings.set_ship_fov(if on_foot > at_the_helm {
            on_foot - 20.0
        } else {
            on_foot + 20.0
        });
    }
    h.wait_until("the field of view of the helm", SERVER, |w| {
        sees_with_the_fov_of(w, true)
    });
    h.key_down(KeyCode::KeyW);
    h.wait_until("the ship pushed ahead", SERVER, |w| {
        velocity(w, id).length() > 5.0 && throttle(w, id, Way::Ahead) > 0.0
    });
    h.press(KeyCode::KeyG);
    let key = |h: &Harness, action| h.world().resource::<KeyMap>().map[&action][0];
    let details = key(&h, GameAction::FlightDetails);
    for panel in [false, true] {
        for (width, height) in [(800, 600), (1280, 720), (1920, 1080)] {
            h.resize(width, height);
            h.frames(10);
            assert!(h.is_visible(&L::marker::<FlightRibbon>()));
            assert!(h.is_visible(&L::marker::<AltitudeTape>()));
            assert_eq!(h.is_visible(&L::marker::<FlightPanel>()), panel);
            h.assert_layout_sane();
            assert_instruments_apart(&mut h, panel);
        }
        h.press(details);
        h.frames(2);
    }
    assert!(
        !h.is_visible(&L::marker::<FlightPanel>()),
        "its key hides it"
    );
    h.key_up(KeyCode::KeyW);
    h.wait_until("the dampeners braking", SERVER, |w| {
        throttle(w, id, Way::Back) > 0.0
    });
    let (down, leave) = (key(&h, GameAction::FlyDown), key(&h, GameAction::LeaveHelm));
    h.key_down(down);
    h.wait_until("the ship pushed down", SERVER, |w| {
        throttle(w, id, Way::Down) > 0.0
    });
    h.key_up(down);
    let steers = |w: &World| w.resource::<Pilot>().steering().is_some();
    assert!(steers(h.world()), "going down leaves the pilot in its seat");
    h.press(leave);
    h.wait_until("the pilot out of its seat", SERVER, |w| !steers(w));
    h.wait_until("the field of view on foot", SERVER, |w| {
        sees_with_the_fov_of(w, false)
    });
}

/// Not a check: the instruments and the marks of a flight in space, in French.
#[test]
#[ignore = "review pictures: UI_SNAPSHOTS=1 cargo test --release -p client --lib e2e::space_flight -- --ignored"]
fn the_instruments_of_a_flight_in_space() {
    let (mut h, id) = pilot_in_space("SpaceFlightShots", &IN_FRENCH);
    let shot = |h: &mut Harness, name: &str| {
        quiet_chat(h);
        h.snapshot(name);
    };
    shot(&mut h, "flight_at_rest");
    let details = h.world().resource::<KeyMap>().map[&GameAction::FlightDetails][0];
    h.press(details);
    h.frames(3);
    shot(&mut h, "flight_details");
    h.press(details);
    eprintln!("the Earth ahead: {}", aim_at(&mut h, id, Lock::Earth));
    h.key_down(KeyCode::KeyW);
    settle_frames(&mut h, 1.0);
    shot(&mut h, "flight_ahead_to_the_earth");
    h.key_up(KeyCode::KeyW);
    eprintln!("the Pale ahead: {}", aim_at(&mut h, id, Lock::Planet(0)));
    h.press(KeyCode::KeyG);
    h.frames(5);
    eprintln!("locked {:?}", h.world().resource::<Pilot>().lock);
    h.key_down(KeyCode::KeyW);
    until_within(&mut h, 60, |w| velocity(w, id).length() > 25.0);
    shot(&mut h, "flight_to_the_pale");
    h.key_up(KeyCode::KeyW);
    h.frames(6);
    shot(&mut h, "flight_retro");
    h.press(KeyCode::Backquote);
    h.key_down(KeyCode::KeyD);
    h.key_down(KeyCode::Space);
    h.frames(20);
    shot(&mut h, "flight_aside_and_up_without_dampeners");
    h.key_up(KeyCode::KeyD);
    h.key_up(KeyCode::Space);
    eprintln!("away: {}", aim_at(&mut h, id, Lock::Earth));
    shot(&mut h, "flight_locked_out_of_view");
    h.press(KeyCode::Backquote);
    h.key_down(KeyCode::KeyW);
    *h.world_mut().resource_mut::<ViewMode>() = ViewMode::ThirdPerson;
    h.frames(20);
    shot(&mut h, "flight_third_person");
    h.resize(800, 600);
    h.frames(10);
    shot(&mut h, "flight_small_window");
}

/// Not a check: the ribbon, the tape and the chase camera of a ship over the Earth, in French.
#[test]
#[ignore = "review pictures: UI_SNAPSHOTS=1 cargo test --release -p client --lib e2e::space_flight -- --ignored"]
fn the_instruments_of_a_flight_over_the_earth() {
    let (mut h, _) = pilot_at("OverTheEarth", &IN_FRENCH, Vec3::new(40.0, 240.0, 40.0));
    quiet_chat(&mut h);
    h.snapshot("over_the_earth_seat");
    *h.world_mut().resource_mut::<ViewMode>() = ViewMode::ThirdPerson;
    h.frames(20);
    quiet_chat(&mut h);
    h.snapshot("over_the_earth_third_person");
}
