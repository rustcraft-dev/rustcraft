//! The Wall (`games/wall/`), the network pack as a server of the official network runs it
//! (`--network-pack wall --ephemeral --world-type void`): its worldgen lays the platform and the
//! gallery in a void world, and its gameplay plays a duel of rounds, and a game alone, with a hub
//! of the tests. The players stand where a client would have put them; a fall off the platform is
//! a drop of their feet, as gravity would, and the walls, movers, push them as the movement does
//! (`shared::players::pushing`). Its mods are built by `just build-mods wall`.

use std::path::Path;

use bevy::math::{IVec3, Vec3};
use server::mods::{testing, Mods};
use server::{PendingTransfers, ServerWorldMap};
use shared::players::game_mode::GameMode;
use shared::world::{BlockId, WorldRules};

use crate::pack_harness::network::*;

const SEED: u32 = 7;

/// Where the gallery's floor has the players wait, and those out watch (`common::WAITING_SPAWN`).
const GALLERY: Vec3 = Vec3::new(15.5, 68.0, 0.5);

/// A server of The Wall reporting to `hub`, with the chunks of its map, and `players` come.
struct Game {
    mods: Mods,
    world_map: ServerWorldMap,
    now: u64,
    /// The replays of its rounds, each skipped at once by its players.
    replays: usize,
}

impl Game {
    fn start(content: &Path, hub: &testing::FakeHub, players: &[(u64, &str)]) -> Self {
        let mut mods = start_mods(content, hub, "wall", SEED);
        let generator = generator(&mut mods, SEED);
        let mut world_map = world_of(&generator, [-1, 3, -1], [1, 4, 0]);
        come(&mut mods, &mut world_map, players);
        Game {
            mods,
            world_map,
            now: 0,
            replays: 0,
        }
    }

    fn tick(&mut self, ticks: u64) {
        let span = shared::WORLD_TICK_RATIO;
        for _ in 0..ticks {
            self.now += 1;
            // the inputs of the world tick, which the walls push the players by
            self.world_map.realtime += span;
            let tick = self.world_map.realtime;
            let ServerWorldMap {
                players, chunks, ..
            } = &mut self.world_map;
            for player in players.values_mut() {
                shared::players::pushing::push_by_movers(player, chunks, tick, span);
            }
            self.mods.tick(self.now, &mut self.world_map);
            self.mods.end_tick();
            self.replays += usize::from(skip_the_replay(&mut self.mods, &mut self.world_map));
        }
    }

    /// Everyone says it is ready: the round starts 3 s later, after the intro of 5 s.
    fn ready(&mut self, players: &[u64]) {
        for &id in players {
            let answer = self.mods.run_command("start", id, &mut self.world_map);
            assert_eq!(answer.as_deref(), Some(""), "everyone was told");
        }
        self.tick((3 + 5) * 20 + 1);
        assert!(self.mods.take_notices().is_empty(), "the round runs");
    }

    fn block(&self, x: i32, y: i32, z: i32) -> Option<BlockId> {
        block_at(&self.world_map, IVec3::new(x, y, z))
    }

    /// The slice the first wall on its way is over and the columns of its holes at the feet's
    /// level, once one shows within `ticks`.
    fn wall(&mut self, ticks: u64) -> (i32, Vec<i32>) {
        for _ in 0..ticks {
            let tick = self.world_map.realtime as f64;
            if let Some(wall) = self
                .world_map
                .chunks
                .movers()
                .iter()
                .find(|mover| mover.present(tick))
            {
                let z = wall.origin_at(tick).z.floor() as i32;
                let cells = wall.cells_at(tick);
                let holes = (-4..=4)
                    // the row at the feet: the cells are from the foot of the wall
                    .filter(|&x| !cells.iter().any(|cell| cell.at == IVec3::new(x, 0, 0)))
                    .collect();
                return (z, holes);
            }
            self.tick(1);
        }
        panic!("no wall came");
    }

    /// Whether a wall is on its way.
    fn walls_shown(&self) -> bool {
        let tick = self.world_map.realtime as f64;
        self.world_map
            .chunks
            .movers()
            .iter()
            .any(|mover| mover.present(tick))
    }

    /// The walls the chat says a player was out after.
    fn walls_told(&mut self) -> String {
        let told = self.mods.take_told();
        let out = told.iter().find(|(_, line)| line.key == "wall.chat.out");
        out.expect("a player is out").1.args[2].clone()
    }

    /// Ticks through the end of the game (the replay, the winners, the results) until the hub
    /// sent each of the `players` to a lobby: however long the end lasts, not a count of ticks.
    fn end_in_the_lobby(&mut self, players: usize) {
        let mut transfers = PendingTransfers::with_tokens();
        let sent = |transfers: &PendingTransfers| transfers.pending().len() == players;
        // two minutes of the game at most, then the answer of the hub, which comes in its time
        for _ in 0..2 * 60 * 20 {
            self.tick(1);
            self.mods
                .network_answers(&mut self.world_map, &mut transfers);
            if sent(&transfers) {
                return;
            }
        }
        wait_hub(
            &mut self.mods,
            &mut self.world_map,
            &mut transfers,
            "sent everyone to the lobby",
            sent,
        );
    }

    /// The results the hub got, once.
    fn results(&mut self, hub: &testing::FakeHub, within: u64) -> Vec<Standing> {
        // the game ends within `within` ticks; the report goes out on its own thread
        self.tick(within);
        wait_results(&mut self.mods, &mut self.world_map, hub)
            .iter()
            .map(standing)
            .collect()
    }
}

#[test]
fn a_duel_on_the_wall_from_the_waiting_end_in_the_lobby() {
    let content = content();
    let hub = hub();
    let mut game = Game::start(content.path(), &hub, &[(1, "ann"), (2, "bob")]);

    // The map: the widest platform over the void, the gallery east of it
    let trim = BlockId::from_name("gray_concrete").unwrap();
    let floor = BlockId::from_name("white_concrete").unwrap();
    assert_eq!(game.block(0, 64, 0), Some(floor));
    assert_eq!(game.block(8, 64, 0), Some(trim), "the edge, 17 wide");
    assert_eq!(game.block(0, 64, 8), None, "the void past its end");
    assert_eq!(
        game.block(15, 67, 0),
        BlockId::from_name("glass"),
        "the gallery"
    );
    let mut rules = WorldRules::default();
    game.mods.sync_rules(&mut rules);
    for rule in ["pvp", "hunger", "mob_spawning", "fall_damage"] {
        assert_eq!(rules.get(rule), Some(false), "{rule}");
    }
    for id in 1..=2 {
        assert_eq!(
            feet(&game.world_map, id),
            GALLERY,
            "{id} waits in the gallery"
        );
    }

    // Both ready: the platform narrows to 9 for two, each at its place across its middle
    game.ready(&[1, 2]);
    assert_eq!(game.block(4, 64, 0), Some(trim), "9 wide");
    assert_eq!(game.block(5, 64, 0), None);
    assert_eq!(feet(&game.world_map, 1), Vec3::new(-1.25, 65.0, 0.5));
    assert_eq!(feet(&game.world_map, 2), Vec3::new(2.25, 65.0, 0.5));
    for id in 1..=2 {
        assert_eq!(game.world_map.players[&id].game_mode, GameMode::Adventure);
    }

    // 3 s later the first wall comes from the north, a doorway three wide and two high
    let (z, holes) = game.wall(4 * 20);
    assert!(z < -7, "it shows before the platform: {z}");
    assert_eq!(holes.len(), 3, "{holes:?}");
    // Ann stands in its doorway, Bob in a column of blocks
    let door = holes[0] as f32 + 1.5;
    let solid = (-4..=4)
        .find(|x| !holes.contains(x) && !holes.contains(&(x - 1)) && !holes.contains(&(x + 1)));
    let solid = solid.expect("a column of blocks away from the door") as f32 + 0.5;
    stand(&mut game.world_map, 1, Vec3::new(door, 65.0, 0.5));
    stand(&mut game.world_map, 2, Vec3::new(solid, 65.0, 0.5));
    // it goes by: Ann stays where she was, Bob is pushed ahead of it, off the platform's end
    // the first wall goes by in 21 steps of 5 ticks, before the second comes
    game.tick(22 * 5);
    assert_eq!(
        feet(&game.world_map, 1),
        Vec3::new(door, 65.0, 0.5),
        "Ann went through"
    );
    let bob = feet(&game.world_map, 2);
    assert!(bob.z > 7.5, "Bob over the void: {bob}");
    assert_eq!(bob.x, solid, "pushed straight on");
    assert!(
        !game.walls_shown(),
        "the wall is taken away past the platform"
    );

    // Bob falls: out, to the gallery; Ann wins the first round
    stand(&mut game.world_map, 2, Vec3::new(solid, 50.0, 10.0));
    game.tick(1);
    assert_eq!(feet(&game.world_map, 2), GALLERY, "Bob watches");
    // the second round, 5 s later: both back at their places
    game.tick(5 * 20 + 1);
    assert_eq!(feet(&game.world_map, 1), Vec3::new(-1.25, 65.0, 0.5));
    assert_eq!(feet(&game.world_map, 2), Vec3::new(2.25, 65.0, 0.5));
    // a fall before the walls come only puts back at the place
    stand(&mut game.world_map, 2, Vec3::new(2.25, 50.0, 0.5));
    game.tick(1);
    assert_eq!(feet(&game.world_map, 2), Vec3::new(2.25, 65.0, 0.5));
    // once they come, Bob falls again: Ann has won two rounds of three, the game
    game.tick(3 * 20);
    stand(&mut game.world_map, 2, Vec3::new(2.25, 50.0, 0.5));
    let standings = game.results(&hub, 20);
    assert_eq!(
        standings,
        [(account(1), 1, true, 2), (account(2), 2, false, 0)]
    );
    assert_eq!(game.replays, 2, "each round played again, once");

    // The results show a while, then everyone goes back to the lobby
    game.tick(20);
    assert!(
        hub.requests("POST /v1/network/lobby").is_empty(),
        "the results show"
    );
    game.end_in_the_lobby(2);
    assert_phases(&hub);
}

/// Alone, `/start` starts the game after the intro: an endless round, scored by the walls passed, that
/// wins nothing.
#[test]
fn alone_the_wall_is_endless_practice() {
    let content = content();
    let hub = hub();
    let mut game = Game::start(content.path(), &hub, &[(1, "ann")]);
    game.ready(&[1]);
    assert_eq!(feet(&game.world_map, 1).y, 65.0, "on the platform");
    // Ann stands in the hole of each wall of the first two waves, which go by
    for _ in 0..2 {
        let (_, holes) = game.wall(5 * 20);
        let x = holes[0] as f32 + 0.5;
        stand(&mut game.world_map, 1, Vec3::new(x, 65.0, 0.5));
        let mut waited = 0;
        while game.walls_shown() {
            game.tick(1);
            waited += 1;
            assert!(waited <= 25 * 6, "the wall goes by");
        }
        assert_eq!(
            feet(&game.world_map, 1),
            Vec3::new(x, 65.0, 0.5),
            "never pushed"
        );
    }
    game.mods.take_told();
    stand(&mut game.world_map, 1, Vec3::new(0.5, 50.0, 0.5));
    game.tick(1);
    assert_eq!(
        game.walls_told(),
        "2",
        "the walls of the chat are those passed"
    );
    let standings = game.results(&hub, 20);
    assert_eq!(standings, [(account(1), 1, false, 2)]);
}

/// Alone, a wall pushes Ann off the platform and goes by while she falls: it counts neither in her
/// score nor in the chat, which counts the walls she passed.
#[test]
fn the_wall_that_pushes_a_player_off_is_not_one_it_passed() {
    let content = content();
    let hub = hub();
    let mut game = Game::start(content.path(), &hub, &[(1, "ann")]);
    game.ready(&[1]);
    let (_, holes) = game.wall(5 * 20);
    stand(
        &mut game.world_map,
        1,
        Vec3::new(holes[0] as f32 + 0.5, 65.0, 0.5),
    );
    let gone = |game: &mut Game| {
        for _ in 0..25 * 6 {
            game.tick(1);
            if !game.walls_shown() {
                return;
            }
        }
        panic!("the wall never went by");
    };
    gone(&mut game);
    game.wall(5 * 20);
    // off the platform, not fallen far enough to be out yet
    stand(&mut game.world_map, 1, Vec3::new(0.5, 62.0, 12.5));
    gone(&mut game);
    game.mods.take_told();
    stand(&mut game.world_map, 1, Vec3::new(0.5, 50.0, 12.5));
    game.tick(1);
    assert_eq!(game.walls_told(), "1");
    let standings = game.results(&hub, 20);
    assert_eq!(standings, [(account(1), 1, false, 1)]);
}

/// Alone, Play again: the results end at once, the platform is laid whole again (its widest,
/// a hole the walls left filled), Ann waits again ready in the gallery, and her second game is
/// reported as the round after the first.
#[test]
fn alone_the_wall_plays_again_on_the_platform_laid_again() {
    let content = content();
    let hub = hub();
    let mut game = Game::start(content.path(), &hub, &[(1, "ann")]);
    let trim = BlockId::from_name("gray_concrete").unwrap();
    let floor = BlockId::from_name("white_concrete").unwrap();
    game.ready(&[1]);
    assert_eq!(game.block(5, 64, 0), None, "9 wide alone");
    // once the walls come, she falls
    game.wall(5 * 20);
    stand(&mut game.world_map, 1, Vec3::new(0.5, 50.0, 0.5));
    game.results(&hub, 20);
    // a hole in the floor
    game.world_map.chunks.remove_block(IVec3::new(0, 64, 0));

    let chosen = game.mods.run_command("again", 1, &mut game.world_map);
    assert_eq!(chosen.as_deref(), Some(""), "Ann chose to play again");
    game.tick(1);
    assert_eq!(game.block(0, 64, 0), Some(floor), "the hole filled");
    assert_eq!(game.block(8, 64, 0), Some(trim), "17 wide again");
    assert!(!game.walls_shown());
    assert_eq!(feet(&game.world_map, 1), GALLERY, "back in the gallery");
    assert_eq!(game.world_map.players[&1].game_mode, GameMode::Adventure);

    // ready already: 3 s, the intro, then the second game, on the platform for one
    game.tick((3 + 5) * 20 + 1);
    assert_eq!(feet(&game.world_map, 1).y, 65.0, "on the platform");
    assert_eq!(game.block(5, 64, 0), None, "9 wide alone");
    game.wall(5 * 20);
    stand(&mut game.world_map, 1, Vec3::new(0.5, 50.0, 0.5));
    game.tick(20);
    let mut transfers = PendingTransfers::with_tokens();
    wait_hub(
        &mut game.mods,
        &mut game.world_map,
        &mut transfers,
        "sent the second results",
        |_| hub.requests("POST /v1/network/results").len() == 2,
    );
    let results: Vec<serde_json::Value> = bodies(&hub, "POST /v1/network/results")
        .iter()
        .map(|body| serde_json::from_str(body).unwrap())
        .collect();
    assert_eq!(results[0].get("round"), None, "the first as before");
    assert_eq!(results[1]["round"], 1);
    assert!(transfers.pending().is_empty(), "Ann stayed");
    assert!(game.mods.take_notices().is_empty(), "the pack still runs");
}
