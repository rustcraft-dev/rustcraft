//! The Orb (`games/orb/`), the network pack as a server of the official network runs it
//! (`--network-pack orb --ephemeral --world-type void`): its worldgen lays the stadium in a void
//! world, and its gameplay plays a match of spell football with a hub of the tests. The orb of
//! ether is moved and touched here as the spells and the bodies would have (`server::mob::orb`,
//! tested there): the test plays the match around it. Its mods are built by `just build-mods
//! orb`.

use std::path::Path;

use bevy::math::{IVec3, Vec3};
use server::mods::{testing, Mods};
use server::{PendingTransfers, ServerWorldMap};
use shared::players::game_mode::{DamageSource, GameMode};
use shared::players::spells::{GlyphSet, MAX_ETHER, SCEPTRE_ETHER};
use shared::world::{BlockId, ItemId, MobId, MobKind, WorldRules};

use crate::pack_harness::network::*;

const SEED: u32 = 7;

/// Where the gallery has the players wait, and the spectators watch (`common::WAITING_SPAWN`).
const GALLERY: Vec3 = Vec3::new(0.5, 77.0, -20.5);
/// The kick-off places of a duel: 12 blocks from the centre line, in each half.
const ANN_KICKOFF: Vec3 = Vec3::new(-11.5, 65.0, 0.5);
const BOB_KICKOFF: Vec3 = Vec3::new(12.5, 65.0, 0.5);
/// Where a wizard of Givre knocked out comes back: before its goal.
const BOB_COMEBACK: Vec3 = Vec3::new(28.5, 65.0, 0.5);
/// The centre of an orb wholly in the goal of Givre (east), of Braise (west), and under the
/// pitch.
const IN_GIVRE_GOAL: Vec3 = Vec3::new(33.0, 66.0, 0.5);
const IN_BRAISE_GOAL: Vec3 = Vec3::new(-32.0, 66.0, 0.5);
const UNDER_THE_PITCH: Vec3 = Vec3::new(0.5, 40.0, 0.5);
/// The seconds of a kick-off's countdown, of the cheers of a goal, and of the length of a match.
const KICKOFF_SECS: u64 = 3;
const GOAL_SECS: u64 = 4;
const TIME_SECS: u64 = 360;

/// A server of The Orb reporting to `hub`, with the chunks of its stadium, and `players` come.
struct Game {
    mods: Mods,
    world_map: ServerWorldMap,
    now: u64,
    /// The replays of its rounds, each skipped at once by its players.
    replays: usize,
}

impl Game {
    fn start(content: &Path, hub: &testing::FakeHub, players: &[(u64, &str)]) -> Self {
        let mut mods = start_mods(content, hub, "orb", SEED);
        let generator = generator(&mut mods, SEED);
        let mut world_map = world_of(&generator, [-3, 2, -2], [2, 6, 1]);
        come_at(&mut mods, &mut world_map, players, GALLERY);
        Game {
            mods,
            world_map,
            now: 0,
            replays: 0,
        }
    }

    fn tick(&mut self, ticks: u64) {
        for _ in 0..ticks {
            mods_tick(&mut self.mods, &mut self.world_map, &mut self.now);
            self.skip_the_replay();
        }
    }

    /// Every player saw enough of the replay of a round as soon as it is sent (`/replayed`): the
    /// round goes on at the next tick.
    fn skip_the_replay(&mut self) {
        let sent = self.mods.take_replays();
        let starts = |(_, view): &(_, Option<shared::messages::ReplayView>)| {
            view.as_ref().is_some_and(|view| view.votes == 0)
        };
        if !sent.iter().any(starts) {
            return;
        }
        self.replays += 1;
        let players: Vec<u64> = self.world_map.players.keys().copied().collect();
        for player in players {
            self.mods
                .run_command("replayed", player, &mut self.world_map);
        }
    }

    /// Everyone says it is ready: the match starts 3 s later, after the intro of 5.
    fn ready(&mut self, players: &[u64]) {
        for &id in players {
            let answer = self.mods.run_command("start", id, &mut self.world_map);
            assert_eq!(answer.as_deref(), Some(""), "everyone was told");
        }
        self.tick(8 * 20 + 1);
        assert!(self.mods.take_notices().is_empty(), "the match runs");
    }

    fn block(&self, x: i32, y: i32, z: i32) -> Option<BlockId> {
        self.world_map
            .chunks
            .get_block(IVec3::new(x, y, z))
            .map(|block| block.id)
    }

    /// How many of `item` `player` has.
    fn count(&self, player: u64, item: ItemId) -> u32 {
        self.world_map.players[&player].inventory.total_of(item)
    }

    /// The orbs of ether in the world.
    fn orbs(&self) -> Vec<MobId> {
        let mut orbs: Vec<MobId> = self
            .world_map
            .mobs
            .iter()
            .filter(|(_, mob)| mob.kind == MobKind::EtherOrb)
            .map(|(&id, _)| id)
            .collect();
        orbs.sort_unstable();
        orbs
    }

    /// The one orb of the match, and where it is.
    fn orb(&self) -> (MobId, Vec3) {
        let [orb] = self.orbs()[..] else {
            panic!("one orb: {:?}", self.orbs());
        };
        (orb, self.world_map.mobs[&orb].position)
    }

    /// `player` touches the orb, as a spell or a body of its would have; the next tick sees it.
    fn touch(&mut self, player: u64) {
        let (orb, _) = self.orb();
        self.world_map.mobs.get_mut(&orb).unwrap().touched = Some((player, 0));
        self.tick(1);
    }

    /// The orb goes to `at`, last touched by `player`: the next tick sees it.
    fn shoot(&mut self, player: u64, at: Vec3) {
        let (orb, _) = self.orb();
        let mob = self.world_map.mobs.get_mut(&orb).unwrap();
        mob.touched = Some((player, 0));
        mob.position = at;
        self.tick(1);
    }

    /// `player` shoots into the goal at `at`, then the cheers and the next kick-off go by: the
    /// orb is on the centre spot again.
    fn goal(&mut self, player: u64, at: Vec3) {
        self.shoot(player, at);
        assert!(self.orbs().is_empty(), "the orb goes at the goal");
        self.tick((GOAL_SECS + KICKOFF_SECS) * 20 + 1);
        assert_eq!(self.orbs().len(), 1, "a new kick-off");
    }

    /// The results the hub got, once.
    fn results(&mut self, hub: &testing::FakeHub, within: u64) -> Vec<Standing> {
        self.tick(within);
        wait_results(&mut self.mods, &mut self.world_map, hub)
            .iter()
            .map(standing)
            .collect()
    }
}

#[test]
fn a_duel_of_the_orb_with_an_own_goal_an_out_and_a_knockout_won_at_five() {
    let content = content();
    let hub = hub();
    let named = |name| BlockId::from_name(name);
    let mut game = Game::start(content.path(), &hub, &[(1, "ann"), (2, "bob")]);

    // The stadium: the grass pitch and its centre line, the rune circle, the walls, each goal
    // framed with gold and netted with its side's glass, the gallery
    assert_eq!(game.block(5, 64, 5), named("grass"));
    assert_eq!(game.block(0, 64, 10), named("white_concrete"), "the line");
    assert_eq!(game.block(4, 64, 0), named("rune_stone"));
    assert_eq!(game.block(0, 66, 18), named("polished_basalt"), "a wall");
    assert_eq!(game.block(31, 66, 0), None, "the mouth of Givre's goal");
    assert_eq!(game.block(31, 66, 5), named("gold_block"), "its frame");
    assert_eq!(game.block(-36, 66, 0), named("orange_stained_glass"));
    assert_eq!(game.block(36, 66, 0), named("light_blue_stained_glass"));
    assert_eq!(game.block(0, 76, -20), named("glass"), "the gallery");
    let mut rules = WorldRules::default();
    game.mods.sync_rules(&mut rules);
    for (rule, value) in [
        ("pvp", true),
        ("hunger", false),
        ("fall_damage", false),
        ("blast_breaking", true),
        ("blinking", false),
    ] {
        assert_eq!(rules.get(rule), Some(value), "{rule}");
    }
    for id in 1..=2 {
        assert_eq!(feet(&game.world_map, id), GALLERY, "{id} waits");
    }

    // Both ready: Ann for Braise in the west half, Bob for Givre in the east, in survival, each
    // with a staff in hand, every glyph and a full ether; the orb drops after the countdown
    game.ready(&[1, 2]);
    assert_eq!(feet(&game.world_map, 1), ANN_KICKOFF);
    assert_eq!(feet(&game.world_map, 2), BOB_KICKOFF);
    let staff = ItemId::from_name("wizard_staff").unwrap();
    for id in 1..=2 {
        let player = &game.world_map.players[&id];
        assert_eq!(player.game_mode, GameMode::Survival);
        assert_eq!(game.count(id, staff), 1);
        assert_eq!(player.spellbook.known, GlyphSet::ALL);
        assert_eq!(player.spellbook.ether, MAX_ETHER);
        assert!(
            !player.may_build_at(IVec3::new(3, 65, 3)),
            "no block of one's own"
        );
    }
    assert!(game.orbs().is_empty(), "not before the countdown");
    game.tick(KICKOFF_SECS * 20 + 1);
    let (_, at) = game.orb();
    assert!(
        (at.x - 0.5).abs() < 1e-3 && (at.z - 0.5).abs() < 1e-3,
        "{at}"
    );
    assert!(at.y > 65.0, "over the centre spot: {at}");

    // The spells dig and build the pitch; Ann scores in Givre's goal: the pitch is laid again,
    // and a new kick-off follows
    game.world_map.chunks.remove_block(IVec3::new(5, 64, 5));
    game.world_map.chunks.remove_block(IVec3::new(5, 63, 5));
    let stone = shared::world::BlockData::new(
        named("stone").unwrap(),
        shared::world::BlockDirection::Front,
    );
    game.world_map
        .chunks
        .set_block(IVec3::new(-3, 65, 2), stone);
    game.goal(1, IN_GIVRE_GOAL);
    assert_eq!(game.block(5, 64, 5), named("grass"), "the crater filled");
    assert_eq!(game.block(5, 63, 5), named("dirt"));
    assert_eq!(game.block(-3, 65, 2), None, "the bulwark gone");
    assert_eq!(feet(&game.world_map, 1), ANN_KICKOFF);
    assert_eq!(feet(&game.world_map, 2), BOB_KICKOFF);

    // An orb under the pitch is out: it drops on the centre spot again 2 s later
    game.shoot(2, UNDER_THE_PITCH);
    assert!(game.orbs().is_empty());
    game.tick(2 * 20 + 1);
    let (_, at) = game.orb();
    assert!(at.y > 70.0, "high over the centre spot: {at}");

    // Bob pushes the orb into his own goal: Braise scores, and Bob no goal
    game.goal(2, IN_GIVRE_GOAL);

    // Ann knocks Bob out: he comes back at once before his goal, armed again
    game.world_map
        .players
        .get_mut(&2)
        .unwrap()
        .hurt(100, DamageSource::Player(1));
    game.tick(2);
    assert!(!game.world_map.players[&2].is_dead(), "brought back");
    assert_eq!(feet(&game.world_map, 2), BOB_COMEBACK);
    assert_eq!(game.count(2, staff), 1);
    assert_eq!(game.world_map.players[&2].spellbook.ether, MAX_ETHER);
    assert!(game.mods.take_notices().is_empty(), "the pack still runs");

    // Bob answers in Braise's goal, then Ann scores two more and the fifth: five take the match
    game.goal(2, IN_BRAISE_GOAL);
    for _ in 0..2 {
        game.touch(2);
        game.goal(1, IN_GIVRE_GOAL);
    }
    game.shoot(1, IN_GIVRE_GOAL);
    let standings = game.results(&hub, GOAL_SECS * 20 + 2);
    assert_eq!(
        standings,
        [(account(1), 1, true, 5), (account(2), 2, false, 1)]
    );
    game.tick(20);
    assert_eq!(game.replays, 6, "each goal played again, once");
    // the goals, the assists and the knock-outs of each, kept by the hub with the results
    assert_eq!(
        stats(&hub),
        [
            serde_json::json!({"goals": 4, "assists": 0, "knockouts": 1}),
            serde_json::json!({"goals": 1, "assists": 0, "knockouts": 0}),
        ]
    );
    // the orb is gone, and the glyphs lent are taken back
    assert!(game.orbs().is_empty());

    // The results for 15 s, then everyone goes back to the lobby
    game.tick(15 * 20);
    let mut transfers = PendingTransfers::with_tokens();
    wait_hub(
        &mut game.mods,
        &mut game.world_map,
        &mut transfers,
        "sent everyone to the lobby",
        |transfers| transfers.pending().len() == 2,
    );
}

/// Two against one: the one holds the Ember Sceptre and its ether; an assisted goal, then the
/// clock ends the match for the side ahead.
#[test]
fn two_against_one_with_the_sceptre_an_assist_and_the_clock() {
    let content = content();
    let hub = hub();
    let players = [(1, "ann"), (2, "bob"), (3, "cid")];
    let mut game = Game::start(content.path(), &hub, &players);
    game.ready(&[1, 2, 3]);
    let west: Vec<u64> = (1..=3)
        .filter(|&id| feet(&game.world_map, id).x < 0.5)
        .collect();
    let east: Vec<u64> = (1..=3)
        .filter(|&id| feet(&game.world_map, id).x > 0.5)
        .collect();
    let (pair, alone, pair_scores_at) = match (west.len(), east.len()) {
        (2, 1) => (west, east[0], IN_GIVRE_GOAL),
        (1, 2) => (east, west[0], IN_BRAISE_GOAL),
        sides => panic!("two against one: {sides:?}"),
    };
    let staff = ItemId::from_name("wizard_staff").unwrap();
    let sceptre = ItemId::from_name("ember_sceptre").unwrap();
    assert_eq!(game.count(alone, sceptre), 1);
    assert_eq!(game.count(alone, staff), 0);
    assert_eq!(
        game.world_map.players[&alone].spellbook.ether,
        SCEPTRE_ETHER
    );
    for &id in &pair {
        assert_eq!(game.count(id, staff), 1);
        assert_eq!(game.count(id, sceptre), 0);
    }

    // The pair passes and scores: a goal and an assist
    game.tick(KICKOFF_SECS * 20 + 1);
    game.touch(pair[0]);
    game.touch(alone);
    game.touch(pair[0]);
    game.goal(pair[1], pair_scores_at);

    // The time runs out with the pair ahead
    let standings = game.results(&hub, TIME_SECS * 20);
    let won: Vec<_> = standings
        .iter()
        .map(|(account, _, won, _)| (*account, *won))
        .collect();
    for (id, side_won) in [(pair[0], true), (pair[1], true), (alone, false)] {
        assert!(
            won.contains(&(account(id), side_won)),
            "{id}: {standings:?}"
        );
    }
    let results = results_of(&hub);
    assert_eq!(of(&results, pair[1]).stats["goals"], 1);
    assert_eq!(of(&results, pair[0]).stats["assists"], 1, "the pass before");
    assert_eq!(of(&results, alone).stats["goals"], 0);
    assert!(game.mods.take_notices().is_empty(), "the pack still runs");
}
