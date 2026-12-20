use bevy::math::{IVec2, IVec3, Vec2, Vec3};

use super::*;
use crate::world::solar::station::{alcove_cell, OrbitKind};
use crate::world::solar::{round_test_system, sunny_test_system, test_system};
use crate::world::{BlockData, BlockDirection, Bodies};

const TIME: f64 = 91_700.25;

/// The cell of the ground the stations of the tests hang over, in the middle of the first
/// sheet of a round Earth.
const GROUND: IVec3 = IVec3::new(37, 70, -21);

/// The systems of the tests: flat without a sun, flat around a sun, round, round around a sun.
fn systems() -> [Solar; 4] {
    let mut sunny_round = round_test_system();
    sunny_round.sun = sunny_test_system().sun;
    [
        test_system(),
        sunny_test_system(),
        round_test_system(),
        sunny_round,
    ]
}

/// `solar` with a station of `kind` founded halfway up the orbits over the top of `ground`.
fn over(solar: &Solar, kind: OrbitKind, ground: IVec3) -> Solar {
    let (lowest, highest) = solar.station_radii();
    let way = (solar.earth_point(ground.as_vec3() + 0.5, TIME) - solar.centre).normalize();
    let at = solar.centre + way * (lowest + highest) / 2.0;
    let station = solar
        .found_station((0, "Spire"), kind, at, (TIME, TIME as u64))
        .unwrap_or_else(|why| panic!("{kind:?} over {ground}: {why:?}"));
    let mut solar = solar.clone();
    solar.stations.push(station);
    solar
}

/// A map of `solar` loaded around `GROUND` and up to over it.
fn map(solar: &Solar) -> ChunkMap {
    let mut chunks =
        ChunkMap::with_loaded_region(GROUND - IVec3::splat(48), GROUND + IVec3::new(48, 96, 48));
    chunks.set_bodies(Bodies::default().with_solar(Some(solar.clone())));
    chunks.set_earth(solar.land);
    chunks
}

/// A cell of the alcove of the first station, off its middle.
fn aboard(solar: &Solar) -> IVec3 {
    alcove_cell(solar.stations[0].alcove) + IVec3::new(12, -7, 30)
}

/// The bugs caught: a thread hung from a station that goes round the Earth, which would sweep
/// its cable across the ground, from a point out of every station, or two threads from one
/// station.
#[test]
fn an_orbital_anchor_holds_only_in_a_fixed_station_without_one() {
    for solar in systems() {
        let fixed = over(&solar, OrbitKind::Fixed, GROUND);
        let chunks = map(&fixed);
        assert_eq!(may_lay(&chunks, End::Orbital, aboard(&fixed)), Ok(0));
        for out in [GROUND, (solar.centre + Vec3::X * 3000.0).as_ivec3()] {
            assert_eq!(
                may_lay(&chunks, End::Orbital, out),
                Err(ThreadRefusal::NotInStation),
                "{out}"
            );
        }
        let mut anchored = fixed.clone();
        anchored.stations[0].thread.orbital = Some(aboard(&fixed));
        let other = aboard(&fixed) + IVec3::X;
        assert_eq!(anchored.orbital_station(other), Err(ThreadRefusal::Taken));
        let circling = over(&solar, OrbitKind::Low, GROUND);
        assert_eq!(
            circling.orbital_station(aboard(&circling)),
            Err(ThreadRefusal::NotFixed)
        );
    }
}

/// The bugs caught: a ground anchor that holds the thread of a station hanging elsewhere, one
/// under a roof the cable would go through, one in the sky or in a station, or a second ground
/// anchor for one station; and a refusal that does not lead to the place under the station.
#[test]
fn a_ground_anchor_holds_under_its_fixed_station_and_under_the_open_sky_only() {
    for solar in systems() {
        let solar = over(&solar, OrbitKind::Fixed, GROUND);
        let mut chunks = map(&solar);
        let under = solar
            .ground_under(
                &solar.stations[0],
                Vec2::new(GROUND.x as f32, GROUND.z as f32),
            )
            .expect("a fixed station hangs over a column");
        assert!(
            under.distance(Vec2::new(GROUND.x as f32, GROUND.z as f32) + 0.5) < 2.0,
            "{under}"
        );
        assert_eq!(may_lay(&chunks, End::Ground, GROUND), Ok(0));
        let aside = GROUND + IVec3::new(GROUND_REACH as i32 / 2, 0, -3);
        assert_eq!(may_lay(&chunks, End::Ground, aside), Ok(0), "near it");

        let far = GROUND + IVec3::X * (GROUND_REACH as i32 * 4);
        let Err(ThreadRefusal::NoStationOver {
            nearest: Some(nearest),
        }) = may_lay(&chunks, End::Ground, far)
        else {
            panic!(
                "far from the station: {:?}",
                may_lay(&chunks, End::Ground, far)
            );
        };
        let column = IVec2::new(GROUND.x, GROUND.z);
        assert!(
            (nearest - column).abs().max_element() <= 2,
            "the refusal names the column under it: {nearest}"
        );
        for high in [GROUND.with_y(solar.ceiling + 4), aboard(&solar)] {
            assert_eq!(
                may_lay(&chunks, End::Ground, high),
                Err(ThreadRefusal::NotOnEarth),
                "{high}"
            );
        }

        let roof = GROUND + IVec3::Y * 60;
        chunks.set_block(roof, BlockData::new(BlockId::Stone, BlockDirection::Front));
        assert_eq!(
            may_lay(&chunks, End::Ground, GROUND),
            Err(ThreadRefusal::Roofed)
        );
        assert_eq!(may_lay(&chunks, End::Ground, roof + IVec3::Y), Ok(0));

        let mut anchored = solar.clone();
        anchored.stations[0].thread.ground = Some(aside);
        assert_eq!(anchored.ground_station(GROUND), Err(ThreadRefusal::Taken));
        // a station that goes round hangs over no place
        let circling = over(&test_system(), OrbitKind::Low, GROUND);
        assert!(matches!(
            circling.ground_station(GROUND),
            Err(ThreadRefusal::NoStationOver { nearest: None })
        ));
    }
}

/// The bugs caught: a thread whose cabin would jump, or stop, where it goes from a frame to the
/// next, or whose ends are not on its anchors, at any hour of the turning Earth.
#[test]
fn the_path_of_a_thread_goes_on_unbroken_through_the_frames_from_anchor_to_anchor() {
    for solar in systems() {
        let mut solar = over(&solar, OrbitKind::Fixed, GROUND);
        assert_eq!(solar.thread_path(0, TIME), None, "unlinked: no path");
        let orbital = aboard(&solar);
        solar.stations[0].thread = Thread {
            orbital: Some(orbital),
            ground: Some(GROUND),
        };
        let anchor = Solar::anchor_of(GROUND.x as f32, GROUND.z as f32);
        for hour in [0.0, 5.5, 13.0] {
            let time = TIME + hour * crate::DAY_DURATION_IN_TICKS as f64 / 24.0;
            let [earth, space, station] = solar.thread_path(0, time).expect("linked");
            // its ends on its anchors
            assert!(
                earth
                    .from
                    .distance(GROUND.as_vec3() + Vec3::new(0.5, 1.0, 0.5))
                    < 1e-3
            );
            assert!(station.to.distance(orbital.as_vec3() + 0.5) < 1e-3);
            for (leg, point) in [
                (earth, earth.from),
                (space, space.from),
                (space, space.to),
                (station, station.from),
            ] {
                assert_eq!(solar.frame_of(point), leg.frame, "{point} at {hour} h");
            }
            // the climber who leaves the Earth at the top of its leg comes out where the next
            // starts
            let crossing = solar
                .crossing(earth.to, time, true, &mut anchor.clone())
                .expect("one leaves the Earth there");
            assert!(
                crossing.point(earth.to).distance(space.from) < 0.5,
                "out of the Earth at {hour} h: {} for {}",
                crossing.point(earth.to),
                space.from
            );
            // and coming into the station's domain along it, it is on the station's leg
            // (on a flat Earth, whose frame reaches as high as the lowest stations, one may
            // leave it already in the station's domain: the leg in the open space has no length)
            let [_, _, hold] = solar.thread_in_space(0, time).expect("linked");
            let way = (hold - space.from).normalize();
            let inside = space.to + way * 2.0;
            let crossing = solar
                .crossing(inside, time, true, &mut IVec2::default())
                .expect("one comes into the station there");
            let along = station.from + (station.to - station.from).normalize() * 2.0;
            assert!(
                crossing.point(inside).distance(along) < 0.5,
                "into the station at {hour} h: {} for {along}",
                crossing.point(inside)
            );
            let [ball, out, hold] = solar.thread_in_space(0, time).expect("linked");
            assert!(ball.distance(solar.centre) < out.distance(solar.centre));
            assert!(out.distance(space.from) < 1e-3);
            assert!(hold.distance(solar.view(station.to, time, anchor).at) < 0.5);
        }
    }
}
