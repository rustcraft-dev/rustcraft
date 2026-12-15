//! The sun, the stars and the light of a world with a solar system (`SolarSight`), from where
//! the camera is: the sky turned as the Earth's ground is on its ball, the sun hidden by the
//! balls it goes behind, and the light of the night, that of the Earth or of the moon where they
//! are lit. One rule for every frame, read from the angles the balls are seen under, so that
//! nothing jumps at a crossing; on the Earth's ground, the sky of a world without a system.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;
use shared::world::solar::{hidden_share, Around, Frame, Planet};

use super::super::earth_seen;
use super::ball::DUST;
use crate::world::celestial::{sky_rotation, smoothstep, world_sky_tick};
use crate::world::solar::{Sight, SolarSight};
use crate::world::time::{local_clock, ClientTime, LocalHour};
use crate::world::under_veil::{sky_tick, UnderVeil};

/// The angle, seen from the ceiling of the Earth, its ball is under: the light fades by the
/// height of the sun over the limb of a ball as large as that, and the faster the smaller the
/// ball is seen, the sun going behind it sooner, up to `FASTEST`.
const LARGE: f32 = 0.535;
const FASTEST: f32 = 3.;
/// How bright the light of the sky is in space, against the Earth's day, by day and by night: what
/// is turned from the sun there is dark, then near black.
const SPACE_DAY: f32 = 0.6;
const SPACE_NIGHT: f32 = 0.2;
/// How bright the dust of a planet by day is on screen, with the physical sky and without it.
const PHYSICAL_DUST: f32 = 0.9;
const PLAIN_DUST: f32 = 0.55;

/// The sky of the camera in the solar system; none in a world without one, whose sky is told by
/// the clock alone.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct SolarSky(pub Option<Sky>);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky {
    /// How the directions of space are turned in the map.
    pub turn: Quat,
    /// Toward the sun.
    pub sun: Vec3,
    /// How high the sun is over what hides it, as the sine of its height over a horizon: the
    /// ground's on the Earth, the limb of the ball it is nearest to in space and on a planet.
    pub height: f32,
    /// From 0 on the ground of the Earth, under its air, to 1 in the open space and on the
    /// planets.
    pub open: f32,
    /// Where the light of the night comes from, and how bright it is against the moonlight of a
    /// world without a system.
    pub night: Vec3,
    pub night_light: f32,
    /// The dust in the air around the camera, from 0 to 1, and the way up there.
    pub dust: f32,
    pub up: Vec3,
    /// The ball of the planet whose frame the camera is in, its radius in `w`; none, 0.
    pub ground: Vec4,
    /// How the square of the sun is turned around the camera, the sun at its `Z`, and how the
    /// stars are: with it, unless the sun is a body, which goes among them.
    pub face: Quat,
    pub stars: Quat,
    /// The ball of the sun where it is a body, its radius in `w`, and 0 where it is none; and how
    /// bright its light is, against that on the Earth.
    pub ball: Vec4,
    pub power: f32,
}

impl Sky {
    /// How much of the ambient light of the sky there is, against a sky by day.
    pub fn ambient(&self) -> f32 {
        let day = smoothstep(-0.1, 0.2, self.height);
        1f32.lerp(SPACE_NIGHT.lerp(SPACE_DAY, day), self.open)
    }

    /// The lowest the light of the sun comes from: never from under the ground of the Earth.
    pub fn lowest_light(&self, on_the_ground: f32) -> f32 {
        on_the_ground.lerp(-1., self.open)
    }

    /// How much of the light of the day there is, 1 with the sun well up.
    pub fn day(&self) -> f32 {
        smoothstep(-0.1, 0.1, self.height)
    }

    /// How much of the sky the dust around the camera hides, lit by the day: none at night.
    pub fn dusty(&self) -> f32 {
        self.dust * self.day()
    }

    /// The light of the dust on screen, with the physical sky or without it, in linear RGB:
    /// redder while the sun is low.
    pub fn dust_light(&self, physical_sky: bool) -> Vec3 {
        let bright = if physical_sky {
            PHYSICAL_DUST
        } else {
            PLAIN_DUST
        };
        let low = Vec3::new(0.75, 0.5, 0.42);
        DUST * bright * low.lerp(Vec3::ONE, smoothstep(0., 0.35, self.height))
    }
}

/// A ball of the system as the camera sees it: the way to its middle, and the angle its disc is
/// under, from its middle to its limb.
#[derive(Clone, Copy, Debug)]
struct Disc {
    toward: Vec3,
    angle: f32,
}

impl Disc {
    fn new(eye: Vec3, middle: Vec3, radius: f32) -> Self {
        let to = middle - eye;
        Self {
            toward: to.normalize_or(Vec3::NEG_Y),
            angle: (radius / to.length().max(1.)).min(1.).asin(),
        }
    }

    /// How high `way` is over its limb, as `Sky::height`.
    fn height(&self, way: Vec3) -> f32 {
        let over = self.toward.dot(way).clamp(-1., 1.).acos() - self.angle;
        let faster = (LARGE / self.angle.max(1e-3)).clamp(1., FASTEST);
        (over * faster).clamp(-FRAC_PI_2, FRAC_PI_2).sin()
    }

    /// `height` of a sun whose disc is under the angle `sun`: a ball that hides a part of it only
    /// takes that part of the day.
    fn height_of_the_sun(&self, way: Vec3, sun: f32) -> f32 {
        let most = hidden_share(sun, self.angle, 0.);
        1f32.lerp(self.height(way), most)
    }
}

/// The disc of `planet` from the camera of `sight`.
fn planet_disc(sight: &Sight, planet: &Planet) -> Disc {
    Disc::new(sight.eye, sight.planet(planet), planet.body.half)
}

/// What is seen toward a way: the sun, its disc under that angle and as far as that, or the
/// planet of that rank.
#[derive(Clone, Copy)]
enum Seen {
    Sun { angle: f32, far: f32 },
    Planet(usize),
}

/// How high `what`, toward `way`, is over what hides it from the camera: over the horizon of the
/// ground on the Earth, as the sine of its height.
fn height_over(sight: &Sight, way: Vec3, open: f32, what: Seen) -> f32 {
    let over = |middle: Vec3, radius: f32| {
        let disc = Disc::new(sight.eye, middle, radius);
        match what {
            Seen::Sun { far, .. } if sight.eye.distance(middle) > far => 1.,
            Seen::Sun { angle, .. } => disc.height_of_the_sun(way, angle),
            Seen::Planet(_) => disc.height(way),
        }
    };
    let solar = &sight.solar;
    let earth = if sight.frame == Frame::Earth {
        // the horizon sinks from the camera's horizontal to the limb of the ball
        let dip = FRAC_PI_2 - earth_seen(sight).asin();
        if open <= 0. {
            way.y
        } else {
            (way.y.clamp(-1., 1.).asin() + dip * open)
                .clamp(-FRAC_PI_2, FRAC_PI_2)
                .sin()
        }
    } else {
        over(sight.earth(), solar.earth)
    };
    let planets = solar.planets.iter().enumerate();
    planets
        .filter(|(rank, _)| open > 0. && !matches!(what, Seen::Planet(seen) if seen == *rank))
        .map(|(_, planet)| 1f32.lerp(over(sight.planet(planet), planet.body.half), open))
        .fold(earth, f32::min)
}

/// How much of the disc of a ball toward `way` is lit, the sun being toward `sun`.
fn lit_share(way: Vec3, sun: Vec3) -> f32 {
    (1. - way.dot(sun)) * 0.5
}

/// The sky from the camera of `sight`, the sky of the ground at the world clock `tick`, which a
/// veil holds at noon.
pub fn sky_of(sight: &Sight, tick: u64) -> Sky {
    let solar = &sight.solar;
    let open = match sight.frame {
        Frame::Earth => solar.wrapping(sight.eye.y),
        _ => 1.,
    };
    // as the sky is turned over the ground of the Earth
    let turn = sight.view.turn.inverse();
    let face = turn * solar.earth_turn(sight.time) * sky_rotation(tick);
    let ball = sight.sun_ball();
    // from the ground the sun is where its clock has it, and from space where its ball is
    let (sun, seen) = match ball {
        Some(ball) => {
            let to = ball.truncate() - sight.eye;
            let far = to.length();
            let way = (face * Vec3::Z).lerp(to / far, open).normalize();
            let angle = (ball.w / far).min(1.).asin();
            (way, Seen::Sun { angle, far })
        }
        None => {
            // a point, as far as the stars
            let seen = Seen::Sun {
                angle: 0.,
                far: f32::INFINITY,
            };
            (face * Vec3::Z, seen)
        }
    };
    let face = Quat::from_rotation_arc(face * Vec3::Z, sun) * face;
    let height = height_over(sight, sun, open, seen);
    // the light of the night: the nearest planet to the Earth, then the Earth from elsewhere
    let mut lights = Vec::with_capacity(2);
    let moons = (0..solar.planets.len())
        .filter(|rank| solar.sun.is_none() || solar.planets[*rank].around == Around::Earth);
    let moon = moons.min_by(|a, b| {
        let far = |rank: &usize| solar.planets[*rank].orbit.radius;
        far(a).total_cmp(&far(b))
    });
    if let Some(rank) = moon.filter(|rank| sight.frame != Frame::Planet(*rank)) {
        let way = planet_disc(sight, &solar.planets[rank]).toward;
        let over = height_over(sight, way, open, Seen::Planet(rank));
        // as bright as from the Earth, less from farther, and none near it, where it is ground
        let moon = &solar.planets[rank];
        let far = sight.eye.distance(sight.planet(moon));
        let near =
            (moon.orbit.radius / far).min(1.) * smoothstep(moon.domain(), 4. * moon.domain(), far);
        lights.push((way, smoothstep(0., 0.25, over) * lit_share(way, sun) * near));
    }
    if open > 0. {
        let disc = Disc::new(sight.eye, sight.earth(), solar.earth);
        let over = solar
            .planet(sight.frame)
            .map_or(1., |planet| planet_disc(sight, planet).height(disc.toward));
        let wide = (disc.angle / 0.25).min(1.);
        let up = smoothstep(0., 0.25, over);
        lights.push((disc.toward, up * lit_share(disc.toward, sun) * wide * open));
    }
    let power: f32 = lights.iter().map(|(_, light)| light).sum();
    let way: Vec3 = lights.iter().map(|(way, light)| *way * *light).sum();
    // on the ground, what the moon does not light is as the nights of a world without one
    let else_where = -sun * (1. - open) * (1. - power.min(1.));
    let planet = solar.planet(sight.frame);
    let up = match planet {
        // (down is the same everywhere on its sheets)
        Some(planet) if planet.sheets.is_some() => Vec3::Y,
        Some(planet) => (sight.eye - planet.body.middle()).normalize_or(Vec3::Y),
        None => Vec3::Y,
    };
    let air = planet.map_or(0., |planet| planet.air_at(sight.eye));
    Sky {
        turn,
        sun,
        height,
        open,
        night: (way + else_where).normalize_or(-sun),
        night_light: 1f32.lerp(power.min(1.), open),
        dust: 1. - (-8. * air).exp(),
        up,
        ground: match sight.frame {
            Frame::Planet(rank) => sight.planet_ball(rank),
            _ => Vec4::ZERO,
        },
        face,
        stars: if ball.is_some() { turn } else { face },
        ball: ball.map_or(Vec4::ZERO, |ball| {
            let far = ball.truncate().distance(sight.eye);
            (sight.eye + sun * far).extend(ball.w)
        }),
        power: 1f32.lerp(solar.sun_power(sight.view.at, sight.time), open),
    }
}

/// Finds the sky of the camera, after it was put where it draws from.
pub fn solar_sky_system(
    sight: Option<Res<SolarSight>>,
    time: Option<Res<ClientTime>>,
    (under_veil, local): (Option<Res<UnderVeil>>, Option<Res<LocalHour>>),
    mut sky: ResMut<SolarSky>,
) {
    let now = sight.zip(time).and_then(|(sight, time)| {
        // the hour of where the camera is, held at noon under a veil, from the clock's sky
        let local = local.as_deref();
        let tick = sky_tick(local_clock(time.0, local), under_veil.as_deref());
        Some(sky_of(sight.0.as_ref()?, world_sky_tick(tick, local)))
    });
    sky.set_if_neq(SolarSky(now));
}
