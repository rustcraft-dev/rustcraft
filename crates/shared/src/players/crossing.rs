//! The frames of the solar system for a player on its own (`world::solar`,
//! `docs/rfcs/solar-system.md`): afoot, adrift, gliding or flying, it goes from one to another in
//! the shared simulation, at the tick its input is simulated at, so that the client predicts
//! the crossing the server makes. Aboard, the vehicle crosses, on the server, and takes it along.
//!
//! So does a player who walks past the edge of a sheet of a round world (`world::globe`): it goes
//! on over the next one, with everything that holds it there.

use bevy::math::{Vec2, Vec3};

use super::{constants::GRAVITY, movement::let_go_of_places, Player};
use crate::{
    gravity::Gravity,
    messages::PlayerFrameInput,
    world::{
        solar::{Crossing, Frame, EDGE_PUSH},
        ChunkMap, Solar,
    },
};

/// How fast a flyer past the edge of the open space is brought back, in blocks per second, per
/// block past it, and at most.
const FLYER_BACK: f32 = 0.5;
const FLYER_MOST: f32 = 60.0;

/// The one of the six ways nearest to `down`.
fn nearest_gravity(down: Vec3) -> Gravity {
    Gravity::ALL
        .into_iter()
        .max_by(|a, b| {
            let along = |g: &Gravity| g.pull().as_vec3().dot(down);
            along(a).total_cmp(&along(b))
        })
        .unwrap_or_default()
}

/// Takes `player` over the edge of the sheet it is past, if it is: its place, its motion and
/// what holds it to the land are turned with it, so that nothing is felt of it. Keeps it out of
/// the corners of the sheets (`Sheets::corner`). Returns the crossing.
pub(super) fn cross_edges(player: &mut Player, world: &ChunkMap) -> Option<Crossing> {
    if player.deck.is_some() {
        return None;
    }
    player.position = world.globes().out_of_corners(player.position);
    let seam = world.globes().seam_at(player.position)?;
    let crossing = seam.crossing(player.position);
    player.portal_rest = None;
    player.position = crossing.to;
    player.velocity = seam.way(player.velocity);
    player.gravity = Gravity::from_pull(seam.step(player.gravity.pull())).unwrap_or(player.gravity);
    let across = |way: Vec2| {
        let turned = seam.way(Vec3::new(way.x, 0.0, way.y));
        Vec2::new(turned.x, turned.z)
    };
    player.pace = across(player.pace);
    let footwork = &mut player.footwork;
    footwork.bracer_heading = across(footwork.bracer_heading);
    footwork.jet_thrust = seam.way(footwork.jet_thrust);
    if let Some(rope) = &mut footwork.rope {
        rope.anchor = seam.point(rope.anchor);
        rope.block = seam.cell(rope.block);
        rope.face = seam.step(rope.face);
    }
    if let Some(cling) = &mut footwork.cling {
        cling.wall = seam.way(cling.wall);
    }
    if let Some(mantle) = &mut footwork.mantle {
        mantle.from = seam.point(mantle.from);
        mantle.to = seam.point(mantle.to);
        mantle.exit = across(mantle.exit);
    }
    let turned = |heading: f32| {
        let ahead = seam.way(super::riding::forward(heading));
        ahead.x.atan2(ahead.z)
    };
    if let Some(riding) = &mut player.riding {
        riding.heading = turned(riding.heading);
    }
    if let Some(seat) = &mut player.sitting {
        seat.at = seam.cell(seat.at);
        seat.heading = turned(seat.heading);
    }
    if let Some(rest) = &mut player.sleeping {
        rest.foot = seam.cell(rest.foot);
        rest.head = seam.cell(rest.head);
        rest.direction = seam.direction(rest.direction);
    }
    // a cable is strung between two places of one sheet
    footwork.zip = None;
    let camera = &mut player.camera_transform;
    camera.translation = seam.point(camera.translation);
    camera.rotation = crossing.turn * camera.rotation;
    Some(crossing)
}

/// Gives `player`, come out of a portal on the Earth from another frame, a planet or the open
/// space (a station) (`docs/rfcs/portal-far.md`, section 4), the Earth of the land it stands
/// over (`Player::sky_anchor`), as if it had walked there: it did not come down from the open
/// space, whose crossing the anchor is kept for. Its sky is then the one the portal showed of
/// that land, at any height. `from` is where it was before its move.
pub(super) fn come_through_portal(player: &mut Player, world: &ChunkMap, from: Vec3) {
    let Some(solar) = world.solar() else {
        return;
    };
    let at = player.position;
    if solar.frame_of(at) == Frame::Earth && solar.frame_of(from) != Frame::Earth {
        player.sky_anchor = Solar::anchor_of(at.x, at.z);
    }
}

/// Takes `player`, moved by `action`, to the frame it went into, if it left its own, and pushes
/// it back from the edge of the open space. Returns the crossing.
pub(super) fn cross_frames(
    player: &mut Player,
    world: &ChunkMap,
    action: &PlayerFrameInput,
    delta: f32,
) -> Option<Crossing> {
    let solar = world.solar()?;
    // held to the blocks, or to its vehicle
    let held = player.sitting.is_some() || player.sleeping.is_some() || player.deck.is_some();
    if held || player.is_dead() {
        return None;
    }
    if player.riding.is_some() {
        // a mount does not leave the world
        player.position.y = player.position.y.min(solar.ceiling as f32);
        return None;
    }
    if player.is_flying {
        let push = solar.push_back(player.position, Vec3::ZERO);
        player.position += (push * FLYER_BACK / EDGE_PUSH).clamp_length_max(FLYER_MOST) * delta;
    } else {
        let pull = solar.sun_pull(player.position) * GRAVITY.abs();
        player.velocity += (pull + solar.push_back(player.position, player.velocity)) * delta;
    }
    let clock = world.planet_clock();
    let time = clock.at(action.sim_tick? as f64);
    let running = clock.is_running();
    let crossing = solar.crossing(player.position, time, running, &mut player.sky_anchor)?;
    let_go_of_places(player);
    player.portal_rest = None;
    player.position = crossing.point(player.position);
    // a flyer has no momentum
    player.velocity = if player.is_flying {
        Vec3::ZERO
    } else {
        crossing.velocity(player.velocity)
    };
    player.on_ground = false;
    player.gravity = nearest_gravity(crossing.turn * player.gravity.pull().as_vec3());
    let camera = &mut player.camera_transform;
    camera.translation = crossing.point(camera.translation);
    camera.rotation = crossing.turn * camera.rotation;
    Some(crossing)
}

#[cfg(test)]
mod tests {
    use bevy::math::IVec2;

    use super::*;
    use crate::messages::NetworkAction;
    use crate::players::{game_mode::GameMode, movement::simulate_player_movement};
    use crate::world::solar::{test_system, PlanetClock};
    use crate::world::{Bodies, Vault};

    fn space() -> (Solar, ChunkMap) {
        let solar = test_system();
        let mut world = ChunkMap::default();
        world.set_bodies(Bodies::default().with_solar(Some(solar.clone())));
        world.set_vault(Vault::new(400, 1500));
        world.set_planet_clock(PlanetClock::running(9000, 50));
        (solar, world)
    }

    fn step(player: &mut Player, world: &ChunkMap, tick: u64, keys: &[NetworkAction]) -> bool {
        let input = PlayerFrameInput {
            delta_ms: 16,
            inputs: keys.iter().cloned().collect(),
            camera: player.camera_transform,
            sim_tick: Some(tick),
            ..Default::default()
        };
        let outcome = simulate_player_movement(player, world, &input);
        outcome.crossed.is_some()
    }

    /// The bug caught: a player leaving the world, or meeting a planet, held there by chunks that
    /// are only missing, stopped, or turned about.
    #[test]
    fn a_drifter_goes_out_of_the_world_keeping_its_speed_and_its_sky() {
        let (solar, world) = space();
        let mut player = Player {
            position: Vec3::new(900.0, 1605.0, 400.0),
            velocity: Vec3::new(4.0, 25.0, 0.0),
            sky_anchor: IVec2::ZERO,
            ..Default::default()
        };
        let star = Vec3::new(0.2, 0.4, -0.8).normalize();
        let seen = |player: &Player, tick: u64| {
            let time = world.planet_clock().at(tick as f64);
            let view = solar.view(player.position, time, player.sky_anchor);
            player.camera_transform.rotation.inverse() * view.direction(star)
        };
        let mut crossed = 0;
        for tick in 100..200 {
            let (before, epoch) = (seen(&player, tick), player.teleport_epoch);
            if step(&mut player, &world, tick, &[]) {
                crossed += 1;
                assert!(
                    before.distance(seen(&player, tick)) < 0.02,
                    "the sky turned"
                );
                assert_eq!(player.teleport_epoch, epoch);
            }
        }
        assert_eq!(crossed, 1);
        assert_eq!(solar.frame_of(player.position), Frame::Space);
        let speed = Vec3::new(4.0, 25.0, 0.0).length();
        assert!(
            (player.velocity.length() - speed).abs() < 0.5,
            "{}",
            player.velocity
        );
        let away = (player.position - solar.centre).normalize();
        assert!(player.velocity.dot(away) > 20.0, "still going up");
    }

    #[test]
    fn a_drifter_the_moon_comes_upon_goes_into_its_frame_and_falls_behind() {
        let (solar, world) = space();
        let moon = &solar.planets[0];
        let time = world.planet_clock().at(100.0);
        let ahead = moon.orbit.velocity(time).normalize();
        let mut player = Player {
            position: solar.place(moon, time) + ahead * (moon.domain() + 2.0),
            ..Default::default()
        };
        let crossed = (100..160).any(|tick| step(&mut player, &world, tick, &[]));
        assert!(crossed);
        assert_eq!(solar.frame_of(player.position), Frame::Planet(0));
        // the moon comes at it: it goes toward the moon's ground
        assert!(player.velocity.dot(ahead) < -15.0, "{}", player.velocity);
    }

    #[test]
    fn a_rider_does_not_leave_the_world_and_a_flyer_comes_back_from_its_edge() {
        let (solar, world) = space();
        let mut flyer = Player {
            position: solar.centre + Vec3::X * (solar.edge + 400.0),
            game_mode: GameMode::Creative,
            is_flying: true,
            ..Default::default()
        };
        for tick in 0..600 {
            step(&mut flyer, &world, tick, &[]);
        }
        let out = flyer.position.distance(solar.centre);
        assert!(out < solar.edge + 100.0, "still {out} away");
        let mut rider = Player {
            position: Vec3::new(0.0, 1700.0, 0.0),
            riding: Some(crate::players::riding::Riding::flyer(
                1,
                crate::world::MobKind::Horse,
                0,
                0.0,
            )),
            ..Default::default()
        };
        assert!(!step(&mut rider, &world, 0, &[]));
        assert!(rider.position.y <= solar.ceiling as f32);
    }
}

/// Through a portal whose twin is in another frame of the solar system (`docs/rfcs/portal-far.md`,
/// section 4): the passage is the transform between the two portals, and all that depends on the
/// frame follows the new place.
#[cfg(test)]
mod through_portals {
    use bevy::math::{IVec2, IVec3};
    use bevy::transform::components::Transform;

    use super::*;
    use crate::messages::NetworkAction;
    use crate::players::movement::{simulate_player_movement, MovementOutcome};

    /// A player standing on the floor whose top is at `top`, at x = 1, z = 0.5, looking north.
    fn standing(top: i32) -> Player {
        let at = bevy::math::Vec3::new(1.0, top as f32 + 0.9, 0.5);
        let mut player = Player::new(
            1,
            "tester".into(),
            at,
            Transform::from_translation(at + Vec3::Y * 0.8).looking_to(Vec3::NEG_Z, Vec3::Y),
        );
        player.on_ground = true;
        player
    }

    /// One input of 16 ms at the tick `tick`, the camera at the eyes.
    fn step(
        player: &mut Player,
        world: &ChunkMap,
        tick: u64,
        keys: &[NetworkAction],
    ) -> MovementOutcome {
        player.camera_transform.translation = player.position + Vec3::Y * 0.8;
        let input = PlayerFrameInput {
            delta_ms: 16,
            inputs: keys.iter().cloned().collect(),
            camera: player.camera_transform,
            sim_tick: Some(tick),
            ..Default::default()
        };
        simulate_player_movement(player, world, &input)
    }

    /// The bug caught: a player walking from the moon to the Earth through a portal keeping
    /// something of the moon (its weight, its sky, its frame), crossing frames again on the next
    /// step, or thrown by the speed of the moon on its orbit.
    #[test]
    fn walking_from_the_moon_to_the_earth_through_a_portal_ends_on_the_earth_with_its_state() {
        for round in [true, false] {
            let (world, floors) = ChunkMap::earth_and_moon(round);
            let solar = world.solar().expect("a solar system").clone();
            let mut player = standing(floors.moon);
            // its Earth, last left from far away
            player.sky_anchor = IVec2::new(5, -3);
            for tick in 0..20 {
                step(&mut player, &world, tick, &[]);
            }
            assert_eq!(solar.frame_of(player.position), Frame::Planet(0));
            let moon_weight = player.weight;
            assert!(moon_weight < 1.0, "{moon_weight}");
            let (mut passed, mut walking) = (None, 0.0f32);
            for tick in 20..200 {
                let outcome = step(&mut player, &world, tick, &[NetworkAction::MoveForward]);
                assert!(outcome.crossed.is_none(), "crossed frames at {tick}");
                if outcome.turned.is_some() {
                    assert!(passed.is_none(), "through twice");
                    passed = Some(tick);
                    assert!(
                        player.velocity.length() <= walking + 0.5,
                        "{} after {walking}",
                        player.velocity
                    );
                } else if passed.is_none() {
                    walking = walking.max(player.velocity.length());
                }
            }
            assert!(
                passed.is_some(),
                "never went through: {} round {round}",
                player.position
            );
            // on the Earth, west of its portal, walking on its floor
            assert_eq!(solar.frame_of(player.position), Frame::Earth);
            assert!(player.position.x < 6.0, "{}", player.position);
            assert!(player.on_ground);
            assert!((player.position.y - (floors.earth as f32 + 0.9)).abs() < 0.01);
            assert_eq!(player.gravity, crate::gravity::Gravity::Down);
            assert!(player.weight > moon_weight, "{}", player.weight);
            assert!(world.breathable_air_at(player.position));
            if !round {
                // the sky of the land it stands on
                let at = player.position;
                assert_eq!(player.sky_anchor, Solar::anchor_of(at.x, at.z));
            }
        }
    }

    /// The bug caught: a player coming out on the moon from the Earth taking the Earth's weight
    /// along, or crossing frames on the next step.
    #[test]
    fn walking_from_the_earth_to_the_moon_through_a_portal_ends_on_the_moon() {
        for round in [true, false] {
            let (world, floors) = ChunkMap::earth_and_moon(round);
            let solar = world.solar().expect("a solar system").clone();
            let mut player = standing(floors.earth);
            player.position = Vec3::new(7.0, floors.earth as f32 + 0.9, 1.0);
            player.camera_transform = player.camera_transform.looking_to(Vec3::X, Vec3::Y);
            let mut passed = false;
            for tick in 0..200 {
                let outcome = step(&mut player, &world, tick, &[NetworkAction::MoveForward]);
                assert!(outcome.crossed.is_none(), "crossed frames at {tick}");
                passed |= outcome.turned.is_some();
            }
            assert!(
                passed,
                "never went through: {} round {round}",
                player.position
            );
            assert_eq!(solar.frame_of(player.position), Frame::Planet(0));
            assert!(player.position.z > 0.0, "{}", player.position);
            assert!(player.on_ground);
            assert!(player.weight < 1.0, "{}", player.weight);
            assert!(!world.breathable_air_at(player.position));
        }
    }

    /// The bug caught: a player come out of a portal high over the flat Earth, over the heights
    /// where the sky stays still for who climbs, drawing the sky of the land it last left the
    /// Earth from, thousands of blocks away, which turns back at once as it goes down.
    #[test]
    fn out_of_a_portal_high_over_the_flat_earth_the_sky_is_that_of_the_land_under() {
        use crate::world::{BlockId, FaceDirection, Portal, PortalColor};
        let (mut world, floors) = ChunkMap::earth_and_moon(false);
        let solar = world.solar().expect("a solar system").clone();
        // The orange portal on a tower far from the land the player last left, over the sky
        let (x, top) = (3000, solar.sky + 100);
        world.load_region(
            IVec3::new(x - 8, top - 40, -8),
            IVec3::new(x + 16, top + 40, 8),
        );
        world.fill_box(
            IVec3::new(x - 8, top - 1, -8),
            IVec3::new(x + 10, top - 1, 8),
            BlockId::Stone,
        );
        world.fill_box(
            IVec3::new(x + 10, top, -4),
            IVec3::new(x + 10, top + 4, 4),
            BlockId::Stone,
        );
        world.portals_mut().insert(Portal {
            owner: 7,
            color: PortalColor::Orange,
            anchor: IVec3::new(x + 10, top, 0),
            face: FaceDirection::MinusX,
            up: FaceDirection::PlusY,
        });
        let mut player = standing(floors.moon);
        player.sky_anchor = IVec2::ZERO;
        let tower = Solar::anchor_of(x as f32, 0.0);
        assert_ne!(tower, player.sky_anchor);
        for tick in 0..200 {
            step(&mut player, &world, tick, &[NetworkAction::MoveForward]);
        }
        assert_eq!(solar.frame_of(player.position), Frame::Earth);
        assert!(player.position.y > solar.sky as f32, "{}", player.position);
        assert_eq!(player.sky_anchor, tower);
    }

    /// The bug caught: a player come out of a portal on the Earth from a station in the open
    /// space keeping the Earth it last left from, whose sky it drew over land thousands of
    /// blocks away.
    #[test]
    fn out_of_a_portal_from_the_open_space_onto_the_earth_the_sky_is_that_of_the_land_under() {
        let (world, floors) = ChunkMap::earth_and_moon(false);
        let solar = world.solar().expect("a solar system").clone();
        let station = Vec3::new(0.5, solar.floor as f32 + 20.0, 0.5);
        assert_eq!(solar.frame_of(station), Frame::Space);
        let mut player = standing(floors.moon);
        player.sky_anchor = IVec2::ZERO;
        let (x, high) = (3000.5, solar.sky as f32 + 100.0);
        player.position = Vec3::new(x, high, 0.5);
        assert_eq!(solar.frame_of(player.position), Frame::Earth);
        come_through_portal(&mut player, &world, station);
        assert_eq!(player.sky_anchor, Solar::anchor_of(x, 0.5));
    }
}
