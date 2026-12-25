//! Vertigo (`games/vertigo/`), the network pack as a server of the official network runs it
//! (`--network-pack vertigo --ephemeral --world-type void`): its worldgen lays the cube whose six
//! faces are floors, held by gravity crystals, and its gameplay plays a shard hunt with a hub of
//! the tests, alone and with others. The players are walked and flung through the cube by the
//! engine's own movement (`simulate_player_movement`), and put on the shards as their bodies
//! would come.
//! Its mods are built by `just build-mods vertigo`.

use std::path::Path;

use bevy::math::{IVec3, Vec3};
use bevy::prelude::Transform;
use server::mods::{testing, Mods};
use server::ServerWorldMap;
use shared::gravity::Gravity;
use shared::messages::{LangText, NetworkAction, PlayerFrameInput, RoundVerdict};
use shared::players::blocks::UsedItem;
use shared::players::game_mode::GameMode;
use shared::players::movement::simulate_player_movement;
use shared::players::{Player, PLAYER_HEIGHT};
use shared::world::crystals::{select_gravity, Crystal};
use shared::world::{BlockId, ChunkMap, ItemId, WorldRules};

use crate::pack_harness::{named, network::*};

const SEED: u32 = 11;

/// The cube, as the pack lays it (`common`): its cells `-13..=13` on x and z, from the floor's
/// air at y 64 to the ceiling's at 90; the Prism `-5..=5` on x and z, 69 to 79 on y (its top's
/// air at 80); the walls' fields reach 10 cells along them from their middles.
const FLOOR_Y: f32 = 64.0;
const HALF: i32 = 13;
const CEILING_Y: i32 = 90;
const PRISM_HALF: f32 = 5.0;
const PRISM_BOTTOM: f32 = 69.0;
const PRISM_TOP: f32 = 80.0;
const WALL_REACH: f32 = 10.0;
/// Where the players wait: on the floor (`common::WAITING_SPAWN`).
const WAITING: Vec3 = Vec3::new(0.5, 64.0, 8.5);
/// How far from a shard's centre a body catches it (`common::CATCH_RADIUS`).
const CATCH_RADIUS: f32 = 1.5;
/// Well within it.
const ON_THE_SHARD: f32 = 0.2;
/// The pulser each player holds (`common::PULSE_ITEM`).
const FEATHER: &str = "leap_feather";

/// The blocks a shard lights its face with: a spark, a gold shard, an ember shard.
fn shard_tiles() -> [BlockId; 3] {
    ["rune_crown", "gold_block", "ember_heart"].map(named)
}

/// What a shard is: a spark, a gold shard, or an ember shard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Spark,
    Gold,
    Ember,
}

/// A shard out, as its lit face shows it: the centre of the cell of air before the face, its
/// kind, and the gravity of the face (the way from the cell to the face).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shard {
    at: Vec3,
    kind: Kind,
    gravity: Gravity,
}

/// A server of Vertigo reporting to `hub`, with the chunks of its cube, and `players` come.
struct Game {
    mods: Mods,
    world_map: ServerWorldMap,
    now: u64,
}

impl Game {
    fn start(content: &Path, hub: &testing::FakeHub, players: &[(u64, &str)]) -> Self {
        let mut mods = start_mods(content, hub, "vertigo", SEED);
        let generator = generator(&mut mods, SEED);
        let mut world_map = world_of(&generator, [-2, 3, -2], [1, 6, 1]);
        come_at(&mut mods, &mut world_map, players, WAITING);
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
    }

    fn command(&mut self, player: u64, line: &str) -> Option<String> {
        self.mods.run_command(line, player, &mut self.world_map)
    }

    /// Everyone says it is ready: the round starts 3 s later, after the intro of 5.
    fn ready(&mut self, players: &[u64]) {
        for &id in players {
            let answer = self.command(id, "start");
            assert_eq!(answer.as_deref(), Some(""), "everyone was told");
        }
        self.tick(8 * 20 + 1);
        assert!(self.mods.take_notices().is_empty(), "the round runs");
    }

    fn block(&self, at: IVec3) -> Option<BlockId> {
        self.world_map.chunks.get_block(at).map(|block| block.id)
    }

    fn feet(&self, player: u64) -> Vec3 {
        self.world_map.players[&player].position - Vec3::Y * PLAYER_HEIGHT / 2.0
    }

    /// The shards out, by their lit faces: each with the cell of air before it where a body
    /// stands with the face's gravity, as the engine chooses it.
    fn shards(&self) -> Vec<Shard> {
        let tiles = shard_tiles();
        let kinds = [Kind::Spark, Kind::Gold, Kind::Ember];
        let mut shards = Vec::new();
        for x in -HALF - 1..=HALF + 1 {
            for y in FLOOR_Y as i32 - 1..=CEILING_Y + 1 {
                for z in -HALF - 1..=HALF + 1 {
                    let face = IVec3::new(x, y, z);
                    let Some(at) = self
                        .block(face)
                        .and_then(|b| tiles.iter().position(|&t| t == b))
                    else {
                        continue;
                    };
                    let gravity = Gravity::ALL
                        .into_iter()
                        .find(|g| {
                            let cell = face - g.pull();
                            let stand = cell.as_vec3() + Vec3::splat(0.5) + g.up() * 0.4;
                            inside(cell)
                                && self.block(cell).is_none()
                                && select_gravity(&self.world_map.chunks, stand, *g) == *g
                        })
                        .unwrap_or_else(|| panic!("the lit face at {face} has no one before it"));
                    shards.push(Shard {
                        at: (face - gravity.pull()).as_vec3() + Vec3::splat(0.5),
                        kind: kinds[at],
                        gravity,
                    });
                }
            }
        }
        shards
    }

    /// `player`'s body comes to the shard, standing on its face; the next tick sees it.
    fn catch(&mut self, player: u64, shard: Shard) {
        let body = shard.at + shard.gravity.up() * ON_THE_SHARD;
        let p = self.world_map.players.get_mut(&player).unwrap();
        p.teleport(body, shard.gravity);
        self.tick(1);
        assert!(
            !self.shards().contains(&shard),
            "{player} caught the shard at {}",
            shard.at
        );
    }

    /// How many of `item` `player` has.
    fn count(&self, player: u64, item: &str) -> u32 {
        let item = ItemId::from_name(item).unwrap();
        self.world_map.players[&player].inventory.total_of(item)
    }

    /// `player` looks along `look` and right clicks with its leap feather.
    fn pulse(&mut self, player: u64, look: Vec3) {
        let user = self.world_map.players.get_mut(&player).unwrap();
        user.camera_transform = looking(user.position, look);
        let used = UsedItem {
            item: ItemId::from_name(FEATHER).unwrap(),
            target: None,
            against: None,
        };
        self.mods.use_item(player, used, &mut self.world_map);
        assert!(self.mods.take_notices().is_empty(), "the pack still runs");
    }

    /// `player`, flung by its feather along `look`, flies with the engine's movement until it
    /// lands: on which face, and where. The mod sees its new place on the next tick.
    fn fly(&mut self, player: u64, look: Vec3) -> (Gravity, Vec3) {
        let (gravity, at, _) = self.fly_by(player, look);
        (gravity, at)
    }

    /// As `fly`, with the centres of the body at each step of its flight.
    fn fly_by(&mut self, player: u64, look: Vec3) -> (Gravity, Vec3, Vec<Vec3>) {
        let before = self.world_map.players[&player].velocity;
        self.pulse(player, look);
        let body = self.world_map.players.get_mut(&player).unwrap();
        assert_ne!(body.velocity, before, "the feather flings {player}");
        let mut walker = Walker {
            world: &self.world_map.chunks,
            player: body.clone(),
        };
        let mut left = false;
        let mut way = Vec::new();
        for _ in 0..600 {
            walker.step(Vec3::ZERO);
            way.push(walker.player.position);
            left |= !walker.player.on_ground;
            if left && walker.player.on_ground {
                break;
            }
        }
        assert!(left, "{player} took off");
        walker.settle();
        let landed = (walker.player.gravity, walker.player.position);
        *self.world_map.players.get_mut(&player).unwrap() = walker.player;
        self.tick(2);
        (landed.0, landed.1, way)
    }

    /// The results the hub got, once: account, place, won, score.
    fn results(&mut self, hub: &testing::FakeHub, within: u64) -> Vec<Standing> {
        self.tick(within);
        wait_results(&mut self.mods, &mut self.world_map, hub)
            .iter()
            .map(standing)
            .collect()
    }

    /// The verdict the last results showed `player`, if any since the last call.
    fn verdict(&mut self, player: u64) -> Option<RoundVerdict> {
        self.mods
            .take_verdicts()
            .into_iter()
            .rev()
            .find(|(who, _)| *who == player)
            .map(|(_, verdict)| verdict)
    }
}

/// Whether `cell` is a cell of air of the cube, inside its shell.
fn inside(cell: IVec3) -> bool {
    cell.x.abs() <= HALF && cell.z.abs() <= HALF && (FLOOR_Y as i32..=CEILING_Y).contains(&cell.y)
}

/// A camera at `at` looking along `look`.
fn looking(at: Vec3, look: Vec3) -> Transform {
    let up = if look.y.abs() > 0.9 { Vec3::Z } else { Vec3::Y };
    Transform::from_translation(at).looking_to(look, up)
}

/// A body walking through the cube with the engine's own movement.
struct Walker<'a> {
    world: &'a ChunkMap,
    player: Player,
}

impl<'a> Walker<'a> {
    /// A player standing on the floor at `feet`.
    fn on_the_floor(world: &'a ChunkMap, feet: Vec3) -> Self {
        let mut player = Player::new(
            9,
            "walker".into(),
            feet + Vec3::Y * 0.9,
            Transform::IDENTITY,
        );
        player.on_ground = true;
        let mut walker = Walker { world, player };
        walker.settle();
        assert_eq!(walker.player.gravity, Gravity::Down);
        walker
    }

    /// One input, walking toward `toward` in the world (or standing for zero).
    fn step(&mut self, toward: Vec3) {
        self.input(toward, false);
    }

    /// Jumps where it stands, and waits for the body to land: whether `gravity` took it.
    fn jump_into(&mut self, gravity: Gravity) -> bool {
        self.input(Vec3::ZERO, true);
        let took = (0..200).any(|_| {
            self.step(Vec3::ZERO);
            self.player.gravity == gravity
        });
        self.settle();
        took
    }

    fn input(&mut self, toward: Vec3, jump: bool) {
        let camera = if toward == Vec3::ZERO {
            self.player.camera_transform
        } else {
            looking(self.player.position, toward)
        };
        let mut inputs = bevy::platform::collections::HashSet::new();
        if toward != Vec3::ZERO {
            inputs.insert(NetworkAction::MoveForward);
        }
        if jump {
            inputs.insert(NetworkAction::JumpOrFlyUp);
        }
        let input = PlayerFrameInput {
            delta_ms: 16,
            inputs,
            camera,
            ..Default::default()
        };
        simulate_player_movement(&mut self.player, self.world, &input);
    }

    /// Walks toward `toward` until `gravity` takes the body, within `frames` inputs: whether it
    /// did.
    fn walk_until(&mut self, toward: Vec3, gravity: Gravity, frames: u32) -> bool {
        for _ in 0..frames {
            self.step(toward);
            if self.player.gravity == gravity {
                return true;
            }
        }
        false
    }

    /// Stands still until the body lands, its gravity unchanged after.
    fn settle(&mut self) {
        for _ in 0..400 {
            self.step(Vec3::ZERO);
            if self.player.on_ground {
                break;
            }
        }
        assert!(
            self.player.on_ground,
            "never landed: {} under {:?}",
            self.player.position, self.player.gravity
        );
        let gravity = self.player.gravity;
        for _ in 0..30 {
            self.step(Vec3::ZERO);
        }
        assert_eq!(self.player.gravity, gravity, "stands where it landed");
    }

    #[track_caller]
    fn takes(&mut self, toward: Vec3, gravity: Gravity, what: &str) {
        let from = self.player.gravity;
        assert!(
            self.walk_until(toward, gravity, 1500),
            "{what}: walking {toward} from {} under {from:?} never turned to {gravity:?} (still {:?})",
            self.player.position,
            self.player.gravity
        );
        self.settle();
    }

    fn at(&self) -> Vec3 {
        self.player.position
    }
}

#[test]
fn the_cube_lays_six_floors_and_every_way_off_a_face_leads_back_to_the_floor() {
    let content = content();
    let hub = hub();
    let game = Game::start(content.path(), &hub, &[(1, "ann")]);
    let world = &game.world_map.chunks;

    // The shell: a white floor, a wall of a colour on each side with dark lanes at its corners,
    // a ceiling of glass with a clear skylight over the Prism, the Prism in the middle
    let block = |x, y, z| game.block(IVec3::new(x, y, z));
    assert_eq!(block(1, 63, 1), Some(named("white_concrete")));
    assert_eq!(block(14, 70, 0), Some(named("red_concrete")));
    assert_eq!(block(-14, 70, 0), Some(named("lime_concrete")));
    assert_eq!(block(14, 70, 12), Some(named("black_concrete")), "a lane");
    assert_eq!(block(0, 91, 0), Some(named("glass")), "the skylight");
    assert_eq!(block(10, 91, 10), Some(named("purple_stained_glass")));
    assert_eq!(block(0, 77, 0), Some(named("cyan_concrete")), "the Prism");
    assert_eq!(block(0, 67, 0), None, "under the Prism");
    // the crystals face the blocks that hold them, and pull that way
    let crystal = |x, y, z| {
        let at = IVec3::new(x, y, z);
        Crystal::of_block(at, world.get_block(at).expect("a crystal")).map(|c| (c.pull, c.lit))
    };
    assert_eq!(crystal(13, 76, 0), Some((Gravity::East, true)));
    assert_eq!(crystal(0, 76, -13), Some((Gravity::North, true)));
    assert_eq!(crystal(9, 90, 0), Some((Gravity::Up, true)));
    assert_eq!(
        crystal(-6, 76, 0),
        Some((Gravity::East, true)),
        "the Prism's west side"
    );
    assert_eq!(
        crystal(0, 68, 0),
        Some((Gravity::Up, true)),
        "under the Prism"
    );
    // the engine's choice of gravity on each face
    let on = |x: f32, y: f32, z: f32, current| select_gravity(world, Vec3::new(x, y, z), current);
    assert_eq!(on(13.1, 76.5, 0.5, Gravity::East), Gravity::East);
    assert_eq!(on(0.5, 90.1, 9.5, Gravity::Up), Gravity::Up);
    assert_eq!(
        on(0.5, 90.1, 0.5, Gravity::Up),
        Gravity::Down,
        "the skylight"
    );
    assert_eq!(on(0.5, 64.9, 0.5, Gravity::Down), Gravity::Down);

    // The way round: from the floor up a wall, onto the ceiling, through the skylight onto the
    // Prism, over its edge onto its side, back onto its top, down its side and off it to the
    // floor; a jump under the Prism onto its bottom, and off its rim to the floor
    let on_the_floor = |walker: &Walker| (walker.at().y - (FLOOR_Y + 0.9)).abs() < 0.05;
    let mut walker = Walker::on_the_floor(world, Vec3::new(0.5, FLOOR_Y, 0.5));
    walker.takes(Vec3::X, Gravity::East, "the floor onto the east wall");
    assert!(
        walker.at().x > HALF as f32 - 1.0,
        "on the wall: {}",
        walker.at()
    );
    walker.takes(Vec3::Y, Gravity::Up, "up the wall onto the ceiling");
    assert!(
        walker.at().y > CEILING_Y as f32 - 1.0,
        "on the ceiling: {}",
        walker.at()
    );
    walker.takes(Vec3::NEG_X, Gravity::Down, "into the skylight");
    let on_top = walker.at();
    assert!(
        (on_top.y - (PRISM_TOP + 0.9)).abs() < 0.05 && on_top.x.abs() <= PRISM_HALF + 1.0,
        "dropped onto the Prism: {on_top}"
    );
    walker.takes(Vec3::NEG_X, Gravity::East, "off the top onto the west side");
    assert!(
        walker.at().x < -PRISM_HALF && walker.at().y < PRISM_TOP + 0.5,
        "on the side: {}",
        walker.at()
    );
    walker.takes(Vec3::Y, Gravity::Down, "up the side back onto the top");
    assert!(
        (walker.at().y - (PRISM_TOP + 0.9)).abs() < 0.05,
        "{}",
        walker.at()
    );
    walker.takes(Vec3::NEG_X, Gravity::East, "off the top again");
    walker.takes(Vec3::NEG_Y, Gravity::Down, "down the side, off its bottom");
    assert!(on_the_floor(&walker), "back on the floor: {}", walker.at());
    let mut walker = Walker::on_the_floor(world, Vec3::new(0.5, FLOOR_Y, 0.5));
    assert!(
        walker.jump_into(Gravity::Up),
        "a jump under the Prism onto its bottom"
    );
    assert!(
        (walker.at().y - (PRISM_BOTTOM - 0.9)).abs() < 0.05,
        "standing on the bottom: {}",
        walker.at()
    );
    walker.takes(Vec3::Z, Gravity::Down, "off the rim of the bottom");
    assert!(on_the_floor(&walker), "back on the floor: {}", walker.at());

    // A wall's dark lane drops its walker to the floor, at any height
    for height in [3.0, 12.0, 20.0] {
        let mut walker = Walker::on_the_floor(world, Vec3::new(0.5, FLOOR_Y, 4.5));
        walker.takes(Vec3::NEG_X, Gravity::West, "onto the west wall");
        for _ in 0..1000 {
            if walker.at().y >= FLOOR_Y + height {
                break;
            }
            walker.step(Vec3::Y);
        }
        assert_eq!(walker.player.gravity, Gravity::West);
        walker.takes(Vec3::Z, Gravity::Down, "into the lane");
        let at = walker.at();
        assert!(
            (at.y - (FLOOR_Y + 0.9)).abs() < 0.05 && at.z > WALL_REACH,
            "down the lane onto the floor: {at}"
        );
    }

    // The dark edge of the Prism's side drops its walker to the floor
    let mut walker = Walker::on_the_floor(world, Vec3::new(0.5, FLOOR_Y, 0.5));
    walker.takes(Vec3::Z, Gravity::South, "onto the south wall");
    walker.takes(Vec3::Y, Gravity::Up, "onto the ceiling");
    walker.takes(Vec3::NEG_Z, Gravity::Down, "through the skylight");
    walker.takes(Vec3::NEG_X, Gravity::East, "onto the west side");
    // down the side, halfway, then sideways
    while walker.at().y > (PRISM_BOTTOM + PRISM_TOP) / 2.0 {
        walker.step(Vec3::NEG_Y);
    }
    assert_eq!(walker.player.gravity, Gravity::East);
    walker.takes(Vec3::NEG_Z, Gravity::Down, "into the edge's lane");
    assert!(on_the_floor(&walker), "back on the floor: {}", walker.at());
}

/// The players start on the floor; the shards light faces of the cube; a player alone chains
/// them from face to face for a combo and a medal; the round ends with the time, the results,
/// and a new round at once for who plays again.
#[test]
fn a_hunt_alone_chains_shards_across_the_faces_for_a_medal_and_plays_again() {
    let content = content();
    let hub = hub();
    let mut game = Game::start(content.path(), &hub, &[(1, "ann")]);
    let mut rules = WorldRules::default();
    game.mods.sync_rules(&mut rules);
    for (rule, value) in [
        ("pvp", false),
        ("hunger", false),
        ("fall_damage", false),
        ("gliding", false),
    ] {
        assert_eq!(rules.get(rule), Some(value), "{rule}");
    }
    assert_eq!(game.feet(1), WAITING, "waits on the floor");
    assert!(game.shards().is_empty(), "no shard before the round");

    // the shortest round, then alone: the countdown is of the ready
    assert!(game.command(1, "option time 2").is_some());
    game.ready(&[1]);
    let feet = game.feet(1);
    assert_eq!(feet.y, FLOOR_Y, "on the floor: {feet}");
    assert!(feet.x.abs() < HALF as f32 && feet.z.abs() < HALF as f32);
    assert_eq!(game.world_map.players[&1].game_mode, GameMode::Adventure);

    // Alone, one shard out at a time, its face lit, and the leap feather in hand
    let shards = game.shards();
    assert_eq!(shards.len(), 1, "one target: {shards:?}");
    assert_eq!(game.count(1, FEATHER), 1);
    // where a player stands on it, the engine gives it that face's gravity
    for shard in &shards {
        let stand = shard.at + shard.gravity.up() * 0.4;
        assert_eq!(
            select_gravity(&game.world_map.chunks, stand, shard.gravity),
            shard.gravity,
            "{shard:?}"
        );
    }

    // Ann catches shards quickly: each comes on a face of another gravity than the last
    let mut last: Option<Gravity> = None;
    let mut caught = 0;
    for _ in 0..12 {
        let [shard] = game.shards()[..] else {
            panic!("one target: {:?}", game.shards());
        };
        assert_ne!(Some(shard.gravity), last, "the next on another gravity");
        let face = shard.at.floor().as_ivec3() + shard.gravity.pull();
        let lit = game.block(face);
        game.catch(1, shard);
        // its face is put back as it was, and a new shard comes out
        assert_ne!(game.block(face), lit, "the face is not lit any more");
        assert!(!shard_tiles().contains(&game.block(face).unwrap()));
        assert_eq!(game.shards().len(), 1, "the next one for it");
        last = Some(shard.gravity);
        caught += 1;
        game.tick(20);
    }

    // The time runs out: the shards go, and the results come
    let standings = game.results(&hub, 2 * 60 * 20);
    assert!(game.shards().is_empty(), "the shards went with the round");
    let [(who, place, won, score)] = &standings[..] else {
        panic!("one result: {standings:?}");
    };
    assert_eq!(who, &account(1));
    assert_eq!(*place, 1);
    assert!(*won, "a medal for {score} points");
    let stats = &results_of(&hub)[0].stats;
    assert_eq!(stats["shards"], caught);
    assert!(stats["best_combo"] > 1, "{stats:?}");
    // her medal shown, a first score is a record kept with her, and alone a medal is a victory
    let told = |said: &[(u64, LangText)], key: &str| {
        said.iter()
            .find(|(player, text)| *player == 1 && text.key == key)
            .map(|(_, text)| text.args.clone())
    };
    let said = game.mods.take_told();
    assert!(told(&said, "vertigo.medal.earned").is_some(), "{said:?}");
    let record = told(&said, "vertigo.chat.record").expect("a record");
    assert_eq!(record[0], score.to_string());
    assert_eq!(game.verdict(1), Some(RoundVerdict::Victory));

    // Play again, which is being ready: a new round after the intro and the countdown
    game.tick(20);
    let answer = game.command(1, "again");
    assert_eq!(answer.as_deref(), Some(""), "told");
    game.ready(&[]);
    assert!(!game.shards().is_empty(), "a new round, new shards");
    assert_eq!(game.feet(1).y, FLOOR_Y);
    // a round of nothing caught is no record: the best of the first is told
    game.tick(2 * 60 * 20 + 1);
    assert!(game.shards().is_empty(), "the round ended");
    let said = game.mods.take_told();
    assert!(told(&said, "vertigo.medal.none").is_some(), "{said:?}");
    let best = told(&said, "vertigo.chat.best").expect("the best told");
    assert_eq!(
        best[1],
        score.to_string(),
        "the best kept from the first round"
    );
    // no medal alone is a defeat, never a draw
    assert_eq!(game.verdict(1), Some(RoundVerdict::Defeat));
    assert!(game.mods.take_notices().is_empty(), "the pack still runs");
}

/// Two hunters share the cube: the one who chains the faces outscores the one who takes its
/// time; a player out of the cube is put back on its floor; with the surges, an ember shard
/// lights on the Prism.
#[test]
fn two_hunters_share_the_cube_and_the_quick_chain_beats_the_slow_one() {
    let content = content();
    let hub = hub();
    let mut game = Game::start(content.path(), &hub, &[(1, "ann"), (2, "bob")]);
    assert!(game.command(1, "option time 2").is_some());
    assert!(game.command(1, "option surges on").is_some());
    game.ready(&[1, 2]);
    for id in 1..=2 {
        assert_eq!(game.feet(id).y, FLOOR_Y, "{id} on the floor");
    }
    assert_ne!(game.feet(1), game.feet(2), "apart");
    // more hunters, more shards than alone
    let out = game.shards().len();
    assert!(out > 1, "{out}");

    // A body thrown out of the cube comes back onto its floor
    game.world_map
        .players
        .get_mut(&2)
        .unwrap()
        .teleport(Vec3::new(60.0, 40.0, 60.0), Gravity::Down);
    game.tick(1);
    let back = game.feet(2);
    assert!(
        back.x.abs() < HALF as f32 && back.z.abs() < HALF as f32 && back.y == FLOOR_Y,
        "put back: {back}"
    );

    // Ann chains four shards from face to face; Bob catches four sparks, one every 10 s
    let chain = |game: &Game, avoid: Option<Gravity>| {
        let shards = game.shards();
        let other = |s: &&Shard| s.kind != Kind::Ember && Some(s.gravity) != avoid;
        shards
            .iter()
            .filter(other)
            .find(|s| s.kind == Kind::Spark)
            .or_else(|| shards.iter().find(other))
            .copied()
            .expect("a shard of another gravity")
    };
    let spark = |game: &Game| {
        game.shards()
            .into_iter()
            .find(|s| s.kind == Kind::Spark)
            .expect("a spark")
    };
    let mut last = None;
    for _ in 0..4 {
        let shard = chain(&game, last);
        game.catch(1, shard);
        last = Some(shard.gravity);
        game.tick(10);
    }
    for _ in 0..4 {
        game.tick(10 * 20);
        let shard = spark(&game);
        game.catch(2, shard);
    }

    // Past 20 s, a surge: an ember shard on the Prism
    let ember = game
        .shards()
        .into_iter()
        .find(|s| s.kind == Kind::Ember)
        .expect("an ember shard");
    assert!(
        ember.at.x.abs() < PRISM_HALF + 2.0
            && ember.at.z.abs() < PRISM_HALF + 2.0
            && (PRISM_BOTTOM - 1.0..=PRISM_TOP + 1.0).contains(&ember.at.y),
        "{ember:?}"
    );

    let standings = game.results(&hub, 2 * 60 * 20);
    let results = results_of(&hub);
    let (ann, bob) = (of(&results, 1), of(&results, 2));
    assert!(
        ann.score > bob.score,
        "the chain beats the slow hunt: {standings:?}"
    );
    assert_eq!((ann.placement, ann.won), (1, true), "Ann first, and wins");
    assert_eq!((bob.placement, bob.won), (2, false));
    assert_eq!(ann.stats["shards"], 4);
    assert_eq!(bob.stats["shards"], 4);
    assert!(ann.stats["best_combo"] > bob.stats["best_combo"]);
    assert!(game.mods.take_notices().is_empty(), "the pack still runs");
}

/// The leap feather flings its player where it looks: off the floor onto a wall, across the
/// void onto another face, up onto the ceiling, always landing on a face that holds it; it
/// recharges a while, and at once on a catch.
#[test]
fn the_leap_feather_flings_a_player_across_the_void_onto_another_face() {
    let content = content();
    let hub = hub();
    let mut game = Game::start(content.path(), &hub, &[(1, "ann")]);
    game.ready(&[1]);
    let lands = |game: &Game, (gravity, at): (Gravity, Vec3)| {
        let holds = select_gravity(&game.world_map.chunks, at, gravity) == gravity;
        assert!(holds, "{at} does not hold {gravity:?}");
        assert!(
            at.x.abs() < HALF as f32 + 1.0 && at.z.abs() < HALF as f32 + 1.0,
            "{at}"
        );
        gravity
    };
    // from the floor, a little up toward the east wall: onto it
    let start = Vec3::new(0.5, FLOOR_Y, 8.5);
    game.world_map
        .players
        .get_mut(&1)
        .unwrap()
        .teleport(start + Vec3::Y * 0.9, Gravity::Down);
    game.tick(2);
    let flight = game.fly(1, Vec3::new(1.0, 0.25, 0.0).normalize());
    assert_eq!(lands(&game, flight), Gravity::East, "onto the east wall");
    // across the void: onto another face
    game.tick(60);
    let flight = game.fly(1, Vec3::new(-1.0, 0.2, 0.0).normalize());
    let across = lands(&game, flight);
    assert_ne!(across, Gravity::East, "off the wall: {flight:?}");
    // from the floor, a point looked at high on the west wall, across the cube: she flies
    // by it within catching reach, not under it, onto that wall
    game.world_map
        .players
        .get_mut(&1)
        .unwrap()
        .teleport(start + Vec3::Y * 0.9, Gravity::Down);
    game.tick(60);
    let mark = Vec3::new(-HALF as f32 + 0.5, FLOOR_Y + 13.5, 3.5);
    let eyes = start + Vec3::Y * (0.9 + 0.8);
    let (gravity, at, way) = game.fly_by(1, (mark - eyes).normalize());
    assert_eq!(
        lands(&game, (gravity, at)),
        Gravity::West,
        "onto the west wall"
    );
    let by = way
        .iter()
        .map(|at| at.distance(mark))
        .fold(f32::MAX, f32::min);
    assert!(by < CATCH_RADIUS, "by the mark {mark}: {by} off");
    // from the floor away from the walls and the Prism, straight up: onto the ceiling
    game.world_map
        .players
        .get_mut(&1)
        .unwrap()
        .teleport(Vec3::new(7.5, FLOOR_Y + 0.9, 7.5), Gravity::Down);
    game.tick(60);
    let flight = game.fly(1, Vec3::Y);
    assert_eq!(lands(&game, flight), Gravity::Up, "onto the ceiling");

    // From the ceiling, looking down at the floor, the compass takes her back to her start,
    // under the floor's gravity and facing the cube, not the floor she looked at
    game.tick(60);
    let user = game.world_map.players.get_mut(&1).unwrap();
    user.camera_transform = looking(user.position, Vec3::NEG_Y);
    let compass = UsedItem {
        item: ItemId::from_name("compass").unwrap(),
        target: None,
        against: None,
    };
    game.mods.use_item(1, compass, &mut game.world_map);
    let back = &game.world_map.players[&1];
    assert_eq!(back.gravity, Gravity::Down, "the floor's gravity");
    assert_eq!(game.feet(1).y, FLOOR_Y, "on the floor");
    let ahead = back.camera_transform.forward();
    assert!(ahead.y.abs() < 0.1, "facing the cube, not {ahead}");

    // The feather recharges: a second click at once does nothing...
    game.tick(60);
    let still = game.world_map.players[&1].velocity;
    game.pulse(1, Vec3::NEG_Y);
    let flung = game.world_map.players[&1].velocity;
    assert_ne!(flung, still, "a pulse");
    game.pulse(1, Vec3::X);
    assert_eq!(game.world_map.players[&1].velocity, flung, "recharging");
    // ...but a catch recharges it at once
    let [shard] = game.shards()[..] else {
        panic!("one target");
    };
    game.catch(1, shard);
    let before = game.world_map.players[&1].velocity;
    game.pulse(1, shard.gravity.up());
    assert_ne!(
        game.world_map.players[&1].velocity, before,
        "recharged by the catch"
    );
    assert!(game.mods.take_notices().is_empty(), "the pack still runs");
}
