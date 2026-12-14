//! Pictures of the modules of the ships (`docs/rfcs/ship-modules.md`), for a human to look at: the
//! Albatross on a field, its engines lit, in flight, its networks seen through its hull, whole and
//! with no power; the Kestrel on its legs and in the Void. One at a time:
//! `BENCH_GPU=1 UI_SNAPSHOTS=1 cargo test --release -p client --lib e2e::ship_modules -- --ignored --test-threads=1`
//! (on the GPU: lavapipe is too slow for the moving pictures).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use accesskit::Role;
use bevy::camera::visibility::{RenderLayers, VisibilitySystems};
use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::window::WindowRef;
use shared::players::game_mode::GameMode;
use shared::players::Player;
use shared::vehicles::flight::Way;
use shared::vehicles::{links, modules, Alarm, Vehicle, VehicleId, VehiclePose};
use shared::world::{BiomeSet, BlockId, ItemId};

use super::game::enter_world;
use super::harness::{Harness, SERVER};
use super::locator::Locator as L;
use super::mobs::{look_at, right_click};
use super::places::{enter_as, settle, settle_frames};
use super::seed::GameFolder;
use crate::camera::CameraController;
use crate::player::CurrentPlayerMarker;
use crate::portal::TURNED_AWAY_LAYER;
use crate::ui::hud::hotbar::Hotbar;
use crate::ui::hud::inventory::HOLD_TITLE;
use crate::ui::menus::gantry::{PlanButton, WorkButton};
use crate::ui::menus::link::{LetGoButton, LinkRoot, Sendable};
use crate::vehicles::cockpit::Cockpit;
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

fn vehicles(w: &World) -> Vec<VehicleId> {
    let world = w.resource::<ClientWorldMap>();
    world.blocks.vehicles().ids().collect()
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
    let before = vehicles(h.world());
    h.command(&format!("/vehicle spawn {name}"));
    let drawn = |w: &World| {
        let meshes = w.resource::<VehicleMeshes>();
        let world = w.resource::<ClientWorldMap>();
        let vehicles = world.blocks.vehicles();
        vehicles
            .ids()
            .find(|id| meshes.root(*id).is_some() && !before.contains(id))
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
            let ahead = of_vehicle(h.world(), vehicle, |v| v.pose.dir_to_world(Vec3::NEG_Z));
            look_at(h, at + ahead * 40.0);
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
    reel_while(h, name, id, shot, seconds, |_| {});
}

/// `reel`, with `drive` called at each frame.
fn reel_while(
    h: &mut Harness,
    name: &str,
    id: VehicleId,
    shot: Shot,
    seconds: f32,
    mut drive: impl FnMut(&mut Harness),
) {
    if !std::env::var_os("UI_SNAPSHOTS").is_some_and(|value| value == "1") {
        return;
    }
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/ui-snapshots/ship_reels")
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
        drive(h);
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

/// Where the mouth of the docking port of the vehicle `id` is, and the way it faces, in the world.
fn port_of(w: &World, id: VehicleId) -> (Vec3, Vec3) {
    of_vehicle(w, id, |v| {
        let (cell, block) = v
            .blocks()
            .filter(|(_, block)| block.id == BlockId::DockingPort)
            .max_by_key(|(cell, _)| cell.x)
            .expect("a docking port");
        let axes = modules::axes(&block);
        let mouth = cell.as_vec3() + 0.5 + axes.y_axis * 1.5 + axes.z_axis * 2.0;
        (v.pose.to_world(mouth), v.pose.dir_to_world(axes.y_axis))
    })
}

/// Not a check: the Condor, its boosters, its stages and its nuclear engine.
#[test]
#[ignore = "review pictures: UI_SNAPSHOTS=1 cargo test --release -p client --lib e2e::ship_modules -- --ignored"]
fn the_condor_drops_its_stages() {
    let mut h = enter("Condor", &[], 8.2, None);
    pad(&mut h);
    let id = launch(&mut h, "condor");
    settle_frames(&mut h, CHAT_FADES);
    let h = &mut h;
    still(h, "01_pad", id, [32.0, 2.0, -36.0], [0.5, 12.0, 0.5]);
    still(h, "02_foot", id, [13.0, -3.0, -17.0], [0.5, 1.0, 0.5]);
    still(h, "03_head", id, [13.0, 33.0, -15.0], [0.5, 25.0, 0.5]);
    networks(h, "04_networks", id, [26.0, 18.0, -34.0], [0.5, 12.0, 0.5]);
    board(h, id, BlockId::Capsule, CAPSULE_SIDE);
    settle_frames(h, CHAT_FADES);
    h.snapshot("05_aboard");
    let stood = of_vehicle(h.world(), id, |v| v.pose);
    h.key_down(KeyCode::Space);
    h.press(KeyCode::KeyB);
    let shot = Shot::From(
        stood,
        Vec3::new(46.0, -2.0, -48.0),
        Vec3::new(0.5, 10.0, 0.5),
    );
    reel(h, "condor_liftoff", id, shot, 6.0);
    lit(h, id);
    still(h, "06_climb", id, [34.0, -14.0, -40.0], [0.5, 2.0, 0.5]);
    still(h, "07_under", id, [13.0, -18.0, -15.0], [0.5, 0.0, 0.5]);
    camera_back(h);
    h.frames(10);
    h.snapshot("08_aboard_lit");
    settle_frames(h, 4.0);
    h.press(KeyCode::KeyB);
    let aside = Shot::Along(Vec3::new(34.0, 10.0, -36.0), Vec3::new(0.5, 8.0, 0.5), 0.12);
    reel(h, "condor_boosters", id, aside, 4.0);
    h.press(KeyCode::KeyB);
    let under = Shot::Along(
        Vec3::new(26.0, 14.0, -30.0),
        Vec3::new(0.5, 12.0, 0.5),
        0.12,
    );
    reel(h, "condor_stage", id, under, 5.0);
    still(h, "09_upper", id, [20.0, 16.0, -24.0], [0.5, 18.0, 0.5]);
    camera_back(h);
    settle_frames(h, 2.0);
    h.snapshot("10_aboard_upper");
}

/// Not a check: the Haven beside the Earth, from outside and from its rooms, and the Swift docked.
#[test]
#[ignore = "review pictures: UI_SNAPSHOTS=1 cargo test --release -p client --lib e2e::ship_modules -- --ignored"]
fn the_swift_docks_at_the_haven() {
    let mut h = enter(
        "Haven",
        &super::space_living::packs(),
        12.0,
        Some(Vec3::new(2600.0, 11400.0, 1800.0)),
    );
    let h = &mut h;
    let haven = launch(h, "haven");
    settle_frames(h, CHAT_FADES);
    let middle = [0.5, 3.0, 0.5];
    still(h, "01_haven", haven, [26.0, 14.0, -26.0], middle);
    still(h, "02_haven_back", haven, [-24.0, 10.0, 26.0], middle);
    still(h, "03_dome", haven, [9.0, 5.0, -20.0], [0.5, 2.0, -10.0]);
    still(h, "04_airlock", haven, [8.0, 5.0, 24.0], [0.5, 2.0, 10.0]);
    still(h, "05_inside", haven, [0.5, 2.6, 8.5], [0.5, 2.4, -8.0]);
    still(
        h,
        "06_dome_inside",
        haven,
        [0.5, 2.4, -8.0],
        [1.5, 2.8, -20.0],
    );
    networks(h, "07_networks", haven, [22.0, 12.0, -22.0], middle);

    // the Swift turns its port to the one who launches it, so it comes first, and another Haven
    // then, its port before the one of the Swift
    let stands = player(h.world()).position;
    let (mouth, _) = port_of(h.world(), haven);
    let far = stands + Vec3::new(160.013, 0.013, 0.013);
    h.command(&format!("/tp {:.3} {:.3} {:.3}", far.x, far.y, far.z));
    until(h, 10, |w| player(w).position.distance(far) < 2.0);
    let from = player(h.world()).position;
    look_at(h, from + Vec3::new(10.0, 0.6, 0.0));
    h.frames(10);
    let before = vehicles(h.world());
    h.command("/vehicle spawn swift");
    let new = |w: &World| vehicles(w).into_iter().find(|id| !before.contains(id));
    h.wait_until("the Swift launched", SERVER, |w| new(w).is_some());
    let swift = new(h.world()).unwrap();
    h.frames(30);
    let (port, way) = port_of(h.world(), swift);
    eprintln!("the Swift's port at {port} toward {way}, launched from {from}");
    let at = port + way * 14.0 - (mouth - stands) + Vec3::splat(0.001);
    h.command(&format!("/tp {:.3} {:.3} {:.3}", at.x, at.y, at.z));
    until(h, 10, |w| player(w).position.distance(at) < 2.0);
    let haven = launch(h, "haven");
    let (mouth, _) = port_of(h.world(), haven);
    eprintln!("the port of the second Haven at {mouth}");
    board(h, swift, BlockId::CockpitNose, Vec3::new(0.3, 3.0, -2.0));
    settle_frames(h, CHAT_FADES);
    h.snapshot("08_approach");
    // astern, slowly, until the ports draw each other
    let shot = Shot::Along(Vec3::new(30.0, 8.0, 24.0), Vec3::new(14.0, 1.0, 0.5), 0.02);
    let mut astern = false;
    reel_while(h, "swift_docking", haven, shot, 14.0, |h| {
        let (port, _) = port_of(h.world(), swift);
        let speed = of_vehicle(h.world(), swift, |v| v.velocity.length());
        let push = port.distance(mouth) > 2.0 && speed < 2.5;
        if push != astern {
            astern = push;
            if push {
                h.key_down(KeyCode::KeyS);
            } else {
                h.key_up(KeyCode::KeyS);
            }
        }
    });
    h.key_up(KeyCode::KeyS);
    let (port, _) = port_of(h.world(), swift);
    eprintln!("after the docking: {:?} of {mouth}", port.distance(mouth));
    camera_back(h);
    settle_frames(h, 2.0);
    h.snapshot("08_docked_aboard");
    still(h, "08_docked", haven, [34.0, 14.0, -24.0], [10.0, 2.0, 0.5]);
    still(
        h,
        "09_docked_near",
        haven,
        [16.0, 6.0, 12.0],
        [11.0, 1.5, -1.0],
    );
}

/// Not a check: what a builder sees: the module in hand where it would go, its twin, the gantry at
/// work and its screen.
#[test]
#[ignore = "review pictures: UI_SNAPSHOTS=1 cargo test --release -p client --lib e2e::ship_modules -- --ignored"]
fn a_ship_is_built_at_the_yard() {
    let mut h = enter("Yard", &[], 9.5, None);
    pad(&mut h);
    let h = &mut h;
    let feet = player(h.world()).position.floor().as_ivec3();
    let gantry = feet + IVec3::new(0, 0, -5);
    fill(h, gantry, gantry, "ship_gantry");
    h.frames(20);
    open_the_gantry(h, gantry);
    h.snapshot("01_plans");
    h.click(&L::role_lang(Role::Button, "plan.albatross"));
    h.frames(10);
    h.snapshot("02_albatross");
    h.click(&L::marker::<WorkButton>());
    settle_frames(h, 2.0);
    h.snapshot("03_building");
    h.press(KeyCode::Escape);
    let eye = Vec3::new(20.0, 10.0, 8.0) + gantry.as_vec3();
    h.command(&format!("/tp {:.3} {:.3} {:.3}", eye.x, eye.y, eye.z));
    h.frames(10);
    look_at(h, gantry.as_vec3() + Vec3::new(0.0, 8.0, 0.0));
    h.frames(10);
    h.snapshot("04_rising");
    settle_frames(h, 6.0);
    h.snapshot("05_built");

    // a wing in the hand, and its twin, on the tanks of the Albatross
    let ship = h
        .world()
        .resource::<ClientWorldMap>()
        .blocks
        .vehicles()
        .ids()
        .next()
        .unwrap();
    h.command("/give swept_wing 2");
    if !player(h.world()).is_flying {
        h.press(KeyCode::KeyF);
    }
    h.press(KeyCode::KeyN);
    for (name, from) in [
        ("06_wing", Vec3::new(8.0, 4.0, -6.0)),
        ("07_twins", Vec3::new(5.0, 3.0, -15.0)),
    ] {
        let (eye, at) = of_vehicle(h.world(), ship, |v| {
            let (cell, _) = v
                .blocks()
                .filter(|(_, block)| block.id == BlockId::SlimTank)
                .max_by_key(|(cell, _)| (cell.x, -cell.y))
                .unwrap();
            let side = cell.as_vec3() + Vec3::new(1.9, 1.5, 0.5);
            (v.pose.to_world(side + from), v.pose.to_world(side))
        });
        h.command(&format!("/tp {:.3} {:.3} {:.3}", eye.x, eye.y, eye.z));
        until(h, 10, |w| player(w).position.distance(eye) < 2.0);
        h.frames(10);
        look_at(h, at);
        settle_frames(h, 2.0);
        h.snapshot(name);
    }
}

/// Takes the ship its pilot stands at up to `height`, then dives it until its alarm rings.
fn dive(h: &mut Harness, id: VehicleId, height: f32) {
    let up = |w: &World| of_vehicle(w, id, |v| v.pose.translation.y);
    let ground = up(h.world());
    h.key_down(KeyCode::Space);
    until(h, 30, |w| up(w) > ground + height);
    h.key_up(KeyCode::Space);
    h.key_down(KeyCode::ControlLeft);
    let alarm = until(h, 20, |w| of_vehicle(w, id, |v| v.alarm != Alarm::None));
    tell(h, &format!("alarm {alarm}"), id);
}

/// Not a check: the Kestrel dived into the ground, seen from its helm then from beside its pad, and
/// what is left of it.
#[test]
#[ignore = "review pictures: UI_SNAPSHOTS=1 cargo test --release -p client --lib e2e::ship_modules -- --ignored"]
fn a_ship_crashes_at_full_speed() {
    let mut h = enter("Crash", &[], 9.5, None);
    pad(&mut h);
    let h = &mut h;
    let ground = player(h.world()).position;
    for (name, from_beside) in [("helm", false), ("beside", true)] {
        let id = launch(h, "kestrel");
        board(h, id, BlockId::CockpitNose, Vec3::new(3.5, 1.5, -1.0));
        settle_frames(h, CHAT_FADES);
        let stood = of_vehicle(h.world(), id, |v| v.pose);
        dive(h, id, 90.0);
        if from_beside {
            let shot = Shot::From(stood, Vec3::new(30.0, 7.0, -26.0), Vec3::new(0.5, 0.0, 2.0));
            reel(h, "crash", id, shot, 6.0);
        } else {
            h.snapshot("01_alarm");
            let wrecked = until(h, 20, |w| vehicles(w).len() > 3);
            h.snapshot("02_crash");
            tell(h, &format!("wrecked {wrecked}"), id);
            settle_frames(h, 1.0);
            h.snapshot("03_after");
        }
        settle_frames(h, 4.0);
        h.key_up(KeyCode::ControlLeft);
        let seated = player(h.world()).sitting.is_some();
        eprintln!(
            "{name}: {} vehicles, seated {seated}",
            vehicles(h.world()).len()
        );
        still(
            h,
            &format!("04_{name}_wreck"),
            id,
            [24.0, 12.0, -20.0],
            [0.5, 0.0, 2.0],
        );
        camera_back(h);
        if !from_beside {
            h.press(KeyCode::ShiftLeft);
            fly_to(h, ground + Vec3::Z * 20.0, ground + Vec3::NEG_Z * 10.0);
            for _ in vehicles(h.world()) {
                h.command("/vehicle remove");
            }
        }
    }
}

/// Not a check: the rings of the ships.
#[test]
#[ignore = "review pictures: UI_SNAPSHOTS=1 cargo test --release -p client --lib e2e::ship_modules -- --ignored"]
fn the_ships_wear_their_rings() {
    let mut h = enter("Rings", &[], 9.5, None);
    pad(&mut h);
    let h = &mut h;
    for name in [
        "sparrow",
        "kestrel",
        "swift",
        "albatross",
        "airship",
        "biplane",
    ] {
        let id = launch(h, name);
        still(h, name, id, [12.0, 7.0, -14.0], [0.5, 3.0, 0.5]);
        camera_back(h);
        h.command("/vehicle remove");
        h.frames(20);
    }
}

/// Not a check: the jets of the Kestrel and of the Albatross, each way they go in the Void.
#[test]
#[ignore = "review pictures: UI_SNAPSHOTS=1 cargo test --release -p client --lib e2e::ship_modules -- --ignored"]
fn the_ships_show_the_jets_that_push_them() {
    for (name, seat, side, far) in [
        (
            "kestrel",
            BlockId::CockpitNose,
            Vec3::new(3.5, 1.5, -1.0),
            1.0,
        ),
        ("albatross", BlockId::Capsule, CAPSULE_SIDE, 1.6),
    ] {
        let mut h = enter(
            name,
            &super::space_living::packs(),
            12.0,
            Some(Vec3::new(2600.0, 11400.0, 1800.0)),
        );
        let h = &mut h;
        let id = launch(h, name);
        let middle = [0.5, 0.5, 1.0];
        still(
            h,
            &format!("{name}_0_still"),
            id,
            [11.0, 5.0, -12.0],
            middle,
        );
        camera_back(h);
        board(h, id, seat, side);
        settle_frames(h, CHAT_FADES);
        for (way, key) in [
            ("left", KeyCode::KeyA),
            ("right", KeyCode::KeyD),
            ("back", KeyCode::KeyS),
            ("up", KeyCode::Space),
            ("down", KeyCode::ControlLeft),
        ] {
            h.key_down(key);
            settle_frames(h, 0.6);
            if matches!(way, "left" | "back") {
                h.snapshot(&format!("{name}_{way}_aboard"));
            }
            let eye = [11.0 * far, 6.0 * far, -13.0 * far];
            still(h, &format!("{name}_{way}"), id, eye, middle);
            camera_back(h);
            h.key_up(key);
            settle_frames(h, 2.0);
        }
    }
}

/// Opens the screen of the gantry at `at` by a right click on it.
fn open_the_gantry(h: &mut Harness, at: IVec3) {
    for _ in 0..5 {
        look_at(h, at.as_vec3() + Vec3::new(0.5, 0.6, 0.9));
        h.frames(5);
        right_click(h);
        if until(h, 5, |w| {
            w.try_query_filtered::<(), With<PlanButton>>()
                .is_some_and(|mut plans| plans.iter(w).next().is_some())
        }) {
            return;
        }
    }
    panic!("the gantry never opened");
}

/// The bug caught: a gantry whose screen does not open, does not fit, or builds nothing.
#[test]
fn a_gantry_builds_the_plan_its_screen_shows() {
    let mut h = enter_world(GameFolder::new().with_peaceful_world("Gantry"), "Gantry");
    h.command("/gamemode creative");
    h.wait_until("the player on the ground", SERVER, |w| player(w).on_ground);
    let feet = player(h.world()).position.floor().as_ivec3();
    let gantry = feet + IVec3::new(0, 1, -3);
    fill(
        &mut h,
        feet + IVec3::new(-3, 0, -4),
        feet + IVec3::new(3, 4, 0),
        "air",
    );
    fill(&mut h, gantry, gantry, "ship_gantry");
    h.frames(20);
    open_the_gantry(&mut h, gantry);
    assert!(h.is_visible(&L::marker::<WorkButton>()));
    h.assert_layout_sane();
    h.click(&L::marker::<WorkButton>());
    h.wait_until("a ship in the works", SERVER, |w| {
        let world = w.resource::<ClientWorldMap>();
        world
            .blocks
            .vehicles()
            .iter()
            .any(|(_, ship)| ship.len() > 1)
    });
    h.press(KeyCode::Escape);
    h.frames(5);
    assert!(!h.is_visible(&L::marker::<WorkButton>()));
}

/// Flies the player to `eye`, looking at `at`.
fn fly_to(h: &mut Harness, eye: Vec3, at: Vec3) {
    if !player(h.world()).is_flying {
        h.press(KeyCode::KeyF);
    }
    // a little off the middle of a block, which `/tp` reads as a whole number
    let eye = eye + Vec3::splat(0.013);
    h.command(&format!("/tp {:.3} {:.3} {:.3}", eye.x, eye.y, eye.z));
    until(h, 10, |w| player(w).position.distance(eye) < 1.0);
    h.frames(10);
    look_at(h, at);
    h.frames(3);
}

/// The Pelican landed over a connector on the ground, which a pipe under it joins to a chest and
/// to a battery, iron in its hold and the player at its helm.
fn pelican_over_a_base(name: &str) -> (Harness, VehicleId) {
    let items = [(0, ItemId::Connector, 1), (10, ItemId::IronIngot, 40)];
    let folder = GameFolder::new()
        .with_peaceful_world(name)
        .with_items(name, "Tester", &items);
    let mut h = enter_world(folder, name);
    h.command("/gamemode creative");
    h.wait_until("the player on the ground", SERVER, |w| player(w).on_ground);
    pad(&mut h);
    let ship = launch(&mut h, "pelican");
    let (under, ahead) = of_vehicle(h.world(), ship, |v| {
        let cell = links::connectors(v)[0];
        let (mouth, way) = links::mouth(v, cell).unwrap();
        let at = v.pose.to_world(mouth + way * 0.5).floor().as_ivec3();
        (at, v.pose.dir_to_world(Vec3::NEG_Z))
    });
    let pipes = under - IVec3::Y;
    fill(&mut h, pipes, pipes + IVec3::X * 8, "pipe");
    let before = pipes + ahead.round().as_ivec3();
    fill(&mut h, before, before, "pipe");
    let end = under + IVec3::X * 8;
    fill(&mut h, end, end, "chest");
    let battery = end - IVec3::X * 2;
    fill(&mut h, battery, battery, "accumulator");
    h.frames(20);
    // the connector on the pipe, laid from under the nose
    let top = under.as_vec3() + Vec3::new(0.5, 0.0, 0.5);
    // and a block off, which the lock makes up for
    fly_to(
        &mut h,
        top + ahead * 4.2 + Vec3::Y * 0.95,
        top + ahead * 1.1,
    );
    right_click(&mut h);
    h.wait_until("the base's connector", SERVER, |w| vehicles(w).len() == 2);
    (h, ship)
}

/// The bugs caught: a hold that does not open aboard or forgets what it is given; a connector in
/// reach that its key does not lock; a screen of the link that does not open, does not fit, sends
/// nothing, or does not let go.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn a_pilot_locks_its_connector_and_unloads_its_hold_into_the_chest_of_a_base() {
    let (mut h, ship) = pelican_over_a_base("Connectors");
    let h = &mut h;
    // the hold, from its side
    let (side, hold) = of_vehicle(h.world(), ship, |v| {
        let (cell, _) = v
            .blocks()
            .find(|(_, block)| block.id == BlockId::CargoHold)
            .unwrap();
        let at = cell.as_vec3() + 0.5;
        (
            v.pose.to_world(at + Vec3::new(5.0, 0.0, 1.5)),
            v.pose.to_world(at + Vec3::Z * 1.5),
        )
    });
    fly_to(h, side, hold);
    right_click(h);
    h.wait_for(&L::lang(HOLD_TITLE), SERVER);
    h.key_down(KeyCode::ShiftLeft);
    h.click(&L::cell(10));
    h.key_up(KeyCode::ShiftLeft);
    h.frames(20);
    h.snapshot("hold");
    h.press(KeyCode::KeyE);
    h.wait_until("the iron weighed aboard", SERVER, |w| {
        of_vehicle(w, ship, |v| v.stowed.is_some_and(|stowed| stowed > 0))
    });

    board(h, ship, BlockId::CockpitNose, Vec3::new(0.3, 3.0, -2.0));
    h.wait_until("the connector in reach", SERVER, |w| {
        of_vehicle(w, ship, |v| v.pulled.is_some())
    });
    h.wait_until("the screens lit, the hotbar away", SERVER, |w| {
        w.resource::<Cockpit>().has_screens()
            && w.try_query_filtered::<&InheritedVisibility, With<Hotbar>>()
                .is_some_and(|mut bars| bars.iter(w).all(|shown| !shown.get()))
    });
    h.snapshot("in_reach");
    h.press(KeyCode::KeyH);
    h.wait_until("the connectors locked", SERVER, |w| {
        of_vehicle(w, ship, links::is_coupled)
    });
    h.press(KeyCode::KeyH);
    let held = |w: &World, near: bool| {
        w.try_query::<&Sendable>().is_some_and(|mut items| {
            items
                .iter(w)
                .any(|sent| sent.item == ItemId::IronIngot && sent.to_near != near)
        })
    };
    h.wait_until("the iron of the hold shown", SERVER, |w| held(w, true));
    h.frames(30);
    h.assert_layout_sane();
    h.snapshot("link");
    h.click(&L::role_lang(Role::Button, "link.unload"));
    h.frames(60);
    h.snapshot("unloading");
    h.wait_until("the iron in the chest of the base", SERVER, |w| {
        held(w, false) && !held(w, true)
    });
    h.snapshot("unloaded");
    h.click(&L::marker::<LetGoButton>());
    h.wait_until("the connectors apart", SERVER, |w| {
        of_vehicle(w, ship, |v| v.docked.is_none())
    });
    h.wait_until("the screen closed", SERVER, |w| {
        !w.try_query_filtered::<(), With<LinkRoot>>()
            .is_some_and(|mut roots| roots.iter(w).next().is_some())
    });
}

/// Not a check: what the pilot of the Pelican sees from its seat, on the ground, over a base, and
/// locked to it; and the freighter from outside.
#[test]
#[ignore = "review pictures: UI_SNAPSHOTS=1 cargo test --release -p client --lib e2e::ship_modules -- --ignored"]
fn the_pelican_comes_back_to_its_base() {
    let (mut h, ship) = pelican_over_a_base("Cockpit");
    let h = &mut h;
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
    h.command("/time set 10");
    h.command("/gamerule daylight_cycle false");
    still(h, "01_landed", ship, [14.0, 4.0, -16.0], [0.5, 1.0, 1.0]);
    still(
        h,
        "02_connectors",
        ship,
        [5.0, -2.2, -10.0],
        [0.5, -3.0, -5.5],
    );
    camera_back(h);
    board(h, ship, BlockId::CockpitNose, Vec3::new(0.3, 3.0, -2.0));
    settle_frames(h, CHAT_FADES);
    h.snapshot("03_in_reach");
    h.key_down(KeyCode::Space);
    settle_frames(h, 2.0);
    h.key_up(KeyCode::Space);
    h.snapshot("04_taking_off");
    h.key_down(KeyCode::KeyD);
    settle_frames(h, 1.0);
    h.key_up(KeyCode::KeyD);
    settle_frames(h, 3.0);
    h.snapshot("05_sight");
    // back by what the sight tells
    for _ in 0..40 {
        let told = {
            let world = h.world().resource::<ClientWorldMap>();
            links::approach(&world.blocks, ship)
        };
        let pulled = of_vehicle(h.world(), ship, |v| v.pulled.is_some());
        let Some(told) = told.filter(|_| !pulled) else {
            break;
        };
        let (way, far) = told
            .across
            .into_iter()
            .find(|(_, far)| far.abs() > 0.6)
            .unwrap_or(told.out);
        let way = if far < 0.0 { way.opposite() } else { way };
        let key = match way {
            Way::Ahead => KeyCode::KeyW,
            Way::Back => KeyCode::KeyS,
            Way::Right => KeyCode::KeyD,
            Way::Left => KeyCode::KeyA,
            Way::Up => KeyCode::Space,
            Way::Down => KeyCode::ControlLeft,
        };
        h.key_down(key);
        settle_frames(h, f64::from(far.abs() * 0.1).clamp(0.08, 0.6));
        h.key_up(key);
        settle_frames(h, 1.0);
    }
    settle_frames(h, 2.0);
    h.snapshot("06_in_reach_again");
    h.press(KeyCode::KeyH);
    settle_frames(h, 3.0);
    h.snapshot("07_locked");
    still(h, "08_locked", ship, [9.0, 0.0, -15.0], [0.5, -1.0, -3.0]);
}
