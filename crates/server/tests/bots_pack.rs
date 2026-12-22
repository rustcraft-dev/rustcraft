//! The bots of the mini-games (`crates/server/src/bots.rs`, the option Bots of the kit): a server of a
//! game of the network runs whole, its systems ticking as a real one's (`testing::tick_app`), with
//! one player and bots (habitants, as the server is on the network); the bots are moved by the
//! server as its game orders. Each test plays a
//! round from the waiting room to the end of the results, the player doing nothing: the bots
//! play, and win. The mods are built by `just build-mods <pack>`.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use bevy::app::App;
use bevy::math::{IVec3, Vec3};
use server::hub::RealmLink;
use server::mods::{testing, ModEvent, ModLimits, Mods, NetworkHandle, NetworkInstance};
use server::{ServerWorldMap, WorldGenerator};
use shared::content::{install, Content};
use shared::messages::{ChatConversation, NetworkAction, PlayerFrameInput};
use shared::players::game_mode::GameMode;
use shared::players::{Player, PLAYER_HEIGHT};
use shared::world::sky_wells::zones_of;
use shared::world::{
    Biomes, BlockData, BlockDirection, BlockId, ChunkMap, ItemId, WorldGenSettings, WorldPreset,
};

const SEED: u32 = 7;
/// The id and the account of the player of the tests.
const ANN: u64 = 1;

/// The folder of the pack `pack`, its mods built.
fn pack_dir(pack: &str) -> PathBuf {
    let dir = shared::paths::source_games().join(pack);
    server::mods::testing::assert_built(dir)
}

/// A folder of packs holding the game's content, installed in the process.
fn content() -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    let base = tmp.path().join("rustcraft");
    std::fs::create_dir_all(&base).unwrap();
    let game = shared::paths::source_assets().join("content/rustcraft");
    for entry in std::fs::read_dir(game).unwrap() {
        let path = entry.unwrap().path();
        std::fs::copy(&path, base.join(path.file_name().unwrap())).unwrap();
    }
    let (loaded, ..) = Content::load_packs(&base, None).unwrap();
    install(loaded);
    tmp
}

fn void() -> WorldGenSettings {
    WorldGenSettings {
        preset: WorldPreset::Void,
        villages: false,
        dungeons: false,
        ..Default::default()
    }
}

/// The hub of the test: every phase taken, the results credited, a lobby for everyone.
fn hub() -> testing::FakeHub {
    testing::FakeHub::start(|route| match route {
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

/// The bodies of the requests of `route` the hub got.
fn bodies(hub: &testing::FakeHub, route: &str) -> Vec<String> {
    hub.requests(route)
        .iter()
        .map(|request| {
            let body = request
                .split_once("\r\n\r\n")
                .or_else(|| request.split_once("\n\n"))
                .map_or("", |(_, body)| body);
            body.to_string()
        })
        .collect()
}

/// A server of the game `pack`, reporting to `hub`, whose world holds the chunks `from..=to`
/// (in chunks) as its worldgen lays them, and its player Ann arrived at `spawn`.
fn game_server(
    pack: &str,
    content: &Path,
    hub: &testing::FakeHub,
    (from, to): (IVec3, IVec3),
    spawn: Vec3,
) -> App {
    let link = RealmLink::new(&hub.url, uuid::Uuid::nil(), "s3cret".into());
    let handle = NetworkHandle::new(
        link,
        NetworkInstance::Game(pack.into()),
        Duration::from_millis(20),
    );
    // the bots of the network are habitants: this server asks for them, its hub knows nothing
    handle.set_habitants_default(true);
    let mut mods = Mods::start_on_network(
        Some(content),
        &[(pack.to_string(), pack_dir(pack))],
        Some(handle),
        ModLimits {
            tick_ms: 2000,
            load_ms: 20_000,
            generate_ms: 2000,
            ..Default::default()
        },
        SEED,
        &void(),
    )
    .unwrap();
    let generator = WorldGenerator::with(SEED, &void(), Biomes::atlas());
    let bottom = generator.underground().bottom();
    let worldgen = mods.worldgen(generator.terrain().clone(), SEED, bottom, Vec::new());
    let generator = Arc::new(match worldgen {
        Some(worldgen) => generator.with_mods(worldgen),
        None => generator,
    });
    let mut world_map = ServerWorldMap {
        chunks: ChunkMap::default(),
        ephemeral: true,
        ..Default::default()
    };
    // the zones the pack declared, as the server sets them at load
    world_map.chunks.set_zones(zones_of(&mods.sky_wells()));
    for x in from.x..=to.x {
        for y in from.y..=to.y {
            for z in from.z..=to.z {
                let at = IVec3::new(x, y, z);
                world_map
                    .chunks
                    .insert_chunk(at, generator.generate_chunk(at));
            }
        }
    }
    let mut player = Player::new(
        ANN,
        "ann".into(),
        spawn + Vec3::Y * PLAYER_HEIGHT / 2.0,
        Default::default(),
    );
    player.game_mode = GameMode::Adventure;
    world_map.players.insert(ANN, player);
    world_map.accounts.insert(ANN, uuid::Uuid::from_u128(0xa11));
    // the first player may join before the first tick, as `init` lets it
    mods.mark_events(&mut world_map.mod_events);
    world_map.mod_events.push(ModEvent::Joined(ANN));
    let mut app = server::testing::tick_app_with_mods(world_map, 0, mods, generator);
    ticks(&mut app, 1);
    app
}

/// Ticks the server `count` times, Ann's client sending each tick an input with no key held,
/// as a player who does nothing: the server moves her (she falls when her floor goes). Each
/// second it says that it played the replay of the round, if there is one, as a client does by
/// itself (`/replayed over`): the round waits for it.
fn ticks(app: &mut App, count: u64) {
    ticks_as(app, count, |_, input| input);
}

/// As [`ticks`], Ann doing what `act` makes of the input of one who does nothing.
fn ticks_as(app: &mut App, count: u64, act: impl Fn(&App, PlayerFrameInput) -> PlayerFrameInput) {
    for _ in 0..count {
        let now = app.world().resource::<server::ServerTime>().0;
        if let Some(ann) = map(app).players.get(&ANN) {
            let input = PlayerFrameInput {
                time_ms: now * 50,
                delta_ms: 50,
                camera: ann.camera_transform,
                ..Default::default()
            };
            let input = act(app, input);
            server::testing::send_input(app, ANN, input);
        }
        if now.is_multiple_of(20) {
            command(app, "replayed over");
        }
        app.update();
        if now.is_multiple_of(40) && std::env::var_os("BOTS_TRACE").is_some() {
            let map = map(app);
            for (id, player) in &map.players {
                let status = map
                    .bots
                    .get(*id)
                    .map(|bot| (bot.status, bot.orders.goal, bot.orders.place));
                eprintln!("{now} {} {:.2} {status:?}", player.name, player.position);
            }
        }
    }
}

/// Runs `/line` for Ann, as the server would.
fn command(app: &mut App, line: &str) -> Option<String> {
    app.world_mut()
        .resource_scope(|world, mut mods: bevy::prelude::Mut<Mods>| {
            let mut world_map = world.resource_mut::<ServerWorldMap>();
            mods.run_command(line, ANN, &mut world_map)
        })
}

fn map(app: &App) -> &ServerWorldMap {
    app.world().resource::<ServerWorldMap>()
}

/// The bots of the server.
fn bots(app: &App) -> Vec<u64> {
    map(app).bots.ids()
}

fn feet(app: &App, player: u64) -> Vec3 {
    let player = &map(app).players[&player];
    player.position - Vec3::Y * player.height / 2.0
}

/// Ticks until `done`, `most` ticks at most; how many it took.
fn until(app: &mut App, most: u64, what: &str, done: impl Fn(&App) -> bool) -> u64 {
    for tick in 0..most {
        if done(app) {
            return tick;
        }
        ticks(app, 1);
    }
    panic!("never {what} in {most} ticks");
}

/// The results the hub got: (account, placement, won).
fn results(hub: &testing::FakeHub) -> Vec<Vec<(String, u64, bool)>> {
    bodies(hub, "POST /v1/network/results")
        .iter()
        .map(|body| {
            let results: serde_json::Value = serde_json::from_str(body).unwrap();
            results["results"]
                .as_array()
                .expect("a list of results")
                .iter()
                .map(|result| {
                    (
                        result["account"].as_str().unwrap().to_string(),
                        result["placement"].as_u64().unwrap(),
                        result["won"].as_bool().unwrap(),
                    )
                })
                .collect()
        })
        .collect()
}

/// Ann alone asks for `bots` bots (`min` or `max`) and says she is ready: on the network the bots
/// are habitants, who all come at once, named as players, and say they are ready soon after
/// her; the round then begins.
fn fill_and_start(app: &mut App, bots_choice: &str, expected: usize) {
    assert_eq!(
        command(app, &format!("seats {bots_choice}")),
        Some(String::new())
    );
    until(app, 60 * 20, "the habitants", |app| {
        bots(app).len() == expected
    });
    for bot in &bots(app) {
        let name = &map(app).players[bot].name;
        assert!(!name.starts_with("Bot "), "{name}");
    }
    // the habitants say they are ready within four seconds of her
    assert_eq!(command(app, "start"), Some(String::new()));
}

/// Each game of the network with bots, as a lone player joins it: the chunks around its waiting
/// spawn, and that spawn.
const WAITING_ROOMS: [(&str, (IVec3, IVec3), Vec3); 7] = [
    (
        "floor",
        (IVec3::new(-1, 0, -1), IVec3::new(0, 4, 0)),
        Vec3::new(0.5, 65.0, 0.5),
    ),
    (
        "arena",
        (IVec3::new(-1, 3, -1), IVec3::new(0, 4, 1)),
        Vec3::new(0.5, 73.0, 16.5),
    ),
    (
        "wall",
        (IVec3::new(-1, 3, -1), IVec3::new(1, 4, 0)),
        Vec3::new(15.5, 68.0, 0.5),
    ),
    (
        "course",
        (IVec3::new(-1, 4, -1), IVec3::new(0, 4, 0)),
        Vec3::new(0.5, 65.0, 0.5),
    ),
    (
        "pass",
        (IVec3::new(-2, 3, -1), IVec3::new(1, 5, 1)),
        Vec3::new(0.5, 93.0, 16.5),
    ),
    (
        "replica",
        (IVec3::new(-1, 3, -1), IVec3::new(0, 4, 1)),
        Vec3::new(0.5, 65.0, 0.5),
    ),
    (
        "descent",
        (IVec3::new(-1, 1, -2), IVec3::new(0, 6, 1)),
        Vec3::new(0.5, 97.0, 5.5),
    ),
];

/// The other games with bots, whose waiting rooms the first tick after Ann does not fill, or
/// whose most players depend on the options.
const OTHER_ROOMS: [(&str, (IVec3, IVec3), Vec3); 3] = [
    (
        "pit",
        (IVec3::new(-1, 9, -1), IVec3::new(0, 11, 1)),
        Vec3::new(0.5, 182.0, 15.5),
    ),
    (
        "weightless",
        (IVec3::new(-3, 3, -3), IVec3::new(2, 8, 2)),
        Vec3::new(0.0, 65.0, 0.0),
    ),
    (
        "skyblock",
        (IVec3::new(-1, 2, -1), IVec3::new(0, 5, 0)),
        Vec3::new(0.5, 65.0, 0.5),
    ),
];

/// The waiting room of Bed Wars.
const BEDWARS_ROOM: (&str, (IVec3, IVec3), Vec3) = (
    "bedwars",
    (IVec3::new(-4, 3, -4), IVec3::new(3, 6, 3)),
    Vec3::new(0.5, 101.0, 0.5),
);

/// A player who joins a game finds its round full of habitants at once, up to the most players
/// the hub's catalogue gives the game (the pack and the catalogue agree). Then the option Bots
/// off, which a player can always choose, sends them all away.
#[test]
fn a_round_is_full_of_bots_as_soon_as_a_player_joins_up_to_the_catalogue_max() {
    let data = shared::paths::source_assets();
    let catalogue = server::bench::catalogue_beside(&data);
    let content = content();
    for (pack, chunks, spawn) in WAITING_ROOMS {
        let game = catalogue
            .iter()
            .find(|game| game.id == pack)
            .unwrap_or_else(|| panic!("{pack} in apps/hub/network.example.toml"));
        let hub = hub();
        let mut app = game_server(pack, content.path(), &hub, chunks, spawn);
        ticks(&mut app, 2);
        assert_eq!(
            bots(&app).len() + 1,
            game.max_players as usize,
            "{pack}: the round full the tick after Ann"
        );
        // without bots: all leave, and Ann waits alone
        assert_eq!(command(&mut app, "option bots off"), Some(String::new()));
        ticks(&mut app, 1);
        assert!(bots(&app).is_empty(), "{pack}");
    }
}

/// The option Bot difficulty is there in the waiting room of each game with bots, and changes
/// the hands of the bots waiting there.
#[test]
fn the_difficulty_sets_the_hands_of_the_bots_of_each_game() {
    let content = content();
    for (pack, chunks, spawn) in WAITING_ROOMS.into_iter().chain(OTHER_ROOMS) {
        let hub = hub();
        let mut app = game_server(pack, content.path(), &hub, chunks, spawn);
        until(&mut app, 30 * 20, "a bot", |app| !bots(app).is_empty());
        let mut hands = |difficulty: &str| -> f32 {
            let line = format!("option difficulty {difficulty}");
            assert_eq!(command(&mut app, &line), Some(String::new()), "{pack}");
            ticks(&mut app, 1);
            let map = map(&app);
            let skill = |id| map.bots.get(id).map_or(0.0, |bot| bot.style.skill);
            map.bots.ids().into_iter().map(skill).fold(0.0, f32::max)
        };
        let (relaxed, tough) = (hands("relaxed"), hands("tough"));
        assert!(relaxed < tough, "{pack}: {relaxed} {tough}");
    }
}

/// A habitant asked twice whether it is a bot always answers, in every game with bots: a game
/// whose mod wraps the kit hands it the lines of the chat too.
#[test]
fn a_habitant_answers_the_chat_in_every_game_with_bots() {
    let content = content();
    let rooms = WAITING_ROOMS.into_iter().chain(OTHER_ROOMS);
    let mut silent = Vec::new();
    for (pack, chunks, spawn) in rooms.chain([BEDWARS_ROOM]) {
        let hub = hub();
        let mut app = game_server(pack, content.path(), &hub, chunks, spawn);
        until(&mut app, 30 * 20, "a bot", |app| !bots(app).is_empty());
        // each line is for one of them, drawn: one line more than there are bots asks one twice
        for _ in 0..=bots(&app).len() {
            let mut mods = app.world_mut().resource_mut::<Mods>();
            mods.heard(ANN, "are you a bot?");
            ticks(&mut app, 1);
        }
        let answered = |app: &App| {
            let chat = app.world().resource::<ChatConversation>();
            !chat.messages.is_empty()
        };
        // the time to read the line and to type the answer
        for _ in 0..30 * 20 {
            if answered(&app) {
                break;
            }
            ticks(&mut app, 1);
        }
        if !answered(&app) {
            silent.push(pack);
        }
    }
    assert!(silent.is_empty(), "nobody answers in {silent:?}");
}

#[test]
fn collapse_alone_with_a_bot() {
    let content = content();
    let hub = hub();
    let mut app = game_server(
        "floor",
        content.path(),
        &hub,
        (IVec3::new(-1, 0, -1), IVec3::new(0, 4, 0)),
        Vec3::new(0.5, 65.0, 0.5),
    );
    fill_and_start(&mut app, "min", 1);
    let bot = bots(&app)[0];
    // the countdown of the vote and the intro: the bot on the top floor, a shovel in hand
    until(&mut app, 20 * 20, "the go", |app| {
        map(app).players[&bot].game_mode == GameMode::Survival
    });
    assert!(
        (feet(&app, bot).y - 51.0).abs() < 0.2,
        "{}",
        feet(&app, bot)
    );
    // Ann stands still and falls through the crumbling snow; the bot keeps to the snow left
    let start = feet(&app, bot);
    let took = until(&mut app, 60 * 20, "Ann out of the round", |app| {
        feet(app, ANN).y < 20.0
    });
    assert!(took > 5 * 20, "Ann stood until her snow crumbled");
    assert!(
        (feet(&app, bot) - start).length() > 2.0,
        "the bot moved: {} from {start}",
        feet(&app, bot)
    );
    assert!(
        feet(&app, bot).y > 26.0,
        "the bot is up: {}",
        feet(&app, bot)
    );
    // three rounds, the bot taking each: the results go to the hub, without it
    until(&mut app, 120 * 20, "the results", |_| {
        !results(&hub).is_empty()
    });
    ann_lost(&hub);
    // the results over, the bot goes
    until(&mut app, 30 * 20, "the bot gone", |app| {
        bots(app).is_empty()
    });
    assert!(!map(&app).players.contains_key(&bot));
}

/// The results of the one game of a test, Ann's alone: she lost it to the bots.
fn ann_lost(hub: &testing::FakeHub) {
    let results = results(hub);
    assert_eq!(results.len(), 1);
    let [(account, placement, won)] = &results[0][..] else {
        panic!("Ann alone in the results: {results:?}");
    };
    assert_eq!(account, &uuid::Uuid::from_u128(0xa11).to_string());
    assert_eq!((*placement, *won), (2, false), "the bots won");
}

#[test]
fn cage_alone_with_a_bot() {
    let content = content();
    let hub = hub();
    let mut app = game_server(
        "arena",
        content.path(),
        &hub,
        (IVec3::new(-1, 3, -1), IVec3::new(0, 4, 1)),
        Vec3::new(0.5, 73.0, 16.5),
    );
    assert_eq!(
        command(&mut app, "option length short"),
        Some(String::new())
    );
    fill_and_start(&mut app, "min", 1);
    let bot = bots(&app)[0];
    // the choice of the kits: the bot walks to a pedestal of its base and takes its kit
    until(&mut app, 20 * 20, "the bot in its base", |app| {
        map(app).players[&bot].game_mode == GameMode::Adventure && feet(app, bot).y < 70.0
    });
    // the fights: it goes after Ann, who does nothing, and knocks her off the cage, twice
    until(&mut app, 240 * 20, "the results", |_| {
        !results(&hub).is_empty()
    });
    ann_lost(&hub);
    until(&mut app, 30 * 20, "the bot gone", |app| {
        bots(app).is_empty()
    });
}

/// Whatever the kit, a bot knows what to do with it: put on each pedestal in turn, it beats Ann,
/// who does nothing.
#[test]
fn a_bot_of_the_cage_wins_with_each_kit() {
    let content = content();
    for pedestal in 0..5 {
        let hub = hub();
        let mut app = game_server(
            "arena",
            content.path(),
            &hub,
            (IVec3::new(-1, 3, -1), IVec3::new(0, 4, 1)),
            Vec3::new(0.5, 73.0, 16.5),
        );
        assert_eq!(
            command(&mut app, "option length short"),
            Some(String::new())
        );
        fill_and_start(&mut app, "min", 1);
        let bot = bots(&app)[0];
        let mut armed = Vec::new();
        for _ in 0..240 * 20 {
            if !results(&hub).is_empty() {
                break;
            }
            ticks(&mut app, 1);
            // while it chooses, unarmed in its base, it stands on the pedestal
            let at = feet(&app, bot);
            let held = map(&app).players[&bot].inventory.inner.len();
            if held > 0 && armed.is_empty() {
                let slots = &map(&app).players[&bot].inventory.inner;
                armed = slots.values().map(|stack| stack.item_id).collect();
            }
            if held == 0 && at.y < 70.0 && at.x.abs() > 5.0 {
                let mut world_map = app.world_mut().resource_mut::<ServerWorldMap>();
                let player = world_map.players.get_mut(&bot).unwrap();
                player.position = Vec3::new(
                    8.0 * at.x.signum() + 0.5,
                    65.0 + PLAYER_HEIGHT / 2.0,
                    (pedestal * 2 - 4) as f32 + 0.5,
                );
            }
        }
        assert!(!results(&hub).is_empty(), "never over with {armed:?}");
        ann_lost(&hub);
    }
}

#[test]
fn wall_alone_with_a_bot() {
    let content = content();
    let hub = hub();
    let mut app = game_server(
        "wall",
        content.path(),
        &hub,
        (IVec3::new(-1, 3, -1), IVec3::new(1, 4, 0)),
        Vec3::new(15.5, 68.0, 0.5),
    );
    fill_and_start(&mut app, "min", 1);
    let bot = bots(&app)[0];
    until(&mut app, 20 * 20, "the bot on the platform", |app| {
        feet(app, bot).x < 9.0
    });
    // the walls push Ann, who does nothing, off the platform; the bot goes through their holes
    // and takes the three rounds
    until(&mut app, 400 * 20, "the results", |_| {
        !results(&hub).is_empty()
    });
    ann_lost(&hub);
    until(&mut app, 30 * 20, "the bot gone", |app| {
        bots(app).is_empty()
    });
}

#[test]
fn maze_alone_with_a_bot() {
    let content = content();
    let hub = hub();
    let mut app = game_server(
        "course",
        content.path(),
        &hub,
        (IVec3::new(-1, 4, -1), IVec3::new(0, 4, 0)),
        Vec3::new(0.5, 65.0, 0.5),
    );
    fill_and_start(&mut app, "min", 1);
    let bot = bots(&app)[0];
    // the round begins on the start of the course, its row along x at z0
    until(&mut app, 20 * 20, "Ann on the start", |app| {
        feet(app, ANN).x > 5.0
    });
    let z0 = feet(&app, ANN).z.floor() as i32;
    server::testing::load_chunks(
        &mut app,
        IVec3::new(-1, 2, (z0 - 16).div_euclid(16)),
        IVec3::new(11, 5, (z0 + 16).div_euclid(16)),
    );
    // the bot runs the course, jump after jump, to the finish (x 170, 2 blocks each way), Ann
    // staying at the start
    until(&mut app, 300 * 20, "the bot at the finish", |app| {
        feet(app, bot).x > 167.5
    });
    until(&mut app, 330 * 20, "the results", |_| {
        !results(&hub).is_empty()
    });
    ann_lost(&hub);
    until(&mut app, 30 * 20, "the bot gone", |app| {
        bots(app).is_empty()
    });
}

#[test]
fn pass_alone_with_a_bot() {
    let content = content();
    let hub = hub();
    let mut app = game_server(
        "pass",
        content.path(),
        &hub,
        (IVec3::new(-2, 3, -1), IVec3::new(1, 5, 1)),
        Vec3::new(0.5, 93.0, 16.5),
    );
    fill_and_start(&mut app, "min", 1);
    // the bot bridges the corridor and drops into Ann's goal, five times
    until(&mut app, 600 * 20, "the results", |_| {
        !results(&hub).is_empty()
    });
    ann_lost(&hub);
    until(&mut app, 30 * 20, "the bot gone", |app| {
        bots(app).is_empty()
    });
}

/// Breach, the variant of the waiting room: the bot crosses with half the wool, over the wider
/// keystone, and scores as in Classic.
#[test]
fn pass_breach_alone_with_a_bot() {
    let content = content();
    let hub = hub();
    let mut app = game_server(
        "pass",
        content.path(),
        &hub,
        (IVec3::new(-2, 3, -1), IVec3::new(1, 5, 1)),
        Vec3::new(0.5, 93.0, 16.5),
    );
    assert!(command(&mut app, "option variant breach").is_some());
    fill_and_start(&mut app, "min", 1);
    until(&mut app, 600 * 20, "the results", |_| {
        !results(&hub).is_empty()
    });
    ann_lost(&hub);
}

/// Footprints: the bot runs the road of snow, which falls behind it, and scores as in Classic.
#[test]
fn pass_footprints_alone_with_a_bot() {
    let content = content();
    let hub = hub();
    let mut app = game_server(
        "pass",
        content.path(),
        &hub,
        (IVec3::new(-2, 3, -1), IVec3::new(1, 5, 1)),
        Vec3::new(0.5, 93.0, 16.5),
    );
    assert!(command(&mut app, "option variant footprints").is_some());
    fill_and_start(&mut app, "min", 1);
    until(&mut app, 300 * 20, "the results", |_| {
        !results(&hub).is_empty()
    });
    ann_lost(&hub);
}

/// Walls of wool across the corridor, as a player builds to hold a bot back: one on a bridge of
/// hers, from the floor's height up past a head, and one hanging over the void, over where the
/// bot lays its bridge. The bot breaks through both and reaches her base.
#[test]
fn a_bot_of_the_pass_breaks_through_walls_of_wool_across_its_way() {
    breaks_through_walls("classic");
}

/// The same on the road of Footprints, where it cannot stand long before a wall.
#[test]
fn a_bot_of_footprints_breaks_through_walls_of_wool_across_the_road() {
    breaks_through_walls("footprints");
}

fn breaks_through_walls(variant: &str) {
    let content = content();
    let hub = hub();
    let mut app = game_server(
        "pass",
        content.path(),
        &hub,
        (IVec3::new(-2, 3, -1), IVec3::new(1, 5, 1)),
        Vec3::new(0.5, 93.0, 16.5),
    );
    assert!(command(&mut app, &format!("option variant {variant}")).is_some());
    fill_and_start(&mut app, "min", 1);
    let bot = bots(&app)[0];
    until(&mut app, 20 * 20, "the go", |app| {
        map(app).players[&bot].game_mode == GameMode::Survival
    });
    // the walls on Ann's half, across the whole corridor (11 cells each way of the keystone)
    let toward_ann = -feet(&app, bot).x.signum() as i32;
    {
        let wool = BlockId::from_name("orange_wool").unwrap();
        let mut world_map = app.world_mut().resource_mut::<ServerWorldMap>();
        for z in -5..=5 {
            for (u, ys) in [(3, 64..=66), (7, 65..=66)] {
                for y in ys {
                    let at = IVec3::new(toward_ann * u, y, z);
                    world_map
                        .chunks
                        .set_block(at, BlockData::new(wool, BlockDirection::Front));
                }
            }
        }
    }
    until(&mut app, 90 * 20, "the bot on Ann's base", |app| {
        let at = feet(app, bot);
        at.x * toward_ann as f32 >= 12.0 && at.y > 64.5
    });
}

/// Breach: a bot throws a fireball at a foe out on the corridor, rather than go to meet it.
#[test]
fn a_bot_of_breach_throws_a_fireball_at_a_foe_out_on_the_corridor() {
    let content = content();
    let hub = hub();
    let mut app = game_server(
        "pass",
        content.path(),
        &hub,
        (IVec3::new(-2, 3, -1), IVec3::new(1, 5, 1)),
        Vec3::new(0.5, 93.0, 16.5),
    );
    assert!(command(&mut app, "option variant breach").is_some());
    fill_and_start(&mut app, "min", 1);
    let bot = bots(&app)[0];
    let fireball = ItemId::from_name("fireball").unwrap();
    let held = |app: &App| -> u32 {
        map(app).players[&bot]
            .inventory
            .inner
            .values()
            .filter(|stack| stack.item_id == fireball)
            .map(|stack| stack.nb)
            .sum()
    };
    until(&mut app, 20 * 20, "the bot armed", |app| held(app) > 0);
    let stock = held(&app);
    // Ann on a platform of wool on the bot's half of the corridor, beyond its sword's reach
    let x = (feet(&app, bot).x.signum() * 8.0) as i32;
    {
        let wool = BlockId::from_name("orange_wool").unwrap();
        let mut world_map = app.world_mut().resource_mut::<ServerWorldMap>();
        for dx in -1..=1 {
            for dz in -1..=1 {
                let at = IVec3::new(x + dx, 64, dz);
                world_map
                    .chunks
                    .set_block(at, BlockData::new(wool, BlockDirection::Front));
            }
        }
        let ann = world_map.players.get_mut(&ANN).unwrap();
        ann.position = Vec3::new(x as f32 + 0.5, 65.0 + PLAYER_HEIGHT / 2.0, 0.5);
    }
    until(&mut app, 10 * 20, "a fireball thrown", |app| {
        held(app) < stock
    });
}

/// Classic: a foe who waits out on a bridge that joins the bot's base is shot at, then the end of
/// its bridge is broken, so that it cannot walk in.
#[test]
fn a_bot_of_the_pass_shoots_at_a_foe_on_a_bridge_and_cuts_it() {
    let content = content();
    let hub = hub();
    let mut app = game_server(
        "pass",
        content.path(),
        &hub,
        (IVec3::new(-2, 3, -1), IVec3::new(1, 5, 1)),
        Vec3::new(0.5, 93.0, 16.5),
    );
    fill_and_start(&mut app, "min", 1);
    let bot = bots(&app)[0];
    let arrow = ItemId::from_name("arrow").unwrap();
    let arrows = |app: &App| -> u32 {
        let slots = &map(app).players[&bot].inventory.inner;
        let held = slots.values().filter(|stack| stack.item_id == arrow);
        held.map(|stack| stack.nb).sum()
    };
    until(&mut app, 20 * 20, "the bot armed", |app| arrows(app) > 0);
    let stock = arrows(&app);
    // a bridge of Ann's from the middle to the bot's base, and her on it, whatever hits her
    let toward_bot = feet(&app, bot).x.signum() as i32;
    let wool = BlockId::from_name("orange_wool").unwrap();
    {
        let mut world_map = app.world_mut().resource_mut::<ServerWorldMap>();
        for u in 1..=11 {
            world_map.chunks.set_block(
                IVec3::new(toward_bot * u, 64, 2),
                BlockData::new(wool, BlockDirection::Front),
            );
        }
    }
    let end = IVec3::new(toward_bot * 11, 64, 2);
    let (mut shot, mut broken) = (false, false);
    for _ in 0..60 * 20 {
        {
            let mut world_map = app.world_mut().resource_mut::<ServerWorldMap>();
            let ann = world_map.players.get_mut(&ANN).unwrap();
            ann.position = Vec3::new(
                (toward_bot * 3) as f32 + 0.5,
                65.0 + PLAYER_HEIGHT / 2.0,
                2.5,
            );
            ann.health = 20;
        }
        ticks(&mut app, 1);
        shot |= arrows(&app) < stock;
        broken |= map(&app).chunks.get_block(end).is_none();
        if shot && broken {
            return;
        }
    }
    panic!("shot {shot}, cut {broken}");
}

#[test]
fn replica_alone_with_a_bot() {
    let content = content();
    let hub = hub();
    let mut app = game_server(
        "replica",
        content.path(),
        &hub,
        (IVec3::new(-1, 3, -1), IVec3::new(0, 4, 1)),
        Vec3::new(0.5, 65.0, 0.5),
    );
    fill_and_start(&mut app, "min", 1);
    // the bot copies the five models, Ann none
    until(&mut app, 900 * 20, "the results", |_| {
        !results(&hub).is_empty()
    });
    ann_lost(&hub);
    until(&mut app, 30 * 20, "the bot gone", |app| {
        bots(app).is_empty()
    });
}

#[test]
fn descent_alone_with_a_bot() {
    let content = content();
    let hub = hub();
    let mut app = game_server(
        "descent",
        content.path(),
        &hub,
        (IVec3::new(-1, 1, -2), IVec3::new(0, 6, 1)),
        Vec3::new(0.5, 97.0, 5.5),
    );
    fill_and_start(&mut app, "min", 1);
    let bot = bots(&app)[0];
    // the cordée goes down into the first hall: the bot goes for its mobs (Ann does nothing,
    // and once fallen stays so: the test has no client to bring her back)
    until(&mut app, 20 * 20, "the cordée in the hall", |app| {
        feet(app, ANN).y < 90.0
    });
    ticks(&mut app, 2);
    let start = feet(&app, bot);
    until(&mut app, 30 * 20, "the bot fighting", |app| {
        feet(app, bot).distance(start) > 3.0
    });
    // Ann leaves: the bots go with her, and the run ends
    {
        let mut world_map = app.world_mut().resource_mut::<ServerWorldMap>();
        world_map.players.remove(&ANN);
        world_map.mod_events.push(ModEvent::Left(ANN));
    }
    until(&mut app, 5 * 20, "the bot gone", |app| bots(app).is_empty());
}

/// A bot fallen in The Descent waits in the cairn, where it cannot move: another bot goes to
/// the brazier and brings it back, Ann doing nothing.
#[test]
fn a_bot_of_the_descent_brings_a_fallen_partner_back() {
    let content = content();
    let hub = hub();
    let mut app = game_server(
        "descent",
        content.path(),
        &hub,
        (IVec3::new(-1, 1, -2), IVec3::new(0, 6, 1)),
        Vec3::new(0.5, 97.0, 5.5),
    );
    fill_and_start(&mut app, "max", 3);
    let fallen = bots(&app)[0];
    until(&mut app, 20 * 20, "the cordée in the hall", |app| {
        feet(app, fallen).y < 90.0
    });
    ticks(&mut app, 20);
    app.world_mut()
        .resource_mut::<ServerWorldMap>()
        .players
        .get_mut(&fallen)
        .unwrap()
        .health = 0;
    ticks(&mut app, 2);
    until(&mut app, 20 * 20, "the bot in the cairn", |app| {
        map(app).players[&fallen].health > 0
    });
    ticks(&mut app, 5);
    let cairn = feet(&app, fallen);
    until(&mut app, 90 * 20, "the bot brought back", |app| {
        feet(app, fallen).distance(cairn) > 2.5
    });
    assert!(map(&app).players[&fallen].health > 0);
}

/// A race down The Pit: the bots slam through the glass and steer clear of the magma well
/// enough that one of them at least comes to the bottom, long before the ceiling.
#[test]
fn a_bot_of_the_pit_comes_to_the_bottom() {
    let content = content();
    let hub = hub();
    let mut app = game_server(
        "pit",
        content.path(),
        &hub,
        (IVec3::new(-1, -2, -1), IVec3::new(0, 11, 1)),
        Vec3::new(0.5, 182.0, 15.5),
    );
    fill_and_start(&mut app, "max", 7);
    let mut deepest = f32::MAX;
    // the floor of the bottom (`common::BOTTOM_Y`), and a round's longest (`ROUND_CAP_SECS`)
    until(&mut app, 170 * 20, "a bot at the bottom", |app| {
        bots(app).iter().any(|&bot| feet(app, bot).y < -14.0)
    });
    for bot in bots(&app) {
        deepest = deepest.min(feet(&app, bot).y);
    }
    assert!(deepest < feet(&app, ANN).y, "Ann did nothing");
}

/// The bots of The Room Without Up hit a foe who holds still, sooner or later: Ann is frozen,
/// her accessories taken.
#[test]
fn a_bot_of_the_room_without_up_freezes_a_still_foe() {
    let content = content();
    let hub = hub();
    let mut app = game_server(
        "weightless",
        content.path(),
        &hub,
        (IVec3::new(-3, 3, -3), IVec3::new(2, 8, 2)),
        Vec3::new(0.0, 65.0, 0.0),
    );
    // a duel: with more, a side may win before Ann is hit
    fill_and_start(&mut app, "min", 1);
    let armed = |app: &App| {
        let bow = ItemId::from_name("bow").unwrap();
        let inventory = &map(app).players[&ANN].inventory;
        inventory.inner.values().any(|stack| stack.item_id == bow)
    };
    until(&mut app, 30 * 20, "the match", armed);
    until(&mut app, 300 * 20, "Ann frozen", |app| !armed(app));
}

/// The bots of The Room Without Up fly from a post to another by their jetpack, and turn up on
/// all sides of the room: they do not stay where the match put them.
#[test]
fn the_bots_of_the_room_without_up_fly_all_over_it() {
    let content = content();
    let hub = hub();
    let mut app = game_server(
        "weightless",
        content.path(),
        &hub,
        (IVec3::new(-3, 3, -3), IVec3::new(2, 8, 2)),
        Vec3::new(0.0, 65.0, 0.0),
    );
    fill_and_start(&mut app, "min", 1);
    let bot = bots(&app)[0];
    // in the room, over the gallery it waited in
    until(&mut app, 30 * 20, "the match", |app| {
        feet(app, bot).y > 80.0
    });
    ticks(&mut app, 20);
    let start = feet(&app, bot);
    // where it rested, a second without going far, each well away from the others
    let mut posts = vec![start];
    for _ in 0..60 {
        let from = feet(&app, bot);
        ticks(&mut app, 20);
        let at = feet(&app, bot);
        if at.distance(from) < 1.0 && posts.iter().all(|post| post.distance(at) > 4.0) {
            posts.push(at);
        }
    }
    assert!(posts.len() > 3, "{posts:?}");
}

#[test]
fn bedwars_alone_with_a_bot() {
    let content = content();
    let hub = hub();
    let mut app = game_server(
        "bedwars",
        content.path(),
        &hub,
        (IVec3::new(-4, 3, -4), IVec3::new(3, 6, 3)),
        Vec3::new(0.5, 101.0, 0.5),
    );
    // on The Forge, whose saved map gives the cells of the bases
    assert!(command(&mut app, "option map forge").is_some());
    // one a team, so that the least the round waits for is Ann and one bot: a duel
    assert!(command(&mut app, "option team_size solo").is_some());
    let text = std::fs::read_to_string(pack_dir("bedwars").join("maps/forge.ron")).unwrap();
    let forge = server::SavedMap::parse(&text).unwrap();
    // the lowest corner of the map (`common::MAP_AT`)
    let mark = |name: &str| IVec3::new(-57, 48, -57) + forge.marks[name];
    fill_and_start(&mut app, "min", 1);
    let bot = bots(&app)[0];
    // a duel, the bases 0 and 1 face to face: each at the middle of its base
    until(&mut app, 20 * 20, "the bot at its base", |app| {
        feet(app, bot).y < 70.0
    });
    let bot_first = feet(&app, bot).x < 0.0;
    let (home, home_bed, away_bed) = if bot_first {
        (mark("spawn0"), mark("bed0"), mark("bed1"))
    } else {
        (mark("spawn1"), mark("bed1"), mark("bed0"))
    };
    let at = |app: &App, cell: IVec3| map(app).chunks.get_block(cell).map(|block| block.id);
    // it buys wool with the iron of its forge and covers its bed: a block over it
    until(&mut app, 90 * 20, "the bot's bed covered", |app| {
        at(app, home_bed + IVec3::Y).is_some()
    });
    assert!(feet(&app, bot).distance(home.as_vec3()) < 12.0);
    // then it bridges to the middle and on to Ann's base, and breaks her bed, Ann doing
    // nothing, long before the beds go at 9 minutes
    until(&mut app, 8 * 60 * 20, "Ann's bed broken", |app| {
        at(app, away_bed).is_none()
    });
    // and puts her out: the game over, the results go to the hub, without the bot
    until(&mut app, 6 * 60 * 20, "the results", |_| {
        !results(&hub).is_empty()
    });
    ann_lost(&hub);
    until(&mut app, 30 * 20, "the bot gone", |app| {
        bots(app).is_empty()
    });
}

/// A whole round of Bed Wars full of bots, Ann standing at her base: what its bots do, minute by
/// minute, how long any stands in place, and how long the mod's ticks take (as
/// [`skyblock_tick_times`]: the host's side in debug). What each team did (its plan, TNT,
/// fireballs, when its bed broke) is in the mod's log, shown too. Opt-in: `just build-mods
/// bedwars`, then `cargo test -p server --test it -- bots_pack::bedwars_round_measured --ignored
/// --nocapture`, with `BEDWARS_SIZE` (`solo`, `duo`, `trio`, `squad`) and `BEDWARS_MAP` (`forge`,
/// `orchard`, `glacier`), and `BEDWARS_SECS` to stop before the end of the round. `BEDWARS_SEED`
/// starts the round so many ticks later, which draws other plans; `BEDWARS_SKIP=<at>:<secs>` jumps
/// the clock ahead, to see the end of a round with everyone in it.
#[test]
#[ignore = "a measure of a whole round, a few minutes long"]
fn bedwars_round_measured() {
    let _ = bevy::log::tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .try_init();
    shared::perf::set_enabled(true);
    let choice = |name: &str, default: &str| std::env::var(name).unwrap_or(default.into());
    let (size, laid) = (
        choice("BEDWARS_SIZE", "duo"),
        choice("BEDWARS_MAP", "forge"),
    );
    let content = content();
    let hub = hub();
    let mut app = game_server(
        "bedwars",
        content.path(),
        &hub,
        (IVec3::new(-4, 3, -4), IVec3::new(3, 6, 3)),
        Vec3::new(0.5, 101.0, 0.5),
    );
    assert!(command(&mut app, &format!("option map {laid}")).is_some());
    assert!(command(&mut app, &format!("option team_size {size}")).is_some());
    assert_eq!(command(&mut app, "seats max"), Some(String::new()));
    let playing = |app: &App| map(app).players[&ANN].game_mode == GameMode::Survival;
    let later: u64 = choice("BEDWARS_SEED", "0").parse().unwrap();
    ticks(&mut app, 5 * 20 + later);
    if !playing(&app) {
        let _ = command(&mut app, "start");
    }
    until(&mut app, 60 * 20, "the go", playing);
    server::perf::take_mod_times();
    let text = std::fs::read_to_string(pack_dir("bedwars").join(format!("maps/{laid}.ron")));
    let saved = server::SavedMap::parse(&text.unwrap()).unwrap();
    // the beds standing, by their base; the lowest corner of the map is `common::MAP_AT`
    let bed = |app: &App, t: usize| {
        let at = IVec3::new(-57, 48, -57) + saved.marks[&format!("bed{t}")];
        map(app).chunks.get_block(at).is_some()
    };
    let mut beds: Vec<usize> = (0..8).filter(|&t| bed(&app, t)).collect();
    let mut broken: Vec<(usize, u64)> = Vec::new();
    let mut per_tick: Vec<f32> = Vec::new();
    // where each bot last moved from, and since when
    let mut still: std::collections::BTreeMap<u64, (Vec3, u64)> = Default::default();
    let mut stops: Vec<(u64, u64, Vec3, String)> = Vec::new();
    let most: u64 = choice("BEDWARS_SECS", "840").parse().unwrap();
    let skip = std::env::var("BEDWARS_SKIP").ok().map(|skip| {
        let (at, secs) = skip.split_once(':').expect("<at>:<secs>");
        (at.parse::<u64>().unwrap() * 20, secs.to_string())
    });
    for tick in 0..most * 20 {
        if !results(&hub).is_empty() {
            break;
        }
        if let Some((_, secs)) = skip.as_ref().filter(|(at, _)| *at == tick) {
            command(&mut app, &format!("bedwars skip {secs}")).expect("the clock jumped");
        }
        ticks(&mut app, 1);
        per_tick.push(
            server::perf::take_mod_times()
                .iter()
                .map(|t| t.1.total_ms)
                .sum(),
        );
        beds.retain(|&t| {
            let stands = bed(&app, t);
            if !stands {
                broken.push((t, tick / 20));
            }
            stands
        });
        let world = map(&app);
        for bot in world.bots.ids() {
            let Some(player) = world.players.get(&bot) else {
                continue;
            };
            let fights = player.game_mode == GameMode::Survival;
            let (from, since) = *still.entry(bot).or_insert((player.position, tick));
            if !fights || from.distance(player.position) > 1.0 {
                if tick - since > 10 * 20 && fights {
                    stops.push((since / 20, (tick - since) / 20, from, player.name.clone()));
                }
                still.insert(bot, (player.position, tick));
            }
        }
        if std::env::var_os("BEDWARS_TRACE").is_some() && tick.is_multiple_of(100) {
            for bot in world.bots.ids() {
                let player = &world.players[&bot];
                let orders = world.bots.get(bot).map(|b| {
                    let o = &b.orders;
                    (o.goal, o.place, o.mine, o.attack, o.use_item)
                });
                eprintln!(
                    "{} {} {:.1} {orders:?}",
                    tick / 20,
                    player.name,
                    player.position
                );
            }
        }
    }
    let mut sorted = per_tick.clone();
    sorted.sort_by(f32::total_cmp);
    let at = |q: f32| sorted[((sorted.len() - 1) as f32 * q) as usize];
    eprintln!(
        "bed wars {size} on {laid}: {} s; mod ticks avg {:.2} ms, p99 {:.2}, max {:.2}",
        per_tick.len() / 20,
        per_tick.iter().sum::<f32>() / per_tick.len() as f32,
        at(0.99),
        at(1.0)
    );
    eprintln!("  beds gone (base, second): {broken:?}");
    eprintln!("  {} stops over 10 s:", stops.len());
    for (since, secs, at, name) in &stops {
        eprintln!("    at {since} s, {secs} s, {at:.1}, {name}");
    }
    shared::perf::set_enabled(false);
}

/// Ann's hand: her camera toward `at`, the keys `keys` down, the slot `slot` of her hotbar.
fn ann_does(
    app: &App,
    mut input: PlayerFrameInput,
    at: Vec3,
    slot: u32,
    keys: &[NetworkAction],
) -> PlayerFrameInput {
    let eyes = map(app).players[&ANN].standing_eyes();
    input.camera.translation = eyes;
    input.camera.look_at(at, Vec3::Y);
    input.hotbar_slot = slot;
    input.inputs = keys.iter().cloned().collect();
    input
}

/// A person who plays beside a bot of her team: she lays blocks, covers the bed, walks about her
/// base and stands at the forge. The bot takes none of her blocks out, lays none on her, shuts
/// her in nowhere and leaves her a share of the forge; and nobody breaks her bed meanwhile.
#[test]
fn a_bot_of_bed_wars_leaves_its_teammate_her_blocks_her_way_and_her_share() {
    let content = content();
    let hub = hub();
    let mut app = game_server(
        "bedwars",
        content.path(),
        &hub,
        (IVec3::new(-4, 3, -4), IVec3::new(3, 6, 3)),
        Vec3::new(0.5, 101.0, 0.5),
    );
    for option in ["map forge", "team_size duo", "difficulty relaxed"] {
        assert!(command(&mut app, &format!("option {option}")).is_some());
    }
    assert_eq!(command(&mut app, "seats max"), Some(String::new()));
    let playing = |app: &App| map(app).players[&ANN].game_mode == GameMode::Survival;
    ticks(&mut app, 5 * 20);
    if !playing(&app) {
        let _ = command(&mut app, "start");
    }
    until(&mut app, 60 * 20, "the go", playing);
    let text = std::fs::read_to_string(pack_dir("bedwars").join("maps/forge.ron")).unwrap();
    let saved = server::SavedMap::parse(&text).unwrap();
    let mark = |name: &str, t: usize| IVec3::new(-57, 48, -57) + saved.marks[&format!("{name}{t}")];
    let here = feet(&app, ANN);
    let t = (0..8)
        .min_by_key(|&t| mark("spawn", t).as_vec3().distance_squared(here) as i32)
        .unwrap();
    let (spawn, bed, forge) = (mark("spawn", t), mark("bed", t), mark("forge", t));
    let at_base = |at: Vec3| at.distance(spawn.as_vec3()) < 9.0;
    let mate = bots(&app)
        .into_iter()
        .find(|&bot| at_base(feet(&app, bot)))
        .expect("a bot of her team");
    let (ahead, stone) = (
        (spawn - bed).signum(),
        ItemId::from_name("cobblestone").unwrap(),
    );
    let aside = IVec3::new(ahead.z, 0, ahead.x);

    // something to lay, as she would have bought it
    let slot = {
        let mut world_map = app.world_mut().resource_mut::<ServerWorldMap>();
        let ann = world_map.players.get_mut(&ANN).unwrap();
        let left = ann
            .inventory
            .add_item_to_inventory(shared::world::ItemStack {
                item_id: stone,
                item_type: stone.get_default_type(),
                nb: 16,
            });
        assert_eq!(left, 0);
        let held = ann.inventory.inner.iter();
        let slot = held
            .filter(|(_, stack)| stack.item_id == stone)
            .map(|s| *s.0);
        slot.min().unwrap()
    };
    let laid_there = |app: &App, cell: IVec3| map(app).chunks.get_block(cell).is_some();
    // what must hold at every tick, whatever she does
    let check = |app: &App, hers: &[IVec3]| {
        let orders = &map(app).bots.get(mate).unwrap().orders;
        for cell in hers {
            assert!(laid_there(app, *cell), "her block at {cell} is gone");
            assert_ne!(orders.mine, Some(*cell), "it takes her block out");
        }
        let body = feet(app, ANN);
        if let Some(cell) = orders.place {
            let gap = cell.as_vec3() + Vec3::new(0.5, 0.0, 0.5) - body;
            let on_her = gap.x.abs() < 0.8 && gap.z.abs() < 0.8 && (-0.9..1.8).contains(&gap.y);
            assert!(!on_her, "it lays {cell} on her, at {body}");
        }
    };

    // she lays a low wall before her base, and covers her bed
    let wall = (-1..=1).map(|k| spawn + ahead * 3 + aside * k);
    let mut hers: Vec<IVec3> = Vec::new();
    for cell in wall.chain([bed + IVec3::Y]) {
        for tick in 0..60 {
            if laid_there(&app, cell) {
                break;
            }
            // on the top of what is under it, sneaking: a bed is not used
            let on =
                cell.as_vec3() + Vec3::new(0.5, if cell.y > spawn.y { -0.45 } else { 0.0 }, 0.5);
            ticks_as(&mut app, 1, |app, input| {
                let mut keys = vec![NetworkAction::SneakOrFlyDown];
                if tick % 6 == 5 {
                    keys.push(NetworkAction::RightClick);
                }
                ann_does(app, input, on, slot, &keys)
            });
            check(&app, &hers);
        }
        if laid_there(&app, cell) {
            hers.push(cell);
        }
    }
    assert!(hers.len() >= 3, "she laid {hers:?}");

    // she walks about her base, striking the air: nothing holds her back
    let stops = [
        forge.as_vec3() + Vec3::new(0.5, 0.0, 0.5),
        (spawn + ahead * 2).as_vec3() + Vec3::new(0.5, 0.0, 0.5),
    ];
    let walk = |app: &mut App, to: Vec3| {
        for tick in 0..8 * 20 {
            let from = feet(app, ANN);
            if Vec3::new(from.x - to.x, 0.0, from.z - to.z).length() < 0.8 {
                return;
            }
            // round the bed, which stands between the two
            let past = aside.as_vec3() * 3.0;
            let along = (from - bed.as_vec3()).dot(ahead.as_vec3());
            let off = (from - spawn.as_vec3()).dot(aside.as_vec3());
            let goal = (to - bed.as_vec3()).dot(ahead.as_vec3());
            let crosses = (along + 0.5) * (goal + 0.5) < 0.0 || along.abs() < 2.5;
            let to = match (crosses, off < 2.3) {
                (true, true) => from + aside.as_vec3() * 2.0,
                (true, false) => to + past,
                _ => to,
            };
            ticks_as(app, 1, |app, input| {
                let mut keys = vec![NetworkAction::MoveForward];
                if tick % 10 == 0 {
                    keys.push(NetworkAction::LeftClick);
                }
                let eyes = map(app).players[&ANN].standing_eyes();
                ann_does(app, input, Vec3::new(to.x, eyes.y, to.z), slot, &keys)
            });
            check(app, &hers);
        }
        panic!("Ann is held at {} on her way to {to}", feet(app, ANN));
    };
    for _ in 0..4 {
        for to in stops {
            walk(&mut app, to);
        }
    }
    // and waits at the forge, the bot about: part of what falls there is hers
    walk(&mut app, stops[0]);
    let iron = ItemId::from_name("iron_ingot").unwrap();
    let had = |app: &App| -> u32 {
        let held = map(app).players[&ANN].inventory.inner.values();
        held.filter(|stack| stack.item_id == iron)
            .map(|s| s.nb)
            .sum()
    };
    let before = had(&app);
    for _ in 0..30 * 20 {
        ticks(&mut app, 1);
        check(&app, &hers);
    }
    let took = had(&app) - before;
    // an iron falls a second at the least
    assert!(took >= 30 / 4, "she took {took} iron in 30 s");
    assert!(laid_there(&app, bed), "her bed is broken already");
}

#[test]
fn skyblock_alone_with_a_bot() {
    let content = content();
    let hub = hub();
    let mut app = game_server(
        "skyblock",
        content.path(),
        &hub,
        (IVec3::new(-5, 2, -5), IVec3::new(4, 5, 4)),
        Vec3::new(0.5, 65.0, 0.5),
    );
    // a short round, an island each: Ann's east, the bot's west
    assert!(command(&mut app, "option length short").is_some());
    fill_and_start(&mut app, "min", 1);
    let bot = bots(&app)[0];
    until(&mut app, 20 * 20, "the go", |app| {
        map(app).players[&bot].game_mode == GameMode::Survival
    });
    assert!(feet(&app, bot).x < -40.0, "{}", feet(&app, bot));
    let block = |name: &str| shared::world::BlockId::from_name(name).unwrap();
    // the blocks the bot laid on the top level of its island, around it
    let laid = |app: &App| {
        let fillers = ["cobblestone", "dirt", "stone"].map(block);
        let mut n = 0;
        for x in -64..=-40 {
            for z in -12..=12 {
                let at = map(app)
                    .chunks
                    .get_block(IVec3::new(x, 64, z))
                    .map(|b| b.id);
                n += usize::from(at.is_some_and(|at| fillers.contains(&at)));
            }
        }
        n
    };
    // what of it the island holds as saved
    let saved = laid(&app);
    // it mines its generator, picks up its stone and widens its island with it
    until(&mut app, 5 * 60 * 20, "the bot's island widened", |app| {
        let now = app.world().resource::<server::ServerTime>().0;
        if std::env::var_os("BOTS_TRACE").is_some() && now.is_multiple_of(200) {
            let inventory = &map(app).players[&bot].inventory;
            let held: Vec<String> = inventory
                .inner
                .values()
                .map(|stack| format!("{:?}x{}", stack.item_id, stack.nb))
                .collect();
            eprintln!("{now} laid {} held {held:?}", laid(app));
        }
        laid(app) >= saved + 8
    });
    // and goes on widening it within the round: no need to play the round to its end
    until(&mut app, 5 * 60 * 20, "16 blocks laid", |app| {
        laid(app) >= saved + 16
    });
    // Ann leaves: the bot goes with her
    {
        let mut world_map = app.world_mut().resource_mut::<ServerWorldMap>();
        world_map.players.remove(&ANN);
        world_map.mod_events.push(ModEvent::Left(ANN));
    }
    until(&mut app, 30 * 20, "the bot gone", |app| {
        bots(app).is_empty()
    });
}

/// A farmer of Skyblock tills its field, sows it (its button comes up between the hoe and the
/// seed, which nothing lays otherwise), reaps it once ripe and sells the crop for coins. With an
/// island for each bot, some of them farm.
#[test]
fn a_farmer_of_skyblock_sows_reaps_and_sells() {
    let content = content();
    let hub = hub();
    let mut app = game_server(
        "skyblock",
        content.path(),
        &hub,
        (IVec3::new(-5, 2, -5), IVec3::new(4, 5, 4)),
        Vec3::new(0.5, 65.0, 0.5),
    );
    let playing = |app: &App| map(app).players[&ANN].game_mode == GameMode::Survival;
    assert_eq!(command(&mut app, "seats max"), Some(String::new()));
    until(&mut app, 60 * 20, "the habitants", |app| {
        bots(app).len() >= 6 || playing(app)
    });
    if !playing(&app) {
        let _ = command(&mut app, "start");
    }
    until(&mut app, 60 * 20, "the go", playing);
    // the plots of the top level a crop stands on
    let crops = |app: &App| -> Vec<(IVec3, BlockId)> {
        let chunks = &map(app).chunks;
        (-80..80)
            .flat_map(|x| (-80..80).map(move |z| IVec3::new(x, 65, z)))
            .filter(|&at| {
                let soil = chunks.get_block(at - IVec3::Y);
                soil.is_some_and(|b| b.id == BlockId::TilledSoil)
            })
            .filter_map(|at| Some((at, chunks.get_block(at)?.id)))
            .collect()
    };
    let saved = crops(&app).len();
    until(&mut app, 8 * 60 * 20, "a plot sown by a bot", |app| {
        let now = app.world().resource::<server::ServerTime>().0;
        now.is_multiple_of(20) && crops(app).len() > saved
    });
    // a ripe crop taken, then a crop gone from the hands of a bot as coins come: a sale
    let ripe = [
        BlockId::RipeRye,
        BlockId::RipeCarrots,
        BlockId::RipePotatoes,
    ];
    let purse = |app: &App, bot: u64| {
        let count = |name: &str| -> u32 {
            let id = ItemId::from_name(name).unwrap();
            let stacks = map(app).players[&bot].inventory.inner.values();
            stacks.filter(|s| s.item_id == id).map(|s| s.nb).sum()
        };
        let grown = ["rye", "carrot", "potato"].map(count).iter().sum::<u32>();
        (grown, count("sky_coin"))
    };
    let mut stood: Vec<IVec3> = Vec::new();
    let mut held: std::collections::BTreeMap<u64, (u32, u32)> = Default::default();
    let mut reaped = false;
    for tick in 0..10 * 60 * 20 {
        ticks(&mut app, 1);
        if !reaped && tick % 20 == 0 {
            let crops = crops(&app);
            let ripe_at = |at: IVec3| crops.iter().any(|&(c, id)| c == at && ripe.contains(&id));
            reaped = stood.iter().any(|&at| !ripe_at(at));
            stood = crops
                .iter()
                .map(|c| c.0)
                .filter(|&at| ripe_at(at))
                .collect();
        }
        for bot in bots(&app) {
            let (grown, coins) = purse(&app, bot);
            let before = held.insert(bot, (grown, coins)).unwrap_or((grown, coins));
            if reaped && grown < before.0 && coins > before.1 {
                return;
            }
        }
    }
    panic!("no crop sold (reaped: {reaped})");
}

/// How long Skyblock's calls take in each tick of a round of its eight islands, seven of them
/// the bots': the average, the worst ticks, minute by minute. The server of a test is built in
/// debug, so the host's side of each call (the reads and writes of the world) is slower than on a
/// release server; the mod's own code is its release wasm, as in production. Opt-in:
/// `just build-mods skyblock`, then `cargo test -p server --test it --
/// bots_pack::skyblock_tick_times --ignored --nocapture` (`SKYBLOCK_LOG=1` shows the mod's log).
/// The habitants come one at a time, and the round may start before the last: the first line
/// says how many islands it played.
#[test]
#[ignore]
fn skyblock_tick_times() {
    if std::env::var_os("SKYBLOCK_LOG").is_some() {
        let _ = bevy::log::tracing_subscriber::fmt()
            .with_writer(std::io::stderr)
            .try_init();
    }
    shared::perf::set_enabled(true);
    let content = content();
    let hub = hub();
    let mut app = game_server(
        "skyblock",
        content.path(),
        &hub,
        (IVec3::new(-5, 2, -5), IVec3::new(4, 5, 4)),
        Vec3::new(0.5, 65.0, 0.5),
    );
    let length = std::env::var("SKYBLOCK_LENGTH").unwrap_or_else(|_| "short".into());
    assert!(command(&mut app, &format!("option length {length}")).is_some());
    // an island for each habitant: the round starts by itself once they fill most of them
    let playing = |app: &App| map(app).players[&ANN].game_mode == GameMode::Survival;
    assert_eq!(command(&mut app, "seats max"), Some(String::new()));
    until(&mut app, 60 * 20, "the habitants", |app| {
        bots(app).len() >= 6 || playing(app)
    });
    if !playing(&app) {
        let _ = command(&mut app, "start");
    }
    until(&mut app, 60 * 20, "the go", playing);
    let islanders = map(&app)
        .players
        .values()
        .filter(|p| p.game_mode == GameMode::Survival)
        .count();
    server::perf::take_mod_times();
    let mut per_tick: Vec<f32> = Vec::new();
    let mut hooks: Vec<(String, f32, f32, u32)> = Vec::new();
    for _ in 0..25 * 60 * 20 {
        if !results(&hub).is_empty() {
            break;
        }
        ticks(&mut app, 1);
        let mut used = 0.0;
        for (hook, sum) in server::perf::take_mod_times() {
            used += sum.total_ms;
            match hooks.iter_mut().find(|h| h.0 == hook) {
                Some(h) => {
                    h.1 += sum.total_ms;
                    h.2 = h.2.max(sum.max_ms);
                    h.3 += sum.runs;
                }
                None => hooks.push((hook, sum.total_ms, sum.max_ms, sum.runs)),
            }
        }
        per_tick.push(used);
    }
    let stats = |ticks: &[f32]| {
        let mut sorted = ticks.to_vec();
        sorted.sort_by(f32::total_cmp);
        let at = |q: f32| sorted[((sorted.len() - 1) as f32 * q) as usize];
        format!(
            "avg {:.2} ms, p50 {:.2}, p99 {:.2}, max {:.2}, over 5 ms {}, over 20 ms {}",
            ticks.iter().sum::<f32>() / ticks.len() as f32,
            at(0.5),
            at(0.99),
            at(1.0),
            ticks.iter().filter(|&&t| t > 5.0).count(),
            ticks.iter().filter(|&&t| t > 20.0).count(),
        )
    };
    eprintln!(
        "skyblock, {islanders} islands, {} ticks: {}",
        per_tick.len(),
        stats(&per_tick)
    );
    for (minute, ticks) in per_tick.chunks(60 * 20).enumerate() {
        eprintln!("  minute {minute}: {}", stats(ticks));
    }
    let mut worst: Vec<(usize, f32)> = per_tick.iter().copied().enumerate().collect();
    worst.sort_by(|a, b| b.1.total_cmp(&a.1));
    eprintln!(
        "  worst ticks (tick of the round, ms): {:?}",
        &worst[..10.min(worst.len())]
    );
    for (hook, total, max, runs) in hooks {
        eprintln!("  {hook}: {runs} calls, {total:.0} ms in all, max {max:.2} ms");
    }
    shared::perf::set_enabled(false);
}
