//! The trains in a game (`crate::trains`, `docs/rfcs/trains.md`): cars put on a track, driven from
//! the cab of the locomotive, and walked through.

use bevy::prelude::*;
use shared::players::game_mode::GameMode;
use shared::vehicles::VehicleId;
use shared::world::BlockId;

use super::game::enter_world;
use super::harness::{Harness, SERVER};
use super::mobs::look_at;
use super::seed::GameFolder;
use super::space_living::local_player;
use super::vehicles::{helm_and_forward, sit_at_the_helm};
use crate::constants::VIDEO_SETTINGS_PATH;
use crate::trains::Trains;
use crate::ui::hud::mount::MountLine;
use crate::vehicles::VehicleMeshes;
use crate::world::ClientWorldMap;

/// The car of the first train that holds a block `id`, once it is drawn.
fn car_with(w: &World, id: BlockId) -> Option<VehicleId> {
    let vehicles = w.resource::<ClientWorldMap>().blocks.vehicles();
    vehicles
        .iter()
        .filter(|(_, vehicle)| vehicle.blocks().any(|(_, block)| block.id == id))
        .map(|(car, _)| car)
        .find(|car| w.resource::<VehicleMeshes>().root(*car).is_some())
}

fn place(w: &World, id: VehicleId) -> Vec3 {
    let vehicles = w.resource::<ClientWorldMap>().blocks.vehicles();
    vehicles.get(id).expect("the car").centre_of_mass()
}

fn speed(w: &World, id: VehicleId) -> f32 {
    let vehicles = w.resource::<ClientWorldMap>().blocks.vehicles();
    vehicles.get(id).expect("the car").velocity.length()
}

/// A world by day with a line of railway, and on it `cars`, the first one hindmost.
fn line_with(cars: &[&str]) -> Harness {
    let world = "Trains";
    let folder = GameFolder::new()
        .with_peaceful_world(world)
        .with_player(world, "Tester", |player| {
            player.game_mode = GameMode::Creative
        })
        .with_file(VIDEO_SETTINGS_PATH, "(render_distance: 8, clouds: Off)");
    let mut h = enter_world(folder, world);
    h.set_time("day");
    h.command("/track lay 150 left 60 90 150");
    for (i, car) in cars.iter().enumerate() {
        h.command(&format!("/train spawn {car}"));
        // along the line, for the next one to find room near
        h.command("/tp ~ ~ ~-14");
        h.wait_until("the car told", SERVER, |w| {
            w.resource::<ClientWorldMap>()
                .blocks
                .vehicles()
                .iter()
                .count()
                > i
        });
    }
    h
}

/// Seats the player at the helm of the locomotive `engine`, from the floor of its cab.
fn climb_into_the_cab(h: &mut Harness, engine: VehicleId) {
    let (helm, forward) = helm_and_forward(h.world(), engine);
    let floor = helm - forward * 1.3 - Vec3::Y * 0.4;
    h.command(&format!(
        "/tp {:.3} {:.3} {:.3}",
        floor.x + 0.013,
        floor.y,
        floor.z + 0.013
    ));
    h.wait_until("aboard", SERVER, |w| {
        let deck = local_player(w).deck;
        deck.is_some_and(|deck| deck.vehicle == engine)
    });
    sit_at_the_helm(h, engine);
}

/// The bugs caught: cars that do not couple, a train that does not answer its driver or whose
/// driver is corrected off the seat, and a coach left behind.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn a_train_is_driven_from_its_cab_and_its_coach_follows() {
    let mut h = line_with(&["coach", "locomotive"]);
    h.wait_until("the cars drawn and coupled", SERVER, |w| {
        car_with(w, BlockId::SteamBoiler).is_some()
            && w.resource::<Trains>().0.iter().any(|t| t.cars.len() == 2)
    });
    let engine = car_with(h.world(), BlockId::SteamBoiler).unwrap();
    let coach = {
        let trains = &h.world().resource::<Trains>().0;
        let cars = trains[0].cars.iter().map(|(id, _)| *id);
        cars.into_iter().find(|id| *id != engine).unwrap()
    };
    climb_into_the_cab(&mut h, engine);
    h.snapshot("seated");
    let (from, apart) = {
        let w = h.world();
        let from = place(w, engine);
        (from, from.distance(place(w, coach)))
    };
    h.key_down(KeyCode::KeyW);
    h.wait_until("the train under way", SERVER, |w| speed(w, engine) > 5.0);
    h.key_up(KeyCode::KeyW);
    h.frames(20);
    h.snapshot("under_way");
    h.wait_until("the train far along", SERVER, |w| {
        place(w, engine).distance(from) > 40.0
    });
    let w = h.world();
    assert!(local_player(w).sitting.is_some(), "still at the helm");
    assert!((place(w, engine).distance(place(w, coach)) - apart).abs() < 1.0);
    let line = w
        .try_query_filtered::<&Text, With<MountLine>>()
        .unwrap()
        .iter(w)
        .next()
        .map(|text| text.0.clone());
    assert!(line.is_some_and(|line| !line.is_empty()));
}

/// Not a check: the ready cars on the line, from outside and from inside, at rest and at work.
#[test]
#[ignore = "review: UI_SNAPSHOTS=1 cargo test -p client --lib the_ready_cars_on -- --ignored"]
fn the_ready_cars_on_the_line() {
    let mut h = line_with(&["freight_car", "sleeping_car", "coach", "locomotive"]);
    h.wait_until("the cars drawn", SERVER, |w| {
        car_with(w, BlockId::SteamBoiler).is_some()
            && w.resource::<Trains>().0.iter().any(|t| t.cars.len() == 4)
    });
    h.frames(300);
    h.double_jump();
    let cars: Vec<VehicleId> = {
        let trains = &h.world().resource::<Trains>().0;
        trains[0].cars.iter().map(|(id, _)| *id).collect()
    };
    let go = |h: &mut Harness, at: Vec3, look: Vec3, name: &str| {
        h.command(&format!("/tp {:.2} {:.2} {:.2}", at.x, at.y, at.z));
        h.frames(30);
        look_at(h, look);
        h.frames(20);
        h.snapshot(name);
    };
    for (i, &car) in cars.iter().enumerate() {
        let (middle, along, side) = {
            let vehicles = h.world().resource::<ClientWorldMap>().blocks.vehicles();
            let vehicle = vehicles.get(car).unwrap();
            let (lo, hi) = vehicle.bounds().unwrap();
            let middle = (lo + hi + 1).as_vec3() / 2.0;
            (
                vehicle.pose.to_world(middle),
                vehicle.pose.dir_to_world(Vec3::NEG_Z),
                vehicle.pose.dir_to_world(Vec3::X),
            )
        };
        let outside = middle + side * 13.0 + along * 7.0 + Vec3::Y * 3.5;
        go(&mut h, outside, middle, &format!("car_{i}_side"));
        let inside = middle - along * 5.0 + Vec3::Y * 0.2;
        go(
            &mut h,
            inside,
            middle + along * 5.0,
            &format!("car_{i}_inside"),
        );
    }
    let (head, along, side) = {
        let vehicles = h.world().resource::<ClientWorldMap>().blocks.vehicles();
        let vehicle = vehicles.get(cars[0]).unwrap();
        (
            vehicle.centre_of_mass(),
            vehicle.pose.dir_to_world(Vec3::NEG_Z),
            vehicle.pose.dir_to_world(Vec3::X),
        )
    };
    let ahead = head + along * 26.0 + side * 12.0 + Vec3::Y * 9.0;
    go(&mut h, ahead, head - along * 10.0, "the_whole_train");
    let joint = head - along * 8.0;
    go(
        &mut h,
        joint + side * 5.0 + Vec3::Y * 3.0,
        joint,
        "the_first_joint",
    );
    let engine = car_with(h.world(), BlockId::SteamBoiler).unwrap();
    // out of the air, then with no fuel to burn again
    h.command("/gamemode survival");
    h.command("/gamemode creative");
    climb_into_the_cab(&mut h, engine);
    h.snapshot("cab");
    h.press(KeyCode::F5);
    h.key_down(KeyCode::KeyW);
    h.wait_until("fast", SERVER, |w| speed(w, engine) > 10.0);
    h.key_up(KeyCode::KeyW);
    h.snapshot("fast_from_behind");
    h.frames(200);
    h.snapshot("in_the_curve");
}

/// Not a check: the track layer in hand, its track shown before it is laid.
#[test]
#[ignore = "review: UI_SNAPSHOTS=1 cargo test -p client --lib the_track_layer_in_hand -- --ignored"]
fn the_track_layer_in_hand() {
    let world = "Layer";
    let folder = GameFolder::new()
        .with_peaceful_world(world)
        .with_player(world, "Tester", |player| {
            player.game_mode = GameMode::Creative
        })
        .with_file(VIDEO_SETTINGS_PATH, "(render_distance: 8, clouds: Off)");
    let mut h = enter_world(folder, world);
    h.set_time("day");
    h.command("/give track_layer 1");
    h.frames(30);
    h.double_jump();
    h.command("/tp ~ ~6 ~");
    h.frames(20);
    let player = local_player(h.world()).position;
    let ahead = local_player(h.world())
        .camera_transform
        .forward()
        .with_y(0.0)
        .normalize();
    look_at(&mut h, player + ahead * 8.0 - Vec3::Y * 8.0);
    h.frames(10);
    h.snapshot("start");
    super::mobs::right_click(&mut h);
    let side = Vec3::new(-ahead.z, 0.0, ahead.x);
    look_at(&mut h, player + ahead * 45.0 + side * 6.0 - Vec3::Y * 8.0);
    h.frames(20);
    h.snapshot("planned");
    super::mobs::right_click(&mut h);
    h.frames(200);
    h.snapshot("laid");
    look_at(&mut h, player + ahead * 10.0 + side * 14.0 - Vec3::Y * 8.0);
    h.frames(20);
    h.snapshot("refused");
}
