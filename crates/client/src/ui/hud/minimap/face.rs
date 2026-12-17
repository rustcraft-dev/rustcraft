//! What the minimap shows (`docs/rfcs/solar-system.md`): the plan of the land from above, the
//! ball of a small world or of the Earth seen from far over it (`paint_globe`), or the radar of
//! the open space, the bodies around the player as they lie from their view (`paint_radar`). It
//! follows where the player is, and the zoom keys go from one to the next past the farthest plan,
//! until the player comes to another place.

use bevy::prelude::*;
use shared::players::ViewMode;
use shared::vehicles::flight::Lock;
use shared::world::solar::{sky_axis, Frame};
use shared::world::SEA_LEVEL;

use super::compose::{MAP_SIZE, UNLOADED};
use super::{MinimapImage, ZOOMS};
use crate::camera::CameraController;
use crate::player::CurrentPlayerMarker;
use crate::ui::hud::flight::body_of;
use crate::vehicles::pilot::Pilot;
use crate::world::celestial::smoothstep;
use crate::world::solar::{Sight, SolarSight};
use crate::world::vault_look::solar::bake::{texel_of, Ground};
use crate::world::vault_look::solar::ball::BallBakes;

/// The kinds of faces, in the order the zoom keys go through them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Plan,
    Globe,
    Radar,
}

/// The radius of the ball and of the radar on the map, in px.
const BALL: f32 = 54.0;
const DIAL: f32 = 58.0;
/// The distance the dial of the radar goes to, and the one under which it tells none apart, in
/// blocks: between them, as far as their logarithm.
const FARTHEST: f32 = 45_000.0;
const NEAREST: f32 = 250.0;
/// The rings of the radar, in blocks.
const RINGS: [f32; 3] = [1_000.0, 5_000.0, 20_000.0];
/// How high over its ground a world of sheets is seen as a ball, in blocks.
const PLAN_UNDER: f32 = 260.0;
/// How many of their radii from a body its ball is shown rather than the radar.
const NEAR_A_BODY: f32 = 2.2;

/// The three ways of a face around the player, in the map: the right and the top of the picture,
/// and the way to the eye that looks at it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Axes {
    pub right: Vec3,
    pub top: Vec3,
    pub out: Vec3,
}

impl Default for Axes {
    fn default() -> Self {
        Self {
            right: Vec3::X,
            top: Vec3::NEG_Z,
            out: Vec3::Y,
        }
    }
}

impl Axes {
    /// Those of a map laid with the north at its top, on ground whose up is `out`.
    pub fn north_up(out: Vec3) -> Self {
        let across = |way: Vec3| (way - out * way.dot(out)).try_normalize();
        let top = across(Vec3::NEG_Z)
            .filter(|_| out.z.abs() < 0.999)
            .or_else(|| across(Vec3::Y))
            .unwrap_or(Vec3::NEG_Z);
        Self {
            right: top.cross(out),
            top,
            out,
        }
    }

    /// `way` along them.
    pub fn of(&self, way: Vec3) -> Vec3 {
        Vec3::new(way.dot(self.right), way.dot(self.top), way.dot(self.out))
    }
}

/// What the minimap shows now.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct MinimapFace {
    pub kind: Kind,
    pub axes: Axes,
    /// The body whose ball is shown, or whose name the radar tells.
    pub body: Option<Lock>,
    /// The frame of the player, and what it is shown there on its own.
    home: Option<(Frame, Kind)>,
    /// The kind the keys chose, until the player comes to another place.
    chosen: Option<Kind>,
    /// Where the ball is, in the map: its middle and its radius.
    ball: Vec4,
    eye: Vec3,
}

impl MinimapFace {
    /// Goes to the next face past the plan, nearer or farther: whether it was on one.
    pub fn zoom(&mut self, image: &mut MinimapImage, farther: bool) {
        let balls = self.home.is_some();
        let next = match (self.kind, farther) {
            (Kind::Plan, true) if image.zoom + 1 == ZOOMS.len() && balls => Kind::Globe,
            (Kind::Plan, true) => {
                image.zoom = (image.zoom + 1).min(ZOOMS.len() - 1);
                return;
            }
            (Kind::Plan, false) => {
                image.zoom = image.zoom.saturating_sub(1);
                return;
            }
            (Kind::Globe, true) | (Kind::Radar, true) => Kind::Radar,
            (Kind::Radar, false) => Kind::Globe,
            (Kind::Globe, false) => {
                // no land to lay flat out there
                if !self.has_a_plan() {
                    return;
                }
                image.zoom = ZOOMS.len() - 1;
                Kind::Plan
            }
        };
        self.chosen = Some(next);
        self.kind = next;
    }

    /// The land the plan lays flat, by its number in the memory of the maps (`memory`): the
    /// Earth's first, then that of each planet. None where the player is over none, or too high
    /// for its chunks to show it.
    pub fn land(&self) -> Option<u32> {
        match self.home {
            None | Some((Frame::Earth, Kind::Plan)) => Some(0),
            Some((Frame::Planet(rank), Kind::Plan)) => Some(1 + rank as u32),
            _ => None,
        }
    }

    fn has_a_plan(&self) -> bool {
        !matches!(
            self.home,
            Some((Frame::Space | Frame::Sun | Frame::Station(_), _))
        )
    }

    /// The angle of a look along `look` on the picture, clockwise from its top.
    pub fn heading(&self, look: Vec3) -> f32 {
        match self.kind {
            Kind::Radar => 0.0,
            _ => {
                let look = self.axes.of(look);
                look.x.atan2(look.y)
            }
        }
    }

    /// Where `at`, a point of the map, falls from the middle of the picture, in px, or none on the
    /// far side of the ball.
    pub fn place(&self, at: Vec3) -> Option<Vec2> {
        match self.kind {
            Kind::Plan => None,
            Kind::Globe => {
                let way = self
                    .axes
                    .of((at - self.ball.truncate()).normalize_or_zero());
                (way.z > 0.0).then_some(Vec2::new(way.x, -way.y) * BALL)
            }
            Kind::Radar => Some(self.on_the_dial(at).0),
        }
    }

    /// Where `at` is on the radar, and its foot on the plane of the view.
    fn on_the_dial(&self, at: Vec3) -> (Vec2, Vec2) {
        let to = self.axes.of(at - self.eye);
        let far = to.length().max(1.0);
        let foot = Vec2::new(to.x, -to.y) / far * dial(far);
        (foot - Vec2::Y * (to.z / far * 13.0), foot)
    }
}

/// How far from the middle of the radar what is `far` is, in px.
fn dial(far: f32) -> f32 {
    DIAL * ((1.0 + far / NEAREST).ln() / (1.0 + FARTHEST / NEAREST).ln()).min(1.0)
}

/// The face the minimap shows on its own from `sight`.
fn kind_at(sight: &Sight) -> Kind {
    let solar = &sight.solar;
    let near = |middle: Vec3, radius: f32| middle.distance(sight.eye) < NEAR_A_BODY * radius;
    match sight.frame {
        Frame::Earth if sight.eye.y < solar.sky as f32 + PLAN_UNDER => Kind::Plan,
        Frame::Earth => Kind::Globe,
        Frame::Planet(rank) => match solar.planets[rank].sheets {
            Some(sheets) if sight.eye.y < sheets.sea as f32 + PLAN_UNDER => Kind::Plan,
            _ => Kind::Globe,
        },
        Frame::Space if near(sight.earth(), solar.earth) => Kind::Globe,
        _ => Kind::Radar,
    }
}

/// The way up from the ground of the ball under the camera of `sight`: that of its land where it
/// is laid flat.
fn up_at(sight: &Sight, ball: Vec4) -> Vec3 {
    let flat = match sight.frame {
        Frame::Earth => true,
        Frame::Planet(rank) => sight.solar.planets[rank].sheets.is_some(),
        _ => false,
    };
    if flat {
        Vec3::Y
    } else {
        (sight.eye - ball.truncate()).normalize_or(Vec3::Y)
    }
}

/// The ball of the body `lock` from `sight`.
pub fn ball_of(sight: &Sight, lock: Lock) -> Option<Vec4> {
    match lock {
        Lock::Earth => Some(sight.earth().extend(sight.solar.earth)),
        Lock::Sun => sight.sun_ball(),
        Lock::Planet(rank) => {
            let planet = sight.solar.planets.get(usize::from(rank))?;
            Some(sight.planet(planet).extend(planet.body.half))
        }
        // a point, from the middle of its alcove
        Lock::Station(rank) => {
            let station = sight.solar.stations.get(usize::from(rank))?;
            let place = sight.solar.station_place(station, sight.time);
            Some(sight.view.seen(sight.eye, place).extend(0.0))
        }
        Lock::Vehicle(_) => None,
    }
}

/// Every body of the system of `sight`, with its ball.
pub fn bodies(sight: &Sight) -> impl Iterator<Item = (Lock, Vec4)> + '_ {
    let planets = (0..sight.solar.planets.len()).map(|rank| Lock::Planet(rank as u8));
    [Lock::Sun, Lock::Earth]
        .into_iter()
        .chain(planets)
        .filter_map(|lock| Some((lock, ball_of(sight, lock)?)))
}

/// The body whose ground is the nearest to the camera of `sight`.
fn nearest(sight: &Sight) -> Option<Lock> {
    let far = |ball: &Vec4| ball.truncate().distance(sight.eye) - ball.w;
    bodies(sight)
        .min_by(|(_, a), (_, b)| far(a).total_cmp(&far(b)))
        .map(|(lock, _)| lock)
}

/// Chooses what the minimap shows from where the player is and how it looks.
pub fn choose_the_face(
    sight: Option<Res<SolarSight>>,
    pilot: Option<Res<Pilot>>,
    camera: Query<&GlobalTransform, With<CameraController>>,
    view_mode: Option<Res<ViewMode>>,
    player: Query<&Transform, With<CurrentPlayerMarker>>,
    mut face: ResMut<MinimapFace>,
) {
    let Some(sight) = sight.as_ref().and_then(|sight| sight.0.as_ref()) else {
        face.set_if_neq(MinimapFace::default());
        return;
    };
    let mut now = *face;
    let home = (sight.frame, kind_at(sight));
    if now.home != Some(home) {
        now.home = Some(home);
        now.chosen = None;
    }
    now.kind = now.chosen.unwrap_or(home.1);
    if now.kind == Kind::Plan && !now.has_a_plan() {
        now.kind = Kind::Globe;
    }
    now.eye = player
        .single()
        .map_or(sight.eye, |player| player.translation);
    let lock = pilot.and_then(|pilot| pilot.lock);
    now.body = match now.kind {
        Kind::Radar => lock.or_else(|| nearest(sight)),
        _ => Some(match sight.frame {
            Frame::Space | Frame::Sun | Frame::Station(_) => nearest(sight).unwrap_or(Lock::Earth),
            frame => body_of(frame),
        }),
    };
    now.ball = now
        .body
        .and_then(|body| ball_of(sight, body))
        .unwrap_or(Vec4::ZERO);
    now.axes = match now.kind {
        Kind::Plan => Axes::default(),
        Kind::Globe => Axes::north_up(up_at(sight, now.ball)),
        Kind::Radar => camera.single().map_or(now.axes, |camera| {
            let view = view_mode.as_deref().copied().unwrap_or_default();
            let ahead = view.look_direction(*camera.forward());
            let right = ahead.cross(*camera.up()).normalize_or(*camera.right());
            Axes {
                right,
                top: ahead,
                out: right.cross(ahead),
            }
        }),
    };
    face.set_if_neq(now);
}

/// The way from the middle of the ball of `face` to its points in the axes of its ground: the
/// turn of the picture.
pub fn to_ground(sight: &Sight, axes: &Axes, body: Lock) -> Mat3 {
    let turn = match body {
        Lock::Planet(rank) => sight.to_ground(Some(usize::from(rank))),
        Lock::Earth => sight.to_ground(None),
        _ => sight.view.turn,
    };
    Mat3::from_cols(turn * axes.right, turn * axes.top, turn * axes.out)
}

/// The latitude and the longitude of the point of a ball toward `way`, in the axes of its ground,
/// in degrees: north is the top of its plan, and the longitude 0 goes through the top of its home.
pub fn latitude_longitude(way: Vec3) -> (f32, f32) {
    (
        (-way.z).clamp(-1.0, 1.0).asin().to_degrees(),
        way.x.atan2(way.y).to_degrees(),
    )
}

/// The way of the point at that latitude and longitude, in degrees (`latitude_longitude`).
#[cfg(test)]
fn way_of(latitude: f32, longitude: f32) -> Vec3 {
    let (sin, cos) = latitude.to_radians().sin_cos();
    let (aside, up) = longitude.to_radians().sin_cos();
    Vec3::new(aside * cos, up * cos, -sin)
}

/// The colour of the ground of a ball toward a way in its axes, linear.
pub struct Grounds<'a> {
    side: usize,
    ground: Option<&'a [Ground]>,
    plain: Vec3,
}

impl<'a> Grounds<'a> {
    pub fn of(bakes: &'a BallBakes, body: Lock) -> Self {
        let (side, ground) = match body {
            Lock::Earth => bakes.earth_ground(),
            Lock::Planet(rank) => bakes.planet_ground(usize::from(rank)),
            _ => None,
        }
        .map_or((1, None), |(side, ground)| (side, Some(ground)));
        Self {
            side,
            ground,
            plain: if body == Lock::Sun {
                Vec3::new(1.0, 0.45, 0.08)
            } else {
                Vec3::new(0.02, 0.08, 0.18)
            },
        }
    }

    pub fn at(&self, way: Vec3) -> Vec3 {
        self.ground
            .map_or(self.plain, |ground| ground[texel_of(self.side, way)].color)
    }
}

/// A picture of `size` px, RGBA in sRGB.
pub struct Canvas<'a> {
    pub size: UVec2,
    pub pixels: &'a mut [u8],
}

impl Canvas<'_> {
    pub fn fill(&mut self, color: [u8; 3]) {
        for pixel in self.pixels.as_chunks_mut::<4>().0 {
            *pixel = [color[0], color[1], color[2], 255];
        }
    }

    /// Lays `color` over the pixel at `at`, `share` of it.
    pub fn lay(&mut self, at: IVec2, color: [u8; 3], share: f32) {
        if at.cmplt(IVec2::ZERO).any() || at.cmpge(self.size.as_ivec2()).any() {
            return;
        }
        let index = (at.y as u32 * self.size.x + at.x as u32) as usize * 4;
        for (channel, color) in self.pixels[index..index + 3].iter_mut().zip(color) {
            let mixed = f32::from(*channel).lerp(f32::from(color), share.clamp(0.0, 1.0));
            *channel = mixed.round() as u8;
        }
    }

    /// A line from `a` to `b`, a pixel of it drawn every `step`.
    pub fn line(&mut self, a: Vec2, b: Vec2, step: f32, color: [u8; 3], share: f32) {
        let long = a.distance(b);
        let mut at = 0.0;
        while at <= long {
            let point = a.lerp(b, at / long.max(1e-3));
            self.lay(point.floor().as_ivec2(), color, share);
            at += step;
        }
    }

    /// The pixels of the disc of `radius` around `middle`, with where each is from it, in radii.
    pub fn disc(&self, middle: Vec2, radius: f32) -> impl Iterator<Item = (IVec2, Vec2)> + use<> {
        let size = self.size.as_vec2();
        let low = (middle - radius).floor().clamp(Vec2::ZERO, size).as_ivec2();
        let high = (middle + radius).ceil().clamp(Vec2::ZERO, size).as_ivec2();
        (low.y..high.y)
            .flat_map(move |y| (low.x..high.x).map(move |x| IVec2::new(x, y)))
            .filter_map(move |at| {
                let from = (at.as_vec2() + 0.5 - middle) / radius;
                (from.length_squared() <= 1.0).then_some((at, from))
            })
    }

    pub fn ring(&mut self, middle: Vec2, radius: f32, color: [u8; 3], share: f32) {
        let count = (radius * 6.5).ceil().max(8.0);
        for index in 0..count as i32 {
            let turn = index as f32 / count * std::f32::consts::TAU;
            let at = middle + Vec2::from_angle(turn) * radius;
            self.lay(at.floor().as_ivec2(), color, share);
        }
    }

    /// A ball of `radius` px, its ground turned as `turn` (`to_ground`), its sun toward `sun` in
    /// the axes of the picture; one of fire has none.
    pub fn ball(
        &mut self,
        middle: Vec2,
        radius: f32,
        grounds: &Grounds,
        turn: Mat3,
        sun: Option<Vec3>,
    ) {
        let disc: Vec<_> = self.disc(middle, radius).collect();
        for (at, from) in disc {
            let out = Vec3::new(
                from.x,
                -from.y,
                (1.0 - from.length_squared()).max(0.0).sqrt(),
            );
            let light = sun.map_or(1.0, |sun| {
                0.1 + 0.95 * smoothstep(-0.08, 0.35, sun.dot(out))
            });
            let rim = 0.65 + 0.35 * out.z.sqrt();
            let color = grounds.at(turn * out) * light * rim;
            let [r, g, b, _] = Color::linear_rgb(color.x, color.y, color.z)
                .to_srgba()
                .to_u8_array();
            self.lay(at, [r, g, b], 1.0);
        }
    }
}

/// Where the sun is from the ball of `body`, in `axes`.
pub fn sun_of(sight: &Sight, axes: &Axes, body: Lock) -> Option<Vec3> {
    let place = match body {
        Lock::Earth => sight.solar.centre,
        Lock::Planet(rank) => {
            let planet = sight.solar.planets.get(usize::from(rank))?;
            sight.solar.place(planet, sight.time)
        }
        _ => return None,
    };
    Some(axes.of(sight.sun_from(place)))
}

/// The colours of the lines of the radar, and of the limb of the balls.
const LINES: [u8; 3] = [0x5A, 0x6E, 0x8C];
const FIRE: [u8; 3] = [0xFF, 0x8A, 0x2A];
const LOCKED: [u8; 3] = [0xFF, 0xD9, 0x5A];

/// Draws the ball of the face on the minimap.
pub fn paint_globe(face: &MinimapFace, sight: &Sight, bakes: &BallBakes, pixels: &mut [u8]) {
    let mut canvas = Canvas {
        size: UVec2::splat(MAP_SIZE),
        pixels,
    };
    canvas.fill(UNLOADED);
    paint_stars(&mut canvas);
    let Some(body) = face.body else {
        return;
    };
    let middle = Vec2::splat(MAP_SIZE as f32 / 2.0);
    let turn = to_ground(sight, &face.axes, body);
    let sun = sun_of(sight, &face.axes, body);
    canvas.ring(middle, BALL + 1.0, LINES, 0.7);
    canvas.ball(middle, BALL, &Grounds::of(bakes, body), turn, sun);
    // its equator and its poles, where the sky turns around
    let pole = turn.transpose() * sky_axis();
    for pole in [pole, -pole] {
        if pole.z > 0.0 {
            let at = middle + Vec2::new(pole.x, -pole.y) * BALL;
            canvas.ring(at, 2.0, [0xFF; 3], 0.35);
        }
    }
}

/// A few stars, the same everywhere.
pub fn paint_stars(canvas: &mut Canvas) {
    let size = canvas.size;
    for index in 0..size.x * size.y / 420 {
        let draw = index.wrapping_mul(2_654_435_761).rotate_left(7) ^ 0x9E37;
        let at = UVec2::new(draw % size.x, (draw / size.x) % size.y);
        let bright = 60 + (draw >> 24) as u8 % 90;
        canvas.lay(at.as_ivec2(), [bright, bright, bright + 20], 0.8);
    }
}

/// How large a body is drawn on the radar, in px.
fn dot_radius(radius: f32) -> f32 {
    (1.0 + 3.6 * (radius / 100.0).log10()).clamp(2.0, 6.5)
}

/// Draws the radar of the face on the minimap: the rings of the distances, the bodies at theirs,
/// each over its foot on the plane of the view, and what is locked framed.
pub fn paint_radar(
    face: &MinimapFace,
    sight: &Sight,
    bakes: &BallBakes,
    going: Option<Vec3>,
    pixels: &mut [u8],
) {
    let mut canvas = Canvas {
        size: UVec2::splat(MAP_SIZE),
        pixels,
    };
    canvas.fill(UNLOADED);
    let middle = Vec2::splat(MAP_SIZE as f32 / 2.0);
    for far in RINGS {
        canvas.ring(middle, dial(far), LINES, 0.35);
    }
    canvas.ring(middle, DIAL, LINES, 0.8);
    for way in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
        canvas.line(middle + way * 6.0, middle + way * DIAL, 3.0, LINES, 0.3);
    }
    // where the ship goes
    if let Some(going) = going.map(|going| face.axes.of(going)) {
        let way = Vec2::new(going.x, -going.y) * 26.0;
        canvas.line(middle, middle + way, 2.0, LOCKED, 0.9);
    }
    let mut seen: Vec<_> = bodies(sight).collect();
    seen.sort_by(|(_, a), (_, b)| {
        let far = |ball: &Vec4| ball.truncate().distance(sight.eye);
        far(b).total_cmp(&far(a))
    });
    for (lock, ball) in seen {
        let (at, foot) = face.on_the_dial(ball.truncate());
        let (at, foot) = (middle + at, middle + foot);
        let radius = dot_radius(ball.w);
        canvas.line(foot, at, 1.0, LINES, 0.9);
        canvas.ring(foot, 1.0, LINES, 0.9);
        let turn = to_ground(sight, &face.axes, lock);
        let sun = sun_of(sight, &face.axes, lock);
        canvas.ball(at, radius, &Grounds::of(bakes, lock), turn, sun);
        if lock == Lock::Sun {
            canvas.ring(at, radius + 1.0, FIRE, 0.6);
        }
        if face.body == Some(lock) {
            canvas.ring(at, radius + 2.5, LOCKED, 0.9);
        }
    }
}

/// How high over its ground the camera of `sight` is: over the sea where the land lies flat.
pub fn altitude(sight: &Sight, ball: Vec4) -> f32 {
    match sight.frame {
        Frame::Earth => sight.eye.y - SEA_LEVEL as f32,
        Frame::Planet(rank) => match sight.solar.planets[rank].sheets {
            Some(sheets) => sight.eye.y - sheets.sea as f32,
            None => ball.truncate().distance(sight.eye) - ball.w,
        },
        _ => ball.truncate().distance(sight.eye) - ball.w,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bug caught: a globe whose east is on its left, or turned from the plan of the same
    /// place.
    #[test]
    fn a_globe_is_turned_as_the_plan_of_the_place_under_the_player() {
        let plan = Axes::default();
        let globe = Axes::north_up(Vec3::Y);
        assert!(globe.right.distance(plan.right) < 1e-6);
        assert!(globe.top.distance(plan.top) < 1e-6);
        for out in [Vec3::X, Vec3::NEG_Y, Vec3::new(0.3, -0.5, 0.8), Vec3::Z] {
            let axes = Axes::north_up(out.normalize());
            for (a, b) in [(axes.right, axes.top), (axes.top, axes.out)] {
                assert!(a.dot(b).abs() < 1e-5 && (a.length() - 1.0).abs() < 1e-5);
            }
            assert!(axes.right.cross(axes.top).distance(axes.out) < 1e-5);
        }
    }

    #[test]
    fn a_place_of_a_ball_is_where_its_latitude_and_its_longitude_say() {
        for latitude in [-80.0, -20.0, 0.0, 45.0] {
            for longitude in [-170.0, -35.0, 0.0, 90.0] {
                let (lat, long) = latitude_longitude(way_of(latitude, longitude));
                assert!((lat - latitude).abs() < 1e-2 && (long - longitude).abs() < 1e-2);
            }
        }
    }

    /// The bug caught: a body behind the ship shown ahead, or a far one nearer than a near one.
    #[test]
    fn the_radar_puts_what_is_ahead_at_its_top_and_the_farther_the_nearer_its_edge() {
        let face = MinimapFace {
            kind: Kind::Radar,
            axes: Axes {
                right: Vec3::X,
                top: Vec3::NEG_Z,
                out: Vec3::Y,
            },
            ..default()
        };
        let at = |way: Vec3| face.place(way).unwrap();
        assert!(at(Vec3::NEG_Z * 4000.0).y < -10.0, "ahead");
        assert!(at(Vec3::X * 4000.0).x > 10.0, "on the right");
        let mut last = 0.0;
        for far in [300.0, 1000.0, 5000.0, 20_000.0] {
            let out = at(Vec3::X * far).length();
            assert!(out > last && out <= MAP_SIZE as f32 / 2.0, "{far}");
            last = out;
        }
    }
}
