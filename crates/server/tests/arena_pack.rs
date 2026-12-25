//! The Cage (`games/arena/`), the network pack as a server of the official network runs it
//! (`--network-pack arena --ephemeral --world-type void`): its worldgen lays the cage over the
//! void, its bases with their pedestals, the gold centre and the gallery, and its gameplay plays a
//! duel and a melee of three with a hub of the tests. The players stand where a client would have
//! put them, and take their hits as the simulation would have dealt them. Its mods are built by
//! `just build-mods arena`.

use std::path::Path;

use bevy::math::{IVec3, Vec3};
use bevy::prelude::Transform;
use server::mods::{testing, Mods};
use server::{PendingTransfers, ServerWorldMap};
use shared::players::blocks::UsedItem;
use shared::players::effects::EffectKind;
use shared::players::game_mode::{DamageSource, GameMode};
use shared::players::shield::Hit;
use shared::world::{BlockId, ItemId, WorldRules};

use crate::pack_harness::network::*;

const SEED: u32 = 7;

/// Where the gallery's floor has the players wait, and those out watch (`common::WAITING_SPAWN`).
const GALLERY: Vec3 = Vec3::new(0.5, 73.0, 16.5);
/// The places of a duel's players in their bases, before the pedestals.
const ANN_START: Vec3 = Vec3::new(-5.5, 65.0, 0.5);
const BOB_START: Vec3 = Vec3::new(6.5, 65.0, 0.5);
/// On the frost's pedestal of Braise's base, and on the centre.
const ON_FROST: Vec3 = Vec3::new(-7.5, 65.0, 0.5);
const CENTRE: Vec3 = Vec3::new(0.5, 65.0, 0.5);
/// Under the cage, in the void.
const FALLEN: Vec3 = Vec3::new(3.5, 50.0, 0.5);

/// A server of The Cage reporting to `hub`, with the chunks of its map, and `players` come.
struct Game {
    mods: Mods,
    world_map: ServerWorldMap,
    now: u64,
    /// The replays of its rounds, each skipped at once by its players.
    replays: usize,
}

impl Game {
    fn start(content: &Path, hub: &testing::FakeHub, players: &[(u64, &str)]) -> Self {
        let mut mods = start_mods(content, hub, "arena", SEED);
        let generator = generator(&mut mods, SEED);
        let mut world_map = world_of(&generator, [-1, 3, -1], [0, 4, 1]);
        come_at(
            &mut mods,
            &mut world_map,
            players,
            Vec3::new(0.5, 74.0, 16.5),
        );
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

    /// Ticks until `done`, at most `within` ticks.
    fn until(&mut self, what: &str, within: u64, done: impl Fn(&Game) -> bool) {
        for _ in 0..within {
            if done(self) {
                return;
            }
            self.tick(1);
        }
        assert!(done(self), "never {what}");
    }

    /// Everyone says it is ready: the game starts 3 s later, after the intro of 5, with the
    /// choice of the kits.
    fn ready(&mut self, players: &[u64]) {
        for &id in players {
            let answer = self.mods.run_command("start", id, &mut self.world_map);
            assert_eq!(answer.as_deref(), Some(""), "everyone was told");
        }
        self.tick(8 * 20 + 1);
        assert!(self.mods.take_notices().is_empty(), "the game runs");
    }

    /// Ticks until the fight of the round, `player` armed.
    fn fight(&mut self, player: u64) {
        self.until("the fight", 12 * 20, |game| {
            ["iron_sword", "stone_sword", "spear", "stone_axe", "dagger"]
                .iter()
                .map(|name| game.count(player, ItemId::from_name(name).unwrap()))
                .sum::<u32>()
                > 0
        });
    }

    fn block(&self, x: i32, y: i32, z: i32) -> Option<BlockId> {
        block_at(&self.world_map, IVec3::new(x, y, z))
    }

    /// How many of `item` `player` has.
    fn count(&self, player: u64, item: ItemId) -> u32 {
        self.world_map.players[&player].inventory.total_of(item)
    }

    /// `striker` hits `player` for `amount`, as a blow of the simulation would have: the next
    /// tick sees it. The velocity it was launched with, from standing still.
    fn hit(&mut self, striker: u64, player: u64, amount: u32) -> Vec3 {
        let target = self.world_map.players.get_mut(&player).unwrap();
        target.velocity = Vec3::ZERO;
        target.invulnerable_ticks = 0;
        assert!(target.hurt(amount, DamageSource::Player(striker)));
        self.tick(1);
        self.world_map.players[&player].velocity
    }

    /// `player` looks along `look` and right clicks with `item`.
    fn use_item(&mut self, player: u64, item: &str, look: Vec3) {
        let user = self.world_map.players.get_mut(&player).unwrap();
        user.camera_transform = Transform::default().looking_to(look, Vec3::Y);
        let used = UsedItem {
            item: ItemId::from_name(item).unwrap(),
            target: None,
            against: None,
        };
        self.mods.use_item(player, used, &mut self.world_map);
        assert!(self.mods.take_notices().is_empty(), "the pack still runs");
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
        self.tick(within);
        wait_results(&mut self.mods, &mut self.world_map, hub)
            .iter()
            .map(standing)
            .collect()
    }
}

#[test]
fn a_duel_in_the_cage_where_each_hit_throws_farther_and_the_centre_takes_a_round() {
    let content = content();
    let hub = hub();
    let named = |name| BlockId::from_name(name);
    let mut game = Game::start(content.path(), &hub, &[(1, "ann"), (2, "bob")]);

    // The map: the floor, Braise's base west and Givre's east with their five pedestals, the gold
    // centre, the rim and its posts, the gallery
    assert_eq!(game.block(-3, 64, 3), named("polished_stone"));
    assert_eq!(game.block(-6, 64, 3), named("orange_concrete"));
    assert_eq!(game.block(6, 64, 3), named("light_blue_concrete"));
    assert_eq!(game.block(-8, 64, 0), named("ice"), "the frost's pedestal");
    assert_eq!(game.block(8, 64, -4), named("iron_block"), "the blade's");
    assert_eq!(game.block(0, 64, 0), named("gold_block"), "the centre");
    assert_eq!(game.block(9, 65, 1), named("polished_basalt"), "the rim");
    assert_eq!(game.block(9, 66, 1), None, "low");
    assert_eq!(game.block(9, 68, 0), named("polished_basalt"), "a post");
    assert_eq!(game.block(0, 63, 0), None, "the void under it");
    assert_eq!(game.block(0, 72, 16), named("glass"), "the gallery");
    let mut rules = WorldRules::default();
    game.mods.sync_rules(&mut rules);
    for (rule, value) in [("pvp", true), ("hunger", false), ("fall_damage", false)] {
        assert_eq!(rules.get(rule), Some(value), "{rule}");
    }
    // Nothing saves a player knocked off the cage: the slide alone of the moves
    for (rule, value) in [
        ("sliding", true),
        ("mantling", false),
        ("wall_kicking", false),
        ("gliding", false),
        ("grappling", false),
    ] {
        assert_eq!(rules.get(rule), Some(value), "{rule}");
    }
    for id in 1..=2 {
        assert_eq!(feet(&game.world_map, id), GALLERY, "{id} waits");
    }

    // Both ready: each in its base, nothing in hand, to choose a kit. Ann steps on the frost's
    // pedestal; Bob keeps the blade, and is held in his base
    game.ready(&[1, 2]);
    assert_eq!(feet(&game.world_map, 1), ANN_START);
    assert_eq!(feet(&game.world_map, 2), BOB_START);
    assert_eq!(game.world_map.players[&1].game_mode, GameMode::Adventure);
    // nothing but the knee pads and the slide greaves the game lends, locked
    let inventory = &game.world_map.players[&1].inventory;
    let mut items: Vec<ItemId> = inventory.inner.values().map(|s| s.item_id).collect();
    items.sort_by_key(|item| item.index());
    let mut lent = vec![ItemId::KneePads, ItemId::SlideGreaves];
    lent.sort_by_key(|item| item.index());
    assert_eq!(items, lent);
    assert!(inventory.accessories_locked());
    stand(&mut game.world_map, 1, ON_FROST);
    stand(&mut game.world_map, 2, CENTRE);
    game.tick(1);
    assert_eq!(feet(&game.world_map, 2), BOB_START, "held in his base");

    // The fight: Ann the frost (a spear and the shard), Bob the blade (an iron sword, swift)
    game.fight(1);
    let item = |name| ItemId::from_name(name).unwrap();
    assert_eq!(game.count(1, item("spear")), 1);
    assert_eq!(game.count(1, item("snowball")), 1);
    assert_eq!(game.count(2, item("iron_sword")), 1);
    assert!(game.world_map.players[&2]
        .effects
        .get(EffectKind::Swiftness)
        .is_some());

    // Ann hits Bob, east of her: he flies east and up, and each hit farther than the last
    stand(&mut game.world_map, 1, Vec3::new(2.5, 65.0, 0.5));
    stand(&mut game.world_map, 2, Vec3::new(4.5, 65.0, 0.5));
    let first = game.hit(1, 2, 4);
    assert!(first.x > 0.0 && first.y > 0.0, "{first}");
    assert!(first.z.abs() < 1e-3);
    let second = game.hit(1, 2, 4);
    assert!(
        second.x > first.x && second.y > first.y,
        "{first} then {second}"
    );
    // a blow met by the guard of Bob's sword takes less, throws him less far, and the next one
    // throws him as if it had not been
    let guarded = |game: &mut Game| {
        let health = game.world_map.players[&2].health;
        let bob = game.world_map.players.get_mut(&2).unwrap();
        bob.velocity = Vec3::ZERO;
        bob.camera_transform = Transform::default().looking_to(Vec3::NEG_X, Vec3::Y);
        bob.fencing.guard_ms = 400;
        let blow = Hit::Blow {
            posture: 18.0,
            source: DamageSource::Player(1),
        };
        assert!(bob.guard(bob.position - Vec3::X * 2.0, 4, blow).is_some());
        bob.fencing.guard_ms = 0;
        game.tick(1);
        let bob = &game.world_map.players[&2];
        assert!(bob.health < health && bob.health + 4 > health);
        bob.velocity
    };
    let held = guarded(&mut game);
    assert!(held.x > 0.0 && held.x < second.x, "{held}, not {second}");
    assert_eq!(guarded(&mut game), held, "it adds nothing to the next");
    // a blow under 2 hearts' worth is no hit
    let none = game.hit(1, 2, 1);
    assert_eq!(none, Vec3::ZERO);

    // Ann's shard slows Bob in front of her, not when she looks away
    game.use_item(1, "snowball", Vec3::X);
    assert!(game.world_map.players[&2]
        .effects
        .get(EffectKind::Slowness)
        .is_some());
    game.world_map.players.get_mut(&2).unwrap().effects = Default::default();
    game.world_map.mod_cooldowns.clear();
    game.use_item(1, "snowball", Vec3::NEG_X);
    assert!(game.world_map.players[&2]
        .effects
        .get(EffectKind::Slowness)
        .is_none());

    // Ann holds the centre alone 8 s: the round is hers. Bob steps in a moment: it holds
    stand(&mut game.world_map, 1, CENTRE);
    stand(&mut game.world_map, 2, BOB_START);
    game.tick(4 * 20);
    stand(&mut game.world_map, 2, Vec3::new(1.5, 65.0, 1.5));
    game.tick(20);
    assert!(game.count(1, item("spear")) == 1, "the round goes on");
    stand(&mut game.world_map, 2, BOB_START);
    game.tick(4 * 20 + 1);
    assert_eq!(game.count(1, item("spear")), 0, "the round is over");

    // The next round, 4 s later, from the bases, the kits chosen again: Ann keeps the frost
    game.until("the next round", 5 * 20, |game| {
        feet(&game.world_map, 1) == ANN_START
    });
    game.fight(1);
    assert_eq!(game.count(1, item("snowball")), 1, "her kit kept");
    // Bob falls off the cage: out, in the gallery, and the round is Ann's
    stand(&mut game.world_map, 2, FALLEN);
    game.tick(1);
    assert_eq!(feet(&game.world_map, 2), GALLERY, "out, he watches");
    assert_eq!(game.count(1, item("spear")), 0, "the round is over");

    // Two more falls: four rounds take the best of seven
    for _ in 0..2 {
        game.until("the next round", 5 * 20, |game| {
            feet(&game.world_map, 2) == BOB_START
        });
        game.fight(2);
        stand(&mut game.world_map, 2, FALLEN);
        game.tick(1);
    }
    let standings = game.results(&hub, 4 * 20 + 2);
    assert_eq!(
        standings,
        [(account(1), 1, true, 4), (account(2), 2, false, 0)]
    );
    assert_eq!(game.replays, 4, "each round played again, once");
    // the players put out and the rounds won, kept by the hub with the results
    assert_eq!(
        stats(&hub),
        [
            serde_json::json!({"kills": 0, "rounds_won": 4}),
            serde_json::json!({"kills": 0, "rounds_won": 0}),
        ]
    );

    // The results show a while, then everyone goes back to the lobby
    game.tick(20);
    assert!(
        hub.requests("POST /v1/network/lobby").is_empty(),
        "the results show"
    );
    game.end_in_the_lobby(2);
}

/// Three players fight each for themselves: around the centre, a kill puts one out, and three
/// rounds take the game.
#[test]
fn three_players_fight_each_for_themselves_to_three_rounds() {
    let content = content();
    let hub = hub();
    let mut game = Game::start(content.path(), &hub, &[(1, "ann"), (2, "bob"), (3, "cid")]);
    game.ready(&[1, 2, 3]);
    // they choose in the bases of their parity, two west and one east
    assert!(feet(&game.world_map, 1).x < 0.0 && feet(&game.world_map, 3).x < 0.0);
    assert!(feet(&game.world_map, 2).x > 0.0);
    assert_ne!(feet(&game.world_map, 1), feet(&game.world_map, 3));
    // Bob takes the ember, on the pedestal of Givre's base
    stand(&mut game.world_map, 2, Vec3::new(8.5, 65.0, 2.5));

    for round in 0..3 {
        game.fight(1);
        if round == 0 {
            // his right click dashes him along his look, and up
            assert_eq!(game.count(2, ItemId::MotherEmber), 1);
            game.world_map.players.get_mut(&2).unwrap().velocity = Vec3::ZERO;
            game.use_item(2, "mother_ember", Vec3::X);
            let dash = game.world_map.players[&2].velocity;
            assert!(dash.x > 10.0 && dash.y > 0.0, "{dash}");
        }
        // each starts on the ring around the centre, 5 blocks out
        for id in 1..=3 {
            let at = feet(&game.world_map, id);
            let out = Vec3::new(at.x - 0.5, 0.0, at.z - 0.5).length();
            assert!((4.0..=6.0).contains(&out), "{id} at {at}");
        }
        // Ann kills Cid: back at once, out, in the gallery; Bob falls: the round is Ann's
        game.world_map
            .players
            .get_mut(&3)
            .unwrap()
            .hurt(100, DamageSource::Player(1));
        game.tick(2);
        assert!(!game.world_map.players[&3].is_dead(), "brought back");
        assert_eq!(feet(&game.world_map, 3), GALLERY, "out, he watches");
        let item = ItemId::from_name("iron_sword").unwrap();
        assert!(
            game.count(1, item) == 1,
            "two still stand: the round goes on"
        );
        stand(&mut game.world_map, 2, FALLEN);
        if round < 2 {
            game.tick(1);
            assert_eq!(game.count(1, item), 0, "the round is over");
        }
    }
    let standings = game.results(&hub, 1);
    assert_eq!(standings[0], (account(1), 1, true, 3));
    for standing in &standings[1..] {
        assert_eq!((standing.1, standing.2, standing.3), (2, false, 0));
    }
}

/// The rules Duel: two players under crossing blades, the best of 3 rounds, each to the death
/// without the knock back of the hits; at the time, more health takes the round.
#[test]
fn a_duel_under_crossing_blades_is_fought_to_the_death_in_the_best_of_three() {
    use shared::world::CombatStyle;
    let content = content();
    let hub = hub();
    let mut game = Game::start(content.path(), &hub, &[(1, "ann"), (2, "bob")]);
    let chose = game
        .mods
        .run_command("option rules duel", 1, &mut game.world_map);
    assert!(chose.is_some(), "the option is taken");
    game.ready(&[1, 2]);
    let mut rules = WorldRules::default();
    game.mods.sync_rules(&mut rules);
    assert_eq!(rules.combat, CombatStyle::Crossed);
    assert_eq!(rules.get("natural_regen"), Some(false), "wounds stay");
    let sword = ItemId::from_name("iron_sword").unwrap();

    // A hit throws no farther than the blow did: no knock back of the Cage
    game.fight(1);
    stand(&mut game.world_map, 1, Vec3::new(2.5, 65.0, 0.5));
    stand(&mut game.world_map, 2, Vec3::new(4.5, 65.0, 0.5));
    assert_eq!(game.hit(1, 2, 4), Vec3::ZERO);
    assert_eq!(game.world_map.players[&2].health, 16, "the wound stays");
    // Holding the centre takes nothing
    stand(&mut game.world_map, 2, CENTRE);
    game.tick(9 * 20);
    assert_eq!(game.count(2, sword), 1, "the round goes on");
    // Ann kills Bob, past the moment the hit left him untouchable: the round is hers
    let bob = game.world_map.players.get_mut(&2).unwrap();
    bob.invulnerable_ticks = 0;
    bob.hurt(100, DamageSource::Player(1));
    game.tick(2);
    assert_eq!(game.count(1, sword), 0, "the round is over");

    // The second round, healed: at the time, Ann has more health and takes it, and the duel
    game.until("the next round", 6 * 20, |game| {
        feet(&game.world_map, 2) == BOB_START
    });
    assert_eq!(game.world_map.players[&2].health, 20);
    game.fight(1);
    game.hit(1, 2, 5);
    let standings = game.results(&hub, 91 * 20);
    assert_eq!(
        standings,
        [(account(1), 1, true, 2), (account(2), 2, false, 0)]
    );
    assert_eq!(
        stats(&hub),
        [
            serde_json::json!({"kills": 1, "rounds_won": 2}),
            serde_json::json!({"kills": 0, "rounds_won": 0}),
        ]
    );
}
