//! A network pack as a server of the official network runs it (`--network-pack <pack> --ephemeral
//! --world-type void`), without a network of players: its mods on a hub of the tests, the chunks
//! of its map, and players put where their clients would have moved them. Each test builds its
//! game from these functions, and says itself what it ticks and what it checks.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use bevy::math::{IVec3, Vec3};
use rustcraft_protocol::api::ResultsRequest;
use server::hub::RealmLink;
use server::mods::{testing, ModEvent, ModLimits, Mods, NetworkHandle, NetworkInstance};
use server::{PendingTransfers, ServerWorldMap, WorldGenerator};
use shared::content::{install, Content};
use shared::players::{Player, PLAYER_HEIGHT};
use shared::world::{Biomes, BlockId, ItemId, ItemStack, WorldGenSettings, WorldPreset};

pub use super::WAIT_TIMEOUT;
pub use rustcraft_protocol::api::GameResult;
pub use server::testing::lay_chunks;

/// The folder of the network pack `pack`, its mods built.
pub fn pack_dir(pack: &str) -> PathBuf {
    testing::assert_built(shared::paths::source_games().join(pack))
}

/// A folder of packs holding the game's content, installed in the process.
pub fn content() -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    let base = tmp.path().join("rustcraft");
    super::write_content_files(&base, &[]);
    let (loaded, ..) = Content::load_packs(&base, None).unwrap();
    install(loaded);
    tmp
}

pub fn void() -> WorldGenSettings {
    WorldGenSettings {
        preset: WorldPreset::Void,
        villages: false,
        dungeons: false,
        ..Default::default()
    }
}

/// The hub of the test: every phase taken, the results credited, a lobby for everyone, every
/// ghost kept and none to load.
pub fn hub() -> testing::FakeHub {
    testing::FakeHub::start(|route| match route {
        _ if route.starts_with("PUT /v1/network/ghosts/") => {
            (200, r#"{"best":true,"record":true}"#.into())
        }
        "PUT /v1/network/phase" => (204, String::new()),
        "POST /v1/network/results" => (200, r#"{"credited":[]}"#.into()),
        "POST /v1/network/lobby" => {
            let token = rustcraft_protocol::netcode::encode_token(&[4, 5, 6]);
            (
                200,
                format!(r#"{{"host":"203.0.113.7","port":25000,"connect_token":"{token}"}}"#),
            )
        }
        _ => (404, r#"{"error":"not_found","message":"No."}"#.into()),
    })
}

/// The link to `hub` of a server that plays `pack`.
pub fn network_handle(hub: &testing::FakeHub, pack: &str) -> NetworkHandle {
    let link = RealmLink::new(&hub.url, uuid::Uuid::nil(), "s3cret".into());
    let instance = NetworkInstance::Game(pack.into());
    NetworkHandle::new(link, instance, Duration::from_millis(20))
}

/// The budgets of a real server, wide: a test runs slower on a busy machine.
pub fn wide_limits() -> ModLimits {
    ModLimits {
        tick_ms: 2000,
        load_ms: 20_000,
        generate_ms: 2000,
        ..Default::default()
    }
}

/// The mods of a server that plays `pack` in a void world and reports to `hub`.
pub fn start_mods(content: &Path, hub: &testing::FakeHub, pack: &str, seed: u32) -> Mods {
    let handle = network_handle(hub, pack);
    start_mods_in(content, handle, pack, pack_dir(pack), wide_limits(), seed)
}

/// `start_mods`, of the pack in the folder `dir`, on `handle` and with `limits`.
pub fn start_mods_in(
    content: &Path,
    handle: NetworkHandle,
    pack: &str,
    dir: PathBuf,
    limits: ModLimits,
    seed: u32,
) -> Mods {
    let network = [(pack.to_string(), dir)];
    let handle = Some(handle);
    let mut mods =
        Mods::start_on_network(Some(content), &network, handle, limits, seed, &void()).unwrap();
    let notices = mods.take_notices();
    assert!(
        notices.is_empty(),
        "the pack loads without a word: {notices:?}"
    );
    mods
}

/// The generator of the void world of `mods`, with the worldgen of their pack if it has one.
pub fn generator(mods: &mut Mods, seed: u32) -> Arc<WorldGenerator> {
    let generator = WorldGenerator::with(seed, &void(), Biomes::atlas());
    let bottom = generator.underground().bottom();
    let worldgen = mods.worldgen(generator.terrain().clone(), seed, bottom, Vec::new());
    Arc::new(match worldgen {
        Some(worldgen) => generator.with_mods(worldgen),
        None => generator,
    })
}

/// A world that holds the chunks `from..=to` (in chunks) of `generator`.
pub fn world_of(
    generator: &WorldGenerator,
    from: impl Into<IVec3>,
    to: impl Into<IVec3>,
) -> ServerWorldMap {
    let mut world_map = ServerWorldMap::default();
    lay_chunks(&mut world_map.chunks, generator, from, to);
    world_map
}

/// The hub account of `player`.
pub fn account(player: u64) -> uuid::Uuid {
    uuid::Uuid::from_u128(0xacc0_0000 + u128::from(player))
}

/// `name` joins as the player `id` at `position`; the mods hear of it at their next events.
pub fn arrive(world_map: &mut ServerWorldMap, id: u64, name: &str, position: Vec3) {
    let player = Player::new(id, name.into(), position, Default::default());
    world_map.players.insert(id, player);
    world_map.accounts.insert(id, account(id));
    world_map.mod_events.push(ModEvent::Joined(id));
}

/// `players` join at the spawn of a void world, in the waiting room of the pack, which plays
/// with them only: its option Bots fills a round by default.
pub fn come(mods: &mut Mods, world_map: &mut ServerWorldMap, players: &[(u64, &str)]) {
    come_at(mods, world_map, players, Vec3::new(0.5, 66.0, 0.5));
}

/// `come`, at `position`.
pub fn come_at(
    mods: &mut Mods,
    world_map: &mut ServerWorldMap,
    players: &[(u64, &str)],
    position: Vec3,
) {
    // the first call of a mod lays the maps it placed when it started
    mods.events(world_map);
    for &(id, name) in players {
        arrive(world_map, id, name, position);
    }
    mods.events(world_map);
    mods.run_command("seats off", players[0].0, world_map);
    let notices = mods.take_notices();
    assert!(notices.is_empty(), "the pack still runs: {notices:?}");
}

/// The next tick of the mods, in the order of a server's.
pub fn mods_tick(mods: &mut Mods, world_map: &mut ServerWorldMap, now: &mut u64) {
    *now += 1;
    mods.set_now(*now);
    mods.tick(*now, world_map);
    mods.events(world_map);
    // the end of the server's tick: the quotas of the next one start again
    mods.end_tick();
}

/// Every player saw enough of the replay of a round as soon as it is sent (`/replayed`), and the
/// round goes on at the next tick: whether one was sent.
pub fn skip_the_replay(mods: &mut Mods, world_map: &mut ServerWorldMap) -> bool {
    let sent = (mods.take_replays().iter())
        .any(|(_, view)| view.as_ref().is_some_and(|view| view.votes == 0));
    if sent {
        let players: Vec<u64> = world_map.players.keys().copied().collect();
        for player in players {
            mods.run_command("replayed", player, world_map);
        }
    }
    sent
}

pub fn item(name: &str) -> ItemId {
    ItemId::from_name(name).unwrap_or_else(|| panic!("the item {name}"))
}

pub fn block_at(world_map: &ServerWorldMap, pos: IVec3) -> Option<BlockId> {
    super::block_of(&world_map.chunks, pos)
}

/// The feet of `player`.
pub fn feet(world_map: &ServerWorldMap, player: u64) -> Vec3 {
    world_map.players[&player].position - Vec3::Y * PLAYER_HEIGHT / 2.0
}

/// Puts the feet of `player` at `feet`, as its client would have moved it.
pub fn stand(world_map: &mut ServerWorldMap, player: u64, feet: Vec3) {
    world_map.players.get_mut(&player).unwrap().position = feet + Vec3::Y * PLAYER_HEIGHT / 2.0;
}

/// Puts `nb` of `item` in the inventory of `player`, which has room for them.
pub fn give(world_map: &mut ServerWorldMap, player: u64, item: ItemId, nb: u32) {
    let stack = ItemStack {
        item_id: item,
        item_type: item.get_default_type(),
        nb,
    };
    let inventory = &mut world_map.players.get_mut(&player).unwrap().inventory;
    let left = inventory.add_item_to_inventory(stack);
    assert_eq!(left, 0, "room in the inventory");
}

/// Hands the answers of the hub to the mods until `done`.
pub fn wait_hub(
    mods: &mut Mods,
    world_map: &mut ServerWorldMap,
    transfers: &mut PendingTransfers,
    what: &str,
    done: impl Fn(&PendingTransfers) -> bool,
) {
    let start = Instant::now();
    loop {
        mods.network_answers(world_map, transfers);
        if done(transfers) {
            return;
        }
        assert!(start.elapsed() < WAIT_TIMEOUT, "never {what}");
        thread::sleep(Duration::from_millis(10));
    }
}

/// The bodies of the requests of `route` the hub got.
pub fn bodies(hub: &testing::FakeHub, route: &str) -> Vec<String> {
    let requests = hub.requests(route);
    let body = |request: &String| request.split_once("\r\n\r\n").unwrap().1.to_string();
    requests.iter().map(body).collect()
}

/// The results the hub got, once.
pub fn results_of(hub: &testing::FakeHub) -> Vec<GameResult> {
    let [results] = &bodies(hub, "POST /v1/network/results")[..] else {
        panic!("the results once");
    };
    let results: ResultsRequest = serde_json::from_str(results).unwrap();
    results.results
}

/// Waits for the end of the round to reach `hub`: its results.
pub fn wait_results(
    mods: &mut Mods,
    world_map: &mut ServerWorldMap,
    hub: &testing::FakeHub,
) -> Vec<GameResult> {
    let mut transfers = PendingTransfers::with_tokens();
    wait_hub(mods, world_map, &mut transfers, "ended", |_| {
        !hub.requests("POST /v1/network/results").is_empty()
    });
    let notices = mods.take_notices();
    assert!(notices.is_empty(), "the pack still runs: {notices:?}");
    results_of(hub)
}

/// The result of `player`.
pub fn of(results: &[GameResult], player: u64) -> &GameResult {
    results
        .iter()
        .find(|result| result.account == account(player))
        .unwrap_or_else(|| panic!("a result for {player}: {results:?}"))
}

/// A player's account, its placement, whether it won, and its score.
pub type Standing = (uuid::Uuid, u32, bool, i64);

pub fn standing(result: &GameResult) -> Standing {
    (result.account, result.placement, result.won, result.score)
}

/// The stats of each result the hub got, in the order of the results.
pub fn stats(hub: &testing::FakeHub) -> Vec<serde_json::Value> {
    let results = results_of(hub);
    let stats = results.iter().map(|result| &result.stats);
    stats.map(|stats| serde_json::json!(stats)).collect()
}

/// Checks that the hub was told that its realm waits, plays and ends.
#[track_caller]
pub fn assert_phases(hub: &testing::FakeHub) {
    let phases: Vec<String> = bodies(hub, "PUT /v1/network/phase")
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

/// The players sent to the lobby the hub (`hub`) gave.
#[track_caller]
pub fn sent_to_the_lobby(transfers: &PendingTransfers) -> Vec<u64> {
    let mut sent: Vec<u64> = transfers
        .pending()
        .iter()
        .map(|transfer| {
            assert_eq!(transfer.address, "203.0.113.7:25000");
            transfer.client
        })
        .collect();
    sent.sort();
    sent
}
