//! The kinds of mobs a pack defines, through the probe pack (`fixtures/packs/probe`): its file
//! defines `probe_moth`, and `/probe spawn` makes one appear where the caller stands. The
//! client is sent the mob as of a pack kind, which the content it was sent names. The probe's
//! `think` sends each moth to the top of the nearest `probe_block`, and the engine flies it
//! there.

use std::thread;
use std::time::{Duration, Instant};

use bevy::math::Vec3;
use server::mods::{ModLimits, Mods, THINK_INTERVAL};
use server::ServerWorldMap;
use shared::content::{install, Content};
use shared::messages::ServerToClientMessage;
use shared::{GameFolderPaths, GameServerConfig, ModSource};

use crate::pack_harness::{probe_folder, serve, solo_config, TestClient, WAIT_TIMEOUT};

impl TestClient {
    /// Takes the updates of mobs of pack kinds out of the inbox: the positions they gave.
    fn take_moth_positions(&mut self) -> Vec<Vec3> {
        let mut positions = Vec::new();
        self.inbox.retain(|m| match m {
            ServerToClientMessage::MobUpdate(update) if update.mob.kind.is_scripted() => {
                positions.push(update.mob.position);
                false
            }
            _ => true,
        });
        positions
    }

    /// Pumps for `time`, then returns the positions of the moth sent meanwhile.
    fn moth_positions_for(&mut self, time: Duration) -> Vec<Vec3> {
        let start = Instant::now();
        let mut positions = self.take_moth_positions();
        while start.elapsed() < time {
            self.pump();
            positions.extend(self.take_moth_positions());
        }
        positions
    }

    /// The calls of the probe's `think` so far, and the server's tick.
    fn thinks(&mut self) -> (u32, u64) {
        let answer = self.ask("/probe thinks");
        let mut words = answer.split(' ').map(|word| word.parse::<u64>().unwrap());
        (words.next().unwrap() as u32, words.next().unwrap())
    }

    /// Clears a box of air from the block of the player 8 blocks toward +x, puts a
    /// `probe_block` in it 6 blocks away and a block up, and returns the centre of that block.
    fn place_probe_block(&mut self) -> Vec3 {
        let at: Vec<i32> = self
            .ask("/probe where")
            .split(' ')
            .map(|word| word.parse().unwrap())
            .collect();
        assert_eq!(self.ask("/probe fill 0 0 -2 8 4 2 air"), "ok");
        let (x, y, z) = (at[0] + 6, at[1] + 1, at[2]);
        assert_eq!(
            self.ask(&format!("/probe set {x} {y} {z} probe_block")),
            "ok"
        );
        Vec3::new(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5)
    }
}

/// Starts a solo server of `paths`, which reads its content files and runs its packs' mods.
fn start_server(paths: &GameFolderPaths) -> (std::net::SocketAddr, thread::JoinHandle<()>) {
    let config = GameServerConfig {
        mods: ModSource::Packs,
        ..solo_config("moths")
    };
    serve(paths, config)
}

#[test]
fn a_mob_a_mod_spawns_reaches_the_client_as_of_its_pack_kind() {
    let (_tmp, paths) = probe_folder();
    let (addr, server) = start_server(&paths);
    let (mut client, content) = TestClient::join_with_content(addr, "prober");
    let moth = content
        .mob_named("probe_moth")
        .expect("the content sent names the pack's kind");
    assert!(moth.is_scripted());
    client.land();

    assert_eq!(client.ask("/probe spawn"), "ok");

    let kind = client.wait_for("the moth", |m| match m {
        ServerToClientMessage::MobUpdate(update) if update.mob.kind.is_scripted() => {
            Some(update.mob.kind)
        }
        _ => None,
    });
    assert_eq!(kind, moth);
    assert_eq!(content.mob_names[kind.index()], "probe_moth");
    assert!(content.mob(kind).flies);
    client.exit(server);
}

/// A mod tames a mob of its pack for a player (`mobs::tame`), which then is its owner
/// (`mobs::owner`), sent to the client; the probe moth, a flying mount (`mount: true`), then
/// seats its owner (`mobs::ride`). Untamed, it has no owner and seats no one; a wild mob seats
/// no one either. `players::held` reads the main hand.
#[test]
fn a_mod_tames_a_mob_of_its_pack_which_its_owner_then_rides() {
    let (_tmp, paths) = probe_folder();
    let (addr, server) = start_server(&paths);
    let mut client = TestClient::join(addr, "tamer");
    client.land();
    assert_eq!(client.ask("/probe tame"), "no moth");
    assert_eq!(client.ask("/probe held"), "none");
    assert_eq!(client.ask("/probe spawn"), "ok");
    assert_eq!(client.ask("/probe owner"), "none");
    assert_eq!(
        client.ask("/probe ride"),
        "false",
        "a wild moth seats no one"
    );
    assert_eq!(client.ask("/probe tame"), "true");
    assert_eq!(client.ask("/probe owner"), "tamer");
    client.wait_for("the tamed moth", |m| match m {
        ServerToClientMessage::MobUpdate(update)
            if update.mob.kind.is_scripted() && update.mob.owner.as_deref() == Some("tamer") =>
        {
            Some(())
        }
        _ => None,
    });
    assert_eq!(client.ask("/probe ride"), "true");
    assert_eq!(client.ask("/probe untame"), "true");
    assert_eq!(client.ask("/probe owner"), "none");
    client.exit(server);
}

#[test]
fn the_mod_thinks_five_times_a_second_and_the_engine_moves_the_mob() {
    let (_tmp, paths) = probe_folder();
    let (addr, server) = start_server(&paths);
    let mut client = TestClient::join(addr, "prober");
    client.land();
    let block = client.place_probe_block();

    assert_eq!(client.ask("/probe spawn"), "ok");

    let start = Instant::now();
    let mut nearest = f32::MAX;
    while nearest > 1.5 {
        assert!(
            start.elapsed() < WAIT_TIMEOUT,
            "the moth came no nearer than {nearest} to {block}"
        );
        client.pump();
        for at in client.take_moth_positions() {
            nearest = nearest.min(at.distance(block));
        }
    }

    // 40 ticks, 2 seconds: 10 calls, give or take those of the edges
    let (calls, tick) = client.thinks();
    let (later_calls, later) = loop {
        let (later_calls, later) = client.thinks();
        if later >= tick + 40 {
            break (later_calls, later);
        }
    };
    let made = later_calls - calls;
    assert!(
        (8..=12).contains(&made),
        "{made} calls in {} ticks",
        later - tick
    );
    client.exit(server);
}

#[test]
fn the_mobs_of_a_disabled_pack_stand() {
    let (_tmp, paths) = probe_folder();
    let (addr, server) = start_server(&paths);
    let mut client = TestClient::join(addr, "prober");
    client.land();
    let block = client.place_probe_block();
    assert_eq!(client.ask("/probe spawn"), "ok");
    client.chat("/probe panic");
    client.answer("Mod probe disabled: ");

    // within a think, it was told to stand
    let positions = client.moth_positions_for(Duration::from_millis(500));
    let mut settled = *positions.last().expect("the moth was sent");
    let later = client.moth_positions_for(Duration::from_millis(1500));
    if let Some(&last) = later.last() {
        assert!(last.distance(settled) < 0.01, "{settled} then {last}");
        settled = last;
    }
    assert!(settled.distance(block) > 3.0, "it flew on to {settled}");
    client.exit(server);
}

/// What `think` costs, the call into the mod and back, for 1, 100 and 1000 moths of one kind:
/// the probe told to keep what each does (`/probe quiet`), so that nothing else is measured.
/// `cargo test --release -p server --test it -- --ignored --nocapture mods_mobs::think_costs`.
#[test]
#[ignore]
fn think_costs() {
    let (_tmp, paths) = probe_folder();
    let content = paths.assets_folder_path.join("content");
    let (loaded, ..) = Content::load_packs(&content.join("rustcraft"), None).unwrap();
    let moth = loaded.mob_named("probe_moth").unwrap();
    install(loaded);
    let unbounded = ModLimits {
        tick_ms: 1_000_000,
        ..Default::default()
    };
    let mut mods = Mods::start(Some(&content), unbounded);
    let mut world_map = ServerWorldMap {
        chunks: shared::world::ChunkMap::with_loaded_region(
            bevy::math::IVec3::splat(-16),
            bevy::math::IVec3::splat(47),
        ),
        ..Default::default()
    };
    assert_eq!(
        mods.run_command("probe quiet", 1, &mut world_map)
            .as_deref(),
        Some("ok")
    );
    let mut now = 0;
    for count in [1u128, 100, 1000] {
        world_map.mobs = (0..count)
            .map(|i| {
                let at = Vec3::new(
                    (i % 32) as f32,
                    8.0 + (i / 32 % 32) as f32,
                    (i / 1024) as f32,
                );
                (i, shared::world::ServerMob::new(moth, at))
            })
            .collect();
        let calls = 200;
        let start = Instant::now();
        for _ in 0..calls {
            mods.think(now, &mut world_map);
            now += THINK_INTERVAL;
        }
        let each = start.elapsed() / calls;
        println!("think for {count} moths: {each:?} a call");
    }
    assert!(!mods.is_disabled("probe"));
}
