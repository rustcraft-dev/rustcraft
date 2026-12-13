//! Pictures of the modules of the ships (`docs/rfcs/ship-modules.md`), for a human to look at: the
//! Albatross on a field, its engines lit, in flight, its networks seen through its hull, whole and
//! with no power; the Kestrel on its legs and in the Void. One at a time:
//! `BENCH_GPU=1 UI_SNAPSHOTS=1 cargo test --release -p client --lib e2e::ship_modules -- --ignored --test-threads=1`
//! (on the GPU: lavapipe is too slow for the moving pictures).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use bevy::camera::visibility::{RenderLayers, VisibilitySystems};
use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::window::WindowRef;
use shared::players::game_mode::GameMode;
use shared::players::Player;
use shared::vehicles::{Vehicle, VehicleId, VehiclePose};
use shared::world::{BiomeSet, BlockId};

use super::harness::{Harness, SERVER};
use super::mobs::{look_at, right_click};
use super::places::{enter_as, settle, settle_frames};
use crate::camera::CameraController;
use crate::player::CurrentPlayerMarker;
use crate::portal::TURNED_AWAY_LAYER;
use crate::vehicles::power_view::PowerView;
use crate::vehicles::VehicleMeshes;
use crate::world::ClientWorldMap;

const SEED: u32 = 42;
const RENDER: u32 = 14;
/// The seconds a line of the chat takes to fade.
const CHAT_FADES: f64 = 9.0;
/// The time between two pictures of a moving picture, in seconds.
const REEL_PERIOD: f32 = 1.0 / 24.0;

/// Whether the HUD is left out of the pictures.
#[derive(Resource, Default)]
struct NoHud(bool);

fn leave_out_the_hud(
    no_hud: Res<NoHud>,
    mut nodes: Query<(&mut InheritedVisibility, &mut Visibility), With<Node>>,
) {
    for (mut drawn, mut visibility) in &mut nodes {
        if no_hud.0 {
            *drawn = InheritedVisibility::HIDDEN;
        } else if no_hud.is_changed() {
            visibility.set_changed();
        }
    }
}

fn enter(name: &str, packs: &[String], hour: f32, at: Option<Vec3>) -> Harness {
    let mut h = enter_as(
        name,
        SEED,
        packs,
        BiomeSet::Classic,
        RENDER,
        Some(hour),
        |player| {
            player.game_mode = GameMode::Creative;
            if let Some(at) = at {
                player.position = at;
                player.is_flying = true;
            }
        },
    );
    h.app
        .init_resource::<NoHud>()
        .init_resource::<Film>()
        .add_systems(
            PostUpdate,
            (
                leave_out_the_hud.after(VisibilitySystems::VisibilityPropagate),
                follow_the_film.before(TransformSystems::Propagate),
            ),
        );
    h.resize(1920, 1080);
    h.hide_the_view_model();
    h.command("/gamerule mob_spawning false");
    h.command("/gamerule daylight_cycle false");
    settle(&mut h);
    h
}

fn player(w: &World) -> Player {
    w.try_query_filtered::<&Player, With<CurrentPlayerMarker>>()
        .unwrap()
        .single(w)
        .unwrap()
        .clone()
}

fn of_vehicle<T>(w: &World, id: VehicleId, read: impl FnOnce(&Vehicle) -> T) -> T {
    let world = w.resource::<ClientWorldMap>();
    read(world.blocks.vehicles().get(id).expect("the vehicle"))
}

fn until(h: &mut Harness, seconds: u64, condition: impl Fn(&World) -> bool) -> bool {
    let start = web_time::Instant::now();
    while start.elapsed().as_secs() < seconds {
        if condition(h.world()) {
            return true;
        }
        h.frames(1);
    }
    condition(h.world())
}

fn fill(h: &mut Harness, a: IVec3, b: IVec3, block: &str) {
    h.command(&format!(
        "/fill {} {} {} {} {} {} {block} solid cuboid",
        a.x, a.y, a.z, b.x, b.y, b.z
    ));
}

/// A pad of stone in a field of grass before the player, open to the sky.
fn pad(h: &mut Harness) {
    let feet = player(h.world()).position.floor().as_ivec3() - IVec3::Y;
    for x in [-40, -8, 24] {
        for z in [-72, -40, -8] {
            let (a, b) = (
                feet + IVec3::new(x, 0, z),
                feet + IVec3::new(x + 31, 0, z + 31),
            );
            for up in [0, 16, 32] {
                fill(h, a + IVec3::Y * up, b + IVec3::Y * (up + 15), "air");
            }
            fill(h, a - IVec3::Y * 4, b - IVec3::Y * 2, "dirt");
            fill(h, a - IVec3::Y, b - IVec3::Y, "grass");
        }
    }
    let centre = feet + IVec3::new(0, 0, -18);
    for (half, block) in [
        (14, "hewn_stone"),
        (12, "polished_basalt"),
        (9, "hewn_stone"),
        (8, "polished_basalt"),
    ] {
        let around = IVec3::new(half, 0, half);
        fill(
            h,
            centre - around - IVec3::Y,
            centre + around - IVec3::Y,
            block,
        );
    }
    settle_frames(h, 3.0);
}

/// Launches the prefab `name` in front of the player, which looks north.
fn launch(h: &mut Harness, name: &str) -> VehicleId {
    let eye = player(h.world()).position + Vec3::Y * 0.6;
    look_at(h, eye + Vec3::new(0.0, -0.5, -10.0));
    h.frames(10);
    h.command(&format!("/vehicle spawn {name}"));
    let drawn = |w: &World| {
        let meshes = w.resource::<VehicleMeshes>();
        let world = w.resource::<ClientWorldMap>();
        let vehicles = world.blocks.vehicles();
        vehicles
            .ids()
            .filter(|id| meshes.root(*id).is_some())
            .max_by_key(|id| id.0)
    };
    h.wait_until("the vehicle drawn", SERVER, |w| drawn(w).is_some());
    let id = drawn(h.world()).unwrap();
    // its models loaded, and the ship at rest on its legs
    settle_frames(h, 4.0);
    id
}

/// Seats the player by a right click on the side of the module `id` of the vehicle.
fn board(h: &mut Harness, vehicle: VehicleId, id: BlockId, from: Vec3) {
    let (eye, at) = of_vehicle(h.world(), vehicle, |v| {
        let (cell, _) = v.blocks().find(|(_, block)| block.id == id).unwrap();
        let at = cell.as_vec3() + 0.5;
        (v.pose.to_world(at + from), v.pose.to_world(at))
    });
    if !player(h.world()).is_flying {
        h.press(KeyCode::KeyF);
    }
    for _ in 0..4 {
        h.command(&format!("/tp {:.3} {:.3} {:.3}", eye.x, eye.y, eye.z));
        until(h, 10, |w| player(w).position.distance(eye) < 2.0);
        h.frames(10);
        look_at(h, at);
        h.frames(3);
        right_click(h);
        if until(h, 5, |w| player(w).sitting.is_some()) {
            look_at(h, at + Vec3::new(0.0, 0.0, -40.0));
            h.frames(5);
            return;
        }
    }
    panic!("not seated");
}

/// Takes the camera away from the player, and what it does not draw in its own view back.
fn free_the_camera(h: &mut Harness) -> Entity {
    let world = h.world_mut();
    let camera = world
        .query_filtered::<Entity, With<Camera3d>>()
        .iter(world)
        .next()
        .unwrap();
    let layers = world
        .get::<RenderLayers>(camera)
        .cloned()
        .unwrap_or_default()
        .with(TURNED_AWAY_LAYER);
    world
        .entity_mut(camera)
        .insert(layers)
        .remove::<CameraController>();
    camera
}

fn camera_back(h: &mut Harness) {
    let world = h.world_mut();
    let camera = world
        .query_filtered::<Entity, With<Camera3d>>()
        .iter(world)
        .next()
        .unwrap();
    world.entity_mut(camera).insert(CameraController::default());
    h.frames(5);
}

/// How the camera films a ship: from where it stood, the eye still and turning after it (`From`, in
/// its grid then, and what of it is looked at), or along with it (`Along`, from a point of its grid
/// to another, turning about its axis by so many radians a second).
#[derive(Clone, Copy)]
enum Shot {
    From(VehiclePose, Vec3, Vec3),
    Along(Vec3, Vec3, f32),
}

/// The shot being filmed, of which ship, with which camera, since when.
#[derive(Resource, Default)]
struct Film(Option<(VehicleId, Shot, Entity, web_time::Instant)>);

/// Puts the camera where the shot wants it, once the ships are posed for the frame.
fn follow_the_film(
    film: Res<Film>,
    world: Res<ClientWorldMap>,
    mut transforms: Query<&mut Transform>,
) {
    let Some((id, shot, camera, since)) = film.0 else {
        return;
    };
    let Some(pose) = world.blocks.vehicles().get(id).map(|ship| ship.pose) else {
        return;
    };
    let (from, to) = match shot {
        Shot::From(stood, from, to) => (stood.to_world(from), pose.to_world(to)),
        Shot::Along(from, to, turns) => {
            let turn = Quat::from_rotation_y(turns * since.elapsed().as_secs_f32());
            (pose.to_world(to + turn * (from - to)), pose.to_world(to))
        }
    };
    if let Ok(mut transform) = transforms.get_mut(camera) {
        *transform = Transform::from_translation(from).looking_at(to, Vec3::Y);
    }
}

/// Films `id`, without the HUD, until `stop_filming`.
fn start_filming(h: &mut Harness, id: VehicleId, shot: Shot) {
    h.world_mut().resource_mut::<NoHud>().0 = true;
    let camera = free_the_camera(h);
    h.world_mut().resource_mut::<Film>().0 = Some((id, shot, camera, web_time::Instant::now()));
}

fn stop_filming(h: &mut Harness) {
    h.world_mut().resource_mut::<Film>().0 = None;
    h.world_mut().resource_mut::<NoHud>().0 = false;
}

/// Films `id` for `seconds`: a picture every `REEL_PERIOD`, in the folder `name` of `ship_reels`
/// among the snapshots, named by its time in milliseconds.
fn reel(h: &mut Harness, name: &str, id: VehicleId, shot: Shot, seconds: f32) {
    if !std::env::var_os("UI_SNAPSHOTS").is_some_and(|value| value == "1") {
        return;
    }
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../target/ui-snapshots/ship_reels")
        .join(name);
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    start_filming(h, id, shot);
    h.set_camera_targets(RenderTarget::Image(h.target.clone().into()));
    h.frames(2);
    let begun = web_time::Instant::now();
    let saved = Arc::new(AtomicUsize::new(0));
    let mut asked = 0;
    while begun.elapsed().as_secs_f32() < seconds {
        let t = begun.elapsed().as_secs_f32();
        if t >= asked as f32 * REEL_PERIOD {
            asked += 1;
            let path = folder.join(format!("{:06}.png", (t * 1000.0) as u32));
            let saved = saved.clone();
            let target = h.target.clone();
            h.world_mut().spawn(Screenshot::image(target)).observe(
                move |shot: On<ScreenshotCaptured>| {
                    let (image, path, saved) = (shot.image.clone(), path.clone(), saved.clone());
                    std::thread::spawn(move || {
                        let picture = image.try_into_dynamic().unwrap().to_rgb8();
                        picture.save(path).unwrap();
                        saved.fetch_add(1, Ordering::Relaxed);
                    });
                },
            );
        }
        h.frames(1);
    }
    for _ in 0..600 {
        if saved.load(Ordering::Relaxed) == asked {
            break;
        }
        h.frames(1);
    }
    h.set_camera_targets(RenderTarget::Window(WindowRef::Primary));
    stop_filming(h);
}

/// The picture `name` of `id`, without the HUD, from `from` looking at `to` in its grid.
fn still(h: &mut Harness, name: &str, id: VehicleId, from: [f32; 3], to: [f32; 3]) {
    start_filming(h, id, Shot::Along(from.into(), to.into(), 0.0));
    h.frames(12);
    h.snapshot(name);
    stop_filming(h);
}

/// The picture `name` of the networks of `id`, then the view off again.
fn networks(h: &mut Harness, name: &str, id: VehicleId, from: [f32; 3], to: [f32; 3]) {
    camera_back(h);
    h.press(KeyCode::Comma);
    until(h, 10, |w| w.resource::<PowerView>().reading.is_some());
    settle_frames(h, 1.2);
    h.snapshot(&format!("{name}_card"));
    still(h, name, id, from, to);
    camera_back(h);
    h.press(KeyCode::Comma);
}

/// Waits until an engine of `id` burns.
fn lit(h: &mut Harness, id: VehicleId) {
    let lit = until(h, 20, |w| {
        of_vehicle(w, id, |v| v.throttles.iter().any(|t| *t > 0.05))
    });
    assert!(lit, "no engine burns");
}

fn tell(h: &Harness, what: &str, id: VehicleId) {
    let said = of_vehicle(h.world(), id, |v| {
        format!(
            "{:?} {:?} {:?}",
            v.pose.translation, v.velocity, v.throttles
        )
    });
    eprintln!("{what}: {said}");
}

const CAPSULE_SIDE: Vec3 = Vec3::new(0.3, 1.2, -4.6);
const MIDDLE: [f32; 3] = [0.5, 5.0, 0.5];

/// Not a check: the Albatross on its pad, its engines lit, in flight, and its networks.
#[test]
#[ignore = "review pictures: UI_SNAPSHOTS=1 cargo test --release -p client --lib e2e::ship_modules -- --ignored"]
fn the_albatross_lifts_off() {
    let mut h = enter("Albatross", &[], 8.2, None);
    pad(&mut h);
    let id = launch(&mut h, "albatross");
    settle_frames(&mut h, CHAT_FADES);
    let h = &mut h;
    still(h, "01_pad", id, [19.0, 0.0, -19.0], [0.5, 6.5, 0.5]);
    still(h, "02_low", id, [9.0, -7.0, -14.0], [0.5, 4.0, 0.5]);
    still(h, "03_engine", id, [7.0, -6.8, -9.0], [0.5, -4.5, 0.5]);
    still(h, "04_capsule", id, [8.0, 20.0, -9.0], [0.5, 15.5, 0.5]);
    still(h, "05_solar", id, [-13.0, 17.0, -12.0], [0.5, 12.5, 0.5]);
    networks(h, "07_networks", id, [18.0, 7.0, -24.0], MIDDLE);

    board(h, id, BlockId::Capsule, CAPSULE_SIDE);
    settle_frames(h, CHAT_FADES);
    h.snapshot("08_aboard");
    h.press(KeyCode::F5);
    h.frames(20);
    h.snapshot("09_chase");

    let stood = of_vehicle(h.world(), id, |v| v.pose);
    h.key_down(KeyCode::Space);
    let shot = Shot::From(
        stood,
        Vec3::new(32.0, -4.0, -33.0),
        Vec3::new(0.5, 4.0, 0.5),
    );
    reel(h, "albatross_day", id, shot, 5.0);
    lit(h, id);
    let along = Shot::Along(
        Vec3::new(22.0, -4.0, -26.0),
        Vec3::new(0.5, -3.0, 0.5),
        0.25,
    );
    reel(h, "albatross_climb", id, along, 5.0);
    still(h, "11_under", id, [13.0, -16.0, -17.0], [0.5, -4.0, 0.5]);
    still(h, "12_climb", id, [30.0, -8.0, -34.0], [0.5, -6.0, 0.5]);
    networks(
        h,
        "14_networks_flight",
        id,
        [17.0, 2.0, -22.0],
        [0.5, 2.0, 0.5],
    );
    still(h, "15_high", id, [24.0, 14.0, -30.0], [0.5, 0.0, 0.5]);
    still(h, "16_trail", id, [40.0, 22.0, -44.0], [0.5, -22.0, 0.5]);
}

/// Not a check: the Albatross leaves in the night, which its fire lights.
#[test]
#[ignore = "review pictures: UI_SNAPSHOTS=1 cargo test --release -p client --lib e2e::ship_modules -- --ignored"]
fn the_albatross_lights_the_night() {
    let mut h = enter("Night", &[], 19.6, None);
    pad(&mut h);
    let id = launch(&mut h, "albatross");
    let h = &mut h;
    still(h, "01_night", id, [17.0, -2.0, -19.0], [0.5, 5.5, 0.5]);
    camera_back(h);
    board(h, id, BlockId::Capsule, CAPSULE_SIDE);
    let stood = of_vehicle(h.world(), id, |v| v.pose);
    h.key_down(KeyCode::Space);
    let shot = Shot::From(
        stood,
        Vec3::new(34.0, -4.0, -31.0),
        Vec3::new(0.5, 3.0, 0.5),
    );
    reel(h, "albatross_night", id, shot, 5.0);
    lit(h, id);
    still(h, "03_under", id, [14.0, -17.0, -18.0], [0.5, -5.0, 0.5]);
    still(h, "04_trail", id, [34.0, 10.0, -40.0], [0.5, -16.0, 0.5]);
}

/// Not a check: the Kestrel on its legs, its take-off and its flight.
#[test]
#[ignore = "review pictures: UI_SNAPSHOTS=1 cargo test --release -p client --lib e2e::ship_modules -- --ignored"]
fn the_kestrel_takes_off() {
    let mut h = enter("Kestrel", &[], 16.4, None);
    pad(&mut h);
    let id = launch(&mut h, "kestrel");
    settle_frames(&mut h, CHAT_FADES);
    let h = &mut h;
    still(h, "01_front", id, [13.0, 4.0, -15.0], [0.5, 0.5, 0.0]);
    still(h, "02_back", id, [-11.0, 4.0, 18.0], [0.5, 0.5, 2.0]);
    still(h, "03_above", id, [9.0, 14.0, -12.0], [0.5, 0.0, 1.0]);
    networks(h, "04_networks", id, [13.0, 6.0, -15.0], [0.5, 0.5, 1.0]);
    board(h, id, BlockId::CockpitNose, Vec3::new(3.5, 1.5, -1.0));
    settle_frames(h, CHAT_FADES);
    h.snapshot("05_aboard");
    let stood = of_vehicle(h.world(), id, |v| v.pose);
    h.key_down(KeyCode::Space);
    let shot = Shot::From(
        stood,
        Vec3::new(17.0, -3.0, -19.0),
        Vec3::new(0.5, 0.0, 2.0),
    );
    reel(h, "kestrel_takeoff", id, shot, 4.0);
    lit(h, id);
    h.key_down(KeyCode::KeyW);
    settle_frames(h, 1.5);
    let along = Shot::Along(Vec3::new(-15.0, 5.0, 20.0), Vec3::new(0.5, 0.0, 5.0), 0.3);
    reel(h, "kestrel_flight", id, along, 6.0);
    still(h, "07_ahead", id, [-13.0, 5.0, 19.0], [0.5, 0.0, 5.0]);
    tell(h, "ahead", id);
    still(h, "08_aside", id, [22.0, 3.0, 4.0], [0.5, 0.0, 6.0]);
    still(h, "09_nose", id, [10.0, 4.0, -16.0], [0.5, 0.0, 3.0]);
}

/// Not a check: both ships in space, beside the Earth.
#[test]
#[ignore = "review pictures: UI_SNAPSHOTS=1 cargo test --release -p client --lib e2e::ship_modules -- --ignored"]
fn the_ships_fly_beside_the_earth() {
    for (name, seat, side) in [
        ("kestrel", BlockId::CockpitNose, Vec3::new(3.5, 1.5, -1.0)),
        ("albatross", BlockId::Capsule, CAPSULE_SIDE),
    ] {
        let mut h = enter(
            name,
            &super::space_living::packs(),
            12.0,
            Some(Vec3::new(2600.0, 11400.0, 1800.0)),
        );
        let h = &mut h;
        let id = launch(h, name);
        board(h, id, seat, side);
        settle_frames(h, CHAT_FADES);
        h.snapshot(&format!("{name}_1_aboard"));
        // the Earth is toward the axis of the world, and down
        let (far, middle) = if name == "kestrel" {
            (1.0, [0.5, 0.5, 2.0])
        } else {
            (1.9, [0.5, 4.0, 0.5])
        };
        let eye = |x: f32, y: f32, z: f32| [x * far, y * far, z * far];
        let around = [(16.0, 6.0, 18.0), (17.0, 1.0, 22.0), (-16.0, 8.0, 18.0)];
        for (k, (x, y, z)) in around.into_iter().enumerate() {
            still(h, &format!("{name}_2_still_{k}"), id, eye(x, y, z), middle);
        }
        h.key_down(if name == "kestrel" {
            KeyCode::KeyW
        } else {
            KeyCode::Space
        });
        lit(h, id);
        settle_frames(h, 1.0);
        for (k, (x, y, z)) in around.into_iter().enumerate() {
            still(h, &format!("{name}_3_burn_{k}"), id, eye(x, y, z), middle);
        }
        let along = Shot::Along(eye(17.0, 5.0, 20.0).into(), middle.into(), 0.25);
        reel(h, &format!("{name}_space"), id, along, 6.0);
        networks(
            h,
            &format!("{name}_4_networks"),
            id,
            eye(15.0, 6.0, 16.0),
            middle,
        );
    }
}

/// Not a check: the Sparrow on its legs and its take-off, on nozzles of one block.
#[test]
#[ignore = "review pictures: UI_SNAPSHOTS=1 cargo test --release -p client --lib e2e::ship_modules -- --ignored"]
fn the_sparrow_takes_off() {
    let mut h = enter("Sparrow", &[], 8.2, None);
    pad(&mut h);
    let id = launch(&mut h, "sparrow");
    settle_frames(&mut h, CHAT_FADES);
    let h = &mut h;
    still(h, "01_front", id, [11.0, 1.0, -14.0], [0.5, -0.5, 0.5]);
    still(h, "02_low", id, [9.0, -5.0, 10.0], [0.5, -1.5, 0.5]);
    camera_back(h);
    board(h, id, BlockId::Capsule, CAPSULE_SIDE);
    let stood = of_vehicle(h.world(), id, |v| v.pose);
    h.key_down(KeyCode::Space);
    let shot = Shot::From(
        stood,
        Vec3::new(17.0, -3.0, -20.0),
        Vec3::new(0.5, 0.0, 0.5),
    );
    reel(h, "sparrow_takeoff", id, shot, 4.0);
    lit(h, id);
    h.key_down(KeyCode::KeyW);
    settle_frames(h, 1.0);
    still(h, "04_ahead", id, [-13.0, 3.0, 17.0], [0.5, -1.0, 0.5]);
}
