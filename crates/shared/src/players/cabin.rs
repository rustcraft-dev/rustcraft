//! The cabin of the thread (`docs/rfcs/orbital-stations.md`, 11, L9): a right click on a linked
//! anchor (`world::solar::station::thread`) takes the player, and the players standing by it,
//! along the thread to the anchor at its other end (`Footwork::cabin`). The cabin climbs the
//! three legs of `Solar::thread_path_between`, each in its frame: the crossings of the frames
//! (`crossing::cross_frames`) take it from one to the next as they take any traveller, with its
//! view, and the ride goes on along the leg of the frame it came into. At its end it sets its
//! rider down standing on the far anchor, unhurt, once the chunks there are in; midway nothing
//! lets it go.
//!
//! The ride is part of the movement, which the client predicts and replays: where the cabin is
//! along its path (`Cabin::along`) moves by a speed that only depends on that place
//! (`Route::speed`), and its path is a pure function of the time of the input
//! (`PlayerFrameInput::sim_tick`) and of the anchors it left from, known to both sides. It
//! neither falls nor collides, so it needs no terrain until it sets its rider down.

use bevy::math::{IVec3, Mat3, Quat, Vec3};
use bevy::shape::Aabb3d;
use serde::{Deserialize, Serialize};

use super::{
    movement::{MovementOutcome, MAX_FRAME_DELTA_MS},
    Player,
};
use crate::gravity::Gravity;
use crate::messages::PlayerFrameInput;
use crate::world::solar::station::thread::{End, ThreadLeg, ThreadRefusal};
use crate::world::solar::{Frame, Solar};
use crate::world::{world_position_to_chunk_position, ChunkMap};

/// The fastest a cabin goes, in blocks per second (of the frame it goes through).
pub const CABIN_SPEED: f32 = 60.0;
/// How fast it speeds up and slows down, in blocks/s².
pub const CABIN_ACCEL: f32 = 20.0;
/// How fast it goes where it changes frames, in blocks/s: the chunks of the frame it comes into
/// have the time to come.
pub const CABIN_SLOW: f32 = 15.0;
/// The slowest it goes, as it leaves and as it comes, in blocks/s.
const CRAWL: f32 = 2.0;
/// How many players a cabin takes: its seats.
pub const MAX_RIDERS: u8 = 5;
/// How far from the middle of the cabin, which the cable runs through, the rider of each seat
/// stands, in blocks: the seats around the cable, none on it.
const SEAT_SPREAD: f32 = 0.7;
/// How far short of the middle of the orbital anchor the middle of a rider stops, in blocks:
/// out of its block.
const STOP: f32 = 2.0;
/// Room left between a player set down and the block it stands on.
const GAP: f32 = 1e-3;
/// The size of a cabin, as drawn: across, and high, in blocks.
pub const CABIN_WIDTH: f32 = 2.6;
pub const CABIN_HEIGHT: f32 = 2.4;

/// A player riding the cabin of a thread: the station whose thread it rides, the two anchors it
/// rides between, the way it goes, and how far along the path it is, from the top of the ground
/// anchor, in blocks of the frames it went through. Part of the `MovementState`, which the
/// others draw a cabin around. Not saved: a player saved riding is saved at the end of its ride
/// (`Cabin::arrival`).
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Copy)]
pub struct Cabin {
    /// The rank of the station in `Solar::stations`.
    pub station: u16,
    pub ground: IVec3,
    pub orbital: IVec3,
    /// Whether it climbs to the station, else it goes down to the ground.
    pub up: bool,
    /// The leg of the path (`Solar::thread_path_between`) the rider was on at its last input.
    pub leg: u8,
    /// Its seat: where in the cabin it stands (`MAX_RIDERS`).
    pub seat: u8,
    /// How far along the path the middle of the rider is.
    pub along: f32,
}

impl Cabin {
    /// The cell of the anchor the ride ends at.
    pub fn far_anchor(&self) -> IVec3 {
        if self.up {
            self.orbital
        } else {
            self.ground
        }
    }

    /// Where a player `height` high stands on the anchor the ride ends at, in the map of its
    /// frame: where a player saved riding is saved.
    pub fn arrival(&self, height: f32) -> Vec3 {
        standing_on(self.far_anchor() + IVec3::Y, height)
    }

    /// How the cabin of this rider at `position` lies at `time`: the middle of its floor, from
    /// the middle of the rider, and its turn (its up the way of the thread toward the station),
    /// for the clients to draw it.
    pub fn pose(
        &self,
        solar: &Solar,
        position: Vec3,
        height: f32,
        time: f64,
    ) -> Option<(Vec3, Quat)> {
        let route = Route::of(solar, self, time)?;
        let leg = route
            .leg_of(solar.frame_of(position))
            .unwrap_or(usize::from(self.leg));
        let (a, b) = route.across[leg];
        let up = route.ways[leg];
        let floor = -route.seat(leg, self.seat) - up * (height / 2.0);
        Some((floor, Quat::from_mat3(&Mat3::from_cols(a, up, b))))
    }
}

/// The middle of a player `height` high standing on the bottom of the cell `cell`.
fn standing_on(cell: IVec3, height: f32) -> Vec3 {
    cell.as_vec3() + Vec3::new(0.5, height / 2.0 + GAP, 0.5)
}

/// The path of a cabin at a time, as it rides it. Each point along it is one point of space
/// (`Route::in_space`), seen in the map of the frame the rider is in: so that, where a crossing
/// takes the rider out of a frame past the end of its leg (by the margin the frames keep
/// between them), it is where the path goes on in the next.
#[derive(Clone, Copy, Debug)]
pub struct Route<'a> {
    solar: &'a Solar,
    time: f64,
    /// Where the station is in space, and the middle of its alcove.
    place: Vec3,
    middle: Vec3,
    legs: [ThreadLeg; 3],
    /// The way of each leg, toward the station, a unit.
    ways: [Vec3; 3],
    /// How far along the path each leg starts.
    starts: [f32; 3],
    length: f32,
    /// Two ways across each leg, units square to it and to each other, which the seats are
    /// spread along: those of the land in the frame of the Earth, and as it is turned where one
    /// leaves it in the others, so that a rider does not move in the cabin as it crosses.
    across: [(Vec3, Vec3); 3],
}

impl<'a> Route<'a> {
    /// The path of `cabin` at `time`, if its station is there.
    pub fn of(solar: &'a Solar, cabin: &Cabin, time: f64) -> Option<Self> {
        let rank = usize::from(cabin.station);
        let station = solar.stations.get(rank)?;
        let legs = solar.thread_path_between(rank, cabin.ground, cabin.orbital, time)?;
        let lengths = legs.map(|leg| leg.from.distance(leg.to));
        let mut ways = legs.map(|leg| (leg.to - leg.from).normalize_or_zero());
        // a leg of no length (in the open space over a flat Earth) goes the way of the next
        if ways[1] == Vec3::ZERO {
            ways[1] = ways[2];
        }
        if ways.contains(&Vec3::ZERO) {
            return None;
        }
        let starts = [0.0, lengths[0], lengths[0] + lengths[1]];
        let turned = solar.earth_axes(legs[0].to, time);
        let across = [0, 1, 2].map(|leg| {
            let way = ways[leg];
            let side = if leg == 0 { Vec3::X } else { turned * Vec3::X };
            let a = (side - way * way.dot(side))
                .try_normalize()
                .unwrap_or_else(|| way.any_orthonormal_vector());
            (a, a.cross(way))
        });
        Some(Self {
            solar,
            time,
            place: solar.station_place(station, time),
            middle: station.middle(),
            legs,
            ways,
            starts,
            length: starts[2] + lengths[2],
            across,
        })
    }

    /// The leg in the frame `frame`.
    fn leg_of(&self, frame: Frame) -> Option<usize> {
        self.legs.iter().position(|leg| leg.frame == frame)
    }

    /// Where the seat `seat` is from the middle of the cabin on the leg `leg`: the seats evenly
    /// around the cable, the first toward the first way across.
    fn seat(&self, leg: usize, seat: u8) -> Vec3 {
        let (a, b) = self.across[leg];
        let angle = std::f32::consts::TAU * f32::from(seat % MAX_RIDERS) / f32::from(MAX_RIDERS);
        (a * angle.cos() + b * angle.sin()) * SEAT_SPREAD
    }

    /// Where the middle of the cabin is in space at `along`: straight up the column of the
    /// ground anchor as the land lies on the ball up to where one leaves the Earth, then
    /// straight on to the orbital anchor.
    fn in_space(&self, along: f32) -> Vec3 {
        let [earth, space, _] = self.legs;
        if along <= self.starts[1] {
            self.solar
                .earth_point(earth.from + Vec3::Y * along, self.time)
        } else {
            space.from + self.ways[1] * (along - self.starts[1])
        }
    }

    /// Where the middle of the rider of the seat `seat` is at `along`, in the map of the leg
    /// `leg`: past the ends of the leg too, where the crossing has not taken it yet.
    fn point(&self, leg: usize, along: f32, seat: u8) -> Vec3 {
        let middle = match leg {
            0 => self.legs[0].from + Vec3::Y * (along - self.starts[0]),
            1 => self.in_space(along),
            _ => self.middle + (self.in_space(along) - self.place),
        };
        middle + self.seat(leg, seat)
    }

    /// Where along the path the ride of a player `height` high starts or ends: standing on the
    /// ground anchor, and short of the orbital one.
    pub fn ends(&self, height: f32) -> (f32, f32) {
        let low = height / 2.0 + GAP;
        (low, (self.length - STOP).max(low))
    }

    /// The whole length of the path.
    pub fn length(&self) -> f32 {
        self.length
    }

    /// How fast a cabin goes at `along`, in blocks/s: it speeds up from where it left, slows
    /// down to where it comes and where it changes frames, and goes no faster than
    /// `CABIN_SPEED`. The same function both ways, so that down takes as long as up.
    pub fn speed(&self, along: f32, height: f32) -> f32 {
        let (low, high) = self.ends(height);
        let from_ends = (along - low).min(high - along).max(0.0);
        let mut speed = CRAWL + (2.0 * CABIN_ACCEL * from_ends).sqrt();
        for change in [self.starts[1], self.starts[2]] {
            let off = (along - change).abs();
            speed = speed.min(CABIN_SLOW + (2.0 * CABIN_ACCEL * off).sqrt());
        }
        speed.min(CABIN_SPEED)
    }
}

/// Whether `player` may take a cabin: alive, not a spectator, held by nothing else.
pub fn may_board(player: &Player) -> bool {
    !player.is_dead()
        && !player.game_mode.is_spectator()
        && player.footwork.cabin.is_none()
        && player.riding.is_none()
        && player.sitting.is_none()
        && player.sleeping.is_none()
        && player.deck.is_none()
}

/// Takes `player` into the cabin of the thread whose anchor is at `at`, in the seat `seat`, at
/// `time`: from the top of the ground anchor up, or from short of the orbital anchor down. Why
/// not, when that anchor holds no linked thread.
pub fn board(
    player: &mut Player,
    world: &ChunkMap,
    at: IVec3,
    seat: u8,
    time: f64,
) -> Result<(), ThreadRefusal> {
    let solar = world.solar().ok_or(ThreadRefusal::NoSystem)?;
    let end = (world.get_block(at))
        .and_then(|block| End::of(block.id))
        .ok_or(ThreadRefusal::NoThread)?;
    let rank = (solar.stations.iter())
        .position(|station| station.thread.end(end) == Some(at))
        .ok_or(ThreadRefusal::NoThread)?;
    let thread = solar.stations[rank].thread;
    let (Some(ground), Some(orbital)) = (thread.ground, thread.orbital) else {
        return Err(ThreadRefusal::Unlinked);
    };
    let up = end == End::Ground;
    let mut cabin = Cabin {
        station: rank as u16,
        ground,
        orbital,
        up,
        leg: if up { 0 } else { 2 },
        seat: seat.min(MAX_RIDERS - 1),
        along: 0.0,
    };
    let route = Route::of(solar, &cabin, time).ok_or(ThreadRefusal::Unlinked)?;
    let (low, high) = route.ends(player.height);
    cabin.along = if up { low } else { high };
    hold(player);
    player.camera_transform.translation +=
        route.point(usize::from(cabin.leg), cabin.along, cabin.seat) - player.position;
    player.position = route.point(usize::from(cabin.leg), cabin.along, cabin.seat);
    player.velocity = Vec3::ZERO;
    player.footwork.cabin = Some(cabin);
    Ok(())
}

/// What riding takes of the other moves: no flight, no glide, no hold, nothing fallen.
fn hold(player: &mut Player) {
    player.on_ground = false;
    player.is_flying = false;
    player.is_gliding = false;
    player.is_sneaking = false;
    player.is_sprinting = false;
    player.is_swimming = false;
    player.fall_distance = 0.0;
    let footwork = &mut player.footwork;
    footwork.sliding = false;
    footwork.slamming = false;
    footwork.coyote_ms = 0;
    footwork.landing = None;
    footwork.mantle = None;
    footwork.rope = None;
    footwork.zip = None;
    footwork.cling = None;
    footwork.magnetised = false;
    footwork.bracer_ms = 0;
}

/// Rides the cabin of `player` for one input, if it rides one: the outcome of the input. A ride
/// whose path is lost (its station gone, or a frame it does not go through) ends at once on its
/// far anchor.
pub fn ride_cabin(
    player: &mut Player,
    world: &ChunkMap,
    action: &PlayerFrameInput,
) -> Option<MovementOutcome> {
    let mut cabin = player.footwork.cabin?;
    let Some(solar) = world.solar() else {
        player.footwork.cabin = None;
        return None;
    };
    hold(player);
    player.camera_transform = action.camera;
    let time = world.planet_clock().at(action.sim_tick.unwrap_or(0) as f64);
    let route = Route::of(solar, &cabin, time);
    let leg = route.and_then(|route| route.leg_of(solar.frame_of(player.position)));
    let (Some(route), Some(leg)) = (route, leg) else {
        set_down(player, world, &cabin, true);
        return Some(MovementOutcome::default());
    };
    // come into the frame of the next leg, where the crossing put it on the path
    cabin.leg = leg as u8;
    let (low, high) = route.ends(player.height);
    let delta = action.delta_ms.min(MAX_FRAME_DELTA_MS) as f32 / 1000.0;
    let speed = route.speed(cabin.along, player.height);
    let step = speed * delta;
    cabin.along = if cabin.up {
        (cabin.along + step).min(high)
    } else {
        (cabin.along - step).max(low)
    };
    let sign = if cabin.up { 1.0 } else { -1.0 };
    player.position = route.point(leg, cabin.along, cabin.seat);
    player.velocity = route.ways[leg] * speed * sign;
    player.footwork.cabin = Some(cabin);
    let end = if cabin.up { high } else { low };
    if cabin.along == end {
        set_down(player, world, &cabin, false);
    }
    Some(MovementOutcome::default())
}

/// Sets the rider of `cabin` down standing beside the top of its far anchor, out of the cable
/// that rises from it, or on the top where nothing beside holds it, once the chunks there are
/// in: whether it did. Where it is not in the frame of that anchor (`lost`, the path gone), it is taken
/// there as by a teleport.
fn set_down(player: &mut Player, world: &ChunkMap, cabin: &Cabin, lost: bool) -> bool {
    let top = cabin.far_anchor() + IVec3::Y;
    let known =
        |cell: IVec3| world.is_chunk_known(world_position_to_chunk_position(cell.as_vec3()));
    if !known(top) || !known(top - IVec3::Y) {
        return false;
    }
    let half = Vec3::new(player.width, player.height, player.width) / 2.0;
    // each seat first on its own side of the top where a floor holds it there, else on the
    // top, which holds them all if no floor does (players pass through each other)
    let sides = [IVec3::X, IVec3::Z, IVec3::NEG_X, IVec3::NEG_Z];
    let first = usize::from(cabin.seat) % sides.len();
    let free = |spot: Vec3| !world.check_collision_box(&Aabb3d::new(spot, half));
    let floored = |spot: Vec3| {
        let under = spot - Vec3::Y * (half.y + 0.25);
        world.check_collision_box(&Aabb3d::new(under, Vec3::new(half.x, 0.2, half.z)))
    };
    let on = |step: IVec3| standing_on(top + step, player.height);
    let spot = (sides[first..].iter().chain(&sides[..first]))
        .chain(&[IVec3::ZERO])
        .map(|&step| on(step))
        .find(|&spot| free(spot) && floored(spot))
        .or_else(|| {
            [on(IVec3::ZERO), on(IVec3::Y)]
                .into_iter()
                .find(|&spot| free(spot))
        })
        .unwrap_or(on(IVec3::ZERO));
    let solar = world.solar();
    let frame = |at: Vec3| solar.map(|solar| solar.frame_of(at));
    if lost && frame(spot) != frame(player.position) {
        player.teleport_epoch = player.teleport_epoch.wrapping_add(1);
        if frame(spot) == Some(Frame::Earth) {
            player.sky_anchor = Solar::anchor_of(spot.x, spot.z);
        }
    }
    player.footwork.cabin = None;
    if player.gravity != Gravity::Down {
        player.set_gravity(Gravity::Down, spot);
    }
    player.camera_transform.translation += spot - player.position;
    player.position = spot;
    player.velocity = Vec3::ZERO;
    player.fall_distance = 0.0;
    player.on_ground = false;
    true
}

#[cfg(test)]
mod tests;
