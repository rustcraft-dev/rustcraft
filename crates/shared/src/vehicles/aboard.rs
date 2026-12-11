//! Players aboard vehicles (`docs/rfcs/vehicles.md`, The aboard frame, D3): a player standing
//! on a vehicle moves in the frame of its grid, where the deck is still, so that a walk on a
//! moving boat is predicted as exactly as one on the ground, whatever the boat does.
//!
//! `Player::position` and `velocity` stay in the world for everything else (the view, the blows,
//! the reach, the others); the state aboard is `Player::deck`, in grid coordinates, and is the
//! one the reconciliation compares (`MovementState::approx_eq`). Each input carries the vehicle
//! the client drew its player on or about to board, as it drew it (`PlayerFrameInput::deck_frame`):
//! the client and the server move the player with the same pose, so they agree on the boarding,
//! on the look turned into the grid and on the velocity a player leaving it keeps.

use bevy::math::{IVec3, Quat, Vec3};
use bevy::prelude::Transform;
use bevy::shape::Aabb3d;
use serde::{Deserialize, Serialize};

use super::{parts::PartKind, Vehicle, VehicleId, VehiclePose};
use crate::{
    gravity::Gravity,
    messages::PlayerFrameInput,
    players::{
        movement::{let_go_of_places, MovementOutcome},
        sleeping::{self, Rest},
        Player,
    },
    world::ChunkMap,
};

/// How far above a block of a grid the feet of a player in the world may be for it to board.
const BOARD_ABOVE: f32 = 0.35;
/// How far a deck may have risen into the feet of a player in the world for it to board, lifted
/// onto the deck.
const BOARD_LIFT: f32 = 0.6;
/// The step by which a player sunk into a deck is lifted onto it.
const LIFT_STEP: f32 = 0.05;
/// How far out of the box of its grid's blocks a player aboard leaves it, in blocks.
const LEAVE_MARGIN: f32 = 2.0;
/// The steepest a deck leans from the up there for a player to board it, in radians (45°).
const MAX_BOARD_TILT: f32 = std::f32::consts::FRAC_PI_4;
/// Past this lean of its deck from the gravity there, in radians (70°), a player standing aboard
/// is thrown off; one seated stays on its seat (the driver of a plane diving or climbing).
const MAX_ABOARD_TILT: f32 = 70.0 * std::f32::consts::PI / 180.0;
/// The least gravity, as a share of the world's, that throws a player off a leaning deck: in
/// space, a ship may turn over with its passengers.
const LEAST_THROWING: f32 = 0.25;
/// How far, in blocks, from the vehicle's pose on the server the pose a client saw may be for the
/// server to take it: the client draws the vehicles a little in the past.
pub const FRAME_TOLERANCE: f32 = 16.0;
/// How long before, in seconds, a client may have seen a fast vehicle: it may then be that much
/// of its way from the server's.
const FRAME_LAG: f32 = 0.6;
/// How far, in radians, the rotation a client saw may be from the server's, and its spin in
/// radians per second from the server's by four times as much.
const FRAME_TURN_TOLERANCE: f32 = 0.6;
/// How far, in blocks per second, the velocity a client saw may be from the server's.
const FRAME_SPEED_TOLERANCE: f32 = 20.0;
/// How far from a vehicle's box a player in the world names it in its inputs, to board it or to
/// build on it: as far as a player reaches.
const NEAR_MARGIN: f32 = 6.0;

/// How far from a player aboard another vehicle is named in its inputs, for it to walk across.
const NEXT_MARGIN: f32 = 1.5;
/// How much deeper on the next deck than on its own a player is to change: it never swings from
/// one to the other where it stands.
const ACROSS_MARGIN: f32 = 0.2;
/// How far aside, a step and how many of them, a player is put to pass a door of the next deck.
const ACROSS_SLIDE: f32 = 0.05;
const ACROSS_SLIDE_STEPS: u32 = 8;

/// Where a player aboard a vehicle is, in its grid. Part of the `MovementState`; saved with the
/// player, who comes back aboard (`come_back_aboard`).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Deck {
    pub vehicle: VehicleId,
    /// The centre of the player's box, in grid coordinates.
    pub position: Vec3,
    /// The velocity relative to the grid, in its frame.
    pub velocity: Vec3,
}

/// The vehicle a client drew its player aboard, or near enough to board it, as it drew it.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct DeckFrame {
    pub vehicle: VehicleId,
    pub pose: VehiclePose,
    /// The velocity of the grid's origin (`pose.translation`), world frame.
    pub velocity: Vec3,
    /// The angular velocity, world frame.
    pub spin: Vec3,
}

impl DeckFrame {
    /// The frame of `vehicle` as it is.
    pub fn of(id: VehicleId, vehicle: &Vehicle) -> Self {
        Self {
            vehicle: id,
            pose: vehicle.pose,
            velocity: vehicle.velocity_at(vehicle.pose.translation),
            spin: vehicle.spin,
        }
    }

    /// The velocity of the world point `at` carried by the grid.
    pub fn velocity_at(&self, at: Vec3) -> Vec3 {
        self.velocity + self.spin.cross(at - self.pose.translation)
    }

    /// A camera of the world, in the grid's frame.
    pub fn camera_to_local(&self, camera: &Transform) -> Transform {
        Transform {
            translation: self.pose.to_local(camera.translation),
            rotation: self.pose.rotation.inverse() * camera.rotation,
            scale: camera.scale,
        }
    }
}

/// The vehicle a client names in an input of `player` (`PlayerFrameInput::deck_frame`): the one
/// it is aboard, else the one whose box, within `NEAR_MARGIN`, is nearest.
pub fn frame_for(player: &Player, world: &ChunkMap) -> Option<DeckFrame> {
    let vehicles = world.vehicles();
    if let Some(deck) = player.deck {
        return vehicles
            .get(deck.vehicle)
            .map(|vehicle| DeckFrame::of(deck.vehicle, vehicle));
    }
    vehicles
        .near(player.position, NEAR_MARGIN)
        .min_by(|(_, a), (_, b)| {
            let distance = |v: &Vehicle| {
                v.world_box().map_or(f32::INFINITY, |(lo, hi)| {
                    player.position.distance(player.position.clamp(lo, hi))
                })
            };
            let middle = |v: &Vehicle| v.centre_of_mass().distance_squared(player.position);
            distance(a)
                .total_cmp(&distance(b))
                .then(middle(a).total_cmp(&middle(b)))
        })
        .map(|(id, vehicle)| DeckFrame::of(id, vehicle))
}

/// The other vehicle a client names in an input of `player` aboard one
/// (`PlayerFrameInput::next_frame`): the one whose box, within `NEXT_MARGIN`, is nearest, for the
/// player to walk onto from the deck it is on, from a coach of a train to the next.
pub fn next_frame_for(player: &Player, world: &ChunkMap) -> Option<DeckFrame> {
    let deck = player.deck?;
    let vehicles = world.vehicles();
    // where it stands on the deck as it is drawn now, not where the last frame drew it
    let at = vehicles.get(deck.vehicle)?.pose.to_world(deck.position);
    vehicles
        .near(at, NEXT_MARGIN)
        .filter(|(id, _)| *id != deck.vehicle)
        .map(|(id, vehicle)| (depth_in(vehicle, vehicle.pose.to_local(at)), id, vehicle))
        .max_by(|(a, id_a, _), (b, id_b, _)| a.total_cmp(b).then(id_b.cmp(id_a)))
        .map(|(_, id, vehicle)| DeckFrame::of(id, vehicle))
}

/// How deep the grid point `at` is in the box of the blocks of `vehicle`, across its deck:
/// negative out of it.
fn depth_in(vehicle: &Vehicle, at: Vec3) -> f32 {
    let Some((lo, hi)) = vehicle.bounds() else {
        return f32::NEG_INFINITY;
    };
    let (lo, hi) = (lo.as_vec3(), (hi + 1).as_vec3());
    let deep = (at - lo).min(hi - at);
    deep.x.min(deep.z)
}

/// The two frames the server moves `player` with for `input`: the one it is aboard or boards
/// (`checked_frame`) and the next (`next_frame`). Both as the client saw them when both are near
/// enough to the server's, else both the server's own: the step from a deck to the other is made
/// between two poses of the same moment.
pub fn checked_frames(
    player: &Player,
    input: &PlayerFrameInput,
    world: &ChunkMap,
) -> (Option<DeckFrame>, Option<DeckFrame>) {
    let own = |frame: DeckFrame| {
        let vehicle = world.vehicles().get(frame.vehicle)?;
        Some(DeckFrame::of(frame.vehicle, vehicle))
    };
    let frame = checked_frame(player, input, world);
    let Some(seen) = input.next_frame else {
        return (frame, None);
    };
    let next = world
        .vehicles()
        .get(seen.vehicle)
        .map(|vehicle| near_enough(seen, vehicle));
    if frame == input.deck_frame && next == Some(seen) {
        return (frame, next);
    }
    (frame.and_then(own), own(seen))
}

/// The frame the server moves `player` with for `input`: the one the client saw when the vehicle
/// exists and the pose is within `FRAME_TOLERANCE` of the server's, the server's own when it is
/// farther, or when the player is aboard and the input names none (a bot's, a test's). None when
/// the vehicle named is gone and the player is not aboard.
pub fn checked_frame(
    player: &Player,
    input: &PlayerFrameInput,
    world: &ChunkMap,
) -> Option<DeckFrame> {
    let vehicles = world.vehicles();
    let named = input
        .deck_frame
        .and_then(|frame| Some((frame, vehicles.get(frame.vehicle)?)));
    match named {
        Some((frame, vehicle)) => Some(near_enough(frame, vehicle)),
        None => {
            let deck = player.deck?;
            Some(DeckFrame::of(deck.vehicle, vehicles.get(deck.vehicle)?))
        }
    }
}

/// `frame`, as a client saw `vehicle`, within `FRAME_TOLERANCE` of the server's, else the
/// server's own.
fn near_enough(frame: DeckFrame, vehicle: &Vehicle) -> DeckFrame {
    let own = DeckFrame::of(frame.vehicle, vehicle);
    let finite = frame.pose.translation.is_finite()
        && frame.pose.rotation.is_finite()
        && frame.pose.rotation.is_normalized()
        && frame.velocity.is_finite()
        && frame.spin.is_finite();
    let near = finite
        && frame.pose.translation.distance(own.pose.translation)
            <= FRAME_TOLERANCE.max(own.velocity.length() * FRAME_LAG)
        && frame.pose.rotation.angle_between(own.pose.rotation) <= FRAME_TURN_TOLERANCE
        && frame.velocity.distance(own.velocity) <= FRAME_SPEED_TOLERANCE
        && frame.spin.distance(own.spin) <= FRAME_TURN_TOLERANCE * 4.0;
    if near {
        frame
    } else {
        own
    }
}

/// Brings an input sent before its client saw the vehicle it names cross into another frame of
/// the solar system, or over an edge of a round world, into the frame the vehicle is in
/// (`Vehicle::crossed`): the vehicle as the
/// client saw it, the look, and the attitude a pilot asks of it.
pub fn cross_input(input: &mut PlayerFrameInput, world: &ChunkMap) {
    let Some(frame) = input.deck_frame.as_mut() else {
        return;
    };
    let Some(vehicle) = world.vehicles().get(frame.vehicle) else {
        return;
    };
    let Some(crossing) = vehicle.crossed else {
        return;
    };
    let seen = frame.pose.translation;
    if !seen.is_finite() {
        return;
    }
    let is = vehicle.pose.translation;
    let other_frame = world
        .solar()
        .is_some_and(|solar| solar.frame_of(seen) != solar.frame_of(is));
    // over an edge of a round world, the two places are far apart in the map
    let other_sheet =
        !world.globes().is_empty() && crossing.point(seen).distance(is) < seen.distance(is);
    if !other_frame && !other_sheet {
        return;
    }
    frame.pose = frame.pose.crossed(&crossing);
    frame.velocity = crossing.velocity(frame.velocity);
    frame.spin = crossing.turn * frame.spin;
    input.camera.translation = crossing.point(input.camera.translation);
    input.camera.rotation = crossing.turn * input.camera.rotation;
    if let Some(flight) = &mut input.flight {
        flight.attitude = crossing.turn * flight.attitude;
    }
}

/// Moves `player` by one input, aboard the vehicle of `action.deck_frame` or in the world, with
/// `move_player`, the move of `movement`: aboard, on the grid's `ChunkMap` in the grid's frame,
/// then back out into the world through the frame's pose; in the world, as ever, then onto a deck
/// it lands on. A player whose vehicle the input does not name, or is gone, is in the world.
pub(crate) fn move_on_decks(
    player: &mut Player,
    world_map: &ChunkMap,
    action: &PlayerFrameInput,
    move_player: impl FnOnce(&mut Player, &ChunkMap, &PlayerFrameInput) -> MovementOutcome,
) -> MovementOutcome {
    // An input that names the deck the player just left and the one it is on, as one the server
    // makes up from the last it took, is of the latter
    let swapped;
    let mut action = action;
    if let (Some(deck), Some(frame), Some(next)) =
        (player.deck, action.deck_frame, action.next_frame)
    {
        if deck.vehicle == next.vehicle && deck.vehicle != frame.vehicle {
            swapped = PlayerFrameInput {
                deck_frame: Some(next),
                next_frame: Some(frame),
                ..action.clone()
            };
            action = &swapped;
        }
    }
    let frame = action
        .deck_frame
        .filter(|frame| world_map.vehicles().contains(frame.vehicle));
    if player
        .deck
        .is_some_and(|deck| frame.is_none_or(|frame| frame.vehicle != deck.vehicle))
    {
        go_ashore(player);
    }
    match (player.deck, frame) {
        (Some(deck), Some(frame)) => {
            let vehicle = world_map.vehicles().get(frame.vehicle).expect("named");
            move_aboard(player, world_map, vehicle, action, deck, frame, move_player)
        }
        _ => {
            let start = player.position;
            let outcome = move_player(player, world_map, action);
            if let Some(frame) = frame {
                let vehicle = world_map.vehicles().get(frame.vehicle).expect("named");
                if !board(player, world_map, vehicle, frame, start) {
                    bump(player, vehicle, frame, start);
                }
            }
            outcome
        }
    }
}

/// One input of a player aboard: moved in the grid, then its world position and velocity found
/// again from its place in the grid. It leaves the deck once out of the grid's box, inside the
/// world's terrain, or on a deck too steep.
#[allow(clippy::too_many_arguments)]
fn move_aboard(
    player: &mut Player,
    world_map: &ChunkMap,
    vehicle: &Vehicle,
    action: &PlayerFrameInput,
    deck: Deck,
    frame: DeckFrame,
    move_player: impl FnOnce(&mut Player, &ChunkMap, &PlayerFrameInput) -> MovementOutcome,
) -> MovementOutcome {
    // The deck is down, whatever pulls in the world
    let gravity = std::mem::replace(&mut player.gravity, Gravity::Down);
    let from = deck.position;
    player.position = deck.position;
    player.velocity = deck.velocity;
    let mut local = action.clone();
    local.camera = frame.camera_to_local(&action.camera);
    local.deck_frame = None;
    let mut outcome = move_player(player, &vehicle.grid, &local);
    player.camera_transform = action.camera;
    let deck = Deck {
        position: player.position,
        velocity: player.velocity,
        ..deck
    };
    player.deck = Some(deck);
    set_world_motion(player, &deck, &frame);
    player.gravity = world_map.way_down(player.position, gravity);
    outcome.regravitated = (player.gravity != gravity).then_some(gravity);
    // What the move tells of the world is turned back into it, and no column of ether rises
    // in the world from a cell of the grid
    outcome.gusted = outcome.gusted.map(|look| frame.pose.dir_to_world(look));
    if let Some(cast) = &mut outcome.cast {
        cast.raised = None;
    }
    let half = player.half_size();
    let swept = world_map.check_collision_box(&Aabb3d::new(player.position, half));
    if swept
        || is_off(
            world_map,
            vehicle,
            &frame.pose,
            deck.position,
            player.sitting.is_some() || player.sleeping.is_some(),
        )
    {
        go_ashore(player);
    } else if let Some(next) = action.next_frame.filter(|_| player.sleeping.is_none()) {
        step_across(player, world_map, vehicle, (frame, next), from);
    }
    outcome
}

/// Takes `player` from the deck of `from` onto that of the vehicle of `next`, where the two
/// overlap and it is deeper on the latter by `ACROSS_MARGIN`, standing on its floor: the gangway
/// between two coaches has its floor in both grids.
fn step_across(
    player: &mut Player,
    world: &ChunkMap,
    from: &Vehicle,
    (frame, next): (DeckFrame, DeckFrame),
    before: Vec3,
) {
    let (Some(deck), Some(onto)) = (player.deck, world.vehicles().get(next.vehicle)) else {
        return;
    };
    let there = depth_in(onto, next.pose.to_local(player.position));
    if next.vehicle == deck.vehicle
        || there <= 0.0
        || there < depth_in(from, deck.position) + ACROSS_MARGIN
    {
        return;
    }
    let start = player.position;
    if board(player, world, onto, next, start) {
        return;
    }
    // In the air over it, the player goes on, and steps across as it comes down
    let half = Gravity::Down.half_size(player.width, player.height);
    let at = next.pose.to_local(start);
    let lifted = Aabb3d::new(at + Vec3::Y * BOARD_LIFT, half);
    if !onto.grid.check_collision_box(&lifted) {
        return;
    }
    // The jamb of a narrow door, askew in a bend, is slid past; what else stands there stops the
    // player on its deck, as a wall
    let aside = next.pose.dir_to_world(Vec3::X);
    for i in 1..=ACROSS_SLIDE_STEPS {
        for side in [aside, -aside] {
            player.position = start + side * (i as f32 * ACROSS_SLIDE);
            if board(player, world, onto, next, player.position) {
                return;
            }
        }
    }
    player.position = start;
    let held = Deck {
        position: Vec3::new(before.x, deck.position.y, before.z),
        velocity: Vec3::new(0.0, deck.velocity.y, 0.0),
        ..deck
    };
    player.deck = Some(held);
    set_world_motion(player, &held, &frame);
}

/// Puts `player`, aboard a vehicle, at its place on the deck as `world` has the vehicle now:
/// after the vehicle moved. A player whose vehicle is gone stays where it was, until its next
/// input takes it off.
pub fn carry(player: &mut Player, world: &ChunkMap) {
    let Some(deck) = player.deck else {
        return;
    };
    if let Some(vehicle) = world.vehicles().get(deck.vehicle) {
        set_world_motion(player, &deck, &DeckFrame::of(deck.vehicle, vehicle));
    }
}

/// Puts `player`, read from its file with the deck it stood on, the seat it sat on and the bed
/// it lay in, back aboard its vehicle of `world`: where the vehicle is now, on the same Earth,
/// seated again if its seat is still a block of it, up beside its bed. A player whose vehicle is
/// gone, or who was not aboard, is in the world where it left, standing.
pub fn come_back_aboard(player: &mut Player, world: &ChunkMap) {
    let vehicle = player
        .deck
        .and_then(|deck| world.vehicles().get(deck.vehicle));
    let Some(vehicle) = vehicle else {
        player.deck = None;
        player.sitting = None;
        player.sleeping = None;
        return;
    };
    if player
        .sitting
        .is_some_and(|seat| vehicle.block(seat.at).is_none())
    {
        player.sitting = None;
    }
    player.sky_anchor = vehicle.sky_anchor;
    if player.sleeping.is_some() {
        get_up(player, world);
    } else {
        carry(player, world);
    }
}

/// The world position and velocity of a player at `deck` in the grid of `frame`.
fn set_world_motion(player: &mut Player, deck: &Deck, frame: &DeckFrame) {
    player.position = frame.pose.to_world(deck.position);
    player.velocity = frame.velocity_at(player.position) + frame.pose.dir_to_world(deck.velocity);
}

/// Whether a player at `at` in the grid of `vehicle` posed at `pose` is off it: out of its box, or
/// standing on a deck too steep.
fn is_off(world: &ChunkMap, vehicle: &Vehicle, pose: &VehiclePose, at: Vec3, seated: bool) -> bool {
    let Some((lo, hi)) = vehicle.bounds() else {
        return true;
    };
    let lo = lo.as_vec3() - Vec3::splat(LEAVE_MARGIN);
    let hi = (hi + 1).as_vec3() + Vec3::splat(LEAVE_MARGIN);
    at.cmplt(lo).any() || at.cmpgt(hi).any() || (!seated && is_too_steep(world, pose, at))
}

/// Whether the gravity at `at`, in the grid posed at `pose`, throws off who stands there: the
/// deck leans too far from it.
fn is_too_steep(world: &ChunkMap, pose: &VehiclePose, at: Vec3) -> bool {
    let gravity = super::gravity_at(world, pose.to_world(at));
    gravity.length() > LEAST_THROWING * super::standard_gravity()
        && pose.dir_to_world(Vec3::NEG_Y).angle_between(gravity) > MAX_ABOARD_TILT
}

/// Whether one at `at` in the world may step onto a deck posed at `pose`: where something pulls,
/// it leans little from its up.
fn may_board(world: &ChunkMap, pose: &VehiclePose, at: Vec3) -> bool {
    let gravity = super::gravity_at(world, at);
    gravity == Vec3::ZERO || pose.dir_to_world(Vec3::NEG_Y).angle_between(gravity) <= MAX_BOARD_TILT
}

/// Lies `player` down in the bed one of whose halves is at `cell` of the vehicle `id` of `world`:
/// it sleeps aboard, carried with it. Returns whether it does.
pub fn lie_down(player: &mut Player, world: &ChunkMap, id: VehicleId, cell: IVec3) -> bool {
    let rest = (world.vehicles().get(id)).and_then(|vehicle| Rest::of_bed(&vehicle.grid, cell));
    if !rest.is_some_and(|rest| sleeping::lie_down(player, rest)) {
        return false;
    }
    let_go_of_places(player);
    player.deck = Some(Deck {
        vehicle: id,
        position: player.position,
        velocity: Vec3::ZERO,
    });
    carry(player, world);
    true
}

/// Gets `player` up from its bed, in `world` or aboard one of its vehicles.
pub fn get_up(player: &mut Player, world: &ChunkMap) {
    let Some(deck) = player.deck else {
        return sleeping::get_up(player, world);
    };
    let Some(vehicle) = world.vehicles().get(deck.vehicle) else {
        player.sleeping = None;
        return;
    };
    sleeping::get_up(player, &vehicle.grid);
    player.deck = Some(Deck {
        position: player.position,
        velocity: Vec3::ZERO,
        ..deck
    });
    carry(player, world);
}

/// Takes `player` off its deck, where it is in the world, with the velocity it has there. What
/// holds it to places of the grid (a chain, a cable, a wall, a ledge, a seat, a bed) lets go.
pub fn go_ashore(player: &mut Player) {
    if player.deck.take().is_some() {
        let_go_of_places(player);
        player.sleeping = None;
    }
}

/// Boards `player`, moved in `world` from `start`, onto the deck of `vehicle` posed as
/// `frame` says: when its feet stand on a block of the grid, or its move crossed one, or the
/// deck rose into its feet by no more than `BOARD_LIFT`. Returns whether it boarded.
fn board(
    player: &mut Player,
    world: &ChunkMap,
    vehicle: &Vehicle,
    frame: DeckFrame,
    start: Vec3,
) -> bool {
    let free = player.gravity == world.way_down(player.position, player.gravity)
        && player.riding.is_none()
        && player.sitting.is_none()
        && player.sleeping.is_none()
        && !player.is_dead()
        && may_board(world, &frame.pose, player.position);
    if !free {
        return false;
    }
    let grid = &vehicle.grid;
    // upright on the deck, whatever way is down in the world
    let half = Gravity::Down.half_size(player.width, player.height);
    let collides = |centre: Vec3| grid.check_collision_box(&Aabb3d::new(centre, half));
    let (from, to) = (
        frame.pose.to_local(start),
        frame.pose.to_local(player.position),
    );
    let below = Vec3::Y * BOARD_ABOVE;
    let at = if !collides(to) {
        // Standing on the deck, or about to land on it
        if !collides(to - below) {
            // A move that crossed the deck boards where it started, and lands next input
            let crossed = from.y > to.y && !collides(from) && {
                let swept = Aabb3d {
                    min: (from.min(to) - half - below).into(),
                    max: (from.max(to) + half).into(),
                };
                grid.check_collision_box(&swept)
            };
            if !crossed {
                return false;
            }
            from
        } else {
            to
        }
    } else {
        // A deck risen into the feet lifts the player onto it
        let mut lifted = to;
        loop {
            lifted.y += LIFT_STEP;
            if lifted.y - to.y > BOARD_LIFT {
                return false;
            }
            if !collides(lifted) {
                break lifted;
            }
        }
    };
    let world_at = frame.pose.to_world(at);
    let relative = player.velocity - frame.velocity_at(world_at);
    let deck = Deck {
        vehicle: frame.vehicle,
        position: at,
        velocity: frame.pose.dir_to_local(relative),
    };
    let_go_of_places(player);
    player.deck = Some(deck);
    set_world_motion(player, &deck, &frame);
    true
}

/// A player in the world walked into the side of `vehicle`, as `frame` poses it: it stays where
/// it was across, as against a wall, its velocity across stopped. A vehicle is an obstacle.
fn bump(player: &mut Player, vehicle: &Vehicle, frame: DeckFrame, start: Vec3) {
    let grid = &vehicle.grid;
    // upright on the deck, whatever way is down in the world
    let half = Gravity::Down.half_size(player.width, player.height);
    let collides =
        |world: Vec3| grid.check_collision_box(&Aabb3d::new(frame.pose.to_local(world), half));
    if !collides(player.position) || collides(start) {
        return;
    }
    let back = Vec3::new(start.x, player.position.y, start.z);
    if collides(back) {
        return;
    }
    player.position = back;
    let carried = frame.velocity_at(back);
    player.velocity.x = carried.x;
    player.velocity.z = carried.z;
}

/// The vehicle whose helm or cockpit `player` sits at, if it does: the one it drives.
pub fn helm_of(player: &Player, world: &ChunkMap) -> Option<VehicleId> {
    let (deck, seat) = (player.deck?, player.sitting?);
    let vehicle = world.vehicles().get(deck.vehicle)?;
    vehicle
        .block(seat.at)
        .is_some_and(|block| PartKind::of(block.id) == Some(PartKind::Helm))
        .then_some(deck.vehicle)
}

/// Whether `player` sits in the sealed cockpit of a vehicle of `world`
/// (`docs/rfcs/space-living.md`, 5.2): its pilot breathes whatever the air outside. The server's
/// breathing asks it.
pub fn in_sealed_cockpit(player: &Player, world: &ChunkMap) -> bool {
    let (Some(deck), Some(seat)) = (player.deck, player.sitting) else {
        return false;
    };
    world
        .vehicles()
        .get(deck.vehicle)
        .and_then(|vehicle| vehicle.block(seat.at))
        .is_some_and(|block| super::parts::is_cockpit(block.id))
}

/// The rotation of a vehicle's yaw about the world's up, in radians: what the camera of a player
/// aboard turns by as the vehicle turns.
pub fn yaw_of(rotation: Quat) -> f32 {
    let forward = rotation * Vec3::NEG_Z;
    (-forward.x).atan2(-forward.z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::messages::NetworkAction;
    use crate::players::movement::simulate_player_movement;
    use crate::vehicles::Vehicles;
    use crate::world::{BlockData, BlockDirection, BlockId, Chunk};
    use bevy::math::Vec3Swizzles;

    const BOAT: VehicleId = VehicleId(7);

    fn planks() -> BlockData {
        BlockData::new(BlockId::OakPlanks, BlockDirection::Front)
    }

    /// A world of one empty chunk column around the origin, with a 9×9 deck of planks a block
    /// thick whose top is at `y = 21`, at `pose`, moving at `velocity`.
    fn world_with_deck(pose: VehiclePose, velocity: Vec3) -> ChunkMap {
        let mut world = ChunkMap::default();
        for x in -3..=3 {
            for y in -2..=4 {
                for z in -3..=3 {
                    world.insert_chunk(IVec3::new(x, y, z), Chunk::new());
                }
            }
        }
        let deck = (0..9).flat_map(|x| (0..9).map(move |z| (IVec3::new(x, 0, z), planks())));
        let mut vehicle = Vehicle::from_blocks(deck, pose);
        vehicle.velocity = velocity;
        let mut vehicles = Vehicles::default();
        vehicles.insert(BOAT, vehicle);
        *world.vehicles_mut() = vehicles;
        world
    }

    fn player_at(position: Vec3) -> Player {
        Player {
            position,
            ..Default::default()
        }
    }

    fn input(
        world: &ChunkMap,
        player: &Player,
        keys: &[crate::messages::NetworkAction],
    ) -> PlayerFrameInput {
        PlayerFrameInput {
            delta_ms: 16,
            inputs: keys.iter().cloned().collect(),
            deck_frame: frame_for(player, world),
            ..Default::default()
        }
    }

    fn deck_pose() -> VehiclePose {
        VehiclePose::at(Vec3::new(-4.0, 20.0, -4.0))
    }

    #[test]
    fn a_player_falling_onto_a_deck_boards_it_and_stands_on_it() {
        let world = world_with_deck(deck_pose(), Vec3::ZERO);
        let mut player = player_at(Vec3::new(0.5, 24.0, 0.5));
        for _ in 0..120 {
            let action = input(&world, &player, &[]);
            simulate_player_movement(&mut player, &world, &action);
        }
        let deck = player.deck.expect("aboard");
        assert_eq!(deck.vehicle, BOAT);
        assert!(player.on_ground);
        let feet = player.position.y - player.height / 2.0;
        assert!(
            (feet - 21.0).abs() < 0.01,
            "stands on the deck, feet at {feet}"
        );
    }

    #[test]
    fn a_player_aboard_a_moving_deck_is_carried_and_stays_where_it_stands_on_it() {
        let speed = Vec3::new(12.0, 0.0, 0.0);
        let mut world = world_with_deck(deck_pose(), speed);
        // Standing on the deck: moving with it
        let mut player = player_at(Vec3::new(0.5, 21.0 + 0.9 + 0.01, 0.5));
        player.velocity = speed;
        let action = input(&world, &player, &[]);
        simulate_player_movement(&mut player, &world, &action);
        let boarded = player.deck.expect("aboard").position;
        // The deck sails on, the player standing still on it
        for _ in 0..60 {
            let vehicle = world.vehicles_mut().get_mut(BOAT).unwrap();
            vehicle.pose.translation += speed / 60.0;
            let action = input(&world, &player, &[]);
            simulate_player_movement(&mut player, &world, &action);
        }
        let deck = player.deck.expect("still aboard");
        assert!(
            deck.position.xz().abs_diff_eq(boarded.xz(), 1e-3),
            "{deck:?}"
        );
        let carried = world
            .vehicles()
            .get(BOAT)
            .unwrap()
            .pose
            .to_world(deck.position);
        assert!(player.position.abs_diff_eq(carried, 1e-3));
        assert!(
            player.velocity.x > speed.x * 0.9,
            "carried at the deck's speed"
        );
    }

    #[test]
    fn a_player_walking_off_a_deck_leaves_it_with_the_decks_velocity() {
        let speed = Vec3::new(0.0, 0.0, 6.0);
        let mut world = world_with_deck(deck_pose(), speed);
        let mut player = player_at(Vec3::new(0.5, 21.0 + 0.9 + 0.01, 0.5));
        let mut left = None;
        for tick in 0..400 {
            let vehicle = world.vehicles_mut().get_mut(BOAT).unwrap();
            vehicle.pose.translation += speed / 60.0;
            // Walks east, off the side of the deck
            let mut action = input(
                &world,
                &player,
                &[crate::messages::NetworkAction::MoveRight],
            );
            action.camera = Transform::default();
            let aboard = player.deck.is_some();
            simulate_player_movement(&mut player, &world, &action);
            if aboard && player.deck.is_none() {
                left = Some(tick);
                break;
            }
        }
        assert!(left.is_some(), "walked off the deck");
        assert!(
            player.velocity.z > speed.z * 0.9,
            "keeps the deck's velocity: {}",
            player.velocity
        );
    }

    /// The bug caught: a plane diving or climbing steeply threw its driver off its helm, who fell
    /// with the plane's speed, and the plane flew on without one.
    #[test]
    fn a_deck_leaning_past_its_limit_throws_off_a_standing_player_but_not_a_seated_one() {
        let helm = IVec3::new(4, 1, 4);
        let leaning = VehiclePose {
            rotation: Quat::from_rotation_x(80f32.to_radians()),
            ..deck_pose()
        };
        for seated in [false, true] {
            let mut world = world_with_deck(deck_pose(), Vec3::ZERO);
            let vehicle = world.vehicles_mut().get_mut(BOAT).unwrap();
            vehicle.grid.set_block(
                helm,
                BlockData::new(BlockId::VehicleHelm, BlockDirection::Front),
            );
            let mut player = player_at(Vec3::ZERO);
            let position = if seated {
                assert!(crate::players::sitting::sit(
                    &mut player,
                    helm,
                    BlockDirection::Front
                ));
                crate::players::sitting::seated_centre(helm, player.height)
            } else {
                Vec3::new(2.5, 1.0 + player.height / 2.0, 2.5)
            };
            player.deck = Some(Deck {
                vehicle: BOAT,
                position,
                velocity: Vec3::ZERO,
            });
            world.vehicles_mut().get_mut(BOAT).unwrap().pose = leaning;
            carry(&mut player, &world);
            for _ in 0..3 {
                let action = input(&world, &player, &[]);
                simulate_player_movement(&mut player, &world, &action);
            }
            assert_eq!(player.deck.is_some(), seated, "seated: {seated}");
            assert_eq!(player.sitting.is_some(), seated, "seated: {seated}");
        }
    }

    /// The bugs caught: a pilot who goes down and is thrown out of its seat, and one who has no way
    /// to leave it.
    #[test]
    fn going_down_keeps_the_pilot_at_the_helm_and_its_own_key_stands_it_up() {
        let helm = IVec3::new(4, 1, 4);
        let mut world = world_with_deck(deck_pose(), Vec3::ZERO);
        world.vehicles_mut().get_mut(BOAT).unwrap().grid.set_block(
            helm,
            BlockData::new(BlockId::VehicleHelm, BlockDirection::Front),
        );
        let mut player = player_at(Vec3::ZERO);
        assert!(crate::players::sitting::sit(
            &mut player,
            helm,
            BlockDirection::Front
        ));
        player.deck = Some(Deck {
            vehicle: BOAT,
            position: player.position,
            velocity: Vec3::ZERO,
        });
        carry(&mut player, &world);
        for (key, seated) in [
            (NetworkAction::SneakOrFlyDown, true),
            (NetworkAction::LeaveSeat, false),
        ] {
            let action = input(&world, &player, std::slice::from_ref(&key));
            simulate_player_movement(&mut player, &world, &action);
            assert_eq!(helm_of(&player, &world).is_some(), seated, "{key:?}");
        }
        assert!(player.deck.is_some(), "still aboard");
    }

    /// The bug caught: a ship turning over in space that throws its passengers into it.
    #[test]
    fn a_ship_turning_over_where_nothing_weighs_keeps_who_stands_in_it() {
        let over = VehiclePose {
            rotation: Quat::from_rotation_x(170f32.to_radians()),
            ..deck_pose()
        };
        for weightless in [false, true] {
            let mut world = world_with_deck(over, Vec3::ZERO);
            if weightless {
                world.set_vault(crate::world::Vault::new(-100, 0));
            }
            let mut player = player_at(Vec3::ZERO);
            player.deck = Some(Deck {
                vehicle: BOAT,
                position: Vec3::new(2.5, 1.0 + player.height / 2.0, 2.5),
                velocity: Vec3::ZERO,
            });
            carry(&mut player, &world);
            for _ in 0..3 {
                let action = input(&world, &player, &[]);
                simulate_player_movement(&mut player, &world, &action);
            }
            assert_eq!(player.deck.is_some(), weightless);
        }
    }

    /// The world of `world_with_deck`, its deck landed on the side of a moon facing +X, and a
    /// place over the middle of it.
    fn world_with_a_ship_on_a_moons_side() -> (ChunkMap, Vec3) {
        use crate::world::{solar::test_system, Bodies};
        let solar = test_system();
        let moon = solar.planets[0].body;
        let rotation = Quat::from_rotation_arc(Vec3::Y, Vec3::X);
        let middle = moon.middle() + Vec3::X * (moon.half + 1.0);
        let pose = VehiclePose {
            translation: middle - rotation * Vec3::new(4.5, 0.0, 4.5),
            rotation,
        };
        let mut world = world_with_deck(pose, Vec3::ZERO);
        world.set_bodies(Bodies::default().with_solar(Some(solar)));
        for chunk in (0..27).map(|i| IVec3::new(i % 3, i / 3 % 3, i / 9) - 1) {
            let at = crate::world::global_block_to_chunk_pos(&middle.floor().as_ivec3());
            world.insert_chunk(at + chunk, Chunk::new());
        }
        (world, middle + Vec3::X * 2.5)
    }

    /// The bug caught: nobody could stand on the deck of a ship landed on the side of a planet,
    /// which leans from the world's up by a right angle there.
    #[test]
    fn a_player_boards_a_ship_on_the_side_of_a_moon_and_stands_on_its_deck() {
        let (world, above) = world_with_a_ship_on_a_moons_side();
        let mut player = player_at(above);
        player.gravity = Gravity::West;
        for _ in 0..240 {
            let action = input(&world, &player, &[]);
            simulate_player_movement(&mut player, &world, &action);
        }
        let deck = player.deck.expect("aboard");
        assert!(player.on_ground);
        let feet = deck.position.y - player.height / 2.0;
        assert!((feet - 1.0).abs() < 0.01, "feet at {feet}");
        assert_eq!(player.gravity, Gravity::West, "still upright on the moon");
    }

    /// The bug caught: the inputs a pilot sent before it saw its ship cross to another frame of
    /// the solar system were taken with the ship's new pose and the old look, turned from it.
    #[test]
    fn an_input_sent_before_its_ship_crossed_is_brought_across_with_it() {
        use crate::world::{solar::test_system, Bodies};
        let solar = test_system();
        let pose = VehiclePose::at(Vec3::new(1200.0, 1617.0, 900.0));
        let mut world = world_with_deck(pose, Vec3::new(3.0, 50.0, 0.0));
        world.set_bodies(Bodies::default().with_solar(Some(solar.clone())));
        let mut player = player_at(pose.to_world(Vec3::new(4.5, 2.0, 4.5)));
        player.deck = Some(Deck {
            vehicle: BOAT,
            position: Vec3::new(4.5, 1.9, 4.5),
            velocity: Vec3::ZERO,
        });
        let mut action = input(&world, &player, &[]);
        action.camera =
            Transform::from_translation(player.position).with_rotation(Quat::from_rotation_y(0.7));
        // the pilot asks the attitude the ship has
        action.flight = Some(crate::vehicles::flight::Flight {
            attitude: pose.rotation,
            dampeners: true,
            lock: None,
        });
        let seen = action.deck_frame.unwrap();
        let vehicle = world.vehicles_mut().get_mut(BOAT).unwrap();
        let at = vehicle.centre_of_mass();
        let crossing = solar
            .crossing(at, 0.0, true, &mut vehicle.sky_anchor)
            .expect("over the ceiling");
        vehicle.cross(&crossing);
        let own = DeckFrame::of(BOAT, vehicle);
        assert!(own.pose.translation.distance(pose.translation) > 1000.0);
        let before = seen.camera_to_local(&action.camera);
        cross_input(&mut action, &world);
        let frame = action.deck_frame.unwrap();
        assert!(frame.pose.translation.distance(own.pose.translation) < 0.1);
        let after = frame.camera_to_local(&action.camera);
        assert!(after.rotation.angle_between(before.rotation) < 0.01);
        let asked = action.flight.unwrap().attitude;
        assert!(
            asked.angle_between(own.pose.rotation) < 0.01,
            "the ship is asked to turn"
        );
        assert_eq!(
            checked_frame(&player, &action, &world),
            Some(frame),
            "taken as the client saw it"
        );
        // and one sent after is left as it is
        let sent = action.clone();
        cross_input(&mut action, &world);
        assert_eq!(action.deck_frame, sent.deck_frame);
    }

    #[test]
    fn a_player_walking_into_a_vehicles_side_is_stopped_by_it() {
        let world = world_with_deck(VehiclePose::at(Vec3::new(2.0, 20.0, -4.0)), Vec3::ZERO);
        // On a floor of the world beside the deck's side, at the deck's height
        let mut world = world;
        for x in -8..2 {
            for z in -4..5 {
                world.set_block(IVec3::new(x, 19, z), planks());
            }
        }
        let mut player = player_at(Vec3::new(0.0, 20.0 + 0.9 + 0.01, 0.5));
        for _ in 0..120 {
            let mut action = input(
                &world,
                &player,
                &[crate::messages::NetworkAction::MoveRight],
            );
            action.camera = Transform::default();
            simulate_player_movement(&mut player, &world, &action);
        }
        assert!(player.deck.is_none());
        assert!(
            player.position.x + player.width / 2.0 <= 2.0 + 1e-3,
            "stopped by the deck's side at {}",
            player.position
        );
    }

    #[test]
    fn a_look_turned_into_a_turned_grid_walks_the_same_way_in_the_world() {
        let turned = VehiclePose {
            translation: Vec3::new(-4.0, 20.0, 4.0),
            rotation: Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
        };
        let world = world_with_deck(turned, Vec3::ZERO);
        let mut player = player_at(Vec3::new(0.5, 21.0 + 0.9 + 0.01, 0.5));
        let start = player.position;
        for _ in 0..30 {
            // Looking north, walking forward
            let mut action = input(
                &world,
                &player,
                &[crate::messages::NetworkAction::MoveForward],
            );
            action.camera = Transform::default();
            simulate_player_movement(&mut player, &world, &action);
        }
        assert!(player.deck.is_some());
        let walked = player.position - start;
        assert!(
            walked.z < -0.5 && walked.x.abs() < 0.05,
            "walked north: {walked}"
        );
    }

    #[test]
    fn the_server_takes_the_frame_a_client_saw_near_its_own_and_its_own_when_far() {
        let world = world_with_deck(deck_pose(), Vec3::ZERO);
        let player = player_at(Vec3::new(0.5, 22.0, 0.5));
        let mut action = input(&world, &player, &[]);
        let seen = action.deck_frame.as_mut().unwrap();
        seen.pose.translation.x += 1.0;
        let near = *seen;
        assert_eq!(checked_frame(&player, &action, &world), Some(near));
        action.deck_frame.as_mut().unwrap().pose.translation.x += FRAME_TOLERANCE * 2.0;
        let own = DeckFrame::of(BOAT, world.vehicles().get(BOAT).unwrap());
        assert_eq!(checked_frame(&player, &action, &world), Some(own));
    }

    /// The bug caught: a player who left aboard a ship that flew on came back where it left,
    /// in the void, the ship gone on without it.
    #[test]
    fn a_player_who_comes_back_aboard_is_where_its_vehicle_went() {
        let mut world = world_with_deck(deck_pose(), Vec3::ZERO);
        let mut player = player_at(Vec3::new(0.5, 24.0, 0.5));
        for _ in 0..120 {
            let action = input(&world, &player, &[]);
            simulate_player_movement(&mut player, &world, &action);
        }
        let deck = player.deck.expect("aboard");
        // While it was away, the ship flew on to another Earth
        let vehicle = world.vehicles_mut().get_mut(BOAT).unwrap();
        vehicle.pose.translation += Vec3::new(40.0, 25.0, -30.0);
        vehicle.sky_anchor = bevy::math::IVec2::new(2, -1);
        let mut back = player_at(player.position);
        back.deck = Some(deck);
        come_back_aboard(&mut back, &world);
        assert_eq!(back.deck, Some(deck), "still aboard");
        let vehicle = world.vehicles().get(BOAT).unwrap();
        assert!(back
            .position
            .abs_diff_eq(vehicle.pose.to_world(deck.position), 1e-3));
        assert_eq!(back.sky_anchor, vehicle.sky_anchor);
        // and it stays on its deck as it moves again
        let action = input(&world, &back, &[]);
        simulate_player_movement(&mut back, &world, &action);
        assert_eq!(back.deck.map(|deck| deck.vehicle), Some(BOAT));
    }

    /// The bug caught: a player who left asleep in a bed aboard came back standing on the bed,
    /// not up beside it as one who gets up.
    #[test]
    fn a_sleeper_who_comes_back_aboard_is_up_beside_its_bed() {
        use crate::world::decor::{bed_head_step, BED_HEAD};
        let mut world = world_with_deck(deck_pose(), Vec3::ZERO);
        let foot = IVec3::new(4, 1, 4);
        let bed = BlockData::new(BlockId::Bedroll, BlockDirection::Front);
        let vehicle = world.vehicles_mut().get_mut(BOAT).unwrap();
        vehicle.set_block(foot, Some(bed)).unwrap();
        let head = BlockData {
            level: BED_HEAD,
            ..bed
        };
        let head_cell = foot + bed_head_step(BlockDirection::Front);
        vehicle.set_block(head_cell, Some(head)).unwrap();
        let mut player = player_at(Vec3::ZERO);
        assert!(lie_down(&mut player, &world, BOAT, foot));
        // While it was away, the ship sailed on
        let vehicle = world.vehicles_mut().get_mut(BOAT).unwrap();
        vehicle.pose.translation += Vec3::new(30.0, 0.0, 12.0);

        let mut back = player_at(player.position);
        (back.deck, back.sleeping) = (player.deck, player.sleeping);
        come_back_aboard(&mut back, &world);
        assert_eq!(back.sleeping, None, "up");
        let deck = back.deck.expect("still aboard");
        let vehicle = world.vehicles().get(BOAT).unwrap();
        let half = Vec3::new(back.width, back.height, back.width) / 2.0;
        assert!(
            !vehicle
                .grid
                .check_collision_box(&Aabb3d::new(deck.position, half)),
            "not stuck, at {deck:?}"
        );
        let feet = (deck.position - Vec3::Y * half.y).floor().as_ivec3();
        assert!(
            feet.xz() != foot.xz() && feet.xz() != head_cell.xz(),
            "beside its bed, not on it: feet in {feet}"
        );
        assert!(back
            .position
            .abs_diff_eq(vehicle.pose.to_world(deck.position), 1e-3));
    }

    /// The bug caught: a player whose vehicle was taken away while it was gone came back aboard
    /// nothing.
    #[test]
    fn a_player_whose_vehicle_is_gone_comes_back_standing_where_it_left() {
        let world = world_with_deck(deck_pose(), Vec3::ZERO);
        let left = Vec3::new(0.5, 22.0, 0.5);
        let mut back = player_at(left);
        back.deck = Some(Deck {
            vehicle: VehicleId(BOAT.0 + 1),
            position: Vec3::ONE,
            velocity: Vec3::ZERO,
        });
        back.sitting = Some(crate::players::sitting::Seat {
            at: IVec3::ONE,
            heading: 0.0,
        });
        come_back_aboard(&mut back, &world);
        assert_eq!(back.deck, None);
        assert_eq!(back.sitting, None);
        assert_eq!(back.position, left);
    }

    /// A hold of hollow hulls of the family `(bulkhead, hold, companion)`, shut by two
    /// bulkheads, its companionway aft, at `deck_pose`: the world, the cell at the foot of the
    /// companion's ladder, and the height of the top of the deck, in the grid.
    fn hold_world(family: [&str; 3]) -> (ChunkMap, IVec3, f32) {
        let [bulkhead, hold, companion] = family;
        let text = format!(
            r#"(palette: {{'J': "{bulkhead}@south", 'H': "{hold}@south", 'L': "{companion}@south"}},
            layers: [["..J..", "..H..", ".....", ".....", ".....", "..L..", "..J.."]],
            origin: (2, 0, 0))"#
        );
        let blocks = crate::vehicles::blueprint::Blueprint::parse(&text)
            .and_then(|blueprint| blueprint.blocks())
            .expect("a blueprint reads");
        let mut world = world_with_deck(deck_pose(), Vec3::ZERO);
        let mut vehicle = Vehicle::from_blocks(blocks, deck_pose());
        vehicle.anchored = true;
        let ladder: Vec<IVec3> = vehicle
            .blocks()
            .filter(|(_, block)| block.id == BlockId::CompanionLadder)
            .map(|(cell, _)| cell)
            .collect();
        let foot = *ladder.iter().min_by_key(|cell| cell.y).expect("a ladder");
        let top = ladder.iter().map(|cell| cell.y).max().unwrap() as f32 + 1.0;
        let mut vehicles = Vehicles::default();
        vehicles.insert(BOAT, vehicle);
        *world.vehicles_mut() = vehicles;
        (world, foot, top)
    }

    const FAMILIES: [[&str; 3]; 2] = [
        ["hull_bulkhead", "hollow_hull", "hull_companion"],
        ["large_bulkhead", "large_hollow_hull", "large_companion"],
    ];

    /// `player` put aboard `BOAT` of `world` at `at`, in its grid.
    fn aboard_at(world: &ChunkMap, at: Vec3) -> Player {
        let vehicle = world.vehicles().get(BOAT).unwrap();
        let mut player = player_at(vehicle.pose.to_world(at));
        player.deck = Some(Deck {
            vehicle: BOAT,
            position: at,
            velocity: Vec3::ZERO,
        });
        player
    }

    /// The bugs caught: a hollow hull whose hold is not free to stand in, a companion whose hatch
    /// or ladder holds a player back, or whose ladder is not climbed.
    #[test]
    fn a_player_climbs_the_ladder_of_a_companionway_out_of_the_hold_onto_the_deck() {
        for family in FAMILIES {
            let (world, foot, top) = hold_world(family);
            let mut player = aboard_at(&world, Vec3::ZERO);
            let height = player.height;
            let floor = foot.as_vec3() + Vec3::new(0.5, height / 2.0 + 0.01, 0.5);
            player = aboard_at(&world, floor);
            // the ladder is against the side: walking toward it climbs, and out of the hatch
            // onto the deck beside it, where the player stops
            let side = if foot.x > 0 { Vec3::X } else { Vec3::NEG_X };
            for _ in 0..240 {
                let on_deck = player.on_ground
                    && player
                        .deck
                        .is_some_and(|deck| deck.position.y - height / 2.0 > top - 0.05);
                let keys: &[NetworkAction] = if on_deck {
                    &[]
                } else {
                    &[NetworkAction::MoveForward]
                };
                let mut action = input(&world, &player, keys);
                action.camera = Transform::default().looking_to(side, Vec3::Y);
                simulate_player_movement(&mut player, &world, &action);
            }
            let deck = player.deck.expect("aboard");
            let feet = deck.position.y - height / 2.0;
            assert!(
                (feet - top).abs() < 0.05 && player.on_ground,
                "{family:?}: stands at {feet}, the deck at {top}"
            );
        }
    }

    /// The bugs caught: a hatch a player cannot step into, a ladder down which it falls and hurts
    /// itself, or a hold whose floor it does not stand on.
    #[test]
    fn a_player_stepping_into_the_hatch_goes_down_the_ladder_to_the_floor_of_the_hold() {
        for family in FAMILIES {
            let (world, foot, top) = hold_world(family);
            let height = aboard_at(&world, Vec3::ZERO).height;
            let over = Vec3::new(
                foot.x as f32 + 0.5,
                top + height / 2.0 + 0.01,
                foot.z as f32 + 0.5,
            );
            let mut player = aboard_at(&world, over);
            let mut fastest: f32 = 0.0;
            for _ in 0..240 {
                let action = input(&world, &player, &[]);
                simulate_player_movement(&mut player, &world, &action);
                fastest = fastest.min(player.deck.expect("aboard").velocity.y);
            }
            let deck = player.deck.expect("aboard");
            let feet = deck.position.y - height / 2.0;
            assert!(
                (feet - foot.y as f32).abs() < 0.05 && player.on_ground,
                "{family:?}: stands at {feet}, the floor at {}",
                foot.y
            );
            // held by the ladder: far slower than a fall down the same height
            let drop = top - foot.y as f32;
            let free = (2.0 * -crate::players::constants::GRAVITY * drop).sqrt();
            assert!(
                fastest > -free / 2.0,
                "{family:?}: fell down the ladder at {fastest}, freely at {free}"
            );
        }
    }
}
