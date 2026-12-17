//! Where the camera is in the solar system (`shared::world::solar`, `docs/rfcs/solar-system.md`):
//! the clock the planets go by, smooth between the world's ticks, and the view of the camera,
//! from which all that stands in space is drawn and told.

use std::sync::Arc;

use bevy::math::DVec3;
use bevy::prelude::*;
use shared::players::Player;
use shared::world::local_time::hour_lag_toward;
use shared::world::solar::{Frame, Planet, Solar, View};
use shared::world::Globes;
use shared::TICKS_PER_SECOND;

use crate::network::buffered_client::PlayerTickInputsBuffer;
use crate::player::interpolation::RemoteClock;
use crate::player::CurrentPlayerMarker;
use crate::portal::PortalCamera;
use crate::state::GameState;
use crate::world::time::{ClientTime, DayStill, LocalHour};
use crate::world::ClientWorldMap;

/// How far the clock may be from the world's, in ticks, before it jumps to it (`/time set`, a
/// night slept through) rather than catching up.
const JUMP: f64 = 10.0;
/// The share of its lag the clock catches up in a second.
const CATCH_UP: f64 = 2.0;

/// The time the planets are at, in ticks of the world and parts of one, and whether it goes.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct SolarClock {
    pub time: f64,
    pub running: bool,
}

impl SolarClock {
    /// Goes on by `seconds`, toward the time `world`.
    fn advance(&mut self, world: f64, running: bool, seconds: f64) {
        self.running = running;
        if running {
            self.time += seconds * TICKS_PER_SECOND as f64;
        }
        let lag = world - self.time;
        if !running || lag.abs() > JUMP {
            self.time = world;
        } else {
            self.time += lag * (seconds * CATCH_UP).min(1.0);
        }
    }
}

/// The camera of the world in the solar system: none in a world without one.
#[derive(Resource, Clone, Debug, Default)]
pub struct SolarSight(pub Option<Sight>);

/// Where the camera is in space, at a frame.
#[derive(Clone, Debug)]
pub struct Sight {
    pub solar: Arc<Solar>,
    /// The camera, in the map.
    pub eye: Vec3,
    pub frame: Frame,
    pub view: View,
    pub time: f64,
    pub running: bool,
    pub anchor: IVec2,
    /// How many times larger the ball whose sheets the camera is over (`world::globe`) is drawn
    /// than it is in space, around the camera: it is then as large as the blocks around, which
    /// keep their size. 1 in space, and on flat land.
    pub zoom: f32,
}

/// `Sight::zoom` of a camera at `eye` in `frame`.
fn zoom_of(solar: &Solar, frame: Frame, eye: Vec3) -> f32 {
    let (sheets, drawn) = match frame {
        Frame::Earth => (solar.land, solar.earth),
        Frame::Planet(rank) => (solar.planets[rank].sheets, solar.planets[rank].body.half),
        Frame::Space | Frame::Sun | Frame::Station(_) => return 1.0,
    };
    sheets.map_or(1.0, |sheets| {
        let (_, _, block) = sheets.on_ball(eye);
        (sheets.radius() / (f64::from(drawn) * block)) as f32
    })
}

impl Sight {
    /// Where a camera at `eye` is in space at the time of `clock`, the sky of the Earth over the
    /// land anchored at `anchor` (`Solar::view`).
    pub fn new(solar: Arc<Solar>, eye: Vec3, clock: &SolarClock, anchor: IVec2) -> Self {
        let frame = solar.frame_of(eye);
        Self {
            eye,
            frame,
            view: solar.view(eye, clock.time, anchor),
            time: clock.time,
            running: clock.running,
            anchor,
            zoom: zoom_of(&solar, frame, eye),
            solar,
        }
    }

    /// Where the middle of `planet` is, in the map as the camera sees it: at its home from its
    /// own frame.
    pub fn planet(&self, planet: &Planet) -> Vec3 {
        self.view
            .seen(self.eye, self.solar.place(planet, self.time))
    }

    /// Where the middle of the Earth is, in the map as the camera sees it.
    pub fn earth(&self) -> Vec3 {
        self.view.seen(self.eye, self.solar.centre)
    }

    /// The ball of the sun, where it is a body, in the map as the camera sees it: its middle and
    /// its radius.
    pub fn sun_ball(&self) -> Option<Vec4> {
        let sun = self.solar.sun?;
        let place = self.solar.sun_place(self.time)?;
        Some(self.view.seen(self.eye, place).extend(sun.radius))
    }

    /// The way to the sun from `place` in space, in the map as the camera sees it.
    pub fn sun_from(&self, place: Vec3) -> Vec3 {
        self.view.direction(self.solar.sun_way(place, self.time))
    }

    /// The turn from the axes of the map to those of the ground of the planet of rank `rank`, or
    /// of the Earth.
    pub fn to_ground(&self, rank: Option<usize>) -> Quat {
        let turned = match rank {
            Some(rank) => Solar::planet_turn(&self.solar.planets[rank], self.time),
            None => self.solar.earth_turn(self.time),
        };
        turned.inverse() * self.view.turn
    }

    /// The ball of the planet of rank `rank` as it is drawn, its middle and its radius: as large
    /// as the blocks, from over its own sheets (`zoom`).
    pub fn planet_ball(&self, rank: usize) -> Vec4 {
        let planet = &self.solar.planets[rank];
        let home = self.frame == Frame::Planet(rank);
        self.ball(self.planet(planet), planet.body.half, home)
    }

    /// The ball of the Earth, as `planet_ball`.
    pub fn earth_ball(&self) -> Vec4 {
        let home = self.frame == Frame::Earth;
        self.ball(self.earth(), self.solar.earth, home)
    }

    fn ball(&self, middle: Vec3, radius: f32, home: bool) -> Vec4 {
        let zoom = if home { self.zoom } else { 1.0 };
        (self.eye + (middle - self.eye) * zoom).extend(radius * zoom)
    }
}

/// The anchor of the sky (`Solar::view`) of the player's camera at `eye`, `before` the frame and
/// the anchor of the camera drawn the frame before, `player` the player's anchor. On the Earth's
/// ground, that of the land under it; over it, that of the camera before, which keeps the land
/// it climbed from, as the crossing to the open space then does (`Solar::crossing`). Come over
/// it from a planet, which only a portal leads from, that of the land there, which the player
/// takes coming out of the portal (`shared::players::crossing::come_through_portal`); from
/// elsewhere, the player's.
fn sight_anchor(solar: &Solar, eye: Vec3, before: Option<(Frame, IVec2)>, player: IVec2) -> IVec2 {
    if solar.frame_of(eye) != Frame::Earth {
        return player;
    }
    match before {
        _ if eye.y < solar.sky as f32 => Solar::anchor_of(eye.x, eye.z),
        Some((Frame::Earth, anchor)) => anchor,
        Some((Frame::Planet(_), _)) => Solar::anchor_of(eye.x, eye.z),
        _ => player,
    }
}

/// The planets are where they are for the player as it is drawn: aboard, at the time its vehicle
/// is drawn at, and on its own, at the tick its inputs are simulated at.
fn run_the_clock(
    mut clock: ResMut<SolarClock>,
    map: Res<ClientWorldMap>,
    player: Query<&Player, With<CurrentPlayerMarker>>,
    (remote, inputs): (
        Option<Res<RemoteClock>>,
        Option<Res<PlayerTickInputsBuffer>>,
    ),
    (world, still): (Res<ClientTime>, Option<Res<DayStill>>),
    (time, real): (Res<Time>, Res<Time<Real>>),
) {
    let drawn = || remote?.render_tick(real.elapsed_secs_f64());
    let simulated = || {
        let inputs = inputs?;
        Some(inputs.sim_tick(inputs.last_seq)? as f64)
    };
    let aboard = player.single().is_ok_and(|player| player.deck.is_some());
    let tick = if aboard { drawn() } else { simulated() };
    let planets = map.blocks.planet_clock();
    let (now, running) = match tick {
        Some(tick) => (planets.at(tick), planets.is_running()),
        // not in the game yet: the world's clock shows a tick once it is done
        None => (world.0 as f64 + 0.5, !still.is_some_and(|still| still.0)),
    };
    clock.advance(now, running, time.delta_secs_f64());
}

/// Where the camera is in space: from where it was drawn last, then again once it is placed for
/// the frame (`GameSet::Camera`), which may be in another frame of the system.
pub fn sight_system(
    mut sight: ResMut<SolarSight>,
    clock: Res<SolarClock>,
    map: Res<ClientWorldMap>,
    camera: Query<&Transform, (With<Camera3d>, Without<PortalCamera>)>,
    player: Query<&Player, With<CurrentPlayerMarker>>,
) {
    let here = map.blocks.solar().zip(camera.iter().next());
    let player = player
        .single()
        .map_or(IVec2::ZERO, |player| player.sky_anchor);
    let before = sight.0.as_ref().map(|sight| (sight.frame, sight.anchor));
    let here = here.map(|(solar, camera)| {
        let anchor = sight_anchor(solar, camera.translation, before, player);
        Sight::new(solar.clone(), camera.translation, &clock, anchor)
    });
    if here.is_some() || sight.0.is_some() {
        sight.0 = here;
    }
}

/// The ticks the time of day seen from `sight` is behind the clock's: that of the land under its
/// eye on the round Earth, from its ground up and from the open space around it, where it is the
/// hour of the place of the ball under the eye; 0 elsewhere.
pub fn hour_lag_of(sight: &Sight, globes: &Globes) -> i64 {
    match sight.frame {
        Frame::Earth => globes.hour_lag(sight.eye),
        Frame::Space | Frame::Sun | Frame::Station(_) if globes.earth().is_some() => {
            let solar = &sight.solar;
            let from = solar.earth_turn(sight.time).inverse() * (sight.view.at - solar.centre);
            hour_lag_toward(from.as_dvec3().try_normalize().unwrap_or(DVec3::Y))
        }
        Frame::Space | Frame::Sun | Frame::Station(_) | Frame::Planet(_) => 0,
    }
}

/// Finds the time of day where the camera is (`LocalHour`, `hour_lag_of`), or with no solar
/// system, that of the land under the camera.
pub fn local_hour_system(
    sight: Res<SolarSight>,
    map: Res<ClientWorldMap>,
    camera: Query<&Transform, (With<Camera3d>, Without<PortalCamera>)>,
    mut hour: ResMut<LocalHour>,
) {
    let globes = map.blocks.globes();
    let lag = match &sight.0 {
        Some(sight) => hour_lag_of(sight, globes),
        None => camera
            .iter()
            .next()
            .map_or(0, |camera| globes.hour_lag(camera.translation)),
    };
    hour.set_if_neq(LocalHour(lag));
}

pub fn solar_plugin(app: &mut App) {
    app.init_resource::<SolarClock>()
        .init_resource::<SolarSight>()
        .init_resource::<LocalHour>()
        .add_systems(
            PreUpdate,
            (run_the_clock, sight_system, local_hour_system)
                .chain()
                .run_if(in_state(GameState::Game).or_else(in_state(GameState::PreGameLoading))),
        )
        .add_systems(OnExit(GameState::Game), |mut sight: ResMut<SolarSight>| {
            sight.0 = None
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_of_the_planets_goes_smoothly_and_follows_the_worlds() {
        let mut clock = SolarClock::default();
        clock.advance(24_000.0, true, 0.0);
        assert_eq!(clock.time, 24_000.0, "it jumps to a world just joined");
        // 144 frames a second, the world a tick every twentieth of one
        let mut before = clock.time;
        for frame in 1..=1440u64 {
            let world = (24_000 + frame * 20 / 144) as f64;
            clock.advance(world, true, 1.0 / 144.0);
            let step = clock.time - before;
            assert!(step > 0.0 && step < 0.5, "a step of {step} ticks");
            assert!((clock.time - world).abs() < 2.0);
            before = clock.time;
        }
        clock.advance(24_100.0, false, 1.0);
        assert_eq!(clock.time, 24_100.0, "still with the day");
    }

    /// The bug caught: a player come out of a portal from a planet high over the flat Earth
    /// drawing the sky of the land it last left the Earth from, not the one the portal showed,
    /// while who comes down from the open space or climbs keeps its own.
    #[test]
    fn over_the_earth_the_sky_is_that_of_the_land_come_from() {
        let mut solar = shared::world::solar::test_system();
        solar.land = None;
        let high = solar.sky as f32 + 100.0;
        let eye = Vec3::new(3000.0, high, 0.0);
        let (land, player) = (Solar::anchor_of(eye.x, eye.z), IVec2::new(-2, 4));
        assert_ne!(land, player);
        assert_eq!(solar.frame_of(eye), Frame::Earth);
        let anchor = |before| sight_anchor(&solar, eye, before, player);
        // out of a portal from the moon
        assert_eq!(anchor(Some((Frame::Planet(0), IVec2::ZERO))), land);
        // come down from the open space: the Earth the player left by it
        assert_eq!(anchor(Some((Frame::Space, IVec2::ZERO))), player);
        // climbing: the land it climbed from
        assert_eq!(anchor(Some((Frame::Earth, IVec2::ONE))), IVec2::ONE);
        // on the ground, the land under it
        let low = eye.with_y(solar.sky as f32 - 10.0);
        assert_eq!(
            sight_anchor(&solar, low, Some((Frame::Earth, IVec2::ONE)), player),
            land
        );
    }
}
