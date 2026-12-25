//! The Maze (`games/course/`), the network pack as a server of the official network runs
//! it (`--network-pack course --ephemeral --world-type void`): its worldgen lays the course of
//! jumps in a void world, and its gameplay plays a whole round with two players, from
//! the waiting to the way back to the lobby, with a hub of the tests: one runs the course
//! checkpoint by checkpoint (teleported from zone to zone), falls and comes back to its last
//! checkpoint, and finishes; the other stops at the first checkpoint, and the round ends at its
//! time limit; the finisher's run goes to the hub as a ghost of the course. A race of three has a
//! gate at the first checkpoint, where the last one is out. Its mods are built by
//! `just build-mods course`.

use std::path::Path;

use bevy::math::{IVec3, Vec3};
use server::mods::{testing, Mods};
use server::{PendingTransfers, ServerWorldMap};
use shared::players::game_mode::GameMode;
use shared::players::PLAYER_HEIGHT;
use shared::world::{BlockId, WorldRules};

use crate::pack_harness::network::*;

const SEED: u32 = 7;

/// The feet of a player in the box at the spawn, where the players wait and those out watch
/// (`common::WAITING_SPAWN`).
const BOX: Vec3 = Vec3::new(0.5, 65.0, 0.5);

/// The course of the ghosts of a run, as the hub keeps them (`common::GHOST_COURSE`).
const GHOST_COURSE: &str = "maze1-00";

/// The feet of a player standing on each checkpoint of the course, whose row along z is `z0`
/// (`common::Course`): the start, the three checkpoints and the finish, a block higher each.
fn checkpoints(z0: i32) -> [Vec3; 5] {
    std::array::from_fn(|index| {
        let index = index as f32;
        Vec3::new(10.5 + 40.0 * index, 65.0 + index, z0 as f32 + 0.5)
    })
}

/// The server's tick, and the ticks since the round started.
struct Clock {
    now: u64,
    elapsed: u64,
}

/// A server of The Maze reporting to `hub`, with `players` come into the box at the spawn, its
/// round started on the course after the countdown of 20 s and the intro of 5, and the chunks
/// of the box and of the course: the row of its checkpoints along z, and the server's tick.
fn start(
    content: &Path,
    hub: &testing::FakeHub,
    players: &[(u64, &str)],
) -> (Mods, ServerWorldMap, i32, u64) {
    let mut mods = start_mods(content, hub, "course", SEED);
    let mut world_map = ServerWorldMap::default();

    // The players come, spawned over the origin as a void world puts them, and wait in the box
    // there: a client enters the game once the chunks around its spawn came
    come(&mut mods, &mut world_map, players);
    for &(id, _) in players {
        assert_eq!(world_map.players[&id].game_mode, GameMode::Adventure);
        assert_eq!(feet(&world_map, id), BOX, "in the box");
    }

    // The countdown of 20 s and the intro of 5: the round starts on the course, its start the
    // players' spawn
    let mut now = 0;
    for _ in 0..25 * 20 {
        now += 1;
        mods.tick(now, &mut world_map);
        world_map.ghosts.tick(&world_map.players);
    }
    assert!(mods.take_notices().is_empty(), "the round started");
    let start = world_map.mod_spawns[&players[0].0];
    let z0 = (start.z - 0.5) as i32;
    assert!(
        z0 == 0 && start.x == 10.5,
        "the start of the course: {start}"
    );

    // The chunks of the box, and of the course from its start to its finish
    let generator = generator(&mut mods, SEED);
    let chunks = &mut world_map.chunks;
    lay_chunks(chunks, &generator, [-1, 4, -1], [0, 4, 0]);
    let (from, to) = ((z0 - 16).div_euclid(16), (z0 + 16).div_euclid(16));
    lay_chunks(chunks, &generator, [-1, 4, from], [11, 4, to]);
    (mods, world_map, z0, now)
}

/// The block under `feet`.
fn under(feet: Vec3) -> IVec3 {
    IVec3::new(
        feet.x.floor() as i32,
        feet.y as i32 - 1,
        feet.z.floor() as i32,
    )
}

#[test]
fn a_round_of_the_maze_from_the_start_to_the_finish() {
    let content = content();
    let hub = hub();
    let (mut mods, mut world_map, z0, now) = start(content.path(), &hub, &[(1, "ann"), (2, "bob")]);
    let points = checkpoints(z0);

    // The map: the glass box, and the course from the start to the finish, both lines of the
    // first section between
    let glass = BlockId::from_name("glass").unwrap();
    let gold = BlockId::from_name("gold_block").unwrap();
    let checkpoint = BlockId::from_name("light_blue_wool").unwrap();
    assert_eq!(block_at(&world_map, IVec3::new(0, 64, 0)), Some(glass));
    assert_eq!(
        block_at(&world_map, under(points[0])),
        Some(gold),
        "the start"
    );
    for feet in &points[1..4] {
        assert_eq!(
            block_at(&world_map, under(*feet)),
            Some(checkpoint),
            "{feet}"
        );
    }
    assert_eq!(
        block_at(&world_map, under(points[4])),
        Some(gold),
        "the finish"
    );
    assert_eq!(
        block_at(&world_map, IVec3::new(10, 63, z0)),
        None,
        "over the void"
    );
    for (name, what) in [
        ("lime_wool", "the normal line"),
        ("purple_concrete", "the expert line"),
    ] {
        let block = BlockId::from_name(name).unwrap();
        let laid = (13..48).any(|x| {
            (64..=66).any(|y| {
                (z0 - 14..=z0 + 14)
                    .any(|z| block_at(&world_map, IVec3::new(x, y, z)) == Some(block))
            })
        });
        assert!(laid, "{what}");
    }

    // The rules of the game
    let mut rules = WorldRules::default();
    mods.sync_rules(&mut rules);
    for rule in ["pvp", "hunger", "mob_spawning", "item_drops", "fall_damage"] {
        assert_eq!(rules.get(rule), Some(false), "{rule}");
    }
    // The jumps are made for a plain jump: no mantle onto the walls of two, no slide's long
    // jump, no kick
    for rule in [
        "sliding",
        "mantling",
        "wall_kicking",
        "gliding",
        "grappling",
    ] {
        assert_eq!(rules.get(rule), Some(false), "{rule}");
    }

    // The round: both on the start, in adventure
    let mut clock = Clock { now, elapsed: 0 };
    let tick = |clock: &mut Clock,
                ticks: u64,
                step: u64,
                mods: &mut Mods,
                world_map: &mut ServerWorldMap| {
        for _ in 0..ticks {
            clock.now += step;
            mods.tick(clock.now, world_map);
            // the recordings of the ghosts, as `ghosts_system` takes them
            world_map.ghosts.tick(&world_map.players);
        }
    };
    for id in 1..=2 {
        assert_eq!(world_map.players[&id].game_mode, GameMode::Adventure);
        let at = feet(&world_map, id);
        assert_eq!(
            block_at(&world_map, under(at)),
            Some(gold),
            "{id} on the start: {at}"
        );
        assert_eq!(world_map.mod_spawns.get(&id), Some(&points[0]), "{id}");
    }
    // the round's clock, in ticks: it started on the last one
    let play = |clock: &mut Clock, ticks: u64, mods: &mut Mods, world_map: &mut ServerWorldMap| {
        tick(clock, ticks, 1, mods, world_map);
        clock.elapsed += ticks;
    };

    // Ann falls off the course before any checkpoint: back to the start
    play(&mut clock, 20, &mut mods, &mut world_map);
    stand(&mut world_map, 1, Vec3::new(20.5, 40.0, z0 as f32 + 0.5));
    play(&mut clock, 1, &mut mods, &mut world_map);
    assert_eq!(feet(&world_map, 1), points[0], "back on the start");

    // Ann reaches the first checkpoint, then falls: back to it, not to the start
    stand(&mut world_map, 1, points[1]);
    play(&mut clock, 1, &mut mods, &mut world_map);
    assert_eq!(world_map.mod_spawns.get(&1), Some(&points[1]));
    stand(&mut world_map, 1, Vec3::new(55.5, 30.0, z0 as f32 + 1.5));
    play(&mut clock, 1, &mut mods, &mut world_map);
    assert_eq!(
        feet(&world_map, 1),
        points[1],
        "back on the first checkpoint"
    );
    // Bob reaches it too, and stays there
    stand(&mut world_map, 2, points[1]);
    play(&mut clock, 1, &mut mods, &mut world_map);
    assert_eq!(world_map.mod_spawns.get(&2), Some(&points[1]));

    // Ann goes on from checkpoint to checkpoint, a second each, to the finish
    for (index, feet_at) in points.iter().enumerate().skip(2) {
        play(&mut clock, 20, &mut mods, &mut world_map);
        stand(&mut world_map, 1, *feet_at);
        play(&mut clock, 1, &mut mods, &mut world_map);
        assert_eq!(
            world_map.mod_spawns.get(&1),
            Some(feet_at),
            "checkpoint {index}"
        );
    }
    let finish_ms = clock.elapsed * 50;
    assert!(mods.take_notices().is_empty(), "the pack still runs");
    // her run goes to the hub as a ghost, from the start to the finish; Bob's is still recorded
    let mut transfers = PendingTransfers::with_tokens();
    let course = GHOST_COURSE;
    let saved = format!("PUT /v1/network/ghosts/{course}/{}", account(1));
    wait_hub(
        &mut mods,
        &mut world_map,
        &mut transfers,
        "sent the ghost",
        |_| !hub.requests(&saved).is_empty(),
    );
    let [upload] = &bodies(&hub, &saved)[..] else {
        panic!("the ghost once");
    };
    let upload: rustcraft_protocol::api::GhostUpload = serde_json::from_str(upload).unwrap();
    assert_eq!(upload.time_ms, finish_ms);
    let bytes = rustcraft_protocol::api::ghost_bytes(&upload.data).unwrap();
    let ghost = server::ghosts::decode(&bytes).unwrap();
    assert_eq!(ghost.name, "ann");
    assert_eq!(
        ghost.samples.len() as u64,
        clock.elapsed + 1,
        "a sample a tick, from the start's to the finish's"
    );
    let path: Vec<Vec3> = ghost
        .samples
        .iter()
        .map(|sample| sample.position())
        .collect();
    for feet_at in &points[1..] {
        let centre = *feet_at + Vec3::Y * PLAYER_HEIGHT / 2.0;
        assert!(
            path.iter().any(|at| at.distance(centre) < 0.1),
            "through {feet_at}"
        );
    }
    assert!(world_map.ghosts.is_recording(2), "Bob runs on");
    // both asked the hub for their best, for the next start
    for id in 1..=2 {
        let asked = format!("GET /v1/network/ghosts/{course}/{}", account(id));
        assert_eq!(hub.requests(&asked).len(), 1, "{asked}");
    }
    // finished, she stays free on the finish, and a fall takes her back there
    stand(&mut world_map, 1, Vec3::new(160.5, 50.0, z0 as f32 + 0.5));
    play(&mut clock, 1, &mut mods, &mut world_map);
    assert_eq!(feet(&world_map, 1), points[4], "back on the finish");
    assert_eq!(world_map.players[&1].game_mode, GameMode::Adventure);
    assert!(
        hub.requests("POST /v1/network/results").is_empty(),
        "Bob still runs"
    );

    // The time is up after 5 minutes: the round ends, its results sent once
    tick(&mut clock, 6000 / 200, 200, &mut mods, &mut world_map);
    let results = wait_results(&mut mods, &mut world_map, &hub);
    let standings: Vec<_> = results
        .iter()
        .map(|result| (result.account, result.placement, result.won, result.time_ms))
        .collect();
    assert_eq!(
        standings,
        [
            (account(1), 1, true, Some(finish_ms)),
            (account(2), 2, false, None),
        ],
        "the finisher first, with her time"
    );

    // The results for 15 s, then everyone goes back to the lobby; no second report
    tick(&mut clock, 15 * 20, 1, &mut mods, &mut world_map);
    wait_hub(
        &mut mods,
        &mut world_map,
        &mut transfers,
        "sent everyone to the lobby",
        |transfers| transfers.pending().len() == 2,
    );
    let mut sent: Vec<u64> = transfers
        .pending()
        .iter()
        .map(|transfer| {
            assert_eq!(transfer.address, "203.0.113.7:25000");
            transfer.client
        })
        .collect();
    sent.sort();
    assert_eq!(sent, [1, 2]);
    assert!(!world_map.ghosts.is_recording(2), "Bob's run let go");
    assert_eq!(hub.requests("POST /v1/network/results").len(), 1, "once");
    let phases: Vec<String> = bodies(&hub, "PUT /v1/network/phase")
        .iter()
        .map(|body| {
            let body: serde_json::Value = serde_json::from_str(body).unwrap();
            body["phase"].as_str().unwrap().to_string()
        })
        .collect();
    for phase in ["waiting", "playing", "ending"] {
        assert!(
            phases.iter().any(|told| told == phase),
            "{phase}: {phases:?}"
        );
    }
}

#[test]
fn a_race_of_three_shuts_the_last_one_out_at_the_first_gate() {
    let content = content();
    let hub = hub();
    let players = [(1, "ann"), (2, "bob"), (3, "cid")];
    let (mut mods, mut world_map, z0, mut now) = start(content.path(), &hub, &players);
    let points = checkpoints(z0);
    let mut tick = |ticks: u64, mods: &mut Mods, world_map: &mut ServerWorldMap| {
        for _ in 0..ticks {
            now += 1;
            mods.tick(now, world_map);
            world_map.ghosts.tick(&world_map.players);
        }
    };
    // Ann passes the first gate: one of its two places left, Cid still runs
    tick(20, &mut mods, &mut world_map);
    stand(&mut world_map, 1, points[1]);
    tick(1, &mut mods, &mut world_map);
    assert_eq!(world_map.mod_spawns.get(&1), Some(&points[1]));

    // Bob takes the last place: the gate shuts, Cid is out and watches from the box
    tick(20, &mut mods, &mut world_map);
    stand(&mut world_map, 2, points[1]);
    tick(1, &mut mods, &mut world_map);
    assert!(mods.take_notices().is_empty(), "the pack still runs");
    assert_eq!(feet(&world_map, 3), BOX, "in the box");
    // too late for him to come through
    stand(&mut world_map, 3, points[1]);
    tick(1, &mut mods, &mut world_map);
    assert_ne!(world_map.mod_spawns.get(&3), Some(&points[1]));

    // the two left go on to the finish: the round ends, Cid last
    for feet_at in &points[2..] {
        tick(20, &mut mods, &mut world_map);
        stand(&mut world_map, 1, *feet_at);
        stand(&mut world_map, 2, *feet_at);
        tick(1, &mut mods, &mut world_map);
    }
    tick(20, &mut mods, &mut world_map);
    let results = wait_results(&mut mods, &mut world_map, &hub);
    let mut standings: Vec<_> = results
        .iter()
        .map(|r| (r.account, r.placement, r.won, r.time_ms.is_some()))
        .collect();
    standings.sort_by_key(|a| (a.1, a.0));
    assert_eq!(
        standings,
        [
            (account(1), 1, true, true),
            (account(2), 1, true, true),
            (account(3), 3, false, false),
        ],
        "both finishers on the same tick share the first place; Cid last, with no time"
    );
}
