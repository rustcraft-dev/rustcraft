use super::*;
use crate::players::blocks::PORTAL_GUN_REACH;
use crate::world::solar::{round_test_system, sunny_test_system, test_system, PlanetClock};
use crate::world::{BlockId, Bodies, Sheets};
use bevy::math::Vec2;

const TIME: f64 = 9000.0;

fn sight<'a>(world: &'a ChunkMap, surface: Option<&'a dyn Fn(i32, i32) -> i32>) -> Sight<'a> {
    Sight {
        world,
        time: TIME,
        anchor: IVec2::ZERO,
        surface,
    }
}

/// The ground of the generation, flat at the sea.
fn sea(_: i32, _: i32) -> i32 {
    crate::world::SEA_LEVEL
}

/// A map of the solar system `solar`, round if it has a land, with no chunk loaded.
fn space(solar: Solar) -> ChunkMap {
    let mut world = ChunkMap::default();
    let land = solar.land;
    world.set_bodies(Bodies::default().with_solar(Some(solar)));
    world.set_earth(land);
    world.set_planet_clock(PlanetClock::Still(TIME as u64));
    world
}

/// How far `point` is from the line from `origin` along `way` (a unit), ahead of it.
fn off_line(origin: Vec3, way: Vec3, point: Vec3) -> f32 {
    let along = (point - origin).dot(way);
    assert!(along > 0.0, "{point} is behind {origin}");
    (point - (origin + way * along)).length()
}

fn ground(end: &Result<FarEnd, FarRefusal>) -> Vec3 {
    match end {
        Ok(FarEnd::Ground { at, .. }) => *at,
        other => panic!("not on the ground: {other:?}"),
    }
}

/// A corridor along -z, its chunks loaded, with a stone wall across it `far` blocks away.
fn corridor(far: i32) -> ChunkMap {
    let mut world =
        ChunkMap::with_loaded_region(IVec3::new(-8, 0, -far - 16), IVec3::new(8, 31, 8));
    world.fill_box(
        IVec3::new(-4, 8, -far),
        IVec3::new(4, 16, -far),
        BlockId::Stone,
    );
    world
}

#[test]
fn a_far_shot_hits_a_wall_far_beyond_the_reach_of_the_near_shot() {
    let far = 3 * PORTAL_GUN_REACH as i32;
    let world = corridor(far);
    let eye = Vec3::new(0.5, 12.5, 0.5);
    let trace = trace(&sight(&world, None), eye, Vec3::NEG_Z);
    let Ok(FarEnd::Face {
        cell, face, hit, ..
    }) = trace.end
    else {
        panic!("{:?}", trace.end);
    };
    assert_eq!(
        (cell, face),
        (IVec3::new(0, 12, -far), FaceDirection::PlusZ)
    );
    assert!(off_line(eye, Vec3::NEG_Z, hit) < 1e-3);
    assert!(trace.length > PORTAL_GUN_REACH);
    assert!(trace.legs.iter().all(|leg| leg.frame == Frame::Earth));
    // the gun's aim sees it too
    let aimed = aimed(&world, eye, Vec3::NEG_Z, 2.0 * far as f32).map(|aimed| aimed.position);
    assert_eq!(aimed, Some(cell));
}

#[test]
fn past_the_loaded_chunks_a_shot_lands_where_it_meets_the_surface_of_the_generation() {
    let world = ChunkMap::with_loaded_region(IVec3::splat(-16), IVec3::splat(15));
    let eye = Vec3::new(0.5, 100.5, 0.5);
    let way = Vec3::new(1.0, -0.1, 0.3).normalize();
    let trace = trace(&sight(&world, Some(&sea)), eye, way);
    let at = ground(&trace.end);
    assert!(off_line(eye, way, at) < 0.1, "{at}");
    assert!(
        (at.y - (crate::world::SEA_LEVEL + 1) as f32).abs() < 0.5,
        "{at}"
    );
    assert!(!world.is_chunk_loaded(global_block_to_chunk_pos(&at.floor().as_ivec3())));
    // the way around it, to walk again once its chunks are made, goes through it
    let Ok(FarEnd::Ground { approach, .. }) = &trace.end else {
        unreachable!()
    };
    assert!(approach.first().unwrap().y > at.y && approach.last().unwrap().y < at.y);
    assert!(trace
        .end
        .as_ref()
        .unwrap()
        .chunks()
        .contains(&trace.end.as_ref().unwrap().chunk()));
}

#[test]
fn without_a_ground_known_a_shot_past_the_loaded_chunks_meets_nothing() {
    let world = ChunkMap::with_loaded_region(IVec3::splat(-16), IVec3::splat(15));
    let way = Vec3::new(1.0, -0.1, 0.0).normalize();
    let trace = trace(&sight(&world, None), Vec3::new(0.5, 100.5, 0.5), way);
    assert_eq!(trace.end, Err(FarRefusal::Nothing));
}

#[test]
fn on_a_round_world_a_shot_goes_straight_on_the_ball_not_in_the_flat_map() {
    let mut world = ChunkMap::default();
    let sheets = Sheets::earth();
    world.set_earth(Some(sheets));
    let eye = Vec3::new(100.5, 80.5, 0.5);
    let way = Vec3::new(1.0, -0.1, 0.0).normalize();
    let trace = trace(&sight(&world, Some(&sea)), eye, way);
    let at = ground(&trace.end);
    // in the flat map it would have met the ground nearer: the ball falls away under it
    let top = (crate::world::SEA_LEVEL + 1) as f32;
    let flat = eye + way * ((eye.y - top) / -way.y);
    assert!(at.distance(eye) > 1.1 * flat.distance(eye), "{at} {flat}");
    // on the ball, it is on the straight line from the eye along the aim
    let (from, turn, _) = sheets.on_ball(eye);
    let along = (turn * way.as_dvec3()).as_vec3();
    let landed = sheets.on_ball(at).0.as_vec3();
    assert!(off_line(from.as_vec3(), along, landed) < 1.0, "{landed}");
}

#[test]
fn from_a_moon_a_shot_aimed_at_the_earth_lands_on_the_land_under_its_aim() {
    let solar = test_system();
    let world = space(solar.clone());
    let moon = &solar.planets[0];
    let place = solar.place(moon, TIME);
    // the moon turns not: its map's axes are those of space
    let toward = (solar.centre - place).normalize();
    let eye = moon.body.middle() + toward * (moon.body.half + 2.0);
    assert_eq!(solar.frame_of(eye), Frame::Planet(0));
    let trace = trace(&sight(&world, Some(&sea)), eye, toward);
    let frames: Vec<Frame> = trace.legs.iter().map(|leg| leg.frame).collect();
    assert_eq!(frames.first(), Some(&Frame::Planet(0)), "{frames:?}");
    assert!(frames.contains(&Frame::Space), "{frames:?}");
    assert_eq!(frames.last(), Some(&Frame::Earth), "{frames:?}");
    // the land there, wrapped on the ball, is on the line of the aim
    let at = ground(&trace.end);
    let column = Vec2::new(at.x, at.z);
    let high = solar.earth + at.y - crate::world::SEA_LEVEL as f32;
    let landed =
        solar.centre + solar.earth_turn(TIME) * solar.way_to_column(column, IVec2::ZERO) * high;
    let from = solar.view(eye, TIME, IVec2::ZERO).at;
    assert!(off_line(from, toward, landed) < 2.0, "{landed}");
    assert!(trace.flight_ticks() > flight_ticks(0.0));
}

#[test]
fn from_a_moon_of_sheets_a_shot_aimed_at_the_round_earth_lands_where_it_aims() {
    let solar = round_test_system();
    let world = space(solar.clone());
    let moon = &solar.planets[0];
    let sheets = moon.sheets.unwrap();
    let toward = (solar.centre - solar.place(moon, TIME)).normalize();
    let column = sheets.column_under(toward.as_dvec3());
    let eye = Vec3::new(column.x as f32, (sheets.sea + 3) as f32, column.y as f32);
    assert_eq!(solar.frame_of(eye), Frame::Planet(0));
    let view = solar.view(eye, TIME, IVec2::ZERO);
    let way = (solar.centre - view.at).normalize();
    let trace = trace(&sight(&world, Some(&sea)), eye, view.direction(way));
    assert_eq!(trace.legs.last().map(|leg| leg.frame), Some(Frame::Earth));
    let at = ground(&trace.end);
    let landed = solar.view(at, TIME, IVec2::ZERO).at;
    assert!(off_line(view.at, way, landed) < 2.0, "{landed}");
}

#[test]
fn a_shot_into_the_sun_burns() {
    let mut solar = sunny_test_system();
    solar.planets.clear();
    let world = space(solar.clone());
    let sun = solar.sun_place(TIME).unwrap();
    let toward = (sun - solar.centre).normalize();
    let eye = solar.centre + toward * 4000.0;
    assert_eq!(solar.frame_of(eye), Frame::Space);
    let trace = trace(&sight(&world, None), eye, toward);
    assert_eq!(trace.end, Err(FarRefusal::Sun));
    assert!(trace.legs.iter().any(|leg| leg.frame == Frame::Sun));
}

#[test]
fn a_shot_into_the_empty_space_meets_nothing() {
    let mut solar = test_system();
    solar.planets.clear();
    let world = space(solar.clone());
    let eye = solar.centre + Vec3::Z * 5000.0;
    assert_eq!(solar.frame_of(eye), Frame::Space);
    let trace = trace(&sight(&world, None), eye, Vec3::Z);
    assert_eq!(trace.end, Err(FarRefusal::Nothing));
}

#[test]
fn a_longer_shot_flies_longer_up_to_the_longest_flight() {
    let ticks = [0.0, 3000.0, 30_000.0, 1e7, 1e9].map(flight_ticks);
    assert!(ticks.windows(2).all(|pair| pair[0] <= pair[1]), "{ticks:?}");
    assert!(ticks[0] < ticks[2]);
    assert_eq!(ticks[3], ticks[4]);
}

/// A stone floor at y = 10, x and z in -8..=8, its chunks loaded.
fn floor() -> ChunkMap {
    let mut world = ChunkMap::with_loaded_region(IVec3::splat(-32), IVec3::splat(31));
    world.fill_box(IVec3::new(-8, 10, -8), IVec3::new(8, 10, 8), BlockId::Stone);
    world
}

#[test]
fn a_shot_landed_on_a_ground_told_roughly_settles_on_the_floor_its_chunks_hold() {
    let world = floor();
    let way = Vec3::new(0.2, -1.0, 0.1).normalize();
    // the ground was thought ten blocks higher
    let at = Vec3::new(0.5, 21.0, 0.5);
    let approach = (-4..=2).map(|i| at + way * (6 * i) as f32).collect();
    let end = FarEnd::Ground {
        at,
        direction: way,
        approach,
    };
    let (cell, face, hit, direction) = settle(&world, &end).unwrap();
    assert_eq!((cell.y, face), (10, FaceDirection::PlusY));
    let portal = snap(
        &world,
        world.portals(),
        1,
        PortalColor::Blue,
        cell,
        face,
        hit,
        direction,
    );
    let portal = portal.expect("a portal on the floor");
    assert_eq!(portal.face, FaceDirection::PlusY);
    assert!(portal.cells().all(|cell| cell.y == 10));
}

#[test]
fn a_portal_with_no_room_on_the_face_hit_snaps_to_the_nearest_floor() {
    let mut world = floor();
    // a pillar one block wide on the floor
    world.fill_box(IVec3::new(0, 11, 0), IVec3::new(0, 14, 0), BlockId::Stone);
    let hit = Vec3::new(0.5, 12.5, 1.0);
    let portal = snap(
        &world,
        world.portals(),
        1,
        PortalColor::Blue,
        IVec3::new(0, 12, 0),
        FaceDirection::PlusZ,
        hit,
        Vec3::NEG_Z,
    )
    .expect("a portal near the pillar");
    assert_eq!(portal.face, FaceDirection::PlusY);
    assert!(portal
        .cells()
        .all(|cell| (cell - IVec3::new(0, 12, 0)).abs().max_element() <= SNAP_REACH));
    // with nothing near, there is no room
    let empty = ChunkMap::with_loaded_region(IVec3::splat(-32), IVec3::splat(31));
    let none = snap(
        &empty,
        empty.portals(),
        1,
        PortalColor::Blue,
        IVec3::new(0, 12, 0),
        FaceDirection::PlusZ,
        hit,
        Vec3::NEG_Z,
    );
    assert_eq!(none, None);
}

/// A far shot down onto the floor, as traced past the loaded chunks, ending at `at`.
fn ground_end(at: Vec3) -> FarTrace {
    FarTrace {
        legs: Vec::new(),
        length: 3000.0,
        end: Ok(FarEnd::Ground {
            at,
            direction: Vec3::NEG_Y,
            approach: vec![at],
        }),
    }
}

fn pick(cell: IVec3) -> ScopePick {
    ScopePick {
        cell,
        face: FaceDirection::PlusY,
        hit: cell.as_vec3() + Vec3::new(0.5, 1.0, 0.5),
        direction: Vec3::new(0.0, -1.0, 0.1),
    }
}

#[test]
fn a_face_picked_in_the_scope_near_the_end_of_the_trace_is_where_the_shot_lands() {
    let at = Vec3::new(3000.5, 70.0, 0.5);
    let near = IVec3::new(3010, 64, 4);
    let picked = ground_end(at).picked(Some(&pick(near)), &Globes::default());
    let Ok(FarEnd::Face {
        cell,
        face,
        hit,
        direction,
    }) = picked.end
    else {
        panic!("not on the face picked: {:?}", picked.end);
    };
    assert_eq!((cell, face), (near, FaceDirection::PlusY));
    // on the face, its way a unit
    assert_eq!(hit.y, (near.y + 1) as f32);
    assert!((direction.length() - 1.0).abs() < 1e-5);
}

#[test]
fn a_face_picked_far_from_the_end_of_the_trace_or_not_numbers_is_ignored() {
    let at = Vec3::new(3000.5, 70.0, 0.5);
    let traced = ground_end(at);
    let far = IVec3::new(3000, 64, 0) + IVec3::X * (PICK_REACH as i32 + 8);
    assert_eq!(
        traced.clone().picked(Some(&pick(far)), &Globes::default()),
        traced
    );
    let mut broken = pick(IVec3::new(3000, 64, 0));
    broken.direction = Vec3::NAN;
    assert_eq!(
        traced.clone().picked(Some(&broken), &Globes::default()),
        traced
    );
    broken = pick(IVec3::new(3000, 64, 0));
    broken.hit = Vec3::INFINITY;
    assert_eq!(
        traced.clone().picked(Some(&broken), &Globes::default()),
        traced
    );
    // a trace with no end takes none
    let refused = FarTrace {
        end: Err(FarRefusal::Sun),
        ..traced
    };
    assert_eq!(
        refused
            .clone()
            .picked(Some(&pick(IVec3::new(3000, 64, 0))), &Globes::default()),
        refused
    );
}

#[test]
fn a_picked_point_off_its_face_is_put_on_it() {
    let cell = IVec3::new(3000, 64, 0);
    let mut off = pick(cell);
    off.hit = Vec3::new(3009.0, 90.0, -7.0);
    let picked = ground_end(Vec3::new(3000.5, 70.0, 0.5)).picked(Some(&off), &Globes::default());
    let Ok(FarEnd::Face { hit, .. }) = picked.end else {
        panic!("{:?}", picked.end);
    };
    let low = cell.as_vec3();
    assert!(
        hit.cmpge(low).all() && hit.cmple(low + Vec3::ONE).all(),
        "{hit}"
    );
    assert_eq!(hit.y, low.y + 1.0);
}

/// The floor of `floor`, with a room shut all round on it: stone walls from x and z -3 to 3, y
/// 11 to 12, hollow inside, under a roof of glass at y = 13, on which no portal stands.
fn shut_room() -> ChunkMap {
    let mut world = floor();
    for side in [-3, 3] {
        world.fill_box(
            IVec3::new(side, 11, -3),
            IVec3::new(side, 12, 3),
            BlockId::Stone,
        );
        world.fill_box(
            IVec3::new(-3, 11, side),
            IVec3::new(3, 12, side),
            BlockId::Stone,
        );
    }
    world.fill_box(IVec3::new(-3, 13, -3), IVec3::new(3, 13, 3), BlockId::Glass);
    world
}

/// Whether `cell` is inside the room of `shut_room` or in its walls.
fn in_the_room(cell: IVec3) -> bool {
    cell.x.abs() <= 3 && cell.z.abs() <= 3 && (10..=13).contains(&cell.y)
}

#[test]
fn a_portal_snapped_from_a_roof_lands_outside_never_on_the_floor_under_it() {
    let world = shut_room();
    // onto the glass roof, where no portal stands: the floor under it is the nearest
    let roof = IVec3::new(0, 13, 0);
    let portal = snap(
        &world,
        world.portals(),
        1,
        PortalColor::Blue,
        roof,
        FaceDirection::PlusY,
        roof.as_vec3() + Vec3::new(0.5, 1.0, 0.5),
        Vec3::NEG_Y,
    )
    .expect("a portal on the floor around the room");
    assert!(
        portal.cells().all(|cell| !in_the_room(cell)),
        "{portal:?} under the roof"
    );
    assert_eq!(portal.face, FaceDirection::PlusY);
}

#[test]
fn a_face_picked_under_a_roof_or_facing_away_is_not_in_sight_of_the_scope() {
    let world = shut_room();
    let camera = Vec3::new(0.5, 13.0 + SCOPE_BACK, 0.5);
    let top = |cell: IVec3| ScopePick {
        cell,
        face: FaceDirection::PlusY,
        hit: cell.as_vec3() + Vec3::new(0.5, 1.0, 0.5),
        direction: Vec3::NEG_Y,
    };
    // the floor in the room, under the roof
    assert!(!top(IVec3::new(0, 10, 0)).in_sight(&world, camera));
    // the roof, and the floor beside the room, are seen
    assert!(top(IVec3::new(0, 13, 0)).in_sight(&world, camera));
    assert!(top(IVec3::new(6, 10, 0)).in_sight(&world, camera));
    // the bottom of the roof faces away
    let under = ScopePick {
        face: FaceDirection::MinusY,
        hit: Vec3::new(0.5, 13.0, 0.5),
        ..top(IVec3::new(0, 13, 0))
    };
    assert!(!under.in_sight(&world, camera));
    // nor is a face of the air, or one past the reach of the viewfinder
    assert!(!top(IVec3::new(0, 20, 0)).in_sight(&world, camera));
    let far = Vec3::new(0.5, 14.0 + 2.0 * (SCOPE_BACK + PICK_REACH), 0.5);
    assert!(!top(IVec3::new(0, 13, 0)).in_sight(&world, far));
}
