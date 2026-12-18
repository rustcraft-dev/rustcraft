use super::*;
use crate::gravity::{Gravity, Pull};
use crate::world::crystals::{select_pull, Crystal};
use crate::world::rooms::{fill, MAX_ROOM};
use crate::world::solar::station::{alcove_cell, OrbitKind};
use crate::world::solar::{test_system, Solar};
use crate::world::{BlockDirection, Bodies, Vault};

/// The side of the hollow inside of the hall of the tests: 22³ = 10 648 cells, more than a room
/// holds out of a station.
const HALL: i32 = 22;

/// The gravity generator of the content.
fn generator_id() -> BlockId {
    BlockId::from_name("gravity_generator").expect("the gravity generator of the pack space")
}

/// `test_system` with a station founded in the open space, and the middle cell of its alcove.
fn station() -> (Solar, IVec3) {
    let mut solar = test_system();
    let (lowest, highest) = solar.station_radii();
    let at = solar.centre + Vec3::X * (lowest + highest) / 2.0;
    let station = solar
        .found_station((0, "Halo"), OrbitKind::Fixed, at, (1000.0, 1000))
        .expect("founded");
    let middle = alcove_cell(station.alcove);
    solar.stations.push(station);
    (solar, middle)
}

/// A map with `solar` over it, if any, and a vault whose weight is gone far below the stations,
/// loaded around a hall of stone from `min`, hollow, `HALL` cells a side inside.
fn hall(solar: Option<Solar>, min: IVec3) -> ChunkMap {
    let max = min + IVec3::splat(HALL + 1);
    // loaded far enough around for a breach to fill its most cells before it meets a chunk not
    // loaded
    let mut chunks = ChunkMap::with_loaded_region(min - IVec3::splat(48), max + IVec3::splat(48));
    if solar.is_some() {
        chunks.set_bodies(Bodies::default().with_solar(solar));
        chunks.set_vault(Vault::new(400, 1500));
    }
    for x in min.x..=max.x {
        for y in min.y..=max.y {
            for z in min.z..=max.z {
                let pos = IVec3::new(x, y, z);
                if pos.cmpeq(min).any() || pos.cmpeq(max).any() {
                    put(&mut chunks, pos, BlockId::Stone, 0);
                }
            }
        }
    }
    chunks
}

fn put(chunks: &mut ChunkMap, pos: IVec3, id: BlockId, level: u8) {
    chunks.set_block(
        pos,
        BlockData {
            level,
            ..BlockData::new(id, BlockDirection::Front)
        },
    );
}

/// A station's hall, its generator in a wall facing in, fed `fed` (of `FED`):
/// the map, the generator's place and a cell in the middle of the hall.
fn weighed_hall(fed: u8) -> (ChunkMap, IVec3, Vec3) {
    let (solar, middle) = station();
    let min = middle - IVec3::splat(HALL / 2);
    let mut chunks = hall(Some(solar), min);
    let at = min + IVec3::new(HALL / 2, 1, 0);
    chunks.set_block(
        at,
        BlockData {
            level: fed,
            ..BlockData::new(generator_id(), BlockDirection::Back)
        },
    );
    chunks.update_gravity_rooms([at], None, usize::MAX);
    (chunks, at, middle.as_vec3() + 0.5)
}

/// The bug caught: a station's hangar too large to hold air, or a hall on the ground that holds
/// it past the limit of the rooms there.
#[test]
fn a_room_of_ten_thousand_cells_is_sealed_in_a_station_and_open_on_the_ground() {
    let cells = (HALL * HALL * HALL) as usize;
    assert!(cells > MAX_ROOM);
    let (solar, middle) = station();
    let min = middle - IVec3::splat(HALL / 2);
    let aboard = fill(&hall(Some(solar), min), min + IVec3::ONE);
    assert!(aboard.sealed);
    assert_eq!(aboard.cells.len(), cells);

    let ground = IVec3::new(0, 20, 0);
    let below = fill(&hall(None, ground), ground + IVec3::ONE);
    assert!(!below.sealed);
    assert!(below.cells.len() <= MAX_ROOM);
}

/// The bugs caught: a fed generator that weighs nothing, or pulls another way than down, or
/// whose room weighs as much when it is breached.
#[test]
fn a_fed_generator_weighs_its_sealed_room_down_whole_and_a_breach_takes_the_weight_away() {
    let (mut chunks, at, inside) = weighed_hall(FED);
    let weightless = Pull::WORLD.weight > chunks.world_pull(inside.y).weight;
    assert!(weightless, "the world weighs nothing in a station");
    for current in Gravity::ALL {
        assert_eq!(select_pull(&chunks, inside, current), Pull::WORLD);
    }

    let hole = at + IVec3::new(3, 0, 0);
    chunks.remove_block(hole);
    chunks.update_gravity_rooms([hole], None, usize::MAX);
    assert_eq!(chunks.gravity_rooms().sealed_cells(at), None);
    assert_eq!(select_pull(&chunks, inside, Gravity::Down).weight, 0.0);
}

/// The bug caught: a generator short of power that weighs as much as a fed one, or nothing.
#[test]
fn a_generator_fed_half_weighs_less_than_a_fed_one_but_some() {
    let pull = |fed: u8| {
        let (chunks, _, inside) = weighed_hall(fed);
        select_pull(&chunks, inside, Gravity::Down)
    };
    let (whole, half, none) = (pull(FED), pull(FED / 2), pull(0));
    assert_eq!(half.gravity, Gravity::Down);
    assert!(none.weight < half.weight && half.weight < whole.weight);
    assert_eq!(none.weight, 0.0);
}

/// The bug caught: a generator that turns the gravity a crystal gives beside it.
#[test]
fn a_crystal_near_wins_over_a_generator() {
    let (mut chunks, _, inside) = weighed_hall(FED);
    let crystal = inside.floor().as_ivec3() + IVec3::new(HALL / 2, 0, 0);
    let east = Gravity::from_pull(IVec3::X).unwrap();
    chunks.set_block(crystal, Crystal::block(east, true));
    let near = crystal.as_vec3() + Vec3::new(-1.5, 0.5, 0.5);
    assert_eq!(select_pull(&chunks, near, Gravity::Down).gravity, east);
    // out of its field, the generator's
    assert_eq!(select_pull(&chunks, inside, Gravity::Down), Pull::WORLD);
}

/// The bug caught: a server, which fills a budget of cells a tick, and a client, which fills at
/// once, that do not find the same weight; or a room cut while it is filled again that weighs
/// nothing meanwhile, as if it were open.
#[test]
fn a_room_filled_a_budget_at_a_time_weighs_as_one_filled_at_once_and_keeps_its_weight_meanwhile() {
    let (whole, at, inside) = weighed_hall(FED);
    let mut budgeted = whole.clone();
    // a wall across the hall, not up to the roof: the room is the same, filled again
    let wall = (1..HALL).map(|x| at + IVec3::new(x - HALL / 2, 1, 2));
    let wall: Vec<IVec3> = wall.collect();
    let mut at_once = whole.clone();
    for map in [&mut budgeted, &mut at_once] {
        for &pos in &wall {
            put(map, pos, BlockId::Stone, 0);
        }
    }
    at_once.update_gravity_rooms(wall.iter().copied(), None, usize::MAX);
    budgeted.update_gravity_rooms(wall.iter().copied(), None, CELLS_PER_TICK / 8);
    assert!(budgeted.gravity_rooms().filling(at));
    assert_eq!(
        select_pull(&budgeted, inside, Gravity::Down),
        Pull::WORLD,
        "a room not known yet keeps its weight"
    );
    let mut steps = 1;
    while budgeted.gravity_rooms().filling(at) {
        budgeted.update_gravity_rooms([], None, CELLS_PER_TICK / 8);
        steps += 1;
    }
    assert!(steps > 1, "filled over several steps");
    assert_eq!(
        budgeted.gravity_rooms().sealed_cells(at),
        at_once.gravity_rooms().sealed_cells(at)
    );
    let min = at - IVec3::new(HALL / 2, 1, 0);
    for x in min.x..=min.x + HALL + 1 {
        for y in min.y..=min.y + HALL + 1 {
            let point = Vec3::new(x as f32 + 0.5, y as f32 + 0.5, inside.z);
            assert_eq!(
                select_pull(&budgeted, point, Gravity::Down),
                select_pull(&at_once, point, Gravity::Down),
                "{point}"
            );
        }
    }
}

/// The bug caught: a generator that never asks for power, or asks as much for any room.
#[test]
fn what_a_generator_asks_and_how_fed_it_is_follow_its_room_and_what_it_got() {
    let rate = generator_id().power_props().rate;
    assert!(rate > 0);
    assert!(demand(rate, 2000) > demand(rate, 1000));
    assert_eq!(demand(rate, 0), 0);
    assert_eq!(fed_level(100, 100), FED);
    assert_eq!(fed_level(0, 100), 0);
    let half = fed_level(50, 100);
    assert!(0 < half && half < FED);
}
