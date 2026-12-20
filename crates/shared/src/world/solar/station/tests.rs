use bevy::math::IVec2;

use super::*;
use crate::gravity::Gravity;
use crate::world::crystals::select_pull;
use crate::world::solar::{round_test_system, sunny_test_system, test_system, HYSTERESIS};
use crate::world::Vault;
use crate::world::{world_position_to_chunk_position, Bodies, ChunkMap, ChunkReach, Portals};
use crate::{CHUNK_SIZE, DAY_DURATION_IN_TICKS, TICKS_PER_SECOND};

const TIME: f64 = 91_700.25;
const DAY: f64 = DAY_DURATION_IN_TICKS as f64;

/// The systems of the tests: flat without a sun, flat around a sun, round.
fn systems() -> [Solar; 3] {
    [test_system(), sunny_test_system(), round_test_system()]
}

/// The ways from the middle of the Earth the stations of the tests are founded along.
fn ways() -> [Vec3; 3] {
    [
        Vec3::new(0.3, 0.8, -0.5).normalize(),
        Vec3::X,
        Vec3::new(-0.2, -0.9, 0.4).normalize(),
    ]
}

/// The point of the open space at `radius` from the middle of the Earth of `solar` along `way`.
fn out_at(solar: &Solar, way: Vec3, radius: f32) -> Vec3 {
    solar.centre + way * radius
}

/// Halfway between the lowest and the highest orbits of `solar`.
fn middle_radius(solar: &Solar) -> f32 {
    let (lowest, highest) = solar.station_radii();
    (lowest + highest) / 2.0
}

fn found(solar: &Solar, kind: OrbitKind, at: Vec3) -> Result<Station, Refusal> {
    let id = solar.stations.len() as u32;
    solar.found_station((id, "Halo"), kind, at, (TIME, TIME as u64))
}

/// `solar` with a station of `kind` founded at `at`.
fn with_station(solar: &Solar, kind: OrbitKind, at: Vec3) -> Solar {
    let station = found(solar, kind, at).unwrap_or_else(|why| panic!("{kind:?} at {at}: {why:?}"));
    let mut solar = solar.clone();
    solar.stations.push(station);
    solar
}

/// The velocity in space of what is at `at` of the map and goes at `velocity` in its frame.
fn in_space(solar: &Solar, at: Vec3, velocity: Vec3) -> Vec3 {
    let view = solar.view(at, TIME, IVec2::ZERO);
    view.turn * velocity + solar.carried(at, TIME, true, IVec2::ZERO)
}

/// The bugs caught: a traveller thrown aside, stopped or carried elsewhere as it comes into a
/// station's frame from the open space or leaves it; one sent to and fro at its edge; or whose
/// crossing a client finds otherwise than the server.
#[test]
fn a_traveller_crosses_into_a_station_and_back_keeping_its_place_in_space_and_its_motion() {
    for system in systems() {
        for (kind, way) in [OrbitKind::Low, OrbitKind::Polar, OrbitKind::Fixed]
            .into_iter()
            .zip(ways())
        {
            let founded_at = out_at(&system, way, middle_radius(&system));
            let solar = with_station(&system, kind, founded_at);
            let station = &solar.stations[0];
            let place = solar.station_place(station, TIME);
            assert!(place.distance(founded_at) < 0.5, "{kind:?}: {place}");
            // its velocity is the way it goes
            let second = TICKS_PER_SECOND as f64;
            let moved = solar.station_place(station, TIME + 0.5 * second)
                - solar.station_place(station, TIME - 0.5 * second);
            let going = solar.carried(station.middle(), TIME, true, IVec2::ZERO);
            assert!(moved.distance(going) < 0.05, "{kind:?}: {moved} {going}");

            // from the open space into it, on the side away from the Earth
            let side = (way + Vec3::new(0.2, -0.1, 0.3)).normalize();
            let at = place + side * (STATION_DOMAIN - 2.0);
            let velocity = Vec3::new(3.0, -2.0, 5.0);
            let mut anchor = IVec2::ZERO;
            let crossing = solar
                .crossing(at, TIME, true, &mut anchor)
                .expect("comes in");
            let after = crossing.point(at);
            assert_eq!(solar.frame_of(after), Frame::Station(0), "{kind:?}");
            let there = solar.view(after, TIME, anchor).at;
            assert!(there.distance(at) < 0.05, "{kind:?}: {at} then {there}");
            let then = in_space(&solar, after, crossing.velocity(velocity));
            assert!(
                then.distance(velocity) < 0.01,
                "{kind:?}: {velocity} then {then}"
            );
            assert_eq!(solar.crossing(after, TIME, true, &mut anchor), None);
            let told = solar.crossing_between(at, after, TIME, true).expect("told");
            assert!(told.point(at).distance(after) < 0.05);
            assert!(told.boost.distance(crossing.boost) < 0.01);

            // and out of it again
            let at = station.middle() + side * (STATION_DOMAIN + HYSTERESIS + 1.0);
            let was = in_space(&solar, at, velocity);
            let crossing = solar
                .crossing(at, TIME, true, &mut anchor)
                .expect("goes out");
            let after = crossing.point(at);
            assert_eq!(solar.frame_of(after), Frame::Space, "{kind:?}");
            let there = solar.view(at, TIME, anchor).at;
            assert!(
                after.distance(there) < 0.05,
                "{kind:?}: {there} then {after}"
            );
            let then = in_space(&solar, after, crossing.velocity(velocity));
            assert!(then.distance(was) < 0.01, "{kind:?}: {was} then {then}");
            assert_eq!(solar.crossing(after, TIME, true, &mut anchor), None);
            let told = solar.crossing_between(at, after, TIME, true).expect("told");
            assert!(told.point(at).distance(after) < 0.05);
            assert!(told.boost.distance(crossing.boost) < 0.01);
        }
    }
}

/// The bug caught: a fixed station that drifts over the ground, or goes away from it, as the
/// Earth turns.
#[test]
fn a_fixed_station_stays_over_the_same_place_of_the_ground() {
    let sunny = sunny_test_system();
    for way in ways() {
        let at = out_at(&sunny, way, middle_radius(&sunny));
        let solar = with_station(&sunny, OrbitKind::Fixed, at);
        let station = &solar.stations[0];
        let over = |time: f64| {
            let out = solar.station_place(station, time) - solar.centre;
            solar.earth_turn(time).inverse() * out
        };
        for hour in 1..48 {
            let time = TIME + f64::from(hour) * DAY / 24.0;
            assert!(over(time).distance(over(TIME)) < 0.5, "{way} at {hour} h");
        }
        let place = |time: f64| solar.station_place(station, time);
        assert!(
            place(TIME).distance(place(TIME + DAY / 4.0)) > 100.0,
            "it goes"
        );
    }
    // where the Earth does not turn, it stands still
    let still = test_system();
    let at = out_at(&still, Vec3::X, middle_radius(&still));
    let solar = with_station(&still, OrbitKind::Fixed, at);
    let station = &solar.stations[0];
    let place = |time: f64| solar.station_place(station, time);
    assert!(place(TIME).distance(place(TIME + DAY / 3.0)) < 0.01);
    assert_eq!(
        solar.carried(station.middle(), TIME, true, IVec2::ZERO),
        Vec3::ZERO
    );
}

/// The bug caught: orbits that go round slower nearer the Earth, or a low orbit as leant as a
/// polar one.
#[test]
fn a_low_station_nearer_the_earth_goes_round_faster_than_a_higher_one() {
    for system in systems() {
        let (lowest, highest) = system.station_radii();
        let orbit = |kind: OrbitKind, radius: f32| {
            let solar = with_station(&system, kind, out_at(&system, ways()[0], radius));
            match solar.stations[0].motion {
                Motion::Circle(orbit) => orbit,
                Motion::Fixed { .. } => panic!("a circle"),
            }
        };
        let (near, far) = (
            orbit(OrbitKind::Low, lowest + 1.0),
            orbit(OrbitKind::Low, highest - 1.0),
        );
        assert!(near.period < far.period, "{} {}", near.period, far.period);
        let poles = system.sun.map_or(Vec3::Y, |sun| sun.earth.axis);
        let polar = orbit(OrbitKind::Polar, highest - 1.0);
        assert!(polar.axis.dot(poles).abs() < 1e-3, "{}", polar.axis);
        assert!(
            far.axis.dot(poles) > 0.5,
            "the way the Earth turns: {}",
            far.axis
        );
    }
}

/// The bug caught: an alcove whose frame meets the home of a planet, the world under the
/// Earth's ceiling or the open space, where a station would take their blocks or lose its own.
#[test]
fn the_frames_of_the_alcoves_meet_no_other_frame() {
    for solar in systems() {
        let fitting: Vec<IVec2> = alcoves().filter(|a| solar.alcove_fits(*a)).collect();
        assert!(!fitting.is_empty());
        for alcove in fitting {
            let reach = STATION_DOMAIN + SLACK - 0.5;
            let mut with = solar.clone();
            with.stations.push(Station {
                id: 1,
                name: "Halo".into(),
                alcove,
                motion: Motion::Fixed { from: Vec3::X },
                founded: 0,
                thread: Thread::default(),
            });
            for i in 0..125 {
                let step = |k: i32| (k as f32 / 2.0 - 1.0) * reach;
                let at =
                    alcove_middle(alcove) + Vec3::new(step(i / 25), step(i / 5 % 5), step(i % 5));
                assert_eq!(solar.frame_of(at), Frame::Earth, "{alcove} {at}");
                assert!(at.y > solar.ceiling as f32 + HYSTERESIS, "{alcove} {at}");
                assert_eq!(with.frame_of(at), Frame::Station(0), "{alcove} {at}");
            }
            // its chunks load and are waited for as the ground's
            let (low, high) = build_cube(alcove);
            for i in 0..8 {
                let corner = IVec3::new(i & 1, i >> 1 & 1, i >> 2 & 1);
                let cell = low + (high - low) * corner;
                assert!(
                    !with.is_open(cell.div_euclid(IVec3::splat(CHUNK_SIZE))),
                    "{cell}"
                );
            }
        }
        // and a station is founded in one that fits, the others in others
        let mut solar = solar;
        for _ in 0..3 {
            let at = out_at(&solar, ways()[1], middle_radius(&solar));
            solar = with_station(&solar, OrbitKind::Low, at);
        }
        for (rank, station) in solar.stations.iter().enumerate() {
            assert!(solar.alcove_fits(station.alcove));
            assert!(solar.stations[..rank]
                .iter()
                .all(|s| s.alcove != station.alcove));
        }
    }
}

/// The bug caught: a station founded so low that its domain takes in the ground of the Earth, or
/// so high that it does the belt's, or out of the open space.
#[test]
fn a_station_whose_domain_would_reach_the_ground_or_the_belt_is_refused() {
    for solar in systems() {
        let (lowest, highest) = solar.station_radii();
        assert!(lowest < highest, "{lowest} {highest}");
        let way = ways()[0];
        let at = |radius: f32| out_at(&solar, way, radius);
        assert_eq!(
            found(&solar, OrbitKind::Low, at(lowest - 5.0)),
            Err(Refusal::TooLow)
        );
        assert_eq!(
            found(&solar, OrbitKind::Low, at(highest + 5.0)),
            Err(Refusal::TooHigh)
        );
        let ground = Vec3::new(10.0, 200.0, -30.0);
        assert_eq!(
            found(&solar, OrbitKind::Low, ground),
            Err(Refusal::NotInOpenSpace)
        );
        let belt = solar.belt.expect("a belt");
        for radius in [lowest + 1.0, highest - 1.0] {
            for kind in [OrbitKind::Low, OrbitKind::Polar, OrbitKind::Fixed] {
                let solar = with_station(&solar, kind, at(radius));
                let station = &solar.stations[0];
                for k in 0..64 {
                    let time = TIME + DAY * f64::from(k) / 8.0;
                    let out = solar.station_place(station, time) - solar.centre;
                    assert!(
                        out.length() - STATION_DOMAIN > solar.earth,
                        "{kind:?} {out}"
                    );
                    assert!(!belt.near(out, STATION_DOMAIN), "{kind:?} {out}");
                    for planet in &solar.planets {
                        let apart = solar.place(planet, time).distance(solar.centre + out);
                        assert!(apart > planet.domain() + STATION_DOMAIN, "{}", planet.id);
                    }
                }
            }
        }
    }
}

/// The bug caught: a player in a station weighed down by the world, breathing, or seeing only a
/// slice of the cube it builds in.
#[test]
fn a_station_weighs_nothing_has_no_air_and_is_reached_far_up_and_down() {
    let system = test_system();
    let solar = with_station(
        &system,
        OrbitKind::Low,
        out_at(&system, Vec3::X, middle_radius(&system)),
    );
    let middle = solar.stations[0].middle();
    let mut world = ChunkMap::default();
    world.set_bodies(Bodies::default().with_solar(Some(solar.clone())));
    world.set_vault(Vault::new(400, 1500));
    assert_eq!(world.air_at(middle), 0.0);
    for current in Gravity::ALL {
        assert_eq!(select_pull(&world, middle, current).weight, 0.0);
    }
    let distance = 4;
    let center = world_position_to_chunk_position(middle);
    let reach =
        |bodies: &Bodies| ChunkReach::new(center, distance, &Portals::default()).bodies(bodies);
    let (with, without) = (reach(world.bodies()), reach(&Bodies::default()));
    for up in [IVec3::Y, IVec3::NEG_Y] {
        let far = center + up * 15;
        assert!(with.within(far, 0), "{far}");
        assert!(!without.within(far, 0), "{far}");
    }
}

#[test]
fn stations_set_in_a_map_give_its_solar_system_anew_and_the_one_before_is_kept() {
    let system = test_system();
    let solar = with_station(
        &system,
        OrbitKind::Polar,
        out_at(&system, Vec3::X, middle_radius(&system)),
    );
    let mut world = ChunkMap::default();
    world.set_bodies(Bodies::default().with_solar(Some(system)));
    let before = world.solar().unwrap().clone();
    world.set_stations(&solar.stations);
    assert!(before.stations.is_empty());
    assert_eq!(world.solar().unwrap().stations, solar.stations);
    let middle = solar.stations[0].middle();
    assert_eq!(world.solar().unwrap().frame_of(middle), Frame::Station(0));
}

/// The bugs caught: the screen of the orbital core telling another period or speed than the
/// orbit a station is then founded on, offering an orbit the server refuses, or a share of
/// shade out of bounds; a station that never meets the night of the Earth.
#[test]
fn the_figures_of_an_orbit_are_those_of_the_station_founded_on_it() {
    for solar in systems() {
        let radius = middle_radius(&solar);
        let mut shaded = false;
        for way in ways() {
            for kind in OrbitKind::ALL {
                let at = out_at(&solar, way, radius);
                let figures = solar.orbit_figures(kind, at, TIME).unwrap();
                let station = found(&solar, kind, at).unwrap();
                assert!((0.0..=1.0).contains(&figures.shade), "{figures:?}");
                shaded |= figures.shade > 0.0;
                match station.motion {
                    Motion::Circle(orbit) => {
                        assert_eq!(figures.period, Some(orbit.period));
                        let speed = orbit.velocity(TIME).length();
                        assert!((figures.speed - speed).abs() < 1e-3 * speed, "{kind:?}");
                    }
                    // turning with the Earth where it turns, standing still where it does not
                    Motion::Fixed { .. } => {
                        assert_eq!(figures.period.is_some(), solar.sun.is_some());
                        assert_eq!(figures.speed > 0.0, solar.sun.is_some());
                    }
                }
            }
        }
        assert_eq!(shaded, solar.sun.is_some(), "the night of the Earth");
        let (lowest, _) = solar.station_radii();
        let low = out_at(&solar, ways()[0], lowest - 5.0);
        for kind in OrbitKind::ALL {
            assert_eq!(solar.orbit_figures(kind, low, TIME), Err(Refusal::TooLow));
        }
    }
}

#[test]
fn every_orbit_is_named_once_and_read_back_from_its_name() {
    for kind in OrbitKind::ALL {
        assert_eq!(OrbitKind::from_name(kind.name()), Some(kind));
    }
    let mut names = OrbitKind::NAMES.to_vec();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), OrbitKind::ALL.len());
}
