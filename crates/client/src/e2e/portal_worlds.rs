//! The view through a portal into another world of the solar system (`docs/rfcs/portal-far.md`,
//! section 5): a pair of portals, one on the Earth and one on a planet of sheets, placed with the
//! portal gun, each seen from the other's world. `UI_SNAPSHOTS=1` keeps pictures of each view.

use std::time::Duration;

use bevy::camera::visibility::{RenderLayers, VisibleEntities};
use bevy::prelude::*;
use shared::players::game_mode::GameMode;
use shared::world::solar::Frame;
use shared::world::{ItemId, ItemStack, PortalColor};
use shared::NOON_IN_DAY;

use super::game::{enter_world, hold_click, slot};
use super::harness::{Harness, SERVER};
use super::locator::Locator as L;
use super::places::{copy_mods, settle};
use super::portals::{own_portal, WALL};
use super::seed::GameFolder;
use super::space_living::local_player;
use crate::camera::CameraController;
use crate::constants::VIDEO_SETTINGS_PATH;
use crate::network::TEST_PACKS_FOLDER;
use crate::portal::elsewhere::{sky_layer, Elsewhere, OtherViews};
use crate::portal::PortalCamera;
use crate::state::GameState;
use crate::ui::hud::hotbar::Hotbar;
use crate::world::celestial::WorldSky;
use crate::world::solar::SolarSight;
use crate::world::ClientWorldMap;

/// A game in Creative, flying, the portal gun in hand, in a world with the pack of Space at noon.
pub(super) fn space_world_with_the_gun(name: &str) -> Harness {
    let folder = GameFolder::new();
    copy_mods(
        &["space".to_string()],
        &folder.path().join(TEST_PACKS_FOLDER),
    );
    let folder = folder
        .with_probe()
        .with_file(VIDEO_SETTINGS_PATH, "(render_distance: 4, clouds: Off)")
        .with_seeded_world(name, 42, NOON_IN_DAY, Duration::ZERO)
        .with_player(name, "Tester", |player| {
            player.position = Vec3::new(0.5, 140.9, 0.5);
            player.game_mode = GameMode::Creative;
            player.is_flying = true;
            player.inventory.inner.insert(
                0,
                ItemStack {
                    item_id: ItemId::PortalGun,
                    item_type: ItemId::PortalGun.get_default_type(),
                    nb: 1,
                },
            );
        });
    let mut h = enter_world(folder, name);
    h.wait_until("the gun in the hand", SERVER, |w| {
        slot(w, 0) == Some((ItemId::PortalGun, 1))
    });
    settle(&mut h);
    h
}

/// The frame of the player's camera.
pub(super) fn frame(w: &World) -> Option<Frame> {
    w.resource::<SolarSight>()
        .0
        .as_ref()
        .map(|sight| sight.frame)
}

/// The height of the highest block under `at`, within the chunks loaded.
fn ground_under(map: &ClientWorldMap, at: Vec3) -> Option<i32> {
    let (x, z) = (at.x.floor() as i32, at.z.floor() as i32);
    let top = at.y.floor() as i32;
    (top - 64..top)
        .rev()
        .find(|&y| map.blocks.get_block(IVec3::new(x, y, z)).is_some())
}

/// Takes the player down from `x`, `high`, `z` to a few blocks over the ground, once its chunks
/// are there.
pub(super) fn stand_over_the_ground(h: &mut Harness, x: f32, high: f32, z: f32) {
    let mut y = high;
    let ground = loop {
        h.command(&format!("/tp {x} {y} {z}"));
        let there = Vec3::new(x, y, z);
        h.wait_until("over the ground", SERVER, |w| {
            let player = local_player(w).position;
            let map = &w.resource::<ClientWorldMap>().blocks;
            player.distance(there) < 2. && shared::players::movement::is_terrain_loaded(player, map)
        });
        settle(h);
        if let Some(ground) = ground_under(h.world().resource::<ClientWorldMap>(), there) {
            break ground;
        }
        y -= 48.;
        assert!(y > high - 400., "no ground under {x} {z}");
    };
    let y = ground as f32 + 4.9;
    h.command(&format!("/tp {x} {y} {z}"));
    h.wait_until("on the spot", SERVER, |w| {
        local_player(w).position.distance(Vec3::new(x, y, z)) < 2.
    });
    settle(h);
}

/// Shoots the portal of `color` onto a wall the probe builds 8 blocks north, at the height of
/// the eyes.
pub(super) fn shoot_a_portal(h: &mut Harness, color: PortalColor) {
    let wall = {
        let w = h.world_mut();
        let eyes = w
            .query_filtered::<&Transform, With<CameraController>>()
            .single(w)
            .unwrap()
            .translation;
        let feet = local_player(w).position.floor().as_ivec3();
        IVec3::new(feet.x, eyes.y.floor() as i32, feet.z - 8)
    };
    h.command(WALL);
    h.wait_until("the wall", SERVER, |w| {
        w.resource::<ClientWorldMap>()
            .blocks
            .get_block(wall)
            .is_some()
    });
    h.aim_at(wall.as_vec3() + Vec3::new(0.5, 0.5, 1.0), wall);
    let button = match color {
        PortalColor::Blue => MouseButton::Left,
        PortalColor::Orange => MouseButton::Right,
    };
    hold_click(h, &L::marker::<Hotbar>(), button, 3);
    h.wait_until("the portal", SERVER, |w| own_portal(w, color).is_some());
}

/// Looks level at the portal of `color` and waits for its camera of the first level to see the
/// other world: the frame it sees.
pub(super) fn look_through(h: &mut Harness, color: PortalColor) -> Frame {
    let portal = own_portal(h.world(), color).unwrap();
    let target = Vec3::from(portal.frame().translation);
    let player = local_player(h.world()).position;
    {
        let w = h.world_mut();
        let mut controller = w.query::<&mut CameraController>().single_mut(w).unwrap();
        controller.angle_x = (-(target.x - player.x)).atan2(-(target.z - player.z));
        controller.angle_y = 0.0;
    }
    let seeing = |w: &World| {
        let main = frame(w)?;
        let mut cameras = w
            .try_query::<(
                &PortalCamera,
                &Camera,
                &Elsewhere,
                Has<crate::portal::camera::Dormant>,
            )>()
            .unwrap();
        let (_, _, view, _) = cameras.iter(w).find(|(portal, camera, _, dormant)| {
            portal.level == 1 && portal.color == color && camera.is_active && !dormant
        })?;
        let seen = w.resource::<OtherViews>().0[view.0].as_ref()?.sight.frame;
        (seen != main).then_some(seen)
    };
    h.wait_until("the camera seeing the other world", SERVER, |w| {
        seeing(w).is_some()
    });
    // the twin's chunks meshed and drawn
    settle(h);
    h.frames(30);
    let w = h.world_mut();
    let seen = seeing(w).expect("still seeing it");
    // the camera sees its own sky, not the player's, and is lit by it alone
    let mut world_sky = w.query_filtered::<(), With<WorldSky>>();
    let mut lights = w.query_filtered::<&RenderLayers, With<DirectionalLight>>();
    let mut cameras = w.query::<(
        &PortalCamera,
        &Camera,
        &Elsewhere,
        &RenderLayers,
        &VisibleEntities,
        Has<crate::portal::camera::Dormant>,
    )>();
    let (_, _, view, layers, visible, _) = cameras
        .iter(w)
        .find(|(portal, camera, .., dormant)| {
            portal.level == 1 && portal.color == color && camera.is_active && !dormant
        })
        .unwrap();
    let own = RenderLayers::layer(sky_layer(view.0));
    assert!(layers.intersects(&own));
    let seen_sky = visible
        .entities
        .values()
        .flatten()
        .filter(|entity| world_sky.get(w, **entity).is_ok())
        .count();
    assert_eq!(seen_sky, 0, "the player's sky seen through the portal");
    assert!(lights.iter(w).any(|layers| layers.intersects(&own)));
    seen
}

/// The bugs caught: a portal into another world showing the player's sky, sun and light in
/// place of the twin's, or its view going dark once the player crosses to the other world.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn a_portal_into_another_world_shows_the_sky_of_that_world() {
    let mut h = space_world_with_the_gun("PortalWorlds");
    let (rank, sheets) = {
        let map = h.world().resource::<ClientWorldMap>();
        let solar = map.blocks.solar().expect("the pack tells its system");
        let (rank, planet) = solar
            .planets
            .iter()
            .enumerate()
            .find(|(_, planet)| planet.sheets.is_some())
            .expect("a planet of sheets");
        (rank, planet.sheets.unwrap())
    };

    // The orange portal on the Earth
    let earth = local_player(h.world()).position;
    stand_over_the_ground(&mut h, earth.x, earth.y, earth.z);
    assert_eq!(frame(h.world()), Some(Frame::Earth));
    shoot_a_portal(&mut h, PortalColor::Orange);
    let earth = local_player(h.world()).position;

    // The blue one on the planet, on the top of its ball
    let (x, z) = (sheets.middle.x as f32 + 0.5, sheets.middle.y as f32 + 0.5);
    stand_over_the_ground(&mut h, x, (sheets.top - 40) as f32, z);
    assert!(matches!(frame(h.world()), Some(Frame::Planet(seen)) if seen == rank));
    shoot_a_portal(&mut h, PortalColor::Blue);

    // From the planet, the Earth through the blue portal
    h.hide_the_view_model();
    assert_eq!(look_through(&mut h, PortalColor::Blue), Frame::Earth);
    h.snapshot("from_the_planet_the_earth");

    // From the Earth, the planet through the orange portal
    stand_over_the_ground(&mut h, earth.x, earth.y + 10., earth.z);
    let seen = look_through(&mut h, PortalColor::Orange);
    assert!(matches!(seen, Frame::Planet(seen) if seen == rank));
    h.snapshot("from_the_earth_the_planet");
    // Closer, looking down through it: the ground of the planet, bent around its ball
    let portal = own_portal(h.world(), PortalColor::Orange).unwrap();
    let centre = Vec3::from(portal.frame().translation);
    let eye = centre + Vec3::new(0., 1.2, 2.5);
    h.command(&format!("/tp {} {} {}", eye.x, eye.y - 1.62, eye.z));
    h.frames(60);
    {
        let w = h.world_mut();
        let eye = w
            .query_filtered::<&Transform, With<CameraController>>()
            .single(w)
            .unwrap()
            .translation;
        let way = (centre - Vec3::Y * 0.7 - eye).normalize();
        let mut controller = w.query::<&mut CameraController>().single_mut(w).unwrap();
        controller.angle_x = (-way.x).atan2(-way.z);
        controller.angle_y = -way.y.asin();
    }
    settle(&mut h);
    h.frames(30);
    h.snapshot("from_the_earth_the_planet_down");
}

/// A command of the probe's mod that lays a stone platform 2 blocks under the block of its
/// author, from 3 blocks west to 3 east and from 10 blocks north to 4 south: a flat floor to walk
/// on to the wall `shoot_a_portal` builds, whatever the ground under it.
pub(super) const PLATFORM: &str = "/probe fill -3 -2 -10 3 -2 4 stone";

/// Lays `PLATFORM` 10 blocks over the ground under `x`, `z` of the world the player is in, and
/// lands the player on it, flight off, from where it shoots the portal of `color`.
fn shoot_from_a_platform(h: &mut Harness, x: f32, high: f32, z: f32, color: PortalColor) {
    stand_over_the_ground(h, x, high, z);
    let over = local_player(h.world()).position + Vec3::Y * 10.0;
    h.command(&format!("/tp {} {} {}", over.x, over.y, over.z));
    h.wait_until("over the ground", SERVER, |w| {
        local_player(w).position.distance(over) < 2.
    });
    settle(h);
    let floor = local_player(h.world()).position.floor().as_ivec3() - IVec3::Y * 2;
    h.command(PLATFORM);
    h.wait_until("the platform", SERVER, |w| {
        w.resource::<ClientWorldMap>()
            .blocks
            .get_block(floor)
            .is_some()
    });
    // F, as in `portals::walking_through_a_portal_is_seamless`, when the player flies still
    if local_player(h.world()).is_flying {
        h.press(KeyCode::KeyF);
    }
    h.wait_until("the player on the platform", SERVER, |w| {
        let player = local_player(w);
        !player.is_flying && player.on_ground
    });
    shoot_a_portal(h, color);
}

/// The bugs caught: a player walking from a planet to the Earth through a portal stopped at it,
/// jumped back by a correction of the server, held on a loading screen while the Earth's chunks
/// come, or left with the state of the planet's frame, its view of it, and not walking on.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn walking_from_a_planet_through_a_portal_goes_on_over_the_earth() {
    let mut h = space_world_with_the_gun("PortalWalk");
    let sheets = {
        let map = h.world().resource::<ClientWorldMap>();
        let solar = map.blocks.solar().expect("the pack tells its system");
        let planet = solar.planets.iter().find(|planet| planet.sheets.is_some());
        planet.expect("a planet of sheets").sheets.unwrap()
    };

    // The orange portal on the Earth, the blue one on the planet, on the top of its ball
    let earth = local_player(h.world()).position;
    shoot_from_a_platform(&mut h, earth.x, earth.y, earth.z, PortalColor::Orange);
    let (x, z) = (sheets.middle.x as f32 + 0.5, sheets.middle.y as f32 + 0.5);
    shoot_from_a_platform(&mut h, x, (sheets.top - 40) as f32, z, PortalColor::Blue);
    assert!(matches!(frame(h.world()), Some(Frame::Planet(_))));
    let (blue, orange, through) = {
        let portals = h.world().resource::<ClientWorldMap>().blocks.portals();
        let blue = own_portal(h.world(), PortalColor::Blue).unwrap();
        let orange = *portals.twin(&blue).unwrap();
        (blue, orange, portals.through(&blue).unwrap())
    };

    // Toward the middle of the blue portal, level, walking on until 4 blocks past the orange one
    let target = Vec3::from(blue.frame().translation);
    let out = Vec3::from(orange.frame().translation);
    let past = |at: Vec3| orange.signed_distance(at) > 4.0 && at.distance(out) < 16.0;
    let player = local_player(h.world()).position;
    {
        let w = h.world_mut();
        let mut controller = w.query::<&mut CameraController>().single_mut(w).unwrap();
        controller.angle_x = (-(target.x - player.x)).atan2(-(target.z - player.z));
        controller.angle_y = 0.0;
    }
    h.frames(10);
    let mut trace = vec![local_player(h.world()).position];
    h.key_down(KeyCode::KeyW);
    for _ in 0..600 {
        h.frames(1);
        let w = h.world();
        assert_eq!(
            *w.resource::<State<GameState>>().get(),
            GameState::Game,
            "held on a loading screen"
        );
        trace.push(local_player(w).position);
        if past(*trace.last().unwrap()) {
            break;
        }
    }
    h.key_up(KeyCode::KeyW);
    let end = *trace.last().unwrap();
    assert!(
        past(end),
        "stopped at {end}, {} in front of the blue portal",
        blue.signed_distance(end)
    );

    // On the Earth, walking on its floor, the camera there too
    let crossing = trace
        .windows(2)
        .position(|pair| pair[0].distance(pair[1]) > 4.0)
        .expect("went through");
    let player = local_player(h.world());
    let map = h.world().resource::<ClientWorldMap>();
    let solar = map.blocks.solar().unwrap();
    assert_eq!(solar.frame_of(player.position), Frame::Earth);
    assert!(player.on_ground);
    // No jump back by a correction of the server: on the planet up to the crossing, on the Earth
    // from it on, and the crossing itself no longer than a slow frame's sprint through the portal
    // (`MAX_FRAME_STEPS`)
    let (before, after) = trace.split_at(crossing + 1);
    assert!(before
        .iter()
        .all(|at| matches!(solar.frame_of(*at), Frame::Planet(_))));
    assert!(after.iter().all(|at| solar.frame_of(*at) == Frame::Earth));
    let frame_secs =
        crate::player::sim_clock::MAX_FRAME_STEPS as f32 * shared::REALTIME_TICK_SECS as f32;
    let sprint =
        shared::players::constants::SPEED * shared::players::constants::SPRINT_SPEED_MULTIPLIER;
    let (from, to) = (
        through.transform_point3(trace[crossing]),
        trace[crossing + 1],
    );
    assert!(
        from.distance(to) < sprint * frame_secs + 0.1,
        "a jump from {from} to {to}"
    );
    h.frames(2);
    assert_eq!(frame(h.world()), Some(Frame::Earth));
}
