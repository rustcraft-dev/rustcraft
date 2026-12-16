//! The portal gun without a limit, end to end (`docs/rfcs/portal-far.md`), on the owner's own
//! example: standing on Rouille, the player shoots the Earth seen in its sky, through the scope;
//! the shot flies, a portal opens on the Earth's ground, and the player walks through a portal on
//! Rouille onto the Earth. `UI_SNAPSHOTS=1` keeps a picture of each step.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use shared::players::game_mode::GameMode;
use shared::players::Player;
use shared::world::portal_far::{FarRefusal, PICK_REACH, SNAP_REACH, WAIT_TICKS};
use shared::world::solar::{Frame, Solar};
use shared::world::{PortalColor, SEA_LEVEL};
use shared::{DAY_DURATION_IN_TICKS, REALTIME_TICK_SECS, TICKS_PER_SECOND, WORLD_TICK_RATIO};

use super::game::hold_click;
use super::harness::{Harness, SERVER};
use super::locator::Locator as L;
use super::places::settle;
use super::portal_scope::{close_the_scope, look_along, open_the_scope};
use super::portal_worlds::{
    frame, look_through, shoot_a_portal, space_world_with_the_gun, stand_over_the_ground, PLATFORM,
};
use super::portals::own_portal;
use super::space_living::local_player;
use crate::camera::CameraController;
use crate::input::data::GameAction;
use crate::network::buffered_client::PlayerTickInputsBuffer;
use crate::portal::elsewhere::{Elsewhere, OtherViews};
use crate::portal::scope::ScopeCamera;
use crate::portal::shot::{refusal_key, Bolt, MAX_FLIGHT_TIME};
use crate::portal::PortalCamera;
use crate::state::{GameState, KeyMap};
use crate::ui::hud::action_bar::ModActionBar;
use crate::ui::hud::hotbar::Hotbar;
use crate::world::rendering::climate::WorldBiomes;
use crate::world::solar::{Sight, SolarSight};
use crate::world::ClientWorldMap;

/// How far from under the place aimed at on the Earth the player stands on Rouille, in radians
/// of its ball: the Earth is then high in its sky, but not straight over the head, where the
/// camera's yaw means nothing.
const TILT: f32 = 0.6;

/// How many days ahead the moment of the shot is looked for: as far as one `/time add` goes.
const DAYS_SEARCHED: u64 = 10;

/// How far apart the moments tried are, in hours of the world.
const HOURS_STEP: f32 = 0.1;

/// The camera's sight of the solar system.
fn sight(w: &World) -> &Sight {
    w.resource::<SolarSight>()
        .0
        .as_ref()
        .expect("in the solar system")
}

/// The real-time tick of the server the last input of the player is simulated at.
fn tick(w: &World) -> u64 {
    let inputs = w.resource::<PlayerTickInputsBuffer>();
    inputs
        .sim_tick(inputs.last_seq)
        .expect("an input acknowledged")
}

/// Why the last far shot of the player opened no portal, as the action bar tells it.
fn refusal(w: &World) -> Option<FarRefusal> {
    let told = w.get_resource::<ModActionBar>()?.0.as_deref()?;
    [
        FarRefusal::Sun,
        FarRefusal::Nothing,
        FarRefusal::NoRoom,
        FarRefusal::Unloaded,
        FarRefusal::Protected,
        FarRefusal::NoCharge,
    ]
    .into_iter()
    .find(|refused| crate::i18n::tr(refusal_key(*refused)) == told)
}

/// A point on the top of a column of dry land of the Earth near the spawn, as the generation makes
/// it, its neighbours dry too: out of the spawn's protection, a ring of columns 16 blocks apart
/// after another.
fn dry_land(w: &World) -> Vec3 {
    let terrain = &w.resource::<WorldBiomes>().0;
    let height = |x: i32, z: i32| terrain.column_shape(x, z).height;
    let dry = |(x, z): (i32, i32)| {
        [(0, 0), (4, 0), (-4, 0), (0, 4), (0, -4)]
            .into_iter()
            .all(|(dx, dz)| height(x + dx, z + dz) > SEA_LEVEL + 1)
    };
    // from 32 blocks off, out of the spawn's protection of the far shots (16 blocks)
    let step = 16;
    let (x, z) = (2..64i32)
        .flat_map(|ring| {
            (-ring..=ring)
                .flat_map(move |dx| (-ring..=ring).map(move |dz| (dx, dz)))
                .filter(move |&(dx, dz): &(i32, i32)| dx.abs().max(dz.abs()) == ring)
        })
        .map(|(dx, dz)| (dx * step, dz * step))
        .find(|column| dry(*column))
        .expect("dry land near the spawn");
    Vec3::new(x as f32 + 0.5, (height(x, z) + 1) as f32, z as f32 + 0.5)
}

/// Where `at`, a point of the Earth's ground, is in space at `time`, for a traveller of `anchor`:
/// on a round Earth where it is (`Solar::view`), on a flat one where its land is wrapped around
/// the ball from the anchor (`Solar::way_to_column`), as the sky of a planet draws it and as a far
/// shot meets it.
fn earth_place(solar: &Solar, at: Vec3, time: f64, anchor: IVec2) -> Vec3 {
    if solar.land.is_some() {
        return solar.view(at, time, anchor).at;
    }
    let high = solar.earth + at.y - SEA_LEVEL as f32;
    let way = solar.way_to_column(Vec2::new(at.x, at.z), anchor);
    solar.centre + solar.earth_turn(time) * way * high
}

/// Where a player of the sky anchor `anchor` stands on the planet of rank `rouille` at `time` to
/// shoot `target`, a point of the Earth's ground: the way out of the planet's middle, in space,
/// `TILT` from the way to `target`, toward the sun. With how well it suits: the least of how high
/// the planet is over `target` and how high the sun is over where the player stands. None when a
/// ball, or the sun, is in the way.
fn stand_for(
    solar: &Solar,
    rouille: usize,
    (target, anchor): (Vec3, IVec2),
    time: f64,
) -> Option<(f32, Vec3)> {
    let planet = &solar.planets[rouille];
    let from = solar.place(planet, time);
    let to = earth_place(solar, target, time, anchor);
    let way = (to - from).normalize();
    let sun = solar.sun_way(from, time);
    let side = (sun - way * sun.dot(way)).try_normalize()?;
    let stand = way * TILT.cos() + side * TILT.sin();
    let mut balls: Vec<(Vec3, f32)> = (solar.planets.iter().enumerate())
        .filter(|(rank, _)| *rank != rouille)
        .map(|(_, other)| (solar.place(other, time), other.body.half))
        .collect();
    balls.extend(
        (solar.sun)
            .zip(solar.sun_place(time))
            .map(|(sun, at)| (at, sun.radius)),
    );
    let clear = balls.iter().all(|&(middle, radius)| {
        let along = (middle - from).dot(way).clamp(0.0, from.distance(to));
        (from + way * along).distance(middle) > radius * 1.5
    });
    let over_target = (to - solar.centre).normalize().dot(-way);
    clear.then_some((over_target.min(stand.dot(sun)), stand))
}

/// The column of the sheets of the planet of rank `rouille` under the way `stand` out of its
/// middle, in space, at `time`.
fn column_under(solar: &Solar, rouille: usize, stand: Vec3, time: f64) -> Vec2 {
    let planet = &solar.planets[rouille];
    let own = Solar::planet_turn(planet, time).inverse() * stand;
    let column = planet.sheets.unwrap().column_under(own.as_dvec3());
    column.as_vec2()
}

/// Lays `PLATFORM` 10 blocks over the ground under `x`, `z` and lands the player on it, flight
/// off, as `portal_worlds::shoot_from_a_platform` does before it shoots.
fn land_on_a_platform(h: &mut Harness, x: f32, high: f32, z: f32) {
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
    if local_player(h.world()).is_flying {
        h.press(KeyCode::KeyF);
    }
    h.wait_until("the player on the platform", SERVER, |w| {
        let player = local_player(w);
        !player.is_flying && player.on_ground
    });
}

/// The angle a pixel of the middle of the screen covers, in radians, as the player's camera draws
/// now.
fn pixel_angle(w: &mut World) -> f32 {
    let height = w
        .query_filtered::<&Window, With<PrimaryWindow>>()
        .single(w)
        .unwrap()
        .resolution
        .height();
    let mut cameras = w.query_filtered::<&Projection, With<CameraController>>();
    match cameras.single(w).unwrap() {
        Projection::Perspective(perspective) => perspective.fov / height,
        other => panic!("not a perspective: {other:?}"),
    }
}

/// How far off `way`, a way from the eye of the camera, the point `at` of the Earth's ground is
/// seen, for a traveller of `anchor`, in radians.
fn angle_off(w: &World, way: Vec3, (at, anchor): (Vec3, IVec2)) -> f32 {
    let sight = sight(w);
    let place = earth_place(&sight.solar, at, sight.time, anchor);
    (sight.view.seen(sight.eye, place) - sight.eye).angle_between(way)
}

/// Turns the camera from its eye toward `at`, a point of the map in the camera's frame.
fn look_at(h: &mut Harness, at: Vec3) {
    let eye = {
        let w = h.world_mut();
        w.query_filtered::<&Transform, With<CameraController>>()
            .single(w)
            .unwrap()
            .translation
    };
    look_along(h, (at - eye).normalize());
}

/// The frame the camera of the first level of the portal of `color` sees, when it is on and
/// sees another world than the player's.
fn seen_through(w: &World, color: PortalColor) -> Option<Frame> {
    let main = frame(w)?;
    let mut cameras = w
        .try_query::<(&PortalCamera, &Camera, &Elsewhere)>()
        .unwrap();
    let (_, _, view) = cameras.iter(w).find(|(portal, camera, _)| {
        portal.level == 1 && portal.color == color && camera.is_active
    })?;
    let seen = w.resource::<OtherViews>().0[view.0].as_ref()?.sight.frame;
    (seen != main).then_some(seen)
}

/// The bugs caught: a far shot fired from a planet at the Earth in its sky meeting nothing,
/// landing elsewhere than where it was aimed, opening at once instead of flying, or later than
/// its flight and the wait for its chunks; the scope not opening over the Earth's ground; the
/// portal pair not showing the Earth from the planet nor the planet from the Earth; and a player
/// walking through it not coming out on the Earth, with its weight and its air, or snapped back;
/// in survival, a gun never charged shooting far.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn from_rouille_a_far_shot_at_the_earth_in_its_sky_opens_a_portal_to_walk_onto_it() {
    let mut h = space_world_with_the_gun("PortalFar");
    // the planets stand still, so that the Earth stays where it is aimed at
    h.command("/gamerule daylight_cycle false");
    h.wait_until("the planets still", SERVER, |w| !sight(w).running);

    // The place to shoot on the Earth: dry land near the spawn, as the generation makes it
    let target = dry_land(h.world());
    let anchor = local_player(h.world()).sky_anchor;

    // A moment when Rouille is high over that place, and the sun over Rouille where the player
    // will stand, nothing between them
    let (solar, rouille) = {
        let solar = sight(h.world()).solar.clone();
        let rouille = (solar.planets.iter())
            .position(|planet| planet.id == "rouille" && planet.sheets.is_some())
            .expect("Rouille, on its sheets");
        (solar, rouille)
    };
    let now = sight(h.world()).time;
    let hour = DAY_DURATION_IN_TICKS as f64 / 24.0;
    let tries = (DAYS_SEARCHED as f32 * 24.0 / HOURS_STEP) as u32;
    let (hours, suits) = (0..=tries)
        .map(|step| step as f32 * HOURS_STEP)
        .filter_map(|hours| {
            let time = now + f64::from(hours) * hour;
            stand_for(&solar, rouille, (target, anchor), time).map(|(suits, _)| (hours, suits))
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .expect("a moment with nothing in the way");
    assert!(
        suits > 0.3,
        "no good moment in {DAYS_SEARCHED} days: {suits}"
    );
    h.command(&format!("/time add {hours:.1}"));
    h.wait_until("the moment of the shot", SERVER, |w| {
        sight(w).time > now + f64::from(hours) * hour - 2.0
    });
    let time = sight(h.world()).time;
    let (_, stand) = stand_for(&solar, rouille, (target, anchor), time).expect("still clear");

    // On Rouille, on a platform over its ground there
    let column = column_under(&solar, rouille, stand, time);
    let sheets = solar.planets[rouille].sheets.unwrap();
    land_on_a_platform(
        &mut h,
        column.x.floor() + 0.5,
        (sheets.top - 40) as f32,
        column.y.floor() + 0.5,
    );
    assert_eq!(frame(h.world()), Some(Frame::Planet(rouille)));
    let on_rouille = local_player(h.world());

    // Aiming at the place on the Earth, seen in the sky: where the client draws it
    let aim = |h: &mut Harness| -> Vec3 {
        let way = {
            let sight = sight(h.world());
            let to = earth_place(&solar, target, sight.time, sight.anchor);
            sight.view.direction((to - sight.view.at).normalize())
        };
        assert!(way.y > 0.0, "the Earth under the horizon: {way}");
        look_along(h, way);
        way
    };
    aim(&mut h);
    h.frames(10);
    let way = aim(&mut h);
    settle(&mut h);
    h.snapshot("aim_at_the_earth_from_rouille");

    // The scope: the viewfinder over the place aimed at on the Earth, under the crosshair's
    // pixel, seeing the Earth. A block of the Earth's ball is hundreds of blocks of its land: the
    // place aimed at is told to the pixel, not to the block
    let pixel = pixel_angle(h.world_mut());
    let at = open_the_scope(&mut h);
    assert_eq!(solar.frame_of(at), Frame::Earth, "the viewfinder at {at}");
    let off = angle_off(h.world(), way, (at, anchor)) / pixel;
    assert!(
        off < 1.0,
        "the viewfinder at {at}, {off} pixels off the aim"
    );
    h.wait_until("the viewfinder seeing the Earth", SERVER, |w| {
        let mut cameras = w
            .try_query_filtered::<&Elsewhere, With<ScopeCamera>>()
            .unwrap();
        cameras.iter(w).next().is_some()
    });
    h.frames(30);
    h.snapshot("scope_on_the_earth");

    // Blue, through the scope: the bolt flies, longer than a near one
    let before = tick(h.world());
    hold_click(&mut h, &L::marker::<Hotbar>(), MouseButton::Left, 1);
    let after = tick(h.world());
    let flight = {
        let w = h.world_mut();
        let mut bolts = w.query::<&Bolt>();
        let far = bolts.iter(w).find(|bolt| bolt.flight() > MAX_FLIGHT_TIME);
        far.expect("the bolt of a far shot").flight()
    };
    h.snapshot("bolt_in_flight");
    // its flight and the wait for the chunks of its end, in real-time ticks, and a second of
    // slack: how far the stamps of the inputs may stray from the server's ticks on a loaded
    // machine
    let flight = (flight * TICKS_PER_SECOND as f32).round() as u64 * WORLD_TICK_RATIO;
    let wait = WAIT_TICKS * WORLD_TICK_RATIO;
    let slack = (1.0 / REALTIME_TICK_SECS) as u64;
    h.wait_until("the blue portal, or why not", SERVER, |w| {
        own_portal(w, PortalColor::Blue).is_some() || refusal(w).is_some()
    });
    let opened = tick(h.world());
    let refused = refusal(h.world());
    let blue = own_portal(h.world(), PortalColor::Blue)
        .unwrap_or_else(|| panic!("no blue portal: {refused:?}"));
    // on the Earth, where it was aimed
    let landed = blue.anchor.as_vec3() + Vec3::splat(0.5);
    assert_eq!(
        solar.frame_of(landed),
        Frame::Earth,
        "the portal at {landed}"
    );
    let off = angle_off(h.world(), way, (landed, anchor)) / pixel;
    assert!(
        off < 1.0,
        "the portal at {landed}, {off} pixels off the aim"
    );
    assert!(
        landed.distance(at) < PICK_REACH + SNAP_REACH as f32 + 2.0,
        "the portal at {landed}, the viewfinder at {at}"
    );
    // after its flight, and no later than the wait for its chunks after
    assert!(
        opened + slack >= after + flight,
        "opened {} ticks after the shot, for a flight of {flight}",
        opened as i64 - after as i64
    );
    assert!(
        opened <= before + flight + wait + slack,
        "opened {} ticks after the shot, for a flight of {flight} and a wait of {wait}",
        opened as i64 - before as i64
    );
    h.frames(30);
    h.snapshot("blue_portal_in_the_scope");
    close_the_scope(&mut h);

    // Orange on a wall on Rouille: through it, the place on the Earth, under its own sky
    shoot_a_portal(&mut h, PortalColor::Orange);
    h.hide_the_view_model();
    assert_eq!(look_through(&mut h, PortalColor::Orange), Frame::Earth);
    h.snapshot("through_the_orange_portal_the_earth");

    // Walking into it, and on until off the blue one, on the Earth's ground
    let orange = own_portal(h.world(), PortalColor::Orange).unwrap();
    let out = Vec3::from(blue.frame().translation);
    look_at(&mut h, Vec3::from(orange.frame().translation));
    {
        let w = h.world_mut();
        let mut controller = w.query::<&mut CameraController>().single_mut(w).unwrap();
        controller.angle_y = 0.0;
    }
    h.frames(10);
    let state = |h: &Harness| *h.world().resource::<State<GameState>>().get();
    h.key_down(KeyCode::KeyW);
    for _ in 0..900 {
        h.frames(1);
        assert_eq!(state(&h), GameState::Game, "held on a loading screen");
        let player = local_player(h.world());
        if solar.frame_of(player.position) == Frame::Earth && player.on_ground {
            break;
        }
    }
    let player = local_player(h.world());
    assert!(
        solar.frame_of(player.position) == Frame::Earth && player.on_ground,
        "stopped at {}, in {:?}, {} from the orange portal",
        player.position,
        solar.frame_of(player.position),
        player
            .position
            .distance(Vec3::from(orange.frame().translation))
    );
    // Up out of the floor portal, looking up, standing on it: looking level again, and walking
    // on, jumping out of whatever hollow it opened in, for at most ten seconds of ticks
    h.snapshot("out_of_the_blue_portal");
    {
        let w = h.world_mut();
        let mut controller = w.query::<&mut CameraController>().single_mut(w).unwrap();
        controller.angle_y = 0.0;
    }
    let jump = h.world().resource::<KeyMap>().map[&GameAction::Jump][0];
    h.key_down(jump);
    let off = |w: &World| {
        let player = local_player(w);
        player.portal_rest.is_none() && player.position.distance(out) > 2.0
    };
    let start = tick(h.world());
    while !off(h.world()) && tick(h.world()) < start + 10 * slack {
        h.frames(1);
        assert_eq!(state(&h), GameState::Game, "held on a loading screen");
    }
    h.key_up(jump);
    h.key_up(KeyCode::KeyW);
    let player = local_player(h.world());
    assert!(
        off(h.world()),
        "stopped at {}, in {:?}, resting on a portal {}, {} from the blue one ({blue:?})",
        player.position,
        solar.frame_of(player.position),
        player.portal_rest.is_some(),
        player.position.distance(out)
    );
    h.wait_until("on the ground", SERVER, |w| local_player(w).on_ground);

    // On the Earth for good: its weight and its air, the camera there, no jump back for three
    // seconds of the server's ticks
    let start = tick(h.world());
    while tick(h.world()) < start + 3 * slack {
        h.frames(1);
        let player = local_player(h.world());
        assert_eq!(
            solar.frame_of(player.position),
            Frame::Earth,
            "back at {}",
            player.position
        );
    }
    let on_earth: Player = local_player(h.world());
    assert_eq!(frame(h.world()), Some(Frame::Earth));
    assert!(
        on_earth.weight > on_rouille.weight,
        "weighs {} on the Earth, {} on Rouille",
        on_earth.weight,
        on_rouille.weight
    );
    assert!(solar.planet_air(on_rouille.position).is_some());
    assert!(solar.planet_air(on_earth.position).is_none());
    h.snapshot("on_the_earth");

    // Turned around, down at the blue portal: Rouille through it
    look_at(&mut h, out);
    h.wait_until("the blue portal seeing Rouille", SERVER, |w| {
        seen_through(w, PortalColor::Blue) == Some(Frame::Planet(rouille))
    });
    settle(&mut h);
    h.frames(30);
    h.snapshot("back_through_the_blue_portal_rouille");

    // In survival, the gun never charged: a far shot, at the sky, is refused for want of a
    // charge, and the portal stays where it is
    h.command("/gamemode survival");
    h.wait_until("in survival", SERVER, |w| {
        local_player(w).game_mode == GameMode::Survival
    });
    look_along(&mut h, Vec3::Y);
    h.frames(10);
    hold_click(&mut h, &L::marker::<Hotbar>(), MouseButton::Left, 1);
    h.wait_for(&L::lang(refusal_key(FarRefusal::NoCharge)), SERVER);
    h.frames(30);
    assert_eq!(own_portal(h.world(), PortalColor::Blue), Some(blue));
}
