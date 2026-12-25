//! The Room Without Up (`games/weightless/`), the network pack as a server of the official
//! network runs it (`--network-pack weightless --ephemeral --world-type void`): its worldgen lays
//! the cube room over the void and declares the weightless zone that holds it, and its gameplay
//! plays a match of two with a hub of the tests. The players move as the simulation moves them
//! from the place the game put them, and take their hits as the simulation would have dealt
//! them. Its mods are built by `just build-mods weightless`.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::Instant;

use bevy::math::Vec3;
use server::mods::{testing, Mods};
use server::{PendingTransfers, ServerWorldMap};
use shared::gravity::Gravity;
use shared::messages::{NetworkAction, PlayerFrameInput};
use shared::players::accessories::accessory_slots;
use shared::players::constants::DRIFT_WEIGHT;
use shared::players::game_mode::DamageSource;
use shared::players::movement::simulate_player_movement;
use shared::players::Player;
use shared::world::crystals::select_pull;
use shared::world::sky_wells::zones_of;
use shared::world::ItemId;

use crate::pack_harness::network::*;

const SEED: u32 = 7;
/// The room's inner cells, `-HALF..HALF` on x and z (`common::HALF`), and its height.
const HALF: f32 = 20.0;
const INNER: std::ops::RangeInclusive<f32> = 81.0..=121.0;

/// An input of `actions`, the camera as the player's.
fn input(player: &Player, actions: &[NetworkAction]) -> PlayerFrameInput {
    PlayerFrameInput {
        delta_ms: 16,
        inputs: actions.iter().cloned().collect(),
        camera: player.camera_transform,
        ..Default::default()
    }
}

/// Whether `at` is inside the room, out of its walls.
fn in_room(at: Vec3) -> bool {
    at.x.abs() < HALF && at.z.abs() < HALF && INNER.contains(&at.y)
}

/// A server of The Room Without Up reporting to `hub`, with the chunks of its room and its zone,
/// and `players` come.
struct Game {
    mods: Mods,
    world_map: ServerWorldMap,
    now: u64,
    /// The windows of the replays sent.
    replays: BTreeSet<(u64, u64)>,
}

impl Game {
    fn start(content: &Path, hub: &testing::FakeHub, players: &[(u64, &str)]) -> Self {
        let mut mods = start_mods(content, hub, "weightless", SEED);
        let generator = generator(&mut mods, SEED);
        // the room and the gallery, and a chunk round them: a body held to a wall needs the
        // chunk beyond it loaded
        let mut world_map = world_of(&generator, [-3, 3, -3], [2, 8, 2]);
        // the zones the pack declared, as the server sets them at load
        world_map.chunks.set_zones(zones_of(&mods.sky_wells()));
        come(&mut mods, &mut world_map, players);
        Game {
            mods,
            world_map,
            now: 0,
            replays: BTreeSet::new(),
        }
    }

    fn tick(&mut self, ticks: u64) {
        for _ in 0..ticks {
            mods_tick(&mut self.mods, &mut self.world_map, &mut self.now);
            let views = self.mods.take_replays().into_iter();
            let windows = views.filter_map(|(_, view)| view.map(|view| (view.from, view.to)));
            self.replays.extend(windows);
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

    /// Everyone says it is ready: the match starts 3 s later, after the intro of 5.
    fn ready(&mut self, players: &[u64]) {
        for &id in players {
            let answer = self.mods.run_command("start", id, &mut self.world_map);
            assert_eq!(answer.as_deref(), Some(""), "everyone was told");
        }
        self.until("the match", 10 * 20, |game| {
            players.iter().all(|id| game.count(*id, item("bow")) > 0)
        });
        assert!(self.mods.take_notices().is_empty(), "the game runs");
    }

    fn player(&self, id: u64) -> &Player {
        &self.world_map.players[&id]
    }

    /// How many of `item` `player` has, out of its accessory slots.
    fn count(&self, player: u64, item: ItemId) -> u32 {
        self.player(player)
            .inventory
            .inner
            .iter()
            .filter(|(slot, stack)| !accessory_slots().contains(*slot) && stack.item_id == item)
            .map(|(_, stack)| stack.nb)
            .sum()
    }

    /// The accessories `player` wears.
    fn worn(&self, player: u64) -> Vec<ItemId> {
        let inventory = &self.player(player).inventory;
        accessory_slots()
            .filter_map(|slot| inventory.inner.get(&slot).map(|stack| stack.item_id))
            .collect()
    }

    /// What the world weighs on `player` where it is (`select_pull`): 0 in the zone, 1 in the
    /// world.
    fn weight(&self, player: u64) -> f32 {
        let player = self.player(player);
        select_pull(&self.world_map.chunks, player.position, player.gravity).weight
    }

    /// `striker` hits `player` for `amount`, as a blow or an arrow of the simulation would have:
    /// the next tick sees it.
    fn hit(&mut self, striker: u64, player: u64, amount: u32) {
        let target = self.world_map.players.get_mut(&player).unwrap();
        target.invulnerable_ticks = 0;
        assert!(target.hurt(amount, DamageSource::Player(striker)));
        self.tick(1);
    }

    /// The results the hub got, once: each player's account, placement, win and score.
    fn results(&mut self, hub: &testing::FakeHub) -> Vec<Standing> {
        let mut transfers = PendingTransfers::with_tokens();
        let start = Instant::now();
        while hub.requests("POST /v1/network/results").is_empty() {
            self.tick(1);
            self.mods
                .network_answers(&mut self.world_map, &mut transfers);
            assert!(start.elapsed() < WAIT_TIMEOUT, "the match ends");
        }
        results_of(hub).iter().map(standing).collect()
    }
}

#[test]
fn a_player_starts_weightless_in_the_room_held_to_its_wall_with_the_kit() {
    let content = content();
    let hub = hub();
    let mut game = Game::start(content.path(), &hub, &[(1, "ann"), (2, "bob")]);

    // Waiting in the gallery under the room, out of the zone: the world's weight
    for id in 1..=2 {
        assert!(!in_room(game.player(id).position), "{id} waits outside");
        assert_eq!(game.weight(id), 1.0, "{id} waits");
    }

    game.ready(&[1, 2]);
    let (ann, bob) = (game.player(1).position, game.player(2).position);
    assert!(in_room(ann) && in_room(bob), "{ann} {bob}");
    // on opposite walls, each against its own
    let near_wall = |x: f32| HALF - x.abs() < 1.0;
    assert!(near_wall(ann.x) && near_wall(bob.x), "{ann} {bob}");
    assert!(ann.x.signum() != bob.x.signum(), "{ann} {bob}");

    for id in 1..=2 {
        // nothing weighs in the room
        assert_eq!(game.weight(id), 0.0, "{id} weighs nothing");
        // the kit: a bow, arrows and a dagger in hand, the jetpack and the boots lent, locked
        for name in ["bow", "arrow", "dagger"] {
            assert!(game.count(id, item(name)) > 0, "{id} holds {name}");
        }
        let worn = game.worn(id);
        assert!(worn.contains(&item("jetpack")), "{id}: {worn:?}");
        assert!(worn.contains(&item("magnetic_boots")), "{id}: {worn:?}");
        assert!(game.player(id).inventory.accessories_locked());

        // From where it stands, its boots catch its wall: it turns to stand on it, and stays in
        // the room
        let mut player = game.player(id).clone();
        let wall = if player.position.x < 0.0 {
            Gravity::West
        } else {
            Gravity::East
        };
        for _ in 0..30 {
            let still = input(&player, &[]);
            simulate_player_movement(&mut player, &game.world_map.chunks, &still);
        }
        assert!(player.footwork.magnetised, "{id} held");
        assert_eq!(player.gravity, wall, "{id} stands on its wall");
        assert!(in_room(player.position), "{id}: {}", player.position);
        // a jump lets go: it drifts off its wall into the room, weighing nothing
        let jump = input(&player, &[NetworkAction::Glide, NetworkAction::JumpOrFlyUp]);
        simulate_player_movement(&mut player, &game.world_map.chunks, &jump);
        let from = player.position;
        for _ in 0..20 {
            let still = input(&player, &[]);
            simulate_player_movement(&mut player, &game.world_map.chunks, &still);
        }
        assert!(
            !player.footwork.magnetised && !player.on_ground,
            "{id} let go"
        );
        assert!(
            player.drifts() && player.weight < DRIFT_WEIGHT,
            "{id} drifts"
        );
        assert!(
            player.position.x.abs() < from.x.abs(),
            "{id} drifts off its wall: {from} to {}",
            player.position
        );
    }
}

#[test]
fn a_hit_freezes_its_target_adrift_and_scores_until_a_side_wins() {
    let content = content();
    let hub = hub();
    let mut game = Game::start(content.path(), &hub, &[(1, "ann"), (2, "bob")]);
    game.ready(&[1, 2]);

    // Ann hits Bob: frozen, without his jetpack, his boots or his weapons, and his health whole
    game.hit(1, 2, 3);
    assert!(game.worn(2).is_empty(), "{:?}", game.worn(2));
    assert!(game.player(2).inventory.accessories_locked());
    assert_eq!(game.count(2, item("bow")), 0);
    assert_eq!(game.player(2).health, 20);
    // frozen, nothing more hurts him: another arrow counts for nothing
    game.hit(1, 2, 3);
    game.tick(1);
    assert_eq!(game.player(2).health, 20);
    // Ann is not frozen
    assert!(game.count(1, item("bow")) > 0);

    // a few seconds later he thaws where he floats: all given back
    game.until("Bob thaws", 10 * 20, |game| game.count(2, item("bow")) > 0);
    assert!(game.worn(2).contains(&item("jetpack")));
    assert!(game.worn(2).contains(&item("magnetic_boots")));
    // Bob hits Ann back once, then Ann hits Bob again and again, each time he thawed
    game.hit(2, 1, 2);
    game.until("Ann thaws", 10 * 20, |game| game.count(1, item("bow")) > 0);
    let start = Instant::now();
    loop {
        if hub.requests("POST /v1/network/results").is_empty() && game.count(2, item("bow")) > 0 {
            game.hit(1, 2, 2);
        }
        game.tick(1);
        if game.count(1, item("bow")) == 0 && game.count(2, item("bow")) == 0 {
            break;
        }
        assert!(start.elapsed() < WAIT_TIMEOUT, "the match ends");
    }

    assert!(!game.replays.is_empty(), "the deciding hit plays again");
    // Ann's side reached the hits first: she wins with its score, more than Bob's side's
    let results = game.results(&hub);
    let ann = results.iter().find(|r| r.0 == account(1)).unwrap();
    let bob = results.iter().find(|r| r.0 == account(2)).unwrap();
    assert!(ann.2 && !bob.2, "{results:?}");
    assert!(ann.1 < bob.1, "{results:?}");
    assert!(ann.3 > bob.3 && bob.3 >= 1, "{results:?}");
    assert!(game.mods.take_notices().is_empty(), "the pack still runs");
}
