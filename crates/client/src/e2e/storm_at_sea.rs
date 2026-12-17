//! Not a check: a motorboat on the deep ocean of the Atlas (seed 42, near 0 0), the swell of the
//! living sea under it (`shared::sea`, `docs/rfcs/living-sea.md` L18): at rest and under way in
//! calm weather, its hull on the skin of the sea and its wake behind it, then in a thunderstorm,
//! pitching, the whitecaps, the streaks of foam and the spray of the gale around it.

use bevy::prelude::*;
use shared::players::game_mode::GameMode;
use shared::players::Player;
use shared::world::{BiomeSet, BlockId};

use super::harness::{Harness, SERVER};
use super::mobs::{look_at, right_click};
use super::places::{enter_as, set_effects, settle, shoot};
use crate::player::CurrentPlayerMarker;
use crate::vehicles::VehicleMeshes;
use crate::world::weather::ClientWeather;
use crate::world::ClientWorldMap;
use shared::vehicles::VehicleId;

/// Where the player starts: over the deep ocean.
const STAND: Vec3 = Vec3::new(0.5, 66.0, 0.5);

fn player(w: &World) -> Player {
    let mut players = w
        .try_query_filtered::<&Player, With<CurrentPlayerMarker>>()
        .unwrap();
    players.single(w).unwrap().clone()
}

/// The seat of the boat `id`, its pose and its velocity, as the client draws it.
fn of_boat(w: &World, id: VehicleId) -> (Vec3, shared::vehicles::VehiclePose, Vec3) {
    let world = w.resource::<ClientWorldMap>();
    let boat = world.blocks.vehicles().get(id).expect("the motorboat");
    let (seat, _) = boat
        .blocks()
        .find(|(_, block)| block.id == BlockId::HelmSeat)
        .expect("its helm seat");
    (
        boat.pose.to_world(seat.as_vec3() + 0.5),
        boat.pose,
        boat.velocity,
    )
}

/// Shots of the boat `id` beside it, low over the water: at rest, three a second apart.
fn at_rest(h: &mut Harness, id: VehicleId, name: &str) {
    for i in 0..3 {
        let (at, pose, _) = of_boat(h.world(), id);
        let side = pose.dir_to_world(Vec3::X).with_y(0.0).normalize_or(Vec3::X);
        shoot(
            h,
            &format!("{name}-at-rest-{i}"),
            at + side * 9.0 + Vec3::Y * 1.0,
            at - Vec3::Y * 0.5,
            Vec3::Y,
        );
        h.frames(40);
    }
}

/// Shots of the boat `id` under way, round and round: its spray from beside, its wake from
/// behind and above, then from right above.
fn under_way(h: &mut Harness, id: VehicleId, name: &str) {
    h.key_down(KeyCode::KeyW);
    h.key_down(KeyCode::KeyD);
    h.wait_until("the motorboat under way", SERVER, |w| {
        of_boat(w, id).2.length() > 4.0
    });
    h.frames(90);
    let (at, pose, velocity) = of_boat(h.world(), id);
    let back = -velocity
        .with_y(0.0)
        .normalize_or(pose.dir_to_world(Vec3::NEG_Z));
    let side = Vec3::Y.cross(back).normalize();
    shoot(
        h,
        &format!("{name}-spray"),
        at - back * 6.0 + side * 5.0 + Vec3::Y * 1.2,
        at - back * 2.0,
        Vec3::Y,
    );
    let (at, _, _) = of_boat(h.world(), id);
    shoot(
        h,
        &format!("{name}-wake"),
        at + back * 16.0 + side * 4.0 + Vec3::Y * 10.0,
        at + back * 5.0,
        Vec3::Y,
    );
    h.frames(30);
    let (at, _, _) = of_boat(h.world(), id);
    shoot(
        h,
        &format!("{name}-wake-top"),
        at + Vec3::new(0.0, 36.0, 0.1),
        at,
        Vec3::NEG_Z,
    );
    h.key_up(KeyCode::KeyD);
    h.key_up(KeyCode::KeyW);
}

#[test]
#[ignore = "review: UI_SNAPSHOTS=1 cargo test --release -p client --lib the_boats_ride_the_living_sea -- --ignored"]
fn the_boats_ride_the_living_sea() {
    let mut h = enter_as("StormAtSea", 42, &[], BiomeSet::Atlas, 8, None, |player| {
        player.position = STAND;
        player.game_mode = GameMode::Creative;
        player.is_flying = true;
    });
    settle(&mut h);
    h.resize(1600, 900);
    h.hide_the_view_model();
    look_at(&mut h, STAND + Vec3::new(0.0, -4.0, -10.0));
    h.frames(5);
    let before: Vec<_> = {
        let world = h.world().resource::<ClientWorldMap>();
        world.blocks.vehicles().ids().collect()
    };
    h.command("/vehicle spawn motorboat");
    let spawned = |w: &World| {
        let meshes = w.resource::<VehicleMeshes>();
        let world = w.resource::<ClientWorldMap>();
        let vehicles = world.blocks.vehicles();
        vehicles
            .ids()
            .find(|id| meshes.root(*id).is_some() && !before.contains(id))
    };
    h.wait_until("the motorboat drawn", SERVER, |w| spawned(w).is_some());
    let id = spawned(h.world()).unwrap();
    h.frames(300);

    // seated at its helm, as a player boards it: a right click on the seat from beside it
    for attempt in 0.. {
        if attempt == 4 {
            h.snapshot("not-seated");
            panic!("not seated at the helm");
        }
        let (seat, pose, _) = of_boat(h.world(), id);
        let eye = seat + pose.dir_to_world(Vec3::new(2.0, 1.0, 0.5));
        h.command(&format!("/tp {:.3} {:.3} {:.3}", eye.x, eye.y, eye.z));
        h.frames(60);
        look_at(&mut h, seat);
        h.frames(3);
        right_click(&mut h);
        h.frames(60);
        if player(h.world()).sitting.is_some() {
            break;
        }
    }

    at_rest(&mut h, id, "calm");
    under_way(&mut h, id, "calm");
    // the sea drawn flat, its foam and the wakes still drawn by the shaders
    set_effects(&mut h, false);
    under_way(&mut h, id, "effects-off");
    set_effects(&mut h, true);
    h.frames(240);

    h.command("/weather thunder");
    h.wait_until("the storm", SERVER, |w| {
        w.resource::<ClientWeather>().thunder > 0.95
    });
    // the server's sea follows the weather as fast as the client's
    h.frames(300);
    at_rest(&mut h, id, "storm");
    let (at, _, _) = of_boat(h.world(), id);
    shoot(
        &mut h,
        "storm-surface",
        at + Vec3::new(-6.0, 2.5, 6.0),
        at + Vec3::new(10.0, -1.0, -10.0),
        Vec3::Y,
    );
    shoot(
        &mut h,
        "storm-wide",
        at + Vec3::new(-20.0, 8.0, 20.0),
        at + Vec3::new(10.0, 0.0, -10.0),
        Vec3::Y,
    );
    under_way(&mut h, id, "storm");
}
