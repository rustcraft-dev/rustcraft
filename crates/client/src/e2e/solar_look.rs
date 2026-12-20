//! Pictures of the solar system (`docs/rfcs/solar-system.md`), for a human to look at: the Earth
//! from under its ceiling to the orbit of the moon, the moon and the planets from the ground by
//! day and by night, from 600 blocks and from their own grounds, the belt, and both sides of
//! each crossing, to compare. Seed 42 with the pack `space`, on the GPU of the machine:
//! `UI_SNAPSHOTS=1 BENCH_GPU=1 BENCH_GPU_TIMES=1 cargo test --profile play -p client --lib e2e::solar_look --
//! --ignored --test-threads=1`. `SOLAR_SHOTS=a,b` takes only the shots whose names hold one of
//! these.

use std::sync::Arc;
use std::time::Duration;

use bevy::camera::visibility::RenderLayers;
use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::window::WindowRef;
use shared::vehicles::flight::Lock;
use shared::world::solar::{PlanetClock, Solar, View};
use shared::world::BiomeSet;
use shared::{DAY_DURATION_IN_TICKS, NOON_IN_DAY};

use super::harness::{Harness, SERVER};
use super::places::{enter_at, settle_frames, shoot};
use crate::camera::CameraController;
use crate::player::{CurrentPlayerMarker, PlayerBody};
use crate::ui::hud::minimap::system_map::{MapView, SystemMap};
use crate::world::celestial::sky_rotation;
use crate::world::rendering::bench::GPU_FRAMES_MS;
use crate::world::time::{ClientTime, DayStill};
use crate::world::vault_look::solar::ball::{BallBakes, Halo, SolarBall};
use crate::world::vault_look::solar::belt::FarBelt;
use crate::world::weather::ClientWeather;
use crate::world::{ChunkMaterial, ClientWorldMap, GraphicsSettings, MeshBacklog, ShaderQuality};

/// The world of the pictures, its player at `stand`.
struct Stage {
    h: Harness,
    solar: Arc<Solar>,
    /// The roots of the UI it hid, and how each was shown.
    hidden: Vec<(Entity, Display)>,
}

/// A day's tick: `day` since the full moon of tick 0, `hour` of the clock (12 noon).
fn tick(day: u64, hour: f32) -> u64 {
    let from_noon = (hour - 12.) / 24. * DAY_DURATION_IN_TICKS as f32;
    (day * DAY_DURATION_IN_TICKS + NOON_IN_DAY).wrapping_add_signed(from_noon as i64)
}

impl Stage {
    fn enter(name: &str, stand: Vec3) -> Self {
        let h = enter_at(
            name,
            42,
            &["space".to_string()],
            BiomeSet::Classic,
            false,
            16,
            stand,
            None,
        );
        Self::around(h)
    }

    /// The stage of the client of `h`, once its chunks are meshed: the sky alone, the planets
    /// holding still.
    fn around(mut h: Harness) -> Self {
        let solar = h.world().resource::<ClientWorldMap>().blocks.solar();
        let solar = solar.expect("the pack tells its system").clone();
        h.wait_until("the chunks meshed", Duration::from_secs(600), |w| {
            w.resource::<MeshBacklog>().0 == 0
        });
        settle_frames(&mut h, 4.);
        // the sky alone, without the player
        h.hide_the_view_model();
        let hidden = Self::hide_the_ui(h.world_mut());
        let world = h.world_mut();
        let mut bodies = world.query_filtered::<&mut Visibility, With<PlayerBody>>();
        for mut body in bodies.iter_mut(world) {
            *body = Visibility::Hidden;
        }
        // the planets hold still from one picture to the next
        world.insert_resource(DayStill(true));
        Self { h, solar, hidden }
    }

    /// Hides the roots of the UI, and gives how each was shown.
    fn hide_the_ui(world: &mut World) -> Vec<(Entity, Display)> {
        let mut nodes = world.query_filtered::<(Entity, &mut Node), Without<ChildOf>>();
        nodes
            .iter_mut(world)
            .map(|(entity, mut node)| {
                let shown = node.display;
                node.display = Display::None;
                (entity, shown)
            })
            .collect()
    }

    /// Shows the UI again for `run`, which types commands into the chat, then hides it again.
    fn with_the_ui(&mut self, run: impl FnOnce(&mut Harness)) {
        let world = self.h.world_mut();
        for (entity, shown) in self.hidden.drain(..) {
            if let Some(mut node) = world.get_mut::<Node>(entity) {
                node.display = shown;
            }
        }
        self.h.frames(2);
        run(&mut self.h);
        self.hidden = Self::hide_the_ui(self.h.world_mut());
    }

    /// Shows the chunks around the player, or not, where the camera is too far for them.
    fn show_the_chunks(&mut self, eye: Vec3) {
        let world = self.h.world_mut();
        let mut players = world.query_filtered::<&Transform, With<CurrentPlayerMarker>>();
        let near = players
            .iter(world)
            .any(|player| player.translation.distance(eye) < 400.);
        let mut chunks =
            world.query_filtered::<&mut Visibility, With<MeshMaterial3d<ChunkMaterial>>>();
        for mut chunk in chunks.iter_mut(world) {
            *chunk = if near {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
        }
    }

    /// Sets the time of the sky, and the one of the planets, which the server tells apart.
    fn set_the_time(world: &mut World, tick: u64) {
        world.insert_resource(ClientTime(tick));
        let mut map = world.resource_mut::<ClientWorldMap>();
        map.blocks.set_planet_clock(PlanetClock::Still(tick));
    }

    /// The picture `name` at `tick`, from `eye` toward `way`, once the ground of the Earth is
    /// painted for there.
    fn shoot(&mut self, name: &str, tick: u64, eye: Vec3, way: Vec3, up: Vec3) {
        if let Ok(wanted) = std::env::var("SOLAR_SHOTS") {
            if !wanted.split(',').any(|part| name.contains(part)) {
                return;
            }
        }
        self.show_the_chunks(eye);
        let h = &mut self.h;
        let world = h.world_mut();
        Self::set_the_time(world, tick);
        let camera = world
            .query_filtered::<Entity, With<Camera3d>>()
            .iter(world)
            .next()
            .unwrap();
        *world.get_mut::<Transform>(camera).unwrap() =
            Transform::from_translation(eye).looking_to(way, up);
        h.frames(5);
        h.wait_until("the balls baked", Duration::from_secs(300), |w| {
            !w.resource::<BallBakes>().busy() && w.resource::<MeshBacklog>().0 == 0
        });
        // the cameras draw into an image only: the light of the sky follows the clock, and the
        // antialiasing the camera, over some frames drawn
        Self::set_the_time(h.world_mut(), tick);
        let image = RenderTarget::Image(h.target.clone().into());
        h.set_camera_targets(image);
        h.frames(40);
        h.set_camera_targets(RenderTarget::Window(WindowRef::Primary));
        h.frames(5);
        shoot(h, name, eye, eye + way * 100., up);
    }

    /// The pictures of both sides of the crossing that one at `eye`, in the map, makes at `tick`.
    fn cross(&mut self, name: &str, tick: u64, eye: Vec3, way: Vec3, up: Vec3) {
        let mut anchor = Solar::anchor_of(eye.x, eye.z);
        let crossing = self.solar.crossing(eye, tick as f64, true, &mut anchor);
        let crossing = crossing.unwrap_or_else(|| panic!("{name}: no crossing at {eye}"));
        self.shoot(&format!("{name}_a"), tick, eye, way, up);
        let (way, up) = (crossing.turn * way, crossing.turn * up);
        self.shoot(&format!("{name}_b"), tick, crossing.point(eye), way, up);
    }

    /// The way toward the sun from the ground at `tick`.
    fn sun(tick: u64) -> Vec3 {
        sky_rotation(tick) * Vec3::Z
    }

    /// The way toward the sun from the Earth, in the axes of space.
    fn sun_in_space(&self, tick: u64) -> Vec3 {
        self.solar.sun_way(self.solar.centre, tick as f64)
    }

    /// The middle of the planet of rank `rank` in the open space.
    fn place(&self, rank: usize, tick: u64) -> Vec3 {
        self.solar.place(&self.solar.planets[rank], tick as f64)
    }

    /// The view from the ground, at the top of the ball.
    fn ground_view(&self, eye: Vec3, tick: u64) -> View {
        self.solar
            .view(eye, tick as f64, Solar::anchor_of(eye.x, eye.z))
    }

    /// The tick from `day` on, of those a quarter of an hour apart over six days at which `fits`
    /// the height of the sun, when the planet `rank` is the nearest to 35° high from the ground:
    /// none if it never is over the haze of the horizon.
    fn when_up(&self, rank: usize, day: u64, fits: impl Fn(f32) -> bool) -> Option<u64> {
        let eye = Vec3::new(0., 90., 0.);
        let off = |tick: u64| {
            let view = self.ground_view(eye, tick);
            let way = (view.seen(eye, self.place(rank, tick)) - eye).normalize();
            // by day, not a thin crescent beside the sun
            let sun = Self::sun(tick);
            let dark = if sun.y > 0. { way.dot(sun).max(0.) } else { 0. };
            (way.y - 0.57).abs() + dark + if way.y < 0.15 { 9. } else { 0. }
        };
        (0..96 * 6)
            .map(|quarter| tick(day, 0.) + quarter * DAY_DURATION_IN_TICKS / 96)
            .filter(|tick| fits(Self::sun(*tick).y))
            .min_by(|a, b| off(*a).total_cmp(&off(*b)))
            .filter(|tick| off(*tick) < 9.)
    }
}

const GROUND: Vec3 = Vec3::new(0., 95., 0.);

#[test]
#[ignore = "review pictures: UI_SNAPSHOTS=1 BENCH_GPU=1 BENCH_GPU_TIMES=1 cargo test --profile play -p client --lib e2e::solar_look -- --ignored"]
fn the_system_from_the_earth_and_from_space() {
    let mut s = Stage::enter("SolarEarth", GROUND);
    // the planets in the sky of the ground
    for (name, rank, day) in [("moon", 0, 0), ("rouille", 1, 1), ("givre", 2, 1)] {
        for (hour, fits) in [
            ("night", (|sun| sun < -0.3) as fn(f32) -> bool),
            ("day", |sun| sun > 0.35),
        ] {
            let Some(tick) = s.when_up(rank, day, fits) else {
                continue;
            };
            let view = s.ground_view(GROUND, tick);
            let way = (view.seen(GROUND, s.place(rank, tick)) - GROUND).normalize();
            s.shoot(&format!("{name}_by_{hour}"), tick, GROUND, way, Vec3::Y);
        }
    }
    // the climb
    let morning = tick(1, 9.5);
    let down = |slope: f32| Vec3::new(0.8, -slope, 0.6).normalize();
    for y in [500., 600., 750., 900., 1200., 1440., 1495., 1505.] {
        let eye = Vec3::new(300., y, 200.);
        let slope = 0.4 + 0.6 * (y - 600.) / 900.;
        s.shoot(&format!("climb_{y}"), morning, eye, down(slope), Vec3::Y);
    }
    let top = Vec3::new(300., 1616.5, 200.);
    s.cross("cross_earth", morning, top, down(1.), Vec3::Y);
    s.cross("cross_earth_down", morning, top, down(6.), Vec3::X);
    s.cross("cross_earth_dusk", tick(1, 18.3), top, down(1.), Vec3::Y);
    s.cross("cross_earth_night", tick(0, 0.5), top, down(1.), Vec3::Y);
    // from space
    let centre = s.solar.centre;
    let sun = s.sun_in_space(morning);
    let aside = sun.any_orthonormal_vector();
    let lit = (sun + 0.5 * aside).normalize();
    for (name, from) in [
        ("earth_day", lit * 4200.),
        ("earth_moon_orbit", (sun + 1.2 * aside).normalize() * 5200.),
        ("earth_terminator", aside * 3600.),
        ("earth_night", (aside * 0.5 - sun).normalize() * 4200.),
        ("earth_eclipse", -sun * 5000.),
        ("earth_far", lit * 10_000.),
    ] {
        s.shoot(name, morning, centre + from, -from.normalize(), Vec3::Y);
    }
    // the planets going around it, from over the orbit of the moon
    let over = s.solar.planets[0].orbit.axis;
    for hour in [0, 5, 10, 15, 20] {
        let name = format!("orbits_{hour}h");
        let up = over.any_orthonormal_vector();
        s.shoot(
            &name,
            tick(3, hour as f32),
            centre + over * 11_000.,
            -over,
            up,
        );
    }
    let low = lit * 2100.;
    s.shoot(
        "earth_low",
        morning,
        centre + low,
        (aside - 0.9 * lit).normalize(),
        lit,
    );
    // each planet from 600 blocks
    for (rank, name) in ["pale", "rouille", "givre"].iter().enumerate() {
        let at = s.place(rank, morning);
        for (side, from) in [
            ("lit", (sun + 0.6 * aside).normalize()),
            ("half", (aside - 0.15 * sun).normalize()),
        ] {
            let name = format!("{name}_600_{side}");
            s.shoot(&name, morning, at + from * 600., -from, Vec3::Y);
        }
    }
    // the belt, in it and from out of it
    let belt = s.solar.belt.expect("the pack has a belt");
    let out = belt.axis.any_orthonormal_vector();
    let along = belt.axis.cross(out);
    s.shoot("belt_in", morning, centre + out * 4100., along, belt.axis);
    let from = (out + 0.5 * belt.axis).normalize() * 8000.;
    s.shoot(
        "belt_out",
        morning,
        centre + from,
        -from.normalize(),
        Vec3::Y,
    );
    s.shoot(
        "belt_night",
        tick(0, 1.),
        GROUND,
        Vec3::new(0.5, 0.9, 0.),
        Vec3::Z,
    );
}

#[test]
#[ignore = "review pictures: UI_SNAPSHOTS=1 BENCH_GPU=1 BENCH_GPU_TIMES=1 cargo test --profile play -p client --lib e2e::solar_look -- --ignored"]
fn each_planet_from_its_ground_and_over_its_crossing() {
    // where the planets lie is the pack's: told by a world of it
    let solar = Stage::enter("SolarPlanets", GROUND).solar;
    let names = ["pale", "rouille", "givre"];
    for (planet, name) in solar.planets.iter().zip(names) {
        let wanted = std::env::var("SOLAR_SHOTS").unwrap_or_default();
        if !wanted.is_empty() && !wanted.split(',').any(|part| part.contains(name)) {
            continue;
        }
        let sheets = planet.sheets.expect("a planet lies on sheets");
        let ground = Vec3::new(
            sheets.middle.x as f32 + 0.5,
            sheets.sea as f32,
            sheets.middle.y as f32 + 0.5,
        );
        let mut s = Stage::enter(&format!("Solar{name}"), ground + Vec3::Y * 34.);
        // a place of space as a way from the point `eye` of the map
        let way_to = |solar: &Solar, eye: Vec3, place: Vec3, tick: u64| {
            let view = solar.view(eye, tick as f64, Solar::anchor_of(eye.x, eye.z));
            (view.seen(eye, place) - eye).normalize()
        };
        // an hour with the sun well up over there, one with the sun low, one at night
        let when = |height: std::ops::Range<f32>| {
            (0..96 * 6)
                .map(|quarter| tick(3, 0.) + quarter * DAY_DURATION_IN_TICKS / 96)
                .find(|tick| {
                    let time = *tick as f64;
                    let view = solar.view(ground, time, Solar::anchor_of(ground.x, ground.z));
                    let sun = solar.sun_way(solar.place(planet, time), time);
                    height.contains(&view.direction(sun).y)
                })
                .expect("the sun goes up and down")
        };
        let (day, low, night) = (when(0.6..1.0), when(0.05..0.3), when(-1.0..-0.5));
        let eye = ground + Vec3::new(8., 30., 8.);
        for (hour, tick) in [("day", day), ("low", low), ("night", night)] {
            let earth = way_to(&solar, eye, solar.centre, tick);
            let flat = earth.with_y(0.).normalize_or(Vec3::X);
            let way = (flat * 0.95 - Vec3::Y * 0.12).normalize();
            s.shoot(&format!("{name}_ground_{hour}"), tick, eye, way, Vec3::Y);
        }
        // the Earth from there
        let to_earth = way_to(&solar, eye, solar.centre, day);
        let up = to_earth.any_orthonormal_vector();
        s.shoot(&format!("{name}_earth_seen"), day, eye, to_earth, up);
        // its chunks and its ball past them
        let high = ground + Vec3::new(20., 130., 20.);
        s.shoot(&format!("{name}_high"), day, high, -Vec3::Y, Vec3::X);
        let aside = Vec3::new(1., -0.8, 0.4).normalize();
        s.shoot(&format!("{name}_rim"), day, high, aside, Vec3::Y);
        // and the crossing out of its frame, its ground read by then (`solar::survey`)
        s.h.frames(1600);
        // one leaves the sheets 32 blocks under their top
        let edge = high.with_y(sheets.top as f32 - 31.);
        s.cross(&format!("{name}_cross"), day, edge, -Vec3::Y, Vec3::X);
    }
}

/// The sun where it is a body: from the ground by day, at dusk and through an eclipse, from the
/// space of the Earth, and from ever nearer.
#[test]
#[ignore = "review pictures: UI_SNAPSHOTS=1 BENCH_GPU=1 BENCH_GPU_TIMES=1 cargo test --profile play -p client --lib e2e::solar_look -- --ignored"]
fn the_sun_from_everywhere() {
    let mut s = Stage::enter("SolarSun", GROUND);
    let sun = s.solar.sun.expect("the pack has a sun");
    for (name, tick) in [("noon", tick(1, 14.)), ("dusk", tick(1, 17.6))] {
        s.shoot(
            &format!("sun_{name}"),
            tick,
            GROUND,
            Stage::sun(tick),
            Vec3::X,
        );
    }
    let top = s.solar.centre + Vec3::Y * s.solar.earth;
    let hidden = |tick: &u64| {
        let turn = s.solar.earth_turn(*tick as f64);
        let place = s.solar.centre + turn * (top - s.solar.centre);
        let up = Stage::sun(*tick).y > 0.3;
        s.solar.eclipse(place, *tick as f64) * f32::from(up)
    };
    let eclipse = (0..12 * DAY_DURATION_IN_TICKS)
        .step_by(50)
        .max_by(|a, b| hidden(a).total_cmp(&hidden(b)))
        .unwrap();
    println!("ECLIPSE at {eclipse}: {}", hidden(&eclipse));
    s.shoot("sun_eclipse", eclipse, GROUND, Stage::sun(eclipse), Vec3::X);
    let morning = tick(1, 9.5);
    let way = s.sun_in_space(morning);
    let aside = way.any_orthonormal_vector();
    let beside = s.solar.centre + aside * 2500.;
    s.shoot(
        "sun_over_the_earth",
        morning,
        beside - way * 1500.,
        way,
        Vec3::Y,
    );
    for far in [12_000., 7000., 4300., 2600., 1960.] {
        let from = Vec3::new(0.7, 0.3, 0.65).normalize();
        let eye = sun.centre + from * far;
        let look = if far < 2000. {
            (from.cross(Vec3::Y) - from * 0.5).normalize()
        } else {
            -from
        };
        s.shoot(&format!("sun_at_{far}"), morning, eye, look, Vec3::Y);
    }
    s.h.world_mut().resource_mut::<GraphicsSettings>().shaders = ShaderQuality::Off;
    s.shoot(
        "sun_plain_noon",
        tick(1, 14.),
        GROUND,
        Stage::sun(tick(1, 14.)),
        Vec3::X,
    );
    let eye = sun.centre + Vec3::new(0.7, 0.3, 0.65).normalize() * 5000.;
    s.shoot("sun_plain_near", morning, eye, sun.centre - eye, Vec3::Y);
}

/// The system without the physical sky, its moon behind the rain, and the interface in space.
#[test]
#[ignore = "review pictures: UI_SNAPSHOTS=1 BENCH_GPU=1 BENCH_GPU_TIMES=1 cargo test --profile play -p client --lib e2e::solar_look -- --ignored"]
fn the_system_without_the_physical_sky_and_behind_the_rain() {
    let mut s = Stage::enter("SolarPlain", GROUND);
    let night = s.when_up(0, 0, |sun| sun < -0.3).expect("the moon rises");
    let day = s.when_up(0, 0, |sun| sun > 0.35).expect("the moon rises");
    let toward_the_moon = |s: &Stage, tick: u64| {
        let view = s.ground_view(GROUND, tick);
        (view.seen(GROUND, s.place(0, tick)) - GROUND).normalize()
    };
    let weather = s.h.world().resource::<ClientWeather>().clone();
    s.h.world_mut()
        .insert_resource(ClientWeather::settled(shared::world::WeatherKind::Rain));
    let way = toward_the_moon(&s, night);
    s.shoot("rain_moon_by_night", night, GROUND, way, Vec3::Y);
    s.h.world_mut().insert_resource(weather);
    s.h.world_mut().resource_mut::<GraphicsSettings>().shaders = ShaderQuality::Off;
    for (name, tick) in [("plain_moon_by_night", night), ("plain_moon_by_day", day)] {
        let way = toward_the_moon(&s, tick);
        s.shoot(name, tick, GROUND, way, Vec3::Y);
    }
    let morning = tick(1, 9.5);
    for y in [600., 900., 1300., 1505.] {
        let eye = Vec3::new(300., y, 200.);
        let way = Vec3::new(0.8, -0.4 - 0.6 * (y - 600.) / 900., 0.6).normalize();
        s.shoot(&format!("plain_climb_{y}"), morning, eye, way, Vec3::Y);
    }
    let top = Vec3::new(300., 1616.5, 200.);
    let way = Vec3::new(0.8, -1., 0.6).normalize();
    s.cross("plain_cross_earth", morning, top, way, Vec3::Y);
    for (rank, name) in ["pale", "rouille", "givre"].iter().enumerate() {
        let at = s.place(rank, morning);
        let sun = s.solar.sun_way(at, morning as f64);
        let from = (sun + sun.any_orthonormal_vector()).normalize();
        s.shoot(
            &format!("plain_{name}"),
            morning,
            at + from * 700.,
            -from,
            Vec3::Y,
        );
    }
}

/// The map and the F3 screen of a player in the open space, and by the moon.
#[test]
#[ignore = "review pictures: UI_SNAPSHOTS=1 BENCH_GPU=1 BENCH_GPU_TIMES=1 cargo test --profile play -p client --lib e2e::solar_look -- --ignored"]
fn the_interface_in_the_open_space() {
    for (name, stand) in [
        ("space", Vec3::new(300., 13_000., 200.)),
        ("moon", Vec3::new(258.5, 4460., -756.5)),
        ("rouille", Vec3::new(-4095.5, 2730., 2048.5)),
        ("sun", Vec3::new(3000., 25_400., 3800.)),
    ] {
        let mut h = enter_at(
            name,
            42,
            &["space".to_string()],
            BiomeSet::Classic,
            false,
            8,
            stand,
            None,
        );
        settle_frames(&mut h, 4.);
        h.press(KeyCode::F3);
        h.frames(30);
        h.snapshot(&format!("interface_{name}"));
        h.press(KeyCode::F3);
        // the views of the map, the far planet chosen, some days ahead
        for (view, chosen, days) in [
            (MapView::System, Lock::Planet(1), 0.),
            (MapView::System, Lock::Planet(2), 3.5),
            (MapView::Globe, Lock::Earth, 0.),
            (MapView::Plan, Lock::Earth, 0.),
        ] {
            if name == "space" && view == MapView::Plan {
                continue;
            }
            h.world_mut().resource_mut::<SystemMap>().view = view;
            h.press(KeyCode::KeyM);
            h.frames(4);
            let mut map = h.world_mut().resource_mut::<SystemMap>();
            map.chosen = chosen;
            map.ahead = days * DAY_DURATION_IN_TICKS as f64;
            h.frames(30);
            h.snapshot(&format!("map_{name}_{view:?}_{days}"));
            h.press(KeyCode::KeyM);
            h.frames(4);
        }
    }
}

/// A station of the picture `halo_picture`: a hub, a ring, its spokes and two wings of panels.
fn halo_picture() -> shared::world::solar::station::picture::Picture {
    use shared::world::BlockId;
    let mut cells = std::collections::HashMap::new();
    let middle = IVec3::splat(64);
    for x in -52..=52 {
        for y in -4..=4 {
            for z in -32..=32 {
                let off = IVec3::new(x, y, z);
                let round = Vec2::new(x as f32, z as f32).length();
                let block = if off.abs().max_element() <= 4 {
                    Some(BlockId::Cobblestone)
                } else if (round - 28.).abs() < 1.6 && y.abs() <= 1 {
                    Some(BlockId::Snow)
                } else if (x == 0 || z == 0) && round < 28. && y == 0 {
                    Some(BlockId::Stone)
                } else if x.abs() >= 34 && z.abs() <= 7 && y == 0 {
                    Some(BlockId::Ice)
                } else {
                    None
                };
                if let Some(block) = block {
                    cells.insert(middle + off, block);
                }
            }
        }
    }
    shared::world::solar::station::picture::Picture::of(&cells)
}

/// Gives the client of `h` the station `Halo` over the point `eye` of the ground at `tick`,
/// `high` blocks from the middle of the Earth, and its picture: none was built on its server.
fn a_station_over(h: &mut Harness, eye: Vec3, tick: u64, high: f32) -> Vec3 {
    use shared::world::solar::station::OrbitKind;
    use shared::world::solar::Station;
    let world = h.world_mut();
    let solar = world
        .resource::<ClientWorldMap>()
        .blocks
        .solar()
        .unwrap()
        .clone();
    let time = tick as f64;
    let view = solar.view(eye, time, Solar::anchor_of(eye.x, eye.z));
    // high in the sky, toward the south east
    let aside = view.turn * Vec3::new(0.5, 0., 0.5);
    let way = ((view.at - solar.centre).normalize() + aside).normalize();
    let place = solar.centre + way * high;
    let station = Station {
        id: 0,
        name: "Halo".into(),
        alcove: solar.free_alcove().unwrap(),
        motion: solar.station_motion(OrbitKind::Fixed, place, time),
        founded: 0,
        thread: Default::default(),
    };
    let mut map = world.resource_mut::<ClientWorldMap>();
    map.blocks.set_stations(std::slice::from_ref(&station));
    world
        .resource_mut::<crate::world::vault_look::far_stations::StationPictures>()
        .0
        .insert(station.id, Arc::new(halo_picture()));
    place
}

/// A station from the ground of the Earth, from the open space, and on the map of the system.
#[test]
#[ignore = "review pictures: UI_SNAPSHOTS=1 cargo test --release -p client --lib e2e::solar_look::a_station -- --ignored"]
fn a_station_from_afar() {
    let mut s = Stage::enter("SolarStation", GROUND);
    let morning = tick(1, 9.5);
    let place = a_station_over(&mut s.h, GROUND, morning, 3000.);
    s.solar =
        s.h.world()
            .resource::<ClientWorldMap>()
            .blocks
            .solar()
            .unwrap()
            .clone();
    let view = s.ground_view(GROUND, morning);
    let up = (view.seen(GROUND, place) - GROUND).normalize();
    s.shoot("station_from_the_ground", morning, GROUND, up, Vec3::Y);
    // the moon beside it, by night
    let night = tick(1, 22.);
    let view = s.ground_view(GROUND, night);
    let up = (view.seen(
        GROUND,
        s.solar.station_place(&s.solar.stations[0], night as f64),
    ) - GROUND)
        .normalize();
    s.shoot("station_from_the_ground_night", night, GROUND, up, Vec3::Y);
    let sun = s.sun_in_space(morning);
    let aside = sun.any_orthonormal_vector();
    for (name, from, far) in [
        ("lit", (sun + 0.5 * aside).normalize(), 500.),
        ("half", aside, 500.),
        (
            "over_the_earth",
            (place - s.solar.centre).normalize(),
            1400.,
        ),
    ] {
        let eye = place + from * far;
        eprintln!("{name}: {:?}", s.solar.frame_of(eye));
        s.shoot(
            &format!("station_from_space_{name}"),
            morning,
            eye,
            -from,
            Vec3::Y,
        );
    }

    // the map of a player in the open space
    let stand = Vec3::new(300., 13_000., 200.);
    let mut h = enter_at(
        "StationMap",
        42,
        &["space".to_string()],
        BiomeSet::Classic,
        false,
        8,
        stand,
        None,
    );
    settle_frames(&mut h, 4.);
    // over the player, so that the radar faces it too
    a_station_over(&mut h, stand, morning, 3000.);
    h.world_mut().resource_mut::<SystemMap>().view = MapView::System;
    h.press(KeyCode::KeyM);
    h.frames(4);
    // near the Earth, where the names of its moon and its stations are no longer crowded out
    let world = h.world_mut();
    let sight = world
        .resource::<crate::world::solar::SolarSight>()
        .0
        .clone();
    let sight = sight.expect("a system");
    world
        .resource_mut::<SystemMap>()
        .zoom_on(&sight, Lock::Earth, 12.);
    h.frames(30);
    h.snapshot("station_map");
    let world = h.world_mut();
    let labels = world
        .query::<&crate::ui::hud::minimap::system_map::SystemStationLabel>()
        .iter(world)
        .count();
    let written: Vec<String> = world
        .query_filtered::<(&Text, &Node), With<crate::ui::hud::minimap::system_map::SystemLabel>>()
        .iter(world)
        .map(|(text, node)| format!("{} {:?} {:?}", text.0, node.left, node.top))
        .collect();
    assert_eq!(labels, 1, "the station named on the map: {written:?}");
    h.press(KeyCode::KeyM);
    h.frames(4);
    h.snapshot("station_radar");
    let world = h.world_mut();
    let marks = world
        .query::<&crate::ui::hud::minimap::markers::MinimapStationMark>()
        .iter(world)
        .count();
    assert_eq!(marks, 1, "the station marked on the minimap");
}

/// The place of the open space where `a_founded_station` founds its station: over the point
/// `ground` of the Earth at `time`, a little aside, between the lowest and the highest orbits.
fn a_place_over(solar: &Solar, ground: Vec3, time: f64) -> IVec3 {
    use shared::world::solar::station::OrbitKind;
    let view = solar.view(ground, time, Solar::anchor_of(ground.x, ground.z));
    let over = (view.at - solar.centre).normalize();
    let (lowest, highest) = solar.station_radii();
    [0.15, 0.3, 0.05, 0.5]
        .into_iter()
        .flat_map(|aside| {
            let way = (over + view.turn * Vec3::new(aside, 0., aside)).normalize();
            [0.2, 0.4, 0.6].map(|share| solar.centre + way * (lowest + (highest - lowest) * share))
        })
        .map(Vec3::floor)
        .find(|at| {
            let figures = solar.orbit_figures(OrbitKind::Fixed, *at + 0.5, time);
            figures.is_ok()
        })
        .expect("a place for a station over the ground")
        .as_ivec3()
}

/// Builds by commands around the cell `core` of the open space a station one knows from afar: a
/// ring of white concrete with two spokes of iron, a hub of glass, a mast and a wing of solar
/// panels over it, the orbital core in the middle; all joined to the core.
fn build_a_station(h: &mut Harness, core: IVec3) {
    let at = |x: i32, y: i32, z: i32| {
        let at = core + IVec3::new(x, y, z);
        format!("{} {} {}", at.x, at.y, at.z)
    };
    for command in [
        format!(
            "/fill {} {} white_concrete walls cylinder",
            at(-40, -1, -40),
            at(40, 2, 40)
        ),
        format!(
            "/fill {} {} glass hollow sphere",
            at(-8, -8, -8),
            at(8, 8, 8)
        ),
        format!("/fill {} {} iron_block", at(-40, -2, -1), at(40, 0, 1)),
        format!("/fill {} {} iron_block", at(-1, -2, -40), at(1, 0, 40)),
        format!("/fill {} {} iron_block", at(0, 8, 0), at(0, 20, 0)),
        format!("/fill {} {} solar_panel", at(-30, 20, -4), at(30, 20, 4)),
        format!("/fill {} {} copper_block", at(36, -3, -6), at(44, 4, 6)),
        format!("/fill {} {} copper_block", at(-44, -3, -6), at(-36, 4, 6)),
        format!("/setblock {} orbital_core", at(0, 0, 0)),
    ] {
        h.command(&command);
        h.frames(5);
    }
}

/// A station built by commands in the open space and founded by `/station found`, as a
/// player's server makes it: on the map of the system, from inside looking at the Earth, from
/// the open space a few hundred blocks away, and from the ground by day and by night.
#[test]
#[ignore = "review pictures: UI_SNAPSHOTS=1 cargo test --release -p client --lib e2e::solar_look::a_founded -- --ignored"]
fn a_founded_station_from_inside_from_afar_and_from_the_ground() {
    use shared::world::solar::station::{alcove_cell, alcove_middle};
    use shared::world::solar::Frame;
    use shared::world::BlockId;

    use super::places::settle;
    use super::space_living::{local_player, quiet_chat};
    use crate::world::solar::SolarClock;
    use crate::world::vault_look::far_stations::StationPictures;

    let mut h = enter_at(
        "FoundedStation",
        42,
        &["space".to_string()],
        BiomeSet::Classic,
        false,
        16,
        GROUND,
        None,
    );
    let solar = h.world().resource::<ClientWorldMap>().blocks.solar();
    let solar = solar.expect("the pack tells its system").clone();
    let core = a_place_over(&solar, GROUND, h.world().resource::<SolarClock>().time);
    let core_block = BlockId::from_name("orbital_core");
    // its feet on the core
    let feet = core.as_vec3() + Vec3::new(0.5, 1., 0.5);
    h.command(&format!("/tp {} {} {}", feet.x, feet.y, feet.z));
    h.wait_until("the player in the open space", SERVER, |w| {
        local_player(w).position.distance(core.as_vec3()) < 4.
    });
    build_a_station(&mut h, core);
    h.wait_until("the station built", SERVER, |w| {
        let world = w.resource::<ClientWorldMap>();
        world.blocks.get_block(core).map(|block| block.id) == core_block
    });
    h.command("/station found Anneau fixed");
    h.wait_until("the founder on its station with its picture", SERVER, |w| {
        let world = w.resource::<ClientWorldMap>();
        let Some(solar) = world.blocks.solar() else {
            return false;
        };
        let Some(station) = solar.stations.first() else {
            return false;
        };
        let pictured = w
            .resource::<StationPictures>()
            .0
            .get(&station.id)
            .is_some_and(|picture| !picture.is_empty());
        pictured
            && solar.frame_of(local_player(w).position) == Frame::Station(0)
            && world
                .blocks
                .get_block(alcove_cell(station.alcove))
                .map(|b| b.id)
                == core_block
    });
    let pictured = h
        .world()
        .resource::<StationPictures>()
        .0
        .values()
        .next()
        .unwrap()
        .cells
        .len();
    eprintln!("the picture of the station has {pictured} cells");

    // the map of the system, near the Earth, the camera the player's for it to show where it is
    quiet_chat(&mut h);
    let world = h.world_mut();
    let camera = world
        .query_filtered::<Entity, With<Camera3d>>()
        .iter(world)
        .next()
        .unwrap();
    world.entity_mut(camera).insert(CameraController::default());
    h.frames(10);
    h.world_mut().resource_mut::<SystemMap>().view = MapView::System;
    h.press(KeyCode::KeyM);
    h.frames(4);
    let world = h.world_mut();
    let sight = world
        .resource::<crate::world::solar::SolarSight>()
        .0
        .clone();
    let sight = sight.expect("a system");
    world
        .resource_mut::<SystemMap>()
        .zoom_on(&sight, Lock::Earth, 12.);
    h.frames(30);
    h.snapshot("founded_station_map");
    h.press(KeyCode::KeyM);
    h.frames(4);
    h.world_mut()
        .entity_mut(camera)
        .remove::<CameraController>();

    let mut s = Stage::around(h);
    let station = s.solar.stations[0].clone();
    let middle = alcove_middle(station.alcove);
    let morning = tick(1, 9.5);
    let place = s.solar.station_place(&station, morning as f64);
    let to_earth = (s.solar.centre - place).normalize();
    let side = to_earth.any_orthonormal_vector();
    // from inside: through the glass of the hub, and from beside the ring, the Earth under it
    s.shoot(
        "founded_station_inside_hub",
        morning,
        middle + Vec3::Y * 1.6,
        (to_earth + side * 0.6).normalize(),
        -to_earth,
    );
    let eye = middle + side * 75. - to_earth * 30.;
    s.shoot(
        "founded_station_inside_beside_the_ring",
        morning,
        eye,
        (middle + to_earth * 60. - eye).normalize(),
        -to_earth,
    );
    // from the open space, a few hundred blocks away
    let sun = s.sun_in_space(morning);
    for (name, from, far) in [
        (
            "lit",
            (sun + 0.5 * sun.any_orthonormal_vector()).normalize(),
            300.,
        ),
        ("over_the_earth", -to_earth, 450.),
    ] {
        let eye = place + from * far;
        eprintln!("{name}: {:?}", s.solar.frame_of(eye));
        s.shoot(
            &format!("founded_station_from_space_{name}"),
            morning,
            eye,
            -from,
            if from.y.abs() > 0.9 { Vec3::X } else { Vec3::Y },
        );
    }
    // from the ground, by day and by night
    s.with_the_ui(|h| {
        h.command(&format!("/tp {} {} {}", GROUND.x, GROUND.y - 1.6, GROUND.z));
        h.wait_until("the player on the Earth", SERVER, |w| {
            let solar = w
                .resource::<ClientWorldMap>()
                .blocks
                .solar()
                .unwrap()
                .clone();
            solar.frame_of(local_player(w).position) == Frame::Earth
        });
        settle(h);
    });
    s.h.wait_until("the ground meshed", Duration::from_secs(600), |w| {
        w.resource::<MeshBacklog>().0 == 0
    });
    for (name, tick) in [("day", morning), ("night", tick(1, 22.))] {
        let view = s.ground_view(GROUND, tick);
        let seen = view.seen(GROUND, s.solar.station_place(&station, tick as f64));
        s.shoot(
            &format!("founded_station_from_the_ground_{name}"),
            tick,
            GROUND,
            (seen - GROUND).normalize(),
            Vec3::Y,
        );
    }
}

/// A hall built in a station founded in the sun as the smoke test of wave 2 builds it
/// (`e2e::stations`), larger: from the eyes of the player standing in it under its fed gravity
/// generator, the HUD shown; its hangar door open on its live curtain of air, from inside; a
/// Swift in it, from inside and through the door; and the hall from the open space.
#[test]
#[ignore = "review pictures: UI_SNAPSHOTS=1 cargo test --release -p client --lib e2e::solar_look::a_station_hall -- --ignored"]
fn a_station_hall_with_its_gravity_generator_and_its_hangar() {
    use super::mobs::{look_at, right_click};
    use super::places::{enter_as, settle};
    use super::space_living::{local_player, packs, quiet_chat};
    use super::stations::{all_live, build_a_hall, door_open, found_a_sunlit_station, IN_SPACE};
    use shared::players::game_mode::GameMode;

    let mut h = enter_as(
        "StationHangar",
        42,
        &packs(),
        BiomeSet::Classic,
        8,
        None,
        |p| {
            p.position = IN_SPACE;
            p.game_mode = GameMode::Creative;
            p.is_flying = false;
        },
    );
    h.wait_until("the solar system", SERVER, |w| {
        w.resource::<ClientWorldMap>().blocks.solar().is_some()
    });
    settle(&mut h);
    let core = found_a_sunlit_station(&mut h, "Hangar");
    let hall = build_a_hall(
        &mut h,
        core + IVec3::new(5, 0, -12),
        IVec3::new(34, 12, 24),
        IVec2::new(15, 9),
    );
    h.wait_until("the curtain live", SERVER, |w| all_live(w, &hall.curtain));
    // a band of grey along the foot of its walls, and a stripe of cyan above
    for (y, block) in [
        (0, "light_gray_concrete"),
        (1, "light_gray_concrete"),
        (5, "cyan_concrete"),
    ] {
        let (a, b) = (hall.lo - 1, hall.hi + 1);
        h.command(&format!(
            "/replace {} {} {} {} {} {} white_concrete {block}",
            a.x,
            hall.lo.y + y,
            a.z,
            b.x,
            hall.lo.y + y,
            b.z
        ));
        h.frames(5);
    }
    let (lo, hi) = (hall.lo.as_vec3(), hall.hi.as_vec3() + 1.);
    let middle = hall.middle_z() as f32 + 0.5;
    let door = Vec3::new(hi.x, lo.y + 4.5, middle);

    // fed, the player stands in the hall, looking at its generator
    hall.feed(&mut h);
    let stand = Vec3::new(lo.x + 7.5, lo.y + 2., middle - 5.5);
    h.command(&format!("/tp {} {} {}", stand.x, stand.y, stand.z));
    h.wait_until("the player on the floor of the hall", SERVER, |w| {
        let me = local_player(w);
        me.on_ground && me.position.distance(stand) < 3.
    });
    settle(&mut h);
    quiet_chat(&mut h);
    look_at(&mut h, hall.generator.as_vec3() + Vec3::new(0.5, 1.2, 0.5));
    h.draw_off_screen();
    h.frames(40);
    h.snapshot("hall_gravity_generator");

    // the lever opens the door, within reach; a Swift launched in the hall, its nose to the door
    let reach = hall.lever.as_vec3() + Vec3::new(-2., 2., 2.);
    h.command(&format!("/tp {} {} {}", reach.x, reach.y, reach.z));
    h.wait_until("the player by the lever", SERVER, |w| {
        let me = local_player(w);
        me.on_ground && me.position.distance(reach) < 3.
    });
    look_at(&mut h, hall.lever.as_vec3() + Vec3::new(0.5, 0.3, 0.5));
    h.frames(3);
    right_click(&mut h);
    h.wait_until("the door open", SERVER, |w| door_open(w, &hall));
    let back = Vec3::new(lo.x + 1.5, lo.y + 2., middle);
    h.command(&format!("/tp {} {} {}", back.x, back.y, back.z));
    h.wait_until("the player at the back of the hall", SERVER, |w| {
        let me = local_player(w);
        me.on_ground && me.position.distance(back) < 3.
    });
    look_at(&mut h, back + Vec3::new(20., 1., 0.));
    h.frames(20);
    h.command("/vehicle spawn swift");
    h.wait_until("the Swift in the hall", SERVER, |w| {
        let world = w.resource::<ClientWorldMap>();
        world.blocks.vehicles().ids().next().is_some()
    });
    let now = h.world().resource::<crate::world::solar::SolarClock>().time as u64;
    let world = h.world_mut();
    let camera = world
        .query_filtered::<Entity, With<CameraController>>()
        .single(world)
        .unwrap();
    world.entity_mut(camera).remove::<CameraController>();

    let mut s = Stage::around(h);
    let station = s.solar.stations[0].clone();
    // at the hour it was founded at, in the sun; the way to it
    let place = s.solar.station_place(&station, now as f64);
    let sun = s.solar.sun_way(place, now as f64);
    // the open door from inside, aside of the Swift
    let eye = Vec3::new(hi.x - 7., lo.y + 6., hi.z - 2.);
    s.shoot(
        "hangar_door_open",
        now,
        eye,
        (door - eye).normalize(),
        Vec3::Y,
    );
    // the Swift in the hall, from beside the door, and through the door from outside
    let ship = Vec3::new(lo.x + 11., lo.y + 3., middle);
    let eye = Vec3::new(hi.x - 2., lo.y + 9., lo.z + 2.);
    s.shoot(
        "hangar_swift_inside",
        now,
        eye,
        (ship - eye).normalize(),
        Vec3::Y,
    );
    let eye = door + Vec3::new(14., 2., 3.);
    s.shoot(
        "hangar_swift_through_the_door",
        now,
        eye,
        (ship - eye).normalize(),
        Vec3::Y,
    );
    // the hall from the open space, its door open, the sun behind the eye and the Earth beyond
    let centre = (lo + hi) / 2.;
    let eye = centre + (sun + Vec3::Y * 0.35).normalize() * 55.;
    s.shoot(
        "hall_from_space",
        now,
        eye,
        (centre - eye).normalize(),
        Vec3::Y,
    );
}

/// Where `follow_the_cabin` holds the camera: this far from the player as it is drawn, its up
/// that one, looking at it.
#[derive(Resource)]
struct HeldBeside {
    off: Vec3,
    up: Vec3,
}

/// Holds the camera beside the player as it is drawn in the frame, once it is placed: the sight
/// of the solar system reads it at the next.
fn hold_beside(
    held: Option<Res<HeldBeside>>,
    players: Query<&Transform, (With<CurrentPlayerMarker>, Without<Camera3d>)>,
    mut cameras: Query<&mut Transform, With<Camera3d>>,
) {
    let (Some(held), Ok(player)) = (held, players.single()) else {
        return;
    };
    let at = player.translation;
    for mut camera in &mut cameras {
        *camera =
            Transform::from_translation(at + held.off).looking_at(at + held.up * 0.1, held.up);
    }
}

/// Frames the local player riding the cabin of a thread from beside it, outside, and saves the
/// picture `name`: the camera is held beside the player, which goes on riding meanwhile.
fn follow_the_cabin(h: &mut Harness, name: &str) {
    use super::space_living::local_player;
    let world = h.world_mut();
    let drawn = world
        .query_filtered::<&Transform, With<CurrentPlayerMarker>>()
        .single(world)
        .unwrap()
        .translation;
    let me = local_player(world);
    let solar = world
        .resource::<ClientWorldMap>()
        .blocks
        .solar()
        .unwrap()
        .clone();
    let time = world.resource::<crate::world::solar::SolarClock>().time;
    let Some((_, turn)) =
        (me.footwork.cabin).and_then(|cabin| cabin.pose(&solar, drawn, me.height, time))
    else {
        panic!("{name}: no cabin ridden at {drawn}");
    };
    let (side, up, ahead) = (turn * Vec3::X, turn * Vec3::Y, turn * Vec3::Z);
    world.insert_resource(HeldBeside {
        off: side * 3.6 + ahead * 1.6 + up * 0.4,
        up,
    });
    h.draw_off_screen();
    h.frames(10);
    h.snapshot(name);
    h.set_camera_targets(RenderTarget::Window(WindowRef::Primary));
    h.world_mut().remove_resource::<HeldBeside>();
}

/// The Thread (wave 3) of a fixed station founded over the land by the spawn, its anchors and
/// docks laid as the smoke test lays them (`e2e::stations`): its cabin leaving the ground and
/// coming into the station, a rider in it; the dialog of the dock by the orbital anchor; the
/// cable from the open space with the Earth, from the station down to the Earth, from the ground
/// by its anchor, and from the land some hundreds of blocks away.
#[test]
#[ignore = "review pictures: UI_SNAPSHOTS=1 cargo test -p client --lib e2e::solar_look::the_thread -- --ignored"]
fn the_thread_from_the_ground_from_space_and_from_its_cabin() {
    use super::places::{enter_generated, flat_world, settle};
    use super::space_living::{local_player, packs, quiet_chat};
    use super::stations::{
        call_the_cabin, frame, lay_a_thread, open_dock, riding, set_down_at, LaidThread,
    };
    use crate::ui::hud::DOCK_TITLE;
    use crate::world::time::ClientTime;
    use shared::players::game_mode::GameMode;
    use shared::players::ViewMode;
    use shared::world::solar::Frame;

    // round, as a new world is
    let round = shared::world::WorldGenSettings {
        round: true,
        ..flat_world(BiomeSet::Classic)
    };
    let mut h = enter_generated("TheThread", 42, &packs(), round, 8, None, &[], |p| {
        p.game_mode = GameMode::Creative;
        p.is_flying = true;
    });
    let LaidThread {
        orbital,
        ground,
        up_dock,
        down_dock,
    } = lay_a_thread(&mut h);

    // goods sent up from the dock by the ground anchor
    let given = ["stone", "iron_ingot", "copper_ingot", "oak_planks"];
    h.command("/clear all");
    for item in given {
        h.command(&format!("/give {item} 32"));
        h.frames(5);
    }
    h.wait_until("the goods given", SERVER, |w| {
        local_player(w).inventory.inner.len() >= given.len()
    });
    let mut slots: Vec<u32> = local_player(h.world())
        .inventory
        .inner
        .keys()
        .copied()
        .collect();
    slots.sort();
    open_dock(&mut h, down_dock);
    for slot in slots {
        h.key_down(KeyCode::ShiftLeft);
        h.click(&super::locator::Locator::cell(slot));
        h.key_up(KeyCode::ShiftLeft);
        h.frames(3);
    }
    h.wait_until("the goods in the dock", SERVER, |w| {
        local_player(w).inventory.inner.is_empty()
    });
    h.press(KeyCode::KeyE);
    h.frames(3);

    // the cabin, seen from outside following it: leaving the ground, and coming into the station
    quiet_chat(&mut h);
    h.hide_the_view_model();
    call_the_cabin(&mut h, ground);
    h.world_mut().insert_resource(ViewMode::ThirdPerson);
    h.app
        .add_systems(Update, hold_beside.after(crate::state::GameSet::Camera));
    let world = h.world_mut();
    let camera = world
        .query_filtered::<Entity, With<CameraController>>()
        .single(world)
        .unwrap();
    world.entity_mut(camera).remove::<CameraController>();
    let shown = Stage::hide_the_ui(h.world_mut());
    follow_the_cabin(&mut h, "thread_cabin_leaving_the_ground");
    h.wait_until("the cabin in the station", SERVER, |w| {
        riding(w) && frame(w) == Frame::Station(0)
    });
    follow_the_cabin(&mut h, "thread_cabin_crossing_into_the_station");
    h.wait_until("the rider set down on the orbital anchor", SERVER, |w| {
        set_down_at(w, orbital, Frame::Station(0))
    });

    // the dock up there, what came up in its last row
    let world = h.world_mut();
    for (entity, display) in shown {
        if let Some(mut node) = world.get_mut::<Node>(entity) {
            node.display = display;
        }
    }
    world.insert_resource(ViewMode::FirstPerson);
    world.entity_mut(camera).insert(CameraController::default());
    h.frames(20);
    open_dock(&mut h, up_dock);
    h.wait_until("the goods come up", SERVER, |w| {
        let world = w.resource::<ClientWorldMap>();
        world.blocks.container(up_dock).is_some_and(|dock| {
            dock.slots[shared::world::solar::station::dock::RECEIVED_SLOTS]
                .iter()
                .flatten()
                .count()
                >= given.len()
        })
    });
    assert!(h.is_visible(&super::locator::Locator::lang(DOCK_TITLE)));
    h.frames(10);
    h.snapshot("thread_dock_dialog");
    h.press(KeyCode::KeyE);
    h.frames(3);
    let world = h.world_mut();
    world.entity_mut(camera).remove::<CameraController>();
    let now = h.world().resource::<ClientTime>().0;

    let mut s = Stage::around(h);
    let [ball, _, hold] = s
        .solar
        .thread_in_space(0, now as f64)
        .expect("a linked thread");
    let station = s.solar.stations[0].clone();
    let place = s.solar.station_place(&station, now as f64);
    let to_earth = (ball - hold).normalize();
    let sun = s.sun_in_space(now);
    let lit = (sun - to_earth * sun.dot(to_earth)).normalize_or(to_earth.any_orthonormal_vector());
    let side = to_earth.cross(lit).normalize();
    eprintln!(
        "the thread in space: from {ball} to {hold}, {} long; the station at {place}; ceiling {}",
        ball.distance(hold),
        s.solar.ceiling
    );
    // from the open space, the sun behind the eye: the Earth, the line from its ball to the
    // station
    let middle = (ball + hold) / 2.0;
    let far = ball.distance(hold).max(60.0) * 2.5;
    let eye = middle + (lit * 0.8 + side * 0.6).normalize() * far - to_earth * far * 0.25;
    s.shoot(
        "thread_from_space",
        now,
        eye,
        (middle - eye).normalize(),
        -to_earth,
    );
    // from beside the orbital anchor, down along the cable to the Earth
    let hold_map = orbital.as_vec3() + 0.5;
    let eye = hold_map - to_earth * 3.0 + side * 2.5 + lit * 1.0;
    s.shoot(
        "thread_from_the_station_down_to_the_earth",
        now,
        eye,
        (hold_map + to_earth * 60.0 - eye).normalize(),
        lit,
    );

    // from the ground by the ground anchor
    let foot = ground.as_vec3() + Vec3::new(0.5, 1.0, 0.5);
    let stand = foot + Vec3::new(5.0, 0.0, 3.0);
    s.with_the_ui(|h| {
        h.command(&format!("/tp {} {} {}", stand.x, stand.y + 1.0, stand.z));
        h.wait_until("the player by the ground anchor", SERVER, |w| {
            frame(w) == Frame::Earth && local_player(w).position.distance(stand) < 4.0
        });
        settle(h);
    });
    s.h.wait_until("the ground meshed", Duration::from_secs(600), |w| {
        w.resource::<MeshBacklog>().0 == 0
    });
    // each eye over the ground of its column, a hill there or not, looking as high over the foot
    // as it was lifted
    let ceiling = s.solar.ceiling;
    let lifted = move |w: &World, eye: Vec3| {
        let world = w.resource::<ClientWorldMap>();
        let column = eye.floor().as_ivec3();
        let top = (0..ceiling)
            .rev()
            .find(|&y| world.blocks.get_block(column.with_y(y)).is_some());
        top.map_or(eye, |top| eye.with_y(eye.y.max(top as f32 + 2.5)))
    };
    for (name, from, high) in [
        (
            "thread_from_the_ground_by_its_anchor",
            Vec3::new(6.0, 2.5, 4.0),
            5.0,
        ),
        (
            "thread_from_the_ground_rising",
            Vec3::new(14.0, 1.5, 9.0),
            40.0,
        ),
        (
            "thread_from_a_hundred_blocks",
            Vec3::new(90.0, 20.0, 40.0),
            110.0,
        ),
    ] {
        let eye = lifted(s.h.world(), foot + from);
        let at = foot + Vec3::Y * (high + eye.y - foot.y - from.y);
        s.shoot(name, now, eye, (at - eye).normalize(), Vec3::Y);
    }

    // from the land some hundreds of blocks away: its foot, and where it leaves the Earth
    let away = foot + Vec3::new(400.0, 30.0, 0.0);
    s.with_the_ui(|h| {
        h.command(&format!("/tp {} {} {}", away.x, away.y, away.z));
        h.wait_until("the player far from the thread", SERVER, |w| {
            frame(w) == Frame::Earth && local_player(w).position.xz().distance(away.xz()) < 3.0
        });
        settle(h);
    });
    s.h.wait_until("the far ground meshed", Duration::from_secs(600), |w| {
        w.resource::<MeshBacklog>().0 == 0
    });
    // over the land or the sea there
    let eye = lifted(s.h.world(), away);
    let leaves = foot.with_y(ceiling as f32);
    for (name, at) in [
        ("thread_from_afar", foot + Vec3::Y * 150.0),
        ("thread_from_afar_where_it_leaves_the_earth", leaves),
    ] {
        s.shoot(name, now, eye, (at - eye).normalize(), Vec3::Y);
    }
}

/// What the balls and the ring cost the GPU, shown against not: needs it idle.
#[test]
#[ignore = "measure: BENCH_GPU=1 BENCH_GPU_TIMES=1 cargo test --profile play -p client --lib e2e::solar_look -- --ignored --nocapture"]
fn what_the_balls_cost_the_gpu() {
    let mut s = Stage::enter("SolarCost", GROUND);
    s.h.resize(1920, 1080);
    let morning = tick(1, 9.5);
    let centre = s.solar.centre;
    let lit = s.sun_in_space(morning);
    let aside = lit.any_orthonormal_vector();
    let pale = s.place(0, morning);
    for (name, tick, eye, way) in [
        (
            "the ground by night",
            tick(0, 0.5),
            GROUND,
            Vec3::new(0.8, 0.5, 0.6),
        ),
        (
            "the ground by day",
            morning,
            GROUND,
            Vec3::new(0.8, 0.5, 0.6),
        ),
        ("the whole Earth", morning, centre + lit * 3000., -lit),
        (
            "close over the Earth",
            morning,
            centre + lit * 1750.,
            aside - 0.9 * lit,
        ),
        ("close over the moon", morning, pale + lit * 440., -lit),
        ("in the belt", morning, centre + Vec3::X * 4100., Vec3::Y),
    ] {
        s.shoot("cost", tick, eye, way.normalize(), Vec3::Z);
        let image = RenderTarget::Image(s.h.target.clone().into());
        s.h.set_camera_targets(image);
        // nothing of them, the balls, the air around them, the ring, all
        let mut times: [Vec<f64>; 5] = default();
        for turn in 0..30 {
            let case = turn % times.len();
            let world = s.h.world_mut();
            let mut drawn = world.query::<(Entity, Has<SolarBall>, Has<Halo>, Has<FarBelt>)>();
            let drawn: Vec<_> = drawn
                .iter(world)
                .filter(|(_, ball, halo, belt)| *ball || *halo || *belt)
                .map(|(entity, ball, halo, belt)| (entity, [false, ball, halo, belt, true][case]))
                .collect();
            for (entity, shown) in drawn {
                let layers = if shown {
                    RenderLayers::layer(0)
                } else {
                    RenderLayers::none()
                };
                world.entity_mut(entity).insert(layers);
            }
            s.h.frames(20);
            GPU_FRAMES_MS.lock().unwrap().clear();
            s.h.frames(80);
            times[case].extend(GPU_FRAMES_MS.lock().unwrap().drain(..));
        }
        s.h.set_camera_targets(RenderTarget::Window(WindowRef::Primary));
        let [none, balls, halos, belt, all] = times.map(|mut times| {
            times.sort_by(f64::total_cmp);
            times[times.len() / 2]
        });
        println!(
            "COST {name}: {none:.3} ms without, all {:+.3}, balls {:+.3}, halos {:+.3}, \
             belt {:+.3}",
            all - none,
            balls - none,
            halos - none,
            belt - none,
        );
    }
}
