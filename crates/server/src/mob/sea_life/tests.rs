use super::*;
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::{Transform, World};
use rand::{rngs::StdRng, SeedableRng};
use shared::players::game_mode::{GameMode, MAX_HEALTH};
use shared::world::{school::School, WorldRules};

use crate::mob::behavior::mob_behavior_system;

/// The sea of the tests: water over a floor of `floor` at y 0, its surface at `DEPTH + 1`
/// (its top cells at `DEPTH`), within `SEA` of the origin along x and z, and land around it.
const DEPTH: i32 = 10;
const SEA: i32 = 20;

fn sea(floor: BlockId) -> ServerWorldMap {
    sea_of(SEA, floor)
}

/// A sea of `size` (`SEA`), its floor of `floor`.
fn sea_of(size: i32, floor: BlockId) -> ServerWorldMap {
    let r = size + 6;
    let mut map = ServerWorldMap {
        chunks: ChunkMap::with_loaded_region(IVec3::new(-r, -16, -r), IVec3::new(r, DEPTH + 16, r)),
        ..Default::default()
    };
    let chunks = &mut map.chunks;
    chunks.fill_box(IVec3::new(-r, -2, -r), IVec3::new(r, 0, r), BlockId::Stone);
    chunks.fill_box(
        IVec3::new(-size, 0, -size),
        IVec3::new(size, 0, size),
        floor,
    );
    chunks.fill_box(
        IVec3::new(-size, 1, -size),
        IVec3::new(size, DEPTH, size),
        BlockId::Water,
    );
    // the land around it
    let (low, high) = (1, DEPTH + 2);
    chunks.fill_box(
        IVec3::new(-r, low, -r),
        IVec3::new(-size - 1, high, r),
        BlockId::Stone,
    );
    chunks.fill_box(
        IVec3::new(size + 1, low, -r),
        IVec3::new(r, high, r),
        BlockId::Stone,
    );
    chunks.fill_box(
        IVec3::new(-size, low, -r),
        IVec3::new(size, high, -size - 1),
        BlockId::Stone,
    );
    chunks.fill_box(
        IVec3::new(-size, low, size + 1),
        IVec3::new(size, high, r),
        BlockId::Stone,
    );
    map
}

/// The height of the surface of the sea of the tests.
const SURFACE: f32 = (DEPTH + 1) as f32;

fn swimmer(kind: MobKind, x: f32, y: f32, z: f32) -> ServerMob {
    ServerMob::new(kind, Vec3::new(x, y, z))
}

fn player_at(id: PlayerId, position: Vec3) -> Player {
    let mut player = Player::new(
        id,
        "tester".to_string(),
        position,
        Transform::from_translation(position),
    );
    player.game_mode = GameMode::Survival;
    player
}

/// Runs `ticks` of the mobs of `map`, calling `each` after every one.
fn run(map: ServerWorldMap, ticks: u32, mut each: impl FnMut(&ServerWorldMap)) -> ServerWorldMap {
    let mut world = World::new();
    world.insert_resource(map);
    for _ in 0..ticks {
        world.run_system_once(mob_behavior_system).unwrap();
        each(world.resource::<ServerWorldMap>());
    }
    world.remove_resource::<ServerWorldMap>().unwrap()
}

fn seconds(seconds: f32) -> u32 {
    (seconds * TICKS_PER_SECOND as f32) as u32
}

fn is_water(map: &ServerWorldMap, at: Vec3) -> bool {
    map.chunks
        .get_block(at.floor().as_ivec3())
        .is_some_and(|block| block.id.is_watery())
}

#[test]
fn the_swimmers_of_the_sea_stay_in_the_water_or_over_it() {
    let kinds = MobKind::ALL
        .into_iter()
        .filter(|kind| kind.is_sea_creature() && kind.is_aquatic());
    for kind in kinds {
        let mut map = sea(BlockId::Sand);
        // near the shore, where a careless one would swim out
        map.mobs
            .insert(1, swimmer(kind, SEA as f32 - 1.0, 5.5, 0.5));
        run(map, seconds(60.0), |map| {
            let mob = &map.mobs[&1];
            let column = mob.position.with_y(SURFACE - 0.5);
            assert!(
                is_water(map, mob.position)
                    || is_water(map, column) && mob.position.y > SURFACE - 1.0,
                "{kind:?} at {}",
                mob.position
            );
        });
    }
}

#[test]
fn a_dolphin_leaps_out_of_the_water_and_falls_back_in() {
    let mut map = sea(BlockId::Sand);
    map.mobs
        .insert(1, swimmer(MobKind::Dolphin, 0.5, SURFACE - 1.0, 0.5));
    let mut highest = f32::MIN;
    // It leaps by chance (`LEAP_CHANCE`) while it swims within a block of the surface, which it
    // does a part of the time only: a minute is a leap short about once in a hundred runs.
    let map = run(map, seconds(300.0), |map| {
        let dolphin = &map.mobs[&1];
        highest = highest.max(dolphin.position.y - dolphin.height / 2.0);
    });
    assert!(
        highest > SURFACE,
        "its belly never left the water: {highest}"
    );
    let dolphin = &map.mobs[&1];
    assert!(dolphin.position.y < SURFACE + 2.0, "{}", dolphin.position);
}

#[test]
fn a_dolphin_escorts_a_swimming_player_for_a_while_and_never_hurts_it() {
    let mut map = sea(BlockId::Sand);
    let start = Vec3::new(-12.0, SURFACE - 1.0, 0.5);
    map.players.insert(7, player_at(7, start));
    map.mobs
        .insert(1, swimmer(MobKind::Dolphin, 0.5, SURFACE - 1.5, 6.5));
    let mut world = World::new();
    world.insert_resource(map);
    let mut beside = 0;
    let swim_ticks = seconds(12.0);
    for tick in 0..swim_ticks {
        // the player swims east
        {
            let mut map = world.resource_mut::<ServerWorldMap>();
            let player = map.players.get_mut(&7).unwrap();
            player.velocity = Vec3::X * 2.0;
            player.position = start + Vec3::X * 2.0 * tick as f32 / TICKS_PER_SECOND as f32;
        }
        world.run_system_once(mob_behavior_system).unwrap();
        let map = world.resource::<ServerWorldMap>();
        if map.mobs[&1].position.distance(map.players[&7].position) < 5.0 {
            beside += 1;
        }
    }
    let map = world.resource::<ServerWorldMap>();
    assert_eq!(map.players[&7].health, MAX_HEALTH);
    assert_eq!(map.mobs[&1].action, MobAction::Chase);
    assert!(
        beside > swim_ticks / 2,
        "beside it {beside} ticks of {swim_ticks}"
    );
}

#[test]
fn a_sea_turtle_comes_up_to_breathe_and_goes_down_again() {
    let mut map = sea(BlockId::Sand);
    let mut turtle = swimmer(MobKind::SeaTurtle, 0.5, 1.5, 0.5);
    turtle.attack_wait = seconds(5.0);
    map.mobs.insert(1, turtle);
    let (mut surfaced, mut down_after) = (false, false);
    run(map, seconds(30.0), |map| {
        let turtle = &map.mobs[&1];
        let top = turtle.position.y + turtle.height / 2.0;
        if top > SURFACE - 0.3 {
            surfaced = true;
        } else if surfaced && top < SURFACE - 2.0 {
            down_after = true;
        }
    });
    assert!(
        surfaced && down_after,
        "surfaced {surfaced}, down again {down_after}"
    );
}

#[test]
fn a_jellyfish_stings_who_touches_it_without_pushing_it_and_not_in_a_peaceful_world() {
    for difficulty in [Difficulty::Normal, Difficulty::Peaceful] {
        let mut map = sea(BlockId::Sand);
        map.difficulty = difficulty;
        let at = Vec3::new(0.5, 5.5, 0.5);
        map.mobs
            .insert(1, swimmer(MobKind::Jellyfish, at.x, at.y, at.z));
        map.players.insert(7, player_at(7, at + Vec3::X * 0.6));
        let map = run(map, seconds(0.5), |_| {});
        let player = &map.players[&7];
        assert_eq!(
            player.health < MAX_HEALTH,
            difficulty.has_hostiles(),
            "{difficulty:?}"
        );
        assert_eq!(player.velocity, Vec3::ZERO, "{difficulty:?}");
    }
}

#[test]
fn a_jellyfish_stings_nobody_out_of_its_reach() {
    let mut map = sea(BlockId::Sand);
    map.mobs
        .insert(1, swimmer(MobKind::Jellyfish, 0.5, 5.5, 0.5));
    map.players
        .insert(7, player_at(7, Vec3::new(4.5, 5.5, 0.5)));
    let map = run(map, seconds(2.0), |_| {});
    assert_eq!(map.players[&7].health, MAX_HEALTH);
}

#[test]
fn a_stingray_and_an_octopus_dart_away_from_a_player_who_comes_close() {
    for kind in [MobKind::Stingray, MobKind::Octopus] {
        let mut map = sea(BlockId::Gravel);
        let lying = Water::of(&ServerMob::new(kind, Vec3::ZERO), (SURFACE, 1.0)).low;
        let mut mob = swimmer(kind, 0.5, lying, 0.5);
        mob.action_ticks = seconds(30.0);
        map.mobs.insert(1, mob);
        let player = Vec3::new(2.0, lying + 0.5, 0.5);
        map.players.insert(7, player_at(7, player));
        let map = run(map, seconds(1.0), |_| {});
        let mob = &map.mobs[&1];
        assert_eq!(mob.action, MobAction::Flee, "{kind:?}");
        assert!(
            mob.position.distance(player) > 1.5 + 2.0,
            "{kind:?} at {}",
            mob.position
        );
    }
}

#[test]
fn an_octopus_lies_still_on_the_floor_while_nothing_frightens_it() {
    let mut map = sea(BlockId::Gravel);
    let mut octopus = swimmer(MobKind::Octopus, 0.5, 4.0, 0.5);
    octopus.action_ticks = seconds(60.0);
    map.mobs.insert(1, octopus);
    let map = run(map, seconds(6.0), |_| {});
    let octopus = &map.mobs[&1];
    assert_eq!(octopus.action, MobAction::Idle);
    let lying = octopus.position.y - octopus.height / 2.0;
    assert!((lying - 1.0).abs() < 0.1, "its bottom at {lying}");
}

#[test]
fn a_crab_walks_sideways() {
    let mut map = sea(BlockId::Sand);
    let mut crab = ServerMob::new(
        MobKind::Crab,
        ServerMob::standing_at(MobKind::Crab, 0.5, 1.0, 0.5),
    );
    crab.on_ground = true;
    map.mobs.insert(1, crab);
    let mut seen_walking = 0;
    run(map, seconds(40.0), |map| {
        let crab = &map.mobs[&1];
        let way = crab.velocity.with_y(0.0);
        if crab.action == MobAction::Walk && way.length() > 0.1 {
            seen_walking += 1;
            let facing = crab.rotation * Vec3::Z;
            assert!(
                facing.dot(way.normalize()).abs() < 0.2,
                "{facing} along {way}"
            );
        }
    });
    assert!(seen_walking > 0, "it never walked");
}

#[test]
fn a_crab_stays_on_the_floor_under_water() {
    let mut map = sea(BlockId::Sand);
    map.mobs
        .insert(1, ServerMob::new(MobKind::Crab, Vec3::new(0.5, 6.0, 0.5)));
    let map = run(map, seconds(10.0), |_| {});
    let crab = &map.mobs[&1];
    assert!(
        crab.position.y - crab.height / 2.0 < 1.1,
        "{}",
        crab.position
    );
}

// Where they come

fn place(depth: i32, floor: BlockId, temperature: f64) -> Place {
    Place {
        depth,
        floor,
        temperature,
        beach: false,
        day: false,
        offshore: false,
    }
}

/// Places of every depth, floor and temperature the tests look at.
fn places() -> impl Iterator<Item = Place> {
    let floors = [
        BlockId::Sand,
        BlockId::Gravel,
        BlockId::Stone,
        BlockId::AzureReef,
        BlockId::Clay,
    ];
    (0..=40).flat_map(move |depth| {
        floors.into_iter().flat_map(move |floor| {
            (-10..=10).flat_map(move |t| {
                (0..8).map(move |bits| Place {
                    beach: bits & 1 != 0 && depth == 0,
                    day: bits & 2 != 0,
                    offshore: bits & 4 != 0 && depth > 0,
                    ..place(depth, floor, f64::from(t) / 10.0)
                })
            })
        })
    })
}

#[test]
fn every_creature_of_the_sea_comes_somewhere_and_only_those_out_of_the_water_to_a_beach() {
    for kind in MobKind::ALL
        .into_iter()
        .filter(|kind| kind.is_sea_creature())
    {
        assert!(
            places().any(|place| suited(&place).iter().any(|&(k, _)| k == kind)),
            "{kind:?}"
        );
    }
    for place in places().filter(|place| place.depth == 0) {
        for (kind, _) in suited(&place) {
            assert!(
                place.beach && kind.is_sea_creature() && !kind.is_aquatic(),
                "{kind:?} at {place:?}"
            );
        }
    }
}

#[test]
fn the_birds_of_the_sea_come_by_day_only() {
    for place in places().filter(|place| !place.day) {
        for (kind, _) in suited(&place) {
            assert!(!kind.is_sea_bird(), "{kind:?} at {place:?}");
        }
    }
}

#[test]
fn warmer_water_suits_every_kind_colder_water_does() {
    for place in places() {
        let warmer = Place {
            temperature: place.temperature + 0.3,
            ..place
        };
        let there: Vec<MobKind> = suited(&warmer).into_iter().map(|(kind, _)| kind).collect();
        for (kind, weight) in suited(&place) {
            assert!(weight > 0);
            assert!(there.contains(&kind), "{kind:?}: {place:?}");
        }
    }
}

#[test]
fn a_group_of_each_kind_comes_in_its_water_or_on_the_ground() {
    let map = sea(BlockId::Sand);
    let mut rng = StdRng::seed_from_u64(3);
    for kind in MobKind::ALL
        .into_iter()
        .filter(|kind| kind.is_sea_creature())
    {
        let group = group(&map.chunks, kind, Vec3::new(0.5, SURFACE, 0.5), 4, &mut rng);
        assert!(!group.is_empty(), "{kind:?}");
        for mob in group {
            assert_eq!(mob.kind, kind);
            assert!(
                may_move_to(&mob, &map.chunks, mob.position),
                "{kind:?} in a block"
            );
            if kind.is_aquatic() {
                assert!(
                    super::super::swim::in_water_at(&mob, &map.chunks, mob.position),
                    "{kind:?}"
                );
            } else {
                let under = mob.position - Vec3::Y * (mob.height / 2.0 + 0.1);
                assert!(
                    !is_water(&map, under),
                    "{kind:?} floats at {}",
                    mob.position
                );
            }
        }
    }
}

#[test]
fn no_group_comes_near_a_player_nor_past_the_caps() {
    let spot = Vec3::new(0.0, 60.0, 0.0);
    let far = [Vec3::new(SPAWN_RING.start + 1.0, 60.0, 0.0)];
    assert!(may_come_at(spot, Dolphin, far, &[], 0));
    assert!(!may_come_at(
        spot,
        Dolphin,
        [Vec3::new(5.0, 60.0, 0.0)],
        &[],
        0
    ));
    assert!(!may_come_at(spot, Dolphin, far, &[], WORLD_CAP));
    let crowd = vec![(Jellyfish, spot + Vec3::X); ZONE_CAP];
    assert!(!may_come_at(spot, Dolphin, far, &crowd, 0));
    let kin = [(Dolphin, spot + Vec3::X * (KIND_SPACING - 1.0))];
    assert!(!may_come_at(spot, Dolphin, far, &kin, 0));
    assert!(may_come_at(spot, Octopus, far, &kin, 0));
}

fn spawning_world(rule: bool, player_at_sea: bool) -> World {
    let mut map = sea_of(80, BlockId::Sand);
    let at = if player_at_sea {
        Vec3::new(0.5, SURFACE + 0.5, 0.5)
    } else {
        Vec3::new(0.5, -500.0, 0.5)
    };
    map.players.insert(7, player_at(7, at));
    let mut world = World::new();
    world.insert_resource(map);
    world.insert_resource(WorldRules {
        mob_spawning: rule,
        ..Default::default()
    });
    world.insert_resource(ServerTime(0));
    world
}

#[test]
fn wild_ones_go_when_every_player_is_far_and_those_hatched_stay() {
    let mut world = spawning_world(false, false);
    {
        let mut map = world.resource_mut::<ServerWorldMap>();
        map.mobs.insert(1, swimmer(Dolphin, 0.5, 5.5, 0.5));
        let mut hatched = swimmer(Jellyfish, 0.5, 5.5, 0.5);
        hatched.hatched = Some(hatched.position);
        map.mobs.insert(2, hatched);
        // the fish of the chunks are none of theirs
        map.mobs
            .insert(3, swimmer(MobKind::Glintfin, 0.5, 5.5, 0.5));
    }
    world.run_system_once(spawning_system).unwrap();
    let map = world.resource::<ServerWorldMap>();
    assert!(!map.mobs.contains_key(&1));
    assert!(map.mobs.contains_key(&2) && map.mobs.contains_key(&3));
}

#[test]
fn creatures_come_around_a_player_at_sea_only_while_the_rule_lets_them() {
    for rule in [true, false] {
        let mut world = spawning_world(rule, true);
        for _ in 0..100 {
            world.run_system_once(spawning_system).unwrap();
        }
        let map = world.resource::<ServerWorldMap>();
        let player = map.players[&7].position;
        let come: Vec<&ServerMob> = map.mobs.values().collect();
        assert_eq!(!come.is_empty(), rule);
        for mob in come {
            assert!(mob.kind.is_sea_creature() && mob.hatched.is_none());
            assert!(
                mob.position.with_y(0.0).distance(player.with_y(0.0)) >= SPAWN_RING.start - 4.0
            );
        }
    }
}

// The birds

/// Whether `at` is in the air: neither in a block nor in the water.
fn in_the_air(map: &ServerWorldMap, at: Vec3) -> bool {
    map.chunks
        .get_block(at.floor().as_ivec3())
        .is_none_or(|block| {
            !block.id.is_watery() && matches!(block.id.get_hitbox(), BlockHitbox::None)
        })
}

#[test]
fn a_gull_flies_over_the_sea_and_never_goes_under_it() {
    let mut map = sea(BlockId::Sand);
    map.mobs
        .insert(1, swimmer(MobKind::Gull, 0.5, SURFACE + 8.0, 0.5));
    let mut flew = false;
    run(map, seconds(120.0), |map| {
        let gull = &map.mobs[&1];
        // on the water at most, sitting
        assert!(
            gull.position.y - gull.height / 2.0 > SURFACE - gull.height,
            "{}",
            gull.position
        );
        flew |= gull.action == MobAction::Walk
            && in_the_air(map, gull.position - Vec3::Y * (gull.height / 2.0 + 1.0));
    });
    assert!(flew);
}

#[test]
fn a_gull_gliding_in_lands_on_its_spot_and_rests_there() {
    let mut map = sea(BlockId::Sand);
    // the land beside the sea, its top at `ground`
    let ground = (DEPTH + 3) as f32;
    let mut gull = swimmer(MobKind::Gull, SEA as f32 - 2.5, SURFACE + 6.0, 0.5);
    let spot = Vec3::new(SEA as f32 + 3.5, ground + gull.height / 2.0 + 0.01, 0.5);
    (gull.action, gull.target, gull.action_ticks) =
        (MobAction::Flee, MobTarget::Position(spot), seconds(10.0));
    map.mobs.insert(1, gull);
    let mut landed = false;
    run(map, seconds(8.0), |map| {
        let gull = &map.mobs[&1];
        if gull.action == MobAction::Idle {
            landed = true;
            assert!(gull.position.distance(spot) < 0.1, "{}", gull.position);
        }
    });
    assert!(landed);
}
#[test]
fn a_resting_gull_takes_off_when_a_player_comes_near() {
    let mut map = sea(BlockId::Sand);
    // on the land beside the sea
    let ground = (DEPTH + 3) as f32;
    let mut gull = swimmer(MobKind::Gull, SEA as f32 + 3.5, ground + 0.26, 0.5);
    gull.action_ticks = seconds(600.0);
    map.mobs.insert(1, gull);
    let map = run(map, seconds(2.0), |map| {
        assert_eq!(
            map.mobs[&1].action,
            MobAction::Idle,
            "rests while nobody comes"
        );
    });
    let mut map = map;
    let near = map.mobs[&1].position + Vec3::X * 1.5;
    map.players.insert(7, player_at(7, near));
    let map = run(map, seconds(1.0), |_| {});
    let gull = &map.mobs[&1];
    assert_ne!(gull.action, MobAction::Idle);
    let map = run(map, seconds(3.0), |_| {});
    assert!(map.mobs[&1].position.y > ground + 1.0, "it flies up");
}

#[test]
fn a_gannet_plunges_into_the_water_onto_a_fish_below_and_eats_it() {
    let mut map = sea(BlockId::Sand);
    map.mobs
        .insert(1, swimmer(MobKind::Gannet, 0.5, SURFACE + 10.0, 0.5));
    map.mobs
        .insert(2, swimmer(MobKind::Glintfin, 4.5, SURFACE - 2.5, 3.5));
    let mut under_water = false;
    let map = run(map, seconds(30.0), |map| {
        if let Some(gannet) = map.mobs.get(&1) {
            under_water |= gannet.position.y < SURFACE - 0.5;
        }
    });
    assert!(under_water, "it plunged");
    assert!(map.mobs.contains_key(&1));
    assert!(!map.mobs.contains_key(&2), "the fish was eaten");
}

/// The bug caught: a school, one mob for all its fish, eaten whole in one bite.
#[test]
fn no_hunter_eats_a_school_whole() {
    for (kind, y) in [
        (MobKind::Gannet, SURFACE + 10.0),
        (MobKind::Shark, SURFACE - 2.5),
    ] {
        let mut map = sea(BlockId::Sand);
        map.mobs.insert(1, swimmer(kind, 0.5, y, 0.5));
        let middle = Vec3::new(4.5, SURFACE - 2.5, 3.5);
        let school = School {
            size: *School::SIZES.start(),
            seed: 1,
            home: middle,
        };
        let school = ServerMob::new_school(MobKind::Glintfin, middle, school);
        map.mobs.insert(2, school);
        let map = run(map, seconds(30.0), |_| {});
        assert!(map.mobs.contains_key(&2), "{kind:?}");
    }
}

// The shark

/// A basin of water `depth` deep over a sand floor at y 0, within `size` of the origin along x
/// and z, its surface at `depth + 1`, and, east of `shelf` if given, a shelf of sand under
/// water only `SHALLOW` deep.
fn basin(size: i32, depth: i32, shelf: Option<i32>) -> ServerWorldMap {
    let r = size + 2;
    let mut map = ServerWorldMap {
        chunks: ChunkMap::with_loaded_region(IVec3::new(-r, -4, -r), IVec3::new(r, depth + 16, r)),
        ..Default::default()
    };
    let chunks = &mut map.chunks;
    chunks.fill_box(IVec3::new(-r, -2, -r), IVec3::new(r, 0, r), BlockId::Sand);
    chunks.fill_box(
        IVec3::new(-size, 1, -size),
        IVec3::new(size, depth, size),
        BlockId::Water,
    );
    if let Some(shelf) = shelf {
        let floor = depth - shark::SHALLOW as i32;
        chunks.fill_box(
            IVec3::new(shelf, 1, -size),
            IVec3::new(size, floor, size),
            BlockId::Sand,
        );
    }
    map
}

#[test]
fn a_shark_never_swims_into_the_shallows_even_after_a_swimmer() {
    let depth = 24;
    let mut map = basin(40, depth, Some(4));
    let surface = (depth + 1) as f32;
    map.mobs
        .insert(1, swimmer(MobKind::Shark, -6.5, surface - 4.0, 0.5));
    // a swimmer on the shelf, just over the edge
    map.players
        .insert(7, player_at(7, Vec3::new(9.5, surface - 0.6, 0.5)));
    let map = run(map, seconds(90.0), |map| {
        let shark = &map.mobs[&1];
        assert!(
            shark::deep_enough(&map.chunks, shark.position),
            "{}",
            shark.position
        );
    });
    assert_eq!(map.players[&7].health, MAX_HEALTH);
}

#[test]
fn a_shark_circles_a_swimmer_at_the_surface_then_bites_once_and_swims_off() {
    let depth = 24;
    let mut map = basin(40, depth, None);
    let surface = (depth + 1) as f32;
    map.mobs
        .insert(1, swimmer(MobKind::Shark, 8.5, surface - 6.0, 0.5));
    map.players
        .insert(7, player_at(7, Vec3::new(0.5, surface - 0.6, 0.5)));
    let (mut circled_at_surface, mut ticks, mut bitten_at) = (0, 0, None);
    let map = run(map, seconds(45.0), |map| {
        ticks += 1;
        let shark = &map.mobs[&1];
        let fin_out = shark.position.y + shark.height / 2.0 > surface - 0.1;
        if shark.action == MobAction::Chase && fin_out {
            circled_at_surface += 1;
        }
        if bitten_at.is_none() && map.players[&7].health < MAX_HEALTH {
            bitten_at = Some(ticks);
        }
    });
    let bitten_at = bitten_at.expect("bitten");
    // it showed its fin a good while before its bite: the circling it was given
    assert!(
        circled_at_surface >= shark::CIRCLING.start / 2,
        "{circled_at_surface}"
    );
    assert!(bitten_at > shark::CIRCLING.start);
    // one bite, then it rests
    let after = map.players[&7].health;
    let map = run(map, seconds(10.0), |_| {});
    assert_eq!(map.players[&7].health, after);
    assert!(MAX_HEALTH - after <= shark::BITE.damage);
}

#[test]
fn a_shark_leaves_a_player_in_a_boat_and_every_player_in_a_peaceful_world_alone() {
    for peaceful in [false, true] {
        let depth = 24;
        let mut map = basin(40, depth, None);
        let surface = (depth + 1) as f32;
        map.mobs
            .insert(1, swimmer(MobKind::Shark, 6.5, surface - 6.0, 0.5));
        let mut player = player_at(7, Vec3::new(0.5, surface - 0.6, 0.5));
        if peaceful {
            map.difficulty = Difficulty::Peaceful;
        } else {
            player.riding = Some(shared::players::riding::Riding::vehicle(
                99,
                MobKind::Boat,
                0,
                0.0,
            ));
        }
        map.players.insert(7, player);
        let map = run(map, seconds(30.0), |map| {
            let shark = &map.mobs[&1];
            assert!(
                !matches!(shark.action, MobAction::Chase | MobAction::Attack),
                "peaceful {peaceful}"
            );
        });
        assert_eq!(map.players[&7].health, MAX_HEALTH);
    }
}

#[test]
fn a_struck_shark_turns_on_its_striker_until_it_is_hurt_enough_to_flee() {
    let depth = 24;
    let surface = (depth + 1) as f32;
    for hurt in [false, true] {
        let mut map = basin(40, depth, None);
        let mut shark = swimmer(MobKind::Shark, 4.5, surface - 6.0, 0.5);
        if hurt {
            shark.damage = shark.max_health() - 1;
        }
        (shark.action, shark.target, shark.action_ticks) =
            (MobAction::Flee, MobTarget::Player(7), seconds(5.0));
        map.mobs.insert(1, shark);
        let at = Vec3::new(0.5, surface - 6.0, 0.5);
        map.players.insert(7, player_at(7, at));
        let start = map.mobs[&1].position.distance(at);
        let map = run(map, seconds(1.0), |_| {});
        let shark = &map.mobs[&1];
        if hurt {
            assert_eq!(shark.action, MobAction::Flee);
            assert!(shark.position.distance(at) > start);
        } else {
            assert!(
                shark.action == MobAction::Attack || map.players[&7].health < MAX_HEALTH,
                "{:?}",
                shark.action
            );
        }
    }
}

#[test]
fn a_shark_eats_a_fish_it_sees() {
    let depth = 24;
    let mut map = basin(40, depth, None);
    map.mobs.insert(1, swimmer(MobKind::Shark, 0.5, 10.5, 0.5));
    map.mobs
        .insert(2, swimmer(MobKind::Glintfin, 8.5, 12.5, 3.5));
    let map = run(map, seconds(20.0), |_| {});
    assert!(!map.mobs.contains_key(&2));
}

#[test]
fn sharks_come_only_to_the_deep_open_sea() {
    for place in places() {
        if suited(&place).iter().any(|&(kind, _)| kind == Shark) {
            assert!(place.offshore && place.depth >= SHARK_DEPTH, "{place:?}");
        }
    }
    // the open sea is far from every shore
    let map = sea_of(80, BlockId::Sand);
    assert!(offshore(&map.chunks, 0, DEPTH + 1, 0, DEPTH));
    let near_shore = 80 - OPEN_SEA_REACH as i32 / 2;
    assert!(!offshore(&map.chunks, near_shore, DEPTH + 1, 0, DEPTH));
}
