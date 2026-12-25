//! The Descent (`games/descent/`), the network pack as a server of the official network
//! runs it (`--network-pack descent --ephemeral --world-type void`): its gameplay lays its saved
//! maps (the camp and the five levels under it) in a void world and plays runs with a hub of the
//! tests. The players stand where their moves would have taken them, as a client's moves put
//! them; a guardian is beaten by its damage, as the blows of a player would leave it, and a
//! player dies by its health. Its mod is built by `just build-mods descent`.

use std::path::Path;

use bevy::math::{IVec3, Vec3};
use server::mods::{testing, ModEvent, Mods, NetworkHandle};
use server::{SavedMap, ServerWorldMap};
use shared::players::PLAYER_HEIGHT;
use shared::world::{BlockId, ItemId, MobKind, WorldRules};

use crate::pack_harness::network::*;

const SEED: u32 = 17;

/// The map of `common`, as the test reads it: the camp's spawn, the lowest corner of each
/// level, and the places of a room from that corner.
const CAMP_SPAWN: Vec3 = Vec3::new(0.5, 97.0, 5.5);
const ENTRY: IVec3 = IVec3::new(10, 1, 33);
const BOSS: IVec3 = IVec3::new(10, 1, 7);
const CAIRN: Vec3 = Vec3::new(19.0, 1.0, 21.5);
/// A cell of the brazier (away from its fire), of the rope and of the well.
const BRAZIER: IVec3 = IVec3::new(14, 1, 20);
const ROPE: IVec3 = IVec3::new(3, 1, 3);
const WELL: IVec3 = IVec3::new(17, 1, 3);
/// Where a revived player stands up, and a cell past the threshold.
const REVIVED: IVec3 = IVec3::new(15, 1, 24);
const PAST_THRESHOLD: IVec3 = IVec3::new(10, 1, 12);
/// The first level's relics and embers, and the second's first relic.
const RELICS_1: [IVec3; 4] = [
    IVec3::new(3, 2, 28),
    IVec3::new(17, 1, 30),
    IVec3::new(8, 1, 18),
    IVec3::new(11, 1, 24),
];
const EMBER_1: IVec3 = IVec3::new(2, 1, 18);

fn room(level: i32) -> IVec3 {
    IVec3::new(-10, 80 - 16 * level, -18)
}

/// The cell `local` of the room of `level`, in the world.
fn cell(level: i32, local: IVec3) -> IVec3 {
    room(level) + local
}

/// Feet standing in the middle of the cell `local` of the room of `level`.
fn on(level: i32, local: IVec3) -> Vec3 {
    cell(level, local).as_vec3() + Vec3::new(0.5, 0.0, 0.5)
}

/// A saved map of the pack, read apart from the mod.
fn saved(name: &str) -> SavedMap {
    let path = pack_dir("descent").join(format!("maps/{name}.ron"));
    let text = std::fs::read_to_string(&path).unwrap();
    SavedMap::parse(&text).unwrap_or_else(|err| panic!("{name}: {err}"))
}

struct Game {
    mods: Mods,
    world_map: ServerWorldMap,
    now: u64,
}

impl Game {
    fn start(content: &Path, hub: &testing::FakeHub, players: &[(u64, &str)]) -> Self {
        Self::start_on(content, network_handle(hub, "descent"), players)
    }

    /// `start`, whose server talks to its hub through `handle`.
    fn start_on(content: &Path, handle: NetworkHandle, players: &[(u64, &str)]) -> Self {
        let dir = pack_dir("descent");
        let mut mods = start_mods_in(content, handle, "descent", dir, wide_limits(), SEED);
        // the chunks of the camp and of the five levels, all under the origin
        let generator = generator(&mut mods, SEED);
        let mut world_map = world_of(&generator, [-1, 1, -2], [0, 6, 1]);
        come_at(
            &mut mods,
            &mut world_map,
            players,
            CAMP_SPAWN + Vec3::Y * 0.9,
        );
        Game {
            mods,
            world_map,
            now: 0,
        }
    }

    fn tick(&mut self, ticks: u64) {
        for _ in 0..ticks {
            mods_tick(&mut self.mods, &mut self.world_map, &mut self.now);
        }
        assert!(self.mods.take_notices().is_empty(), "the pack still runs");
    }

    /// Everyone says it is ready: the run starts 3 s later, after the intro of 5. Those who
    /// played again are ready already.
    fn ready(&mut self, players: &[u64]) {
        for &id in players {
            let answer = self.mods.run_command("start", id, &mut self.world_map);
            assert_eq!(answer.as_deref(), Some(""), "everyone was told");
        }
        self.tick(8 * 20 + 2);
    }

    fn id(&self, at: IVec3) -> Option<BlockId> {
        self.world_map.chunks.get_block(at).map(|block| block.id)
    }

    fn feet(&self, player: u64) -> Vec3 {
        self.world_map.players[&player].position - Vec3::Y * PLAYER_HEIGHT / 2.0
    }

    /// `player` is where its moves took it, for `ticks` ticks.
    fn stand(&mut self, player: u64, feet: Vec3, ticks: u64) {
        let found = self.world_map.players.get_mut(&player).unwrap();
        found.position = feet + Vec3::Y * PLAYER_HEIGHT / 2.0;
        self.tick(ticks);
    }

    /// `player` dies, as by a blow.
    fn die(&mut self, player: u64) {
        self.world_map.players.get_mut(&player).unwrap().health = 0;
        self.world_map.mod_events.push(ModEvent::Died {
            player,
            killer: None,
        });
        self.tick(2);
    }

    fn count(&self, kind: MobKind) -> usize {
        self.world_map
            .mobs
            .values()
            .filter(|mob| mob.kind == kind)
            .count()
    }

    /// The guardian `kind` falls to the blows of the cordée.
    fn beat(&mut self, kind: MobKind) {
        let guardian = self
            .world_map
            .mobs
            .values_mut()
            .find(|mob| mob.kind == kind)
            .expect("the guardian is there");
        guardian.damage = guardian.max_health();
        self.tick(1);
    }

    fn holds(&self, player: u64, item: ItemId) -> bool {
        self.world_map.players[&player]
            .inventory
            .inner
            .values()
            .any(|stack| stack.item_id == item)
    }

    /// The results the hub got, once.
    fn results(&mut self, hub: &testing::FakeHub) -> Vec<GameResult> {
        self.tick(2);
        wait_results(&mut self.mods, &mut self.world_map, hub)
    }
}

#[test]
fn a_cordee_of_two_beats_a_guardian_revives_a_partner_and_climbs_back_with_the_loot() {
    let content = content();
    let hub = hub();
    let named = |name| BlockId::from_name(name);
    let mut game = Game::start(content.path(), &hub, &[(1, "ann"), (2, "bob")]);

    // every map of the pack reads against the content, and the camp and the levels stand in
    // the world as saved
    for (name, at) in [
        ("camp", IVec3::new(-7, 96, -7)),
        ("level1", room(0)),
        ("level2", room(1)),
        ("level5", room(4)),
    ] {
        let map = saved(name);
        for x in 0..map.size.x {
            for y in 0..map.size.y {
                for z in 0..map.size.z {
                    let local = IVec3::new(x, y, z);
                    let here = game.id(at + local);
                    assert_eq!(here, map.cell(local).map(|b| b.id), "{name} at {local}");
                }
            }
        }
    }
    for name in ["level3", "level4"] {
        assert!(saved(name).blocks() > 0);
    }
    assert_eq!(saved("level1").marks["enter"], ENTRY);
    assert_eq!(saved("level1").marks["boss"], BOSS);
    let mut rules = WorldRules::default();
    game.mods.sync_rules(&mut rules);
    for (rule, value) in [
        ("pvp", false),
        ("mob_spawning", false),
        ("item_drops", false),
    ] {
        assert_eq!(rules.get(rule), Some(value), "{rule}");
    }
    // Every move, made for the descent
    assert_eq!(rules.forbidden_moves(), Default::default());
    for id in [1, 2] {
        assert_eq!(game.feet(id), CAMP_SPAWN, "{id} waits on the camp");
    }

    // Both ready: down to the first level's entry, armed, its hall's Stumplings coming
    game.ready(&[1, 2]);
    for id in [1, 2] {
        assert_eq!(game.feet(id), on(0, ENTRY), "{id} at the entry");
        assert!(game.holds(id, ItemId::IronSword), "{id} has its sword");
    }
    assert_eq!(game.count(MobKind::Stumpling), 3, "two, and one for Bob");

    // Ann gathers two relics and an ember heart: they leave the hall
    for at in [RELICS_1[2], RELICS_1[3], EMBER_1] {
        assert!(game.id(cell(0, at)).is_some(), "a pickup at {at}");
        game.stand(1, on(0, at), 1);
        assert_eq!(game.id(cell(0, at)), None, "taken at {at}");
    }
    assert_eq!(
        game.id(cell(0, RELICS_1[0])),
        named("crystal_cluster"),
        "the others stay"
    );

    // Bob falls: he waits in the cairn, with nothing in hand
    game.stand(2, on(0, ENTRY), 1);
    game.die(2);
    let cairn = room(0).as_vec3() + CAIRN;
    assert_eq!(game.feet(2), cairn, "Bob in the cairn");
    assert!(!game.world_map.players[&2].is_dead());
    assert!(!game.holds(2, ItemId::IronSword));
    // Ann on the brazier for 3 s brings him back, for half the loot (1 of 2)
    game.stand(1, on(0, BRAZIER), 2 * 20);
    assert_eq!(game.feet(2), cairn, "not yet");
    game.tick(25);
    assert_eq!(game.feet(2), on(0, REVIVED), "Bob back on his feet");
    assert!(game.holds(2, ItemId::IronSword), "and armed again");

    // Ann crosses the threshold: the Hollow King wakes, with a Stumpling for Bob
    let stumplings = game.count(MobKind::Stumpling);
    game.stand(1, on(0, PAST_THRESHOLD), 2);
    assert_eq!(game.count(MobKind::HollowKing), 1, "the guardian");
    let king = game
        .world_map
        .mobs
        .values()
        .find(|mob| mob.kind == MobKind::HollowKing)
        .unwrap();
    assert!(king.position.distance(on(0, BOSS)) < 2.0, "at its mark");
    assert_eq!(game.count(MobKind::Stumpling), stumplings + 1, "its escort");

    // the rope does nothing while it stands; beaten, its escort and the hall's mobs go
    game.stand(1, on(0, ROPE), 1);
    game.stand(2, on(0, ROPE), 4 * 20);
    assert!(
        hub.requests("POST /v1/network/results").is_empty(),
        "no climb yet"
    );
    game.beat(MobKind::HollowKing);
    assert_eq!(game.count(MobKind::Stumpling), 0, "the level is quiet");

    // both on the rope for 3 s: back up to the camp with the loot (2 relics, 1 of them paid
    // for Bob, and the hoard of 2)
    game.tick(3 * 20 + 2);
    for id in [1, 2] {
        assert_eq!(game.feet(id), CAMP_SPAWN, "{id} back on the camp");
    }
    let results = game.results(&hub);
    let ann = (account(1), 1, true, 3);
    let bob = (account(2), 1, true, 3);
    let standings: Vec<_> = results.iter().map(standing).collect();
    assert_eq!(standings, [ann, bob]);
    assert_eq!(
        stats(&hub),
        [
            serde_json::json!({"guardians": 1, "depth": 1, "banked": 3, "revives": 1}),
            serde_json::json!({"guardians": 1, "depth": 1, "banked": 3, "revives": 0}),
        ]
    );

    // both play again: the relics are back, and the level stands as saved
    game.tick(20);
    for id in [1, 2] {
        let chosen = game.mods.run_command("again", id, &mut game.world_map);
        assert_eq!(chosen.as_deref(), Some(""), "everyone was told");
    }
    game.tick(1);
    for at in [RELICS_1[2], RELICS_1[3], EMBER_1] {
        assert!(game.id(cell(0, at)).is_some(), "back at {at}");
    }
    // playing again is being ready: a new run after the intro and the countdown
    game.ready(&[]);
    assert_eq!(game.feet(1), on(0, ENTRY), "a new run");
    assert_eq!(
        game.count(MobKind::HollowKing),
        0,
        "the last run's guardian is gone"
    );
}

#[test]
fn alone_down_the_well_to_the_second_level_until_the_ember_goes_out() {
    let content = content();
    let hub = hub();
    let mut game = Game::start(content.path(), &hub, &[(1, "ann")]);
    game.ready(&[1]);
    assert_eq!(game.feet(1), on(0, ENTRY));
    assert_eq!(game.count(MobKind::Stumpling), 2, "two alone");
    assert!(
        !game.world_map.players[&1].effects.is_empty(),
        "alone, she strikes harder"
    );

    // the threshold, the Hollow King alone, and the well
    game.stand(1, on(0, PAST_THRESHOLD), 2);
    assert_eq!(game.count(MobKind::Stumpling), 2, "no escort alone");
    game.beat(MobKind::HollowKing);
    game.stand(1, on(0, WELL), 3 * 20 + 2);
    assert_eq!(game.feet(1), on(1, ENTRY), "down at the second level");
    assert_eq!(game.count(MobKind::Shardling), 2, "its Shardlings");

    // the ember burns out (240 s and 30 for the guardian, less what went by): the run is lost,
    // its loot with it
    let start = game.now;
    while hub.requests("POST /v1/network/results").is_empty() && game.now - start < 300 * 20 {
        game.tick(20);
    }
    assert!(game.now - start > 200 * 20, "it burnt a while");
    assert_eq!(game.feet(1), CAMP_SPAWN, "back on the camp");
    let results = game.results(&hub);
    let standings: Vec<_> = results.iter().map(standing).collect();
    assert_eq!(standings, [(account(1), 1, false, 0)], "the loot lost");
    assert_eq!(
        stats(&hub),
        [serde_json::json!({"guardians": 1, "depth": 2, "banked": 0, "revives": 0})]
    );
}

#[test]
fn the_last_one_standing_falling_loses_the_run() {
    let content = content();
    let hub = hub();
    let mut game = Game::start(content.path(), &hub, &[(1, "ann"), (2, "bob")]);
    game.ready(&[1, 2]);
    game.die(1);
    assert_eq!(
        game.feet(1),
        room(0).as_vec3() + CAIRN,
        "Ann waits in the cairn"
    );
    assert!(hub.requests("POST /v1/network/results").is_empty());
    game.die(2);
    for id in [1, 2] {
        assert_eq!(game.feet(id), CAMP_SPAWN, "{id} back on the camp");
    }
    let results = game.results(&hub);
    assert!(results
        .iter()
        .all(|result| (result.placement, result.won, result.score) == (1, false, 0)));
}

/// The bug caught: a player who fell just before the guardian was beaten, whom the bots left in
/// the cairn at the camp until the ember went out.
#[test]
fn a_bot_brings_the_only_player_back_once_the_guardian_is_beaten() {
    let content = content();
    let hub = hub();
    let handle = network_handle(&hub, "descent");
    // the bots of the network are habitants: they fill the round, and say they are ready
    // within seconds of her
    handle.set_habitants_default(true);
    let mut game = Game::start_on(content.path(), handle, &[(1, "ann")]);
    let answer = game.mods.run_command("seats max", 1, &mut game.world_map);
    assert_eq!(answer.as_deref(), Some(""), "the bots are asked for");
    game.tick(2);
    game.ready(&[1]);
    for _ in 0..60 {
        if game.feet(1) != on(0, ENTRY) {
            game.tick(20);
        }
    }
    assert_eq!(game.feet(1), on(0, ENTRY), "the run started");
    game.stand(1, on(0, PAST_THRESHOLD), 2);
    game.die(1);
    let cairn = room(0).as_vec3() + CAIRN;
    assert_eq!(game.feet(1), cairn, "Ann in the cairn");
    game.beat(MobKind::HollowKing);
    game.tick(1);
    // the bots go where their orders say, one of them to the brazier
    let brazier = on(0, BRAZIER);
    let bots = &game.world_map.bots;
    let (bot, goal) = bots
        .ids()
        .into_iter()
        .filter_map(|bot| Some((bot, bots.get(bot)?.orders.goal?)))
        .find(|(_, goal)| goal.distance(brazier) < 2.0)
        .expect("a bot goes to the brazier");
    game.stand(bot, goal, 3 * 20 + 5);
    assert_eq!(game.feet(1), on(0, REVIVED), "Ann back on her feet");
}
