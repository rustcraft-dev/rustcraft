//! The replays on The Pass (`games/pass/`, built by `just build-mods pass`): a duel of two players
//! on the server of its pack, where each goal is played again by the client, exactly as it drew
//! it.
//!
//! The clock of the server is held, and so is the one of the client: what they do is the same
//! whatever the load of the machine. In Breach, a tick of the server runs for each frame of the
//! client; in the Classic Pass, the client draws two frames a tick, and some ticks come late
//! (`Duel::step`). The player of the client and its friend fight a point (`fight`): the blocks
//! placed, mined and blown up, the fireballs or the arrows, the blows, the roll out of one, the
//! dodge, the slide, the items changed in hand, until one of them walks into the goal of the other. All that the client
//! draws at each frame is kept (`Drawn`), then the replay that the server starts by itself is
//! compared with it. At half speed, one frame out of two of the replay falls on a frame of the
//! game: **every** frame of the window is compared, in **each** of the three passes, with nothing
//! left to a tolerance but the rounding of the positions.
//!
//! With `UI_SNAPSHOTS=1` it also saves the same frames as the game and the replay showed them,
//! for a human to compare (`target/ui-snapshots/<test>/`).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use bevy::ui::ComputedStackIndex;
use shared::messages::{
    ChatMessageRequest, ClientToServerMessage, NetworkAction, PlayerId, RemotePose,
};
use shared::players::game_mode::{GameMode, MAX_HEALTH};
use shared::players::{Held, Player, ViewMode, PLAYER_HEIGHT};
use shared::world::BlockData;
use web_time::{Duration, Instant};

use super::harness::{scaled, Harness, Options, SERVER, STARTUP};
use super::locator::Locator as L;
use super::mobs::look_at;
use super::raw_client::{Acts, RawClient};
use super::seed::GameFolder;
use super::waiting_room::{no_bots, spawn_pack_server_with_clock};
use crate::audio::{PlayNamedSound, PlaySound};
use crate::camera::CameraController;
use crate::dropped_items::DroppedItemEntities;
use crate::input::data::GameAction;
use crate::mob::Mob;
use crate::network::pump::NetworkPump;
use crate::network::SendGameMessageExtension;
use crate::player::hand::HeldItem;
use crate::player::interpolation::{RemoteClock, RemoteMotion};
use crate::player::labels::PlateLook;
use crate::player::model::{PlayerAnimation, Pose};
use crate::player::off_hand::OffHandItem;
use crate::player::{CurrentPlayerMarker, HurtFeedback, HurtVignette, PlayerBody};
use crate::replay::file::REPLAYS_FOLDER;
use crate::replay::hands::{HandSeen, ViewModelHands};
use crate::replay::hud::{ReplayPanel, SceneCover};
use crate::replay::tape::DOUBLE;
use crate::replay::view::ReplayEyes;
use crate::replay::{Replays, Stage};
use crate::state::{GameState, KeyMap};
use crate::ui::hud::health::{HEART_FULL_PATH, HEART_HALF_PATH};
use crate::ui::hud::round_hud::RoundHud;
use crate::world::ClientWorldMap;

/// A tick of the server on the clock of the client, whole nanoseconds even cut in four.
const TICK: Duration = Duration::from_nanos(16_666_664);

/// How far two positions, or two directions, may be from one another and be the same: the
/// rounding of the moment they are drawn at.
const CLOSE: f32 = 2e-3;

/// The floor of the bases, over which the feet of the players are, and the height of the pens
/// the players wait in after a goal.
const FLOOR: i32 = 64;
const PENS: f32 = 80.0;

/// A player as the client draws it.
#[derive(Clone, Debug)]
struct Body {
    place: Transform,
    /// Its body about its place, lowered by its stance (`PlayerBody`).
    body: Transform,
    look: Quat,
    /// Its moves: on the ground, sneaking, its roll, its bow drawn, its blows, its guard...
    pose: RemotePose,
    /// How its model stands: its head, its arms and its arm, where its walk and its blows are.
    stands: Pose,
    held: Option<Held>,
    off_hand: Option<Held>,
    health: u32,
    mode: GameMode,
    dead: bool,
    /// Whether the camera has its model in its picture, as a player sees those of the others and
    /// not its own.
    seen: bool,
}

/// What the client draws of the game at a frame.
#[derive(Clone, Debug)]
struct Drawn {
    /// The moment of the frame, on the clock of the tape.
    at: f64,
    players: BTreeMap<PlayerId, Body>,
    /// The mobs and the projectiles in flight: fireballs, arrows.
    mobs: BTreeMap<u128, (String, Transform)>,
    items: BTreeSet<u64>,
    /// Every block between the two bases and in them.
    blocks: Arc<Vec<(IVec3, BlockData)>>,
    cracks: BTreeMap<(i32, i32, i32), u32>,
    /// The eye of the player and its field of view, and whether it is out of the player's eyes
    /// that it looks (`ViewMode`).
    camera: Transform,
    fov: f32,
    first_person: bool,
    /// The two hands of the view model, what they hold and where they are, while they show, and
    /// how red the screen is of a hurt.
    hands: [Option<HandSeen>; 2],
    red: f32,
    /// The light of each blast.
    flashes: Vec<f32>,
    /// The hearts of each player on the panel of the replay, in half hearts.
    hearts: BTreeMap<String, u32>,
}

/// What is said of a projectile that landed, which its next frames take away.
const LANDED: &str = " landed";

/// Where the blocks of the game are: the bases, the corridor between them and what is under.
fn cells() -> impl Iterator<Item = IVec3> {
    (-23..=23).flat_map(|x| (58..=72).flat_map(move |y| (-6..=6).map(move |z| IVec3::new(x, y, z))))
}

/// The hearts on the panel of the replay, read from its pictures, by the name of their player.
fn hearts(world: &mut World) -> BTreeMap<String, u32> {
    let mut rows = world.query::<(&Name, &ChildOf, &Children)>();
    let hearts: Vec<(Entity, Vec<Entity>)> = rows
        .iter(world)
        .filter(|(name, ..)| name.as_str() == "Replay hearts")
        .map(|(_, row, hearts)| (row.parent(), hearts.to_vec()))
        .collect();
    let mut names = world.query::<(&Name, &ChildOf, &Text)>();
    let names: BTreeMap<Entity, String> = names
        .iter(world)
        .filter(|(name, ..)| name.as_str() == "Replay player")
        .map(|(_, row, text)| (row.parent(), text.0.clone()))
        .collect();
    let assets = world.resource::<AssetServer>();
    hearts
        .into_iter()
        .map(|(row, hearts)| {
            let halves = hearts.iter().filter_map(|&heart| {
                let picture = &world.get::<ImageNode>(heart)?.image;
                let path = assets.get_path(picture.id())?.to_string();
                Some(match path {
                    path if path == HEART_FULL_PATH => 2,
                    path if path == HEART_HALF_PATH => 1,
                    _ => 0,
                })
            });
            (names[&row].clone(), halves.sum())
        })
        .collect()
}

/// The players whose model the camera has in its picture.
fn seen(world: &mut World) -> BTreeSet<Entity> {
    let mut cameras = world.query_filtered::<&RenderLayers, With<CameraController>>();
    let camera = cameras.single(world).unwrap().clone();
    let mut players = world.query_filtered::<Entity, With<Player>>();
    let players: Vec<Entity> = players.iter(world).collect();
    let mut meshes = world.query_filtered::<(), With<Mesh3d>>();
    let mut children = world.query::<&Children>();
    let mut drawn = |&player: &Entity| {
        children.query(world).iter_descendants(player).any(|part| {
            let layers = world.get::<RenderLayers>(part).cloned().unwrap_or_default();
            meshes.get(world, part).is_ok()
                && world
                    .get::<InheritedVisibility>(part)
                    .is_some_and(|v| v.get())
                && layers.intersects(&camera)
        })
    };
    players
        .iter()
        .filter(|player| drawn(player))
        .copied()
        .collect()
}

/// What the client draws now: the player of the client, or its double in a replay, as `own`.
fn drawn(world: &mut World, at: f64, own: PlayerId, last: Option<&Drawn>) -> Drawn {
    let replays = world.resource::<Replays>().plays();
    let mut players = BTreeMap::new();
    let seen = seen(world);
    let mut query = world.query::<(
        Entity,
        &Player,
        &Transform,
        &HeldItem,
        &OffHandItem,
        &PlayerAnimation,
        &Children,
        (Option<&RemoteMotion>, Has<CurrentPlayerMarker>),
    )>();
    let mut bodies = world.query_filtered::<&Transform, With<PlayerBody>>();
    for (entity, player, place, held, off_hand, model, children, (motion, current)) in
        query.iter(world)
    {
        // the player of the client stays out of its replay: its double plays
        if current && replays {
            continue;
        }
        let id = if player.id == DOUBLE { own } else { player.id };
        let body = Body {
            place: *place,
            body: *bodies
                .iter_many(world, children)
                .matched()
                .next()
                .expect("a body"),
            // where its head is drawn turned
            look: (motion.and_then(RemoteMotion::shown))
                .map_or(player.camera_transform.rotation, |shown| shown.orientation),
            pose: RemotePose::of(player),
            stands: model.pose,
            held: held.0,
            off_hand: off_hand.0,
            health: player.health,
            mode: player.game_mode,
            dead: player.death_cause.is_some(),
            seen: seen.contains(&entity),
        };
        players.insert(id, body);
    }
    let mut query = world.query::<(&Mob, &Transform)>();
    let mobs = query
        .iter(world)
        .map(|(mob, place)| {
            let landed = if mob.landing() { LANDED } else { "" };
            (mob.id, (format!("{:?}{landed}", mob.kind), *place))
        })
        .collect();
    let items = world.resource::<DroppedItemEntities>().ids();
    let map = &world.resource::<ClientWorldMap>().blocks;
    let blocks: Vec<(IVec3, BlockData)> = cells()
        .filter_map(|at| Some((at, *map.get_block(at)?)))
        .collect();
    // the same list while nothing changes: a game of frames holds few of them
    let blocks = match last {
        Some(last) if *last.blocks == blocks => last.blocks.clone(),
        _ => Arc::new(blocks),
    };
    let cracks = cells()
        .filter_map(|at| Some(((at.x, at.y, at.z), map.crack(at)?.progress as u32)))
        .collect();
    let mut query = world.query_filtered::<(&Transform, &Projection), With<CameraController>>();
    let (camera, fov) = match query.single(world).unwrap() {
        (camera, Projection::Perspective(lens)) => (*camera, lens.fov),
        (camera, _) => (*camera, 0.0),
    };
    let hands = world.run_system_cached(|hands: ViewModelHands| hands.seen());
    let hands = hands.unwrap();
    let red = world.resource::<HurtFeedback>().strength();
    let mut query = world.query_filtered::<&PointLight, With<crate::world::tnt::Flash>>();
    let mut flashes: Vec<f32> = query.iter(world).map(|light| light.intensity).collect();
    flashes.sort_by(f32::total_cmp);
    let hearts = hearts(world);
    Drawn {
        at,
        players,
        mobs,
        items: items.into_iter().collect(),
        blocks,
        cracks,
        camera,
        fov,
        first_person: world.resource::<ViewMode>().is_first_person(),
        hands,
        red,
        flashes,
        hearts,
    }
}

fn near(a: &Transform, b: &Transform) -> bool {
    a.translation.distance(b.translation) <= CLOSE && same_turn(a.rotation, b.rotation)
}

/// Whether two models stand the same, every joint of theirs turned alike.
fn same_stand(a: &Pose, b: &Pose) -> bool {
    let turn = |v: Vec3| Quat::from_euler(EulerRot::YXZ, v.y, v.x, v.z);
    let joints = |p: &Pose| {
        let whole = Vec3::new(p.body_pitch, p.body_yaw, 0.0);
        [
            p.head,
            p.torso,
            p.right_arm,
            p.left_arm,
            p.right_leg,
            p.left_leg,
            whole,
        ]
    };
    std::iter::zip(joints(a), joints(b)).all(|(a, b)| same_turn(turn(a), turn(b)))
        && (a.tumble - b.tumble).abs() <= CLOSE
}

fn same_turn(a: Quat, b: Quat) -> bool {
    (a * Vec3::NEG_Z).distance(b * Vec3::NEG_Z) <= CLOSE
        && (a * Vec3::Y).distance(b * Vec3::Y) <= CLOSE
}

impl Drawn {
    /// What `replay` draws otherwise than the game did in this frame, in words: nothing when it is
    /// the same.
    fn differences(&self, replay: &Drawn) -> Vec<String> {
        let mut told = Vec::new();
        let mut tell = |same: bool, what: &str, game: String, replay: String| {
            if !same {
                told.push(format!(
                    "{what}: {game} in the game, {replay} in the replay"
                ));
            }
        };
        let ids = |drawn: &Drawn| drawn.players.keys().copied().collect::<Vec<_>>();
        tell(
            ids(self) == ids(replay),
            "the players",
            format!("{:?}", ids(self)),
            format!("{:?}", ids(replay)),
        );
        for (id, game) in &self.players {
            let Some(again) = replay.players.get(id) else {
                continue;
            };
            let mut of =
                |same: bool, what: &str, a: &dyn std::fmt::Debug, b: &dyn std::fmt::Debug| {
                    tell(
                        same,
                        &format!("{what} of {id}"),
                        format!("{a:?}"),
                        format!("{b:?}"),
                    );
                };
            of(
                near(&game.place, &again.place),
                "the place",
                &game.place,
                &again.place,
            );
            of(
                near(&game.body, &again.body)
                    && game.body.scale.distance(again.body.scale) <= CLOSE,
                "the body",
                &game.body,
                &again.body,
            );
            of(
                same_turn(game.look, again.look),
                "the look",
                &game.look,
                &again.look,
            );
            of(
                game.pose == again.pose,
                "the moves",
                &game.pose,
                &again.pose,
            );
            of(
                same_stand(&game.stands, &again.stands),
                "the model",
                &game.stands,
                &again.stands,
            );
            of(game.held == again.held, "the hand", &game.held, &again.held);
            of(
                game.off_hand == again.off_hand,
                "the off hand",
                &game.off_hand,
                &again.off_hand,
            );
            of(
                game.health == again.health,
                "the health",
                &game.health,
                &again.health,
            );
            of(game.mode == again.mode, "the mode", &game.mode, &again.mode);
            of(
                game.dead == again.dead,
                "the death",
                &game.dead,
                &again.dead,
            );
        }
        let mobs = self.mobs.len() == replay.mobs.len()
            && self.mobs.iter().all(|(id, (kind, place))| {
                (replay.mobs.get(id)).is_some_and(|(k, p)| k == kind && near(place, p))
            });
        tell(
            mobs,
            "the projectiles and the mobs",
            format!("{:?}", self.mobs),
            format!("{:?}", replay.mobs),
        );
        // a frame of the replay lasts less: the light of a blast is that much younger in it
        let flashes = self.flashes.len() == replay.flashes.len()
            && std::iter::zip(&self.flashes, &replay.flashes)
                .all(|(a, b)| (a - b).abs() <= 0.1 * crate::world::tnt::FLASH_INTENSITY);
        tell(
            flashes,
            "the light of the blasts",
            format!("{:?}", self.flashes),
            format!("{:?}", replay.flashes),
        );
        tell(
            self.items == replay.items,
            "the items on the ground",
            format!("{:?}", self.items),
            format!("{:?}", replay.items),
        );
        if self.blocks != replay.blocks {
            let other = |a: &Drawn, b: &Drawn| -> Vec<(IVec3, BlockData)> {
                let cells = a.blocks.iter().filter(|cell| !b.blocks.contains(cell));
                cells.take(5).copied().collect()
            };
            tell(
                false,
                "the blocks",
                format!("{:?}", other(self, replay)),
                format!("{:?}", other(replay, self)),
            );
        }
        tell(
            self.cracks == replay.cracks,
            "the cracks",
            format!("{:?}", self.cracks),
            format!("{:?}", replay.cracks),
        );
        told
    }
}

/// Whether the two players are out of their pens, at their start: a point is played.
fn on_their_bases<'a>(players: impl Iterator<Item = &'a Player>) -> bool {
    let floor = FLOOR as f32;
    let on_floor = |player: &&Player| (floor..floor + 3.0).contains(&player.position.y);
    players.filter(on_floor).count() == 2
}

/// A duel of The Pass, and what the client drew of it at each frame.
struct Duel {
    h: Harness,
    friend: RawClient,
    clock: server::ServerClock,
    own: PlayerId,
    /// The side of the player: 1 when its base is toward +x, -1 toward -x.
    side: f32,
    /// The frames of the client for a tick of the server, and those run since the point began.
    pace: u32,
    run: u32,
    game: Vec<Drawn>,
    /// The moment kept last, how many frames the tape holds of it, and the time it drew.
    kept: (f64, usize, Option<f64>),
    /// The frames of the game pictured, by name.
    pictured: Vec<(String, f64)>,
    /// The goals of the duel, with the one played for.
    goals: u32,
    started: Instant,
}

/// The variants of the game, by the name of their option.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Variant {
    Classic,
    Breach,
}

impl Duel {
    /// Joins a server of The Pass with a friend, there before it in Breach and after it in the
    /// Classic one, and waits for the first point.
    fn start(variant: Variant) -> Self {
        let (addr, clock) = spawn_pack_server_with_clock("pass", &["Tester", "Friend"]);
        let join = || {
            let friend = RawClient::join(addr, 77, Some("Friend"));
            friend.wait_ready(SERVER);
            friend
        };
        let choice = format!("/option variant {variant:?}").to_lowercase();
        let there = (variant == Variant::Breach).then(join);
        if let Some(friend) = &there {
            friend.run_command("/option bots off", SERVER);
            friend.run_command(&choice, SERVER);
        }
        let folder = GameFolder::new()
            .with_file("video.ron", "(render_distance: 6)")
            .with_servers(&[("Duel", &format!("127.0.0.1:{}", addr.port()))]);
        let mut h = Harness::start(folder, Options::default());
        h.wait_for(&L::lang("home.multiplayer"), STARTUP);
        h.click(&L::lang("home.multiplayer"));
        h.join_server_card("Duel");
        h.wait_for_game_state(GameState::Game, SERVER);
        let friend = there.unwrap_or_else(|| {
            no_bots(&mut h);
            h.command(&choice);
            join()
        });
        // two in the room, the round starts by itself
        h.wait_until("the round", SERVER, |w| {
            w.resource::<RoundHud>().0.is_some()
        });
        h.wait_until("the point", SERVER, |w| {
            let mut players = w.try_query::<&Player>().unwrap();
            on_their_bases(players.iter(w))
        });
        let own = h
            .world()
            .resource::<crate::network::TargetServer>()
            .session_token
            .unwrap();
        clock.hold();
        let pace = match variant {
            Variant::Breach => 1,
            Variant::Classic => 2,
        };
        h.world_mut()
            .insert_resource(TimeUpdateStrategy::ManualDuration(TICK / pace));
        let mut duel = Self {
            h,
            friend,
            clock,
            own,
            side: 0.0,
            pace,
            run: 0,
            game: Vec::new(),
            kept: (0.0, 0, None),
            pictured: Vec::new(),
            goals: 0,
            started: Instant::now(),
        };
        duel.side = duel.me().position.x.signum();
        duel.frames(60);
        duel
    }

    /// A tick of the server, what it sent on its way.
    fn step(&mut self) {
        self.clock.step();
        while !self.clock.stepped() {
            assert!(
                self.started.elapsed() < scaled(Duration::from_secs(1200)),
                "timed out stepping the server"
            );
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// The ticks of the server due before the next frame of the client. With two frames a tick,
    /// one tick out of five comes a frame late, as over a network.
    fn steps(&mut self) {
        let late = self.pace > 1 && (self.run / self.pace) % 5 == 4;
        if self.run % self.pace == u32::from(late) {
            self.step();
        }
        self.run += 1;
    }

    /// `act`, which runs one frame of the client, kept, then the others of the same tick.
    fn doing(&mut self, act: impl FnOnce(&mut Harness)) {
        self.steps();
        act(&mut self.h);
        self.keep();
        for _ in 1..self.pace {
            self.steps();
            self.h.frames(1);
            self.keep();
        }
    }

    /// A picture of the frame drawn last, for a human, the clock still while it is taken.
    fn shoot(&mut self, name: &str) {
        let frame = TICK / self.pace;
        let world = self.h.world_mut();
        world.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
        self.h.snapshot(name);
        let world = self.h.world_mut();
        world.insert_resource(TimeUpdateStrategy::ManualDuration(frame));
    }

    /// Presses the key of `action` for a frame.
    fn press(&mut self, action: GameAction) {
        let key = self.key_of(action);
        self.steps();
        self.h.key_down(key);
        self.h.key_up(key);
    }

    /// From the camera that places itself, which each replay starts with, to behind the first
    /// player, then to its eyes.
    fn look_through_the_eyes(&mut self) {
        self.press(GameAction::ToggleViewMode);
        self.press(GameAction::ToggleViewMode);
    }

    fn key_of(&self, action: GameAction) -> KeyCode {
        self.h.world().resource::<KeyMap>().map[&action][0]
    }

    /// Keeps what the game draws now, once for each moment: the last frame of it that changed
    /// anything. The frames a picture takes, at a clock that stands still, change nothing but by
    /// what the server sent late.
    fn keep(&mut self) {
        let replays = self.h.world().resource::<Replays>();
        if replays.plays() {
            return;
        }
        let frames = replays.tape.frames();
        let Some((at, time)) = frames.back().map(|frame| (frame.at, frame.drawn)) else {
            return;
        };
        let count = frames.iter().rev().take_while(|f| f.at == at).count();
        let kept = (at, count, time);
        if self.kept == kept {
            return;
        }
        self.kept = kept;
        let drawn = drawn(self.h.world_mut(), at, self.own, self.game.last());
        self.game.retain(|frame| frame.at != at);
        self.game.push(drawn);
    }

    fn frames(&mut self, count: usize) {
        for _ in 0..count {
            self.doing(|h| h.frames(1));
        }
    }

    #[track_caller]
    fn until(&mut self, what: &str, mut condition: impl FnMut(&mut World) -> bool) {
        let mut frames = 0;
        while !condition(self.h.world_mut()) {
            frames += 1;
            let me = self.me();
            assert!(
                frames < 600,
                "ten seconds of the game without {what}: the player at {}, {} points, {:?}, {:?}",
                me.position,
                me.health,
                me.game_mode,
                me.footwork
            );
            self.frames(1);
        }
    }

    fn me(&mut self) -> Player {
        let world = self.h.world_mut();
        let mut players = world.query_filtered::<&Player, With<CurrentPlayerMarker>>();
        players.single(world).unwrap().clone()
    }

    /// Says at which frame of the point `what` is done: the window holds the last ones.
    fn mark(&self, what: &str) {
        println!("{:>5} {what}", self.game.len());
    }

    /// Runs `command` as the player of the client, with no chat opened over the game.
    fn say(&mut self, command: &str) {
        let content = command.to_string();
        let message = ClientToServerMessage::ChatMessage(ChatMessageRequest { content });
        // between two frames the connection is lent to the pump
        let pump = self.h.world().resource::<NetworkPump>();
        pump.with_lent(|client| client.expect("a connection").send_game_message(message));
    }

    /// The middle of the cell `u` blocks from the keystone toward the base of the player, at the
    /// height `y`.
    fn cell(&self, u: i32, y: i32, z: i32) -> Vec3 {
        IVec3::new(self.side as i32 * u, y, z).as_vec3() + Vec3::splat(0.5)
    }

    /// The feet of a player that stands in that cell.
    fn feet(&self, u: i32, y: i32, z: i32) -> Vec3 {
        self.cell(u, y, z) - Vec3::Y * 0.5
    }

    fn look(&mut self, target: Vec3) {
        look_at(&mut self.h, target);
    }

    fn tap(&mut self, key: KeyCode) {
        self.doing(|h| h.key_down(key));
        self.doing(|h| h.key_up(key));
    }

    fn click(&mut self, button: MouseButton) {
        self.doing(|h| h.button_down(button));
        self.doing(|h| h.button_up(button));
    }

    /// The friend at `feet` looks at `target`, its item `slot` in hand, doing `keys`.
    fn friend_does(&self, feet: Vec3, target: Vec3, slot: u32, keys: Vec<NetworkAction>) {
        let eye = feet + Vec3::Y * 1.7;
        self.friend.act(Acts {
            keys,
            camera: Transform::from_translation(eye).looking_at(target, Vec3::Y),
            hotbar_slot: slot,
        });
    }

    /// A picture of the frame drawn last, to be compared with the same one of the replay.
    fn picture(&mut self, name: &str) {
        let at = self.game.last().unwrap().at;
        let name = format!("goal_{}_{name}", self.goals);
        self.shoot(&format!("{name}_game"));
        self.keep();
        self.pictured.push((name, at));
    }

    /// A point: a fight on a bridge, until the player walks into the goal of its friend, or, for
    /// the second one, the friend into the player's, who then sees its run from behind itself.
    /// Every kind of act of the game is in the last seconds before the goal.
    fn fight(&mut self, variant: Variant) {
        self.goals += 1;
        let (near, far) = (self.cell(11, FLOOR, -4), self.cell(-11, FLOOR, 4));
        let [a, b] = [near.floor().as_ivec3(), far.floor().as_ivec3()];
        // a bridge as wide as the corridor, laid before the window
        self.say(&format!(
            "/fill {} {} {} {} {} {} orange_wool solid cuboid",
            a.x, a.y, a.z, b.x, b.y, b.z
        ));
        self.frames(15);
        let (here, there) = (self.feet(6, FLOOR + 1, 0), self.feet(4, FLOOR + 1, 0));
        self.say(&format!("/tp {} {} {}", here.x, here.y, here.z));
        (self.friend).say(&format!("/tp {} {} {}", there.x, there.y, there.z));
        self.friend_does(there, here + Vec3::Y * 1.2, 0, Vec::new());
        self.until("the players face to face", |w| {
            let mut players = w.query::<&Player>();
            players.iter(w).all(|p| p.position.x.abs() < 8.0)
        });
        self.frames(30);

        self.mark("the fight begins");
        // a block placed beside the friend, then mined, its cracks growing
        let block = self.cell(4, FLOOR + 1, 2).floor().as_ivec3();
        self.tap(KeyCode::Digit2);
        self.look(self.cell(4, FLOOR, 2) + Vec3::Y * 0.5);
        self.frames(2);
        self.click(MouseButton::Right);
        let there_is = move |w: &mut World| {
            let map = &w.resource::<ClientWorldMap>().blocks;
            map.get_block(block).is_some()
        };
        self.until("the block placed", there_is);
        self.tap(KeyCode::Digit1);
        self.look(self.cell(4, FLOOR + 1, 2));
        self.doing(|h| h.button_down(MouseButton::Left));
        self.frames(12);
        self.picture("mining");
        self.until("the block mined", move |w| !there_is(w));
        self.doing(|h| h.button_up(MouseButton::Left));

        self.mark("the block mined");
        // blows given and taken
        self.look(there + Vec3::Y * 1.2);
        self.frames(1);
        self.click(MouseButton::Left);
        self.until("the friend hurt", |w| {
            let mut players = w.query_filtered::<&Player, Without<CurrentPlayerMarker>>();
            players.single(w).unwrap().health < MAX_HEALTH
        });
        // it answers from where the blow threw it, nearer again
        (self.friend).say(&format!("/tp {} {} {}", there.x, there.y, there.z));
        // as soon as it stands again after the blow
        for _ in 0..20 {
            self.friend.click();
            self.frames(6);
            if self.me().health < MAX_HEALTH {
                break;
            }
        }
        assert!(self.me().health < MAX_HEALTH, "a blow of the friend");
        self.picture("blows");
        // thrown by the blow, the player lands in a roll, its key pressed as it falls
        self.until("the player falling back from the blow", |w| {
            let mut players = w.query_filtered::<&Player, With<CurrentPlayerMarker>>();
            let player = players.single(w).unwrap();
            player.fencing.thrown && player.velocity.y < 0.0
        });
        self.tap(self.key_of(GameAction::SlideOrRoll));
        self.until("a roll", |w| {
            let mut players = w.query_filtered::<&Player, With<CurrentPlayerMarker>>();
            players.single(w).unwrap().footwork.roll_ms > 0
        });
        self.frames(6);
        self.picture("roll");

        self.mark("the blows");
        // the friend shoots at the bridge beyond the player: a fireball that blows it up, or an
        // arrow; that of the goal before may still be falling from the bridge it was stuck in
        let shots = |w: &mut World| -> BTreeSet<u128> {
            let mut mobs = w.query::<&Mob>();
            mobs.iter(w).map(|mob| mob.id).collect()
        };
        let before = shots(self.h.world_mut());
        let target = self.cell(9, FLOOR, 2);
        match variant {
            Variant::Breach => {
                self.friend_does(there, target, 2, vec![NetworkAction::RightClick]);
                self.frames(2);
                self.friend_does(there, target, 2, Vec::new());
            }
            Variant::Classic => {
                self.friend_does(there, target, 2, vec![NetworkAction::RightClick]);
                self.frames(30);
                self.picture("bow");
                self.friend_does(there, target, 2, Vec::new());
            }
        }
        self.until("a shot in flight", |w| !shots(w).is_subset(&before));
        self.picture("shot");
        self.frames(10);
        // the friend places a block of its own, and goes on looking at the player
        self.friend_does(
            there,
            self.cell(2, FLOOR, 2) + Vec3::Y * 0.5,
            1,
            vec![NetworkAction::RightClick],
        );
        self.frames(6);
        self.friend_does(there, here + Vec3::Y * 1.2, 1, Vec::new());

        self.mark("the shot");
        // along a free side of the bridge, sword in hand: a dodge, then a run and a slide
        let lane = self.feet(8, FLOOR + 1, -3);
        self.say(&format!("/tp {} {} {}", lane.x, lane.y, lane.z));
        self.until("the player on the free side", move |w| {
            let mut players = w.query_filtered::<&Player, With<CurrentPlayerMarker>>();
            let player = players.single(w).unwrap();
            player.on_ground && player.position.distance(lane) < 1.2
        });
        self.look(self.cell(-11, FLOOR + 2, -3));
        let slide = self.key_of(GameAction::SlideOrRoll);
        let sprint = self.key_of(GameAction::Sprint);
        if !self.the_player_scores() {
            self.tap(self.key_of(GameAction::ToggleViewMode));
            assert_eq!(
                *self.h.world().resource::<ViewMode>(),
                ViewMode::ThirdPerson
            );
        }
        self.doing(|h| h.key_down(KeyCode::KeyW));
        self.tap(slide);
        self.frames(4);
        self.picture("dodge");
        self.frames(8);
        self.doing(|h| h.key_down(sprint));
        self.frames(20);
        self.doing(|h| h.key_down(slide));
        self.until("a slide", |w| {
            let mut players = w.query_filtered::<&Player, With<CurrentPlayerMarker>>();
            players.single(w).unwrap().footwork.sliding
        });
        self.frames(6);
        self.picture("slide");
        self.frames(6);
        self.doing(|h| h.key_up(slide));
        self.doing(|h| h.key_up(sprint));
        self.doing(|h| h.key_up(KeyCode::KeyW));

        self.mark("the slide");
        if !self.the_player_scores() {
            let (door, goal) = (self.feet(16, FLOOR + 1, 0), self.cell(21, FLOOR + 2, 0));
            (self.friend).say(&format!("/tp {} {} {}", door.x, door.y, door.z));
            self.until("the friend before the goal", move |w| {
                let mut players = w.query_filtered::<&Player, Without<CurrentPlayerMarker>>();
                players.single(w).unwrap().position.distance(door) < 2.0
            });
            self.friend_does(door, goal, 0, vec![NetworkAction::MoveForward]);
            self.until("the goal of the friend and its replay", |w| {
                w.resource::<Replays>().plays()
            });
            self.friend_does(door, goal, 0, Vec::new());
            self.mark("the goal");
            return;
        }
        // to the base of the friend, and into its goal, on foot
        let door = self.feet(-16, FLOOR + 1, 0);
        self.say(&format!("/tp {} {} {}", door.x, door.y, door.z));
        self.until("the player before the goal", move |w| {
            let mut players = w.query_filtered::<&Player, With<CurrentPlayerMarker>>();
            let player = players.single(w).unwrap();
            player.position.distance(door) < 2.0
        });
        self.look(self.cell(-21, FLOOR + 2, 0));
        self.doing(|h| h.key_down(KeyCode::KeyW));
        self.until("the goal and its replay", |w| {
            w.resource::<Replays>().plays()
        });
        self.mark("the goal");
        self.h.key_up(KeyCode::KeyW);
    }

    /// Whether the goal played for is the player's: the next one is its friend's.
    fn the_player_scores(&self) -> bool {
        self.goals == 1
    }

    /// The frames of the game in the window of the replay that plays, at their moments of the
    /// replay, and the pictures taken at them.
    fn window(&mut self) -> Vec<Drawn> {
        let replays = self.h.world().resource::<Replays>();
        let reel = &replays.playing.as_ref().expect("a replay").reel;
        let tape = replays.tape.frames();
        // the reel is the end of the tape, its moments counted from its own start
        let lead = tape.len() - reel.frames.len();
        let mut pictured = Vec::new();
        let mut window = Vec::new();
        for index in reel.start..reel.end {
            let (live, at) = (tape[lead + index].at, reel.frames[index].at);
            // two frames at one moment, the second one whole
            if window.last().is_some_and(|last: &Drawn| last.at == at) {
                continue;
            }
            let game = self.game.iter().find(|frame| frame.at == live);
            let game = game.expect("every frame of the window was drawn by the game");
            let pictures = self.pictured.iter().filter(|(_, moment)| *moment == live);
            pictured.extend(pictures.map(|(name, _)| (name.clone(), at)));
            window.push(Drawn { at, ..game.clone() });
        }
        self.pictured = pictured;
        window
    }
}

/// Where the replay that plays is: its stage, its pass and its moment.
fn playing(world: &World) -> Option<(Stage, u32, f64)> {
    let playing = world.resource::<Replays>().playing.as_ref()?;
    Some((playing.stage, playing.pass, playing.at))
}

/// Slowed down, the replay draws pictures between two frames of the game: each player on its way
/// from the one to the other, with the blocks, the cracks, the hearts and the hands of the first.
/// A player put back where it was is drawn farther on its way until then, which no frame may show.
#[track_caller]
fn assert_between_two_frames(world: &mut World, at: f64, own: PlayerId, window: &[Drawn]) {
    let after = window.partition_point(|frame| frame.at < at);
    let (from, to) = (&window[after - 1], &window[after]);
    let before = &window[after.saturating_sub(2)];
    let replay = drawn(world, at, own, Some(from));
    assert!(replay.blocks == from.blocks && replay.cracks == from.cracks);
    assert!(from.players.keys().eq(replay.players.keys()));
    for (id, body) in &replay.players {
        let (a, b) = (&from.players[id], &to.players[id]);
        let place = |body: &Body| body.place.translation;
        let way = place(a).distance(place(b)) + 0.05;
        let between =
            place(a).distance(place(body)) <= way && place(body).distance(place(b)) <= way;
        let goes_on = (before.players.get(id)).is_some_and(|before| {
            let gone = place(a) - place(before);
            let on = place(body) - place(a);
            on.dot(gone) > 0.0 && on.length() <= gone.length() + 0.05
        });
        assert!(
            between || goes_on,
            "{id} at {:?}, between {:?} and {:?}",
            place(body),
            place(a),
            place(b)
        );
        assert_eq!(
            (a.health, a.held, a.dead),
            (body.health, body.held, body.dead)
        );
    }
}

/// Compares the replay drawn now with the frame of `window` at the same moment, if one is: its
/// rank, once they are the same.
#[track_caller]
fn compare(
    world: &mut World,
    own: PlayerId,
    window: &[Drawn],
    last: &mut Option<Drawn>,
    name_of: &BTreeMap<PlayerId, String>,
) -> Option<usize> {
    let (stage, pass, at) = playing(world)?;
    // nothing shows of the scene while it is set, and all of it as soon as it plays
    let mut covers = world.query_filtered::<&ComputedStackIndex, With<SceneCover>>();
    let cover = covers.iter(world).next().map(|node| node.0);
    let setting =
        stage == Stage::Lead || (pass == 0 && matches!(stage, Stage::Laying | Stage::Rewind));
    assert_eq!(cover.is_some(), setting);
    if let Some(cover) = cover {
        // over the plates of the players and the red of a hurt, under the panel
        let mut under = world
            .query_filtered::<&ComputedStackIndex, Or<(With<PlateLook>, With<HurtVignette>)>>();
        assert!(under.iter(world).all(|node| node.0 < cover));
        let mut panels = world.query_filtered::<&ComputedStackIndex, With<ReplayPanel>>();
        assert!(panels.iter(world).all(|node| node.0 > cover));
        // nor is anything heard of it
        assert!(world.resource::<Messages<PlaySound>>().is_empty());
        assert!(world.resource::<Messages<PlayNamedSound>>().is_empty());
    }
    if stage != Stage::Playing {
        return None;
    }
    let end = window.len() - 1;
    let held = at > window[end].at + 1e-5;
    let at_a_frame = |frame: &Drawn| (frame.at - at).abs() < 1e-5;
    let index = if held {
        end
    } else if let Some(index) = window.iter().position(at_a_frame) {
        index
    } else {
        assert_between_two_frames(world, at, own, window);
        return None;
    };
    let replay = drawn(world, at, own, last.as_ref());
    let mut game = window[index].clone();
    if held {
        // the last picture stays, but for what was about to go: a blast fades, a shot that landed
        // is gone
        let fades = std::iter::zip(replay.flashes.iter().rev(), game.flashes.iter().rev());
        assert!(replay.flashes.len() <= game.flashes.len());
        assert!(fades.into_iter().all(|(now, then)| now <= then));
        game.flashes.clone_from(&replay.flashes);
        (game.mobs).retain(|id, (kind, _)| replay.mobs.contains_key(id) || !kind.ends_with(LANDED));
    }
    let game = &game;
    let mut differences = game.differences(&replay);
    // the hearts on the panel are those of each player in this frame of the game
    for (id, body) in &game.players {
        let health = if body.dead { 0 } else { body.health };
        let shown = replay.hearts.get(&name_of[id]);
        if shown != Some(&health) {
            differences.push(format!(
                "the hearts of {id}: {shown:?} for a health of {health}"
            ));
        }
    }
    let through = world.resource::<ReplayEyes>().0;
    let through = through.map(|eyes| world.get::<Player>(eyes).unwrap().id);
    // through the eyes of the player, the picture is the one it saw
    let own_eyes = through == Some(DOUBLE);
    if own_eyes
        && game.first_person
        && (!near(&game.camera, &replay.camera) || (game.fov - replay.fov).abs() > CLOSE)
    {
        differences.push(format!(
            "the eyes of the player: {:?} {} in the game, {:?} {} in the replay",
            game.camera, game.fov, replay.camera, replay.fov
        ));
    }
    if let Some(player) = through {
        // through any eyes, the camera is in the head of the player, turned as it looks, unless
        // the game drew it elsewhere (a roll carries it ahead), and its hand shows what it holds
        let id = if player == DOUBLE { own } else { player };
        let body = &game.players[&id];
        let head = replay.camera.translation - body.place.translation;
        let turned = same_turn(replay.camera.rotation, body.look);
        let as_in_the_game = own_eyes && game.first_person;
        let in_the_head = head.xz().length() <= 0.5 && (0.0..1.2).contains(&head.y);
        if !as_in_the_game && (!in_the_head || !own_eyes && !turned) {
            differences.push(format!(
                "the eyes of {id}: {:?} for a player at {:?} looking {:?}",
                replay.camera, body.place, body.look
            ));
        }
        if !body.dead && replay.hands[0].is_none() {
            differences.push(format!("no hand before the eyes of {id}"));
        }
        // what it held for a while, its hand has had the time to bring up
        let while_ago = game.at - 0.6;
        let settled = window[0].at <= while_ago
            && (window[..=index].iter().rev())
                .take_while(|frame| frame.at >= while_ago)
                .all(|frame| frame.players[&id].held == body.held);
        let shown = replay.hands[0].and_then(|hand| hand.held);
        if settled && shown.map(|held| held.item) != body.held.map(|held| held.item) {
            differences.push(format!(
                "the hand before the eyes of {id}: {shown:?} for {:?}",
                body.held
            ));
        }
    }
    if own_eyes && game.first_person {
        let same = std::iter::zip(game.hands, replay.hands).all(|hands| match hands {
            (Some(a), Some(b)) => {
                (a.held, a.draw) == (b.held, b.draw)
                    && near(&a.place, &b.place)
                    && near(&a.grip, &b.grip)
            }
            (a, b) => a.is_none() == b.is_none(),
        });
        if !same || (game.red - replay.red).abs() > 0.02 {
            differences.push(format!(
                "the hands: {:?}, the red of a hurt {} in the game, {:?}, {} in the replay",
                game.hands, game.red, replay.hands, replay.red
            ));
        }
    }
    // the camera has every player alive in its picture, but the one whose eyes it looks through
    for (id, body) in &replay.players {
        let own = if *id == own { DOUBLE } else { *id };
        let expected = !body.dead && Some(own) != through;
        if body.seen != expected {
            differences.push(format!("the model of {id} in the picture: {}", body.seen));
        }
    }
    if !differences.is_empty() {
        let staged = world.resource::<RemoteClock>().staged;
        let drawn = staged.map(|staged| (staged.tick, staged.frame));
        let mut others = world.query::<(&Player, &RemoteMotion)>();
        let newest: Vec<_> = (others.iter(world))
            .map(|(player, motion)| (player.id, motion.newest().map(|state| state.tick)))
            .collect();
        panic!(
            "the frame {index} of {} (pass {pass}), {} s after it, the others drawn at {drawn:?}, \
             their last states {newest:?}:\n{}",
            window.len(),
            at - window[index].at,
            differences.join("\n")
        );
    }
    *last = Some(replay);
    Some(index)
}

/// The window holds what the fight did: nothing was left out of what is compared.
fn assert_the_window_holds_the_fight(
    window: &[Drawn],
    own: PlayerId,
    scorer: PlayerId,
    variant: Variant,
) {
    let friend = *window[0].players.keys().find(|&&id| id != own).unwrap();
    let changes = |what: &dyn Fn(&Drawn) -> bool| {
        window.iter().any(what) && window.iter().any(|frame| !what(frame))
    };
    assert!(
        changes(&|f| !f.cracks.is_empty()),
        "cracks in a block mined"
    );
    let shot = |f: &Drawn| (f.mobs.keys()).any(|id| !window[0].mobs.contains_key(id));
    assert!(window.iter().any(shot), "a shot in flight");
    let blocks: Vec<usize> = window.iter().map(|frame| frame.blocks.len()).collect();
    assert!(
        blocks.windows(2).any(|pair| pair[1] > pair[0]),
        "a block placed"
    );
    assert!(
        blocks.windows(2).any(|pair| pair[1] < pair[0]),
        "a block broken"
    );
    if variant == Variant::Breach {
        // a fireball takes several blocks at once
        assert!(
            blocks.windows(2).any(|pair| pair[1] + 2 < pair[0]),
            "a blast in the bridge"
        );
    } else {
        assert!(
            changes(&|f| f.players[&friend].pose.bow_draw_ms > 0),
            "a bow drawn"
        );
    }
    for id in [own, friend] {
        let held: BTreeSet<String> = window
            .iter()
            .map(|f| format!("{:?}", f.players[&id].held))
            .collect();
        assert!(
            held.len() > 1,
            "the player {id} changed what it holds: {held:?}"
        );
        assert!(
            changes(&|f| f.players[&id].health < MAX_HEALTH),
            "the player {id} hurt"
        );
        let blows = |f: &Drawn| f.players[&id].pose.hand_uses;
        assert!(
            window.iter().any(|f| blows(f) != blows(&window[0])),
            "a blow of {id}"
        );
    }
    assert!(
        changes(&|f| f.players[&own].pose.footwork.sliding),
        "a slide"
    );
    assert!(
        changes(&|f| f.players[&own].stands.tumble > 0.0),
        "the model of the player turned over in a roll"
    );
    let lowest = (window.iter()).map(|f| f.players[&own].body.scale.y);
    assert!(
        lowest.fold(1.0, f32::min) < 0.9,
        "the body lowered by the slide"
    );
    let dodges = |f: &Drawn| f.players[&own].pose.fencing.dodges;
    assert!(
        window.iter().any(|f| dodges(f) != dodges(&window[0])),
        "a dodge"
    );
    let arm = |f: &Drawn| f.players[&friend].stands.right_arm.x;
    assert!(
        window
            .iter()
            .any(|f| (arm(f) - arm(&window[0])).abs() > 0.1),
        "the arm of the friend's model swung"
    );
    // it ends with the scorer in the goal, and never shows the pens they were put in
    let last = &window.last().unwrap().players[&scorer];
    assert!(
        last.place.translation.y < FLOOR as f32 + 1.0 + PLAYER_HEIGHT / 2.0 - 0.5,
        "falling into the goal, below the floor before it: {last:?}"
    );
    for frame in window {
        for body in frame.players.values() {
            assert!(
                body.place.translation.y < PENS,
                "a player in its pen: {body:?}"
            );
        }
    }
}

/// Plays a goal of The Pass in `variant`, its replay three times over, then a second goal, whose
/// replay both players skip, and the replay saved, from the menu.
fn every_frame_of_a_goal_is_played_again(variant: Variant) {
    let mut duel = Duel::start(variant);
    duel.fight(variant);
    let own = duel.own;
    let window = duel.window();
    let friend = *window[0].players.keys().find(|&&id| id != own).unwrap();
    assert_the_window_holds_the_fight(&window, own, own, variant);
    let names = BTreeMap::from([(own, duel.me().name), (friend, "Friend".to_string())]);

    // The first goal: three passes, each frame compared in each of them, seen from behind, then
    // through the eyes of the scorer, then through those of its friend, by the keys of the panel.
    // The server runs three ticks while the client plays one, as a slow machine would: no pass is
    // cut short for it
    let mut compared = vec![BTreeSet::new(); 3];
    let mut seen_through = vec![BTreeSet::new(); 3];
    let mut last = None;
    let mut frames = 0;
    let mut pictures = duel.pictured.clone();
    let mut turned = 0;
    loop {
        duel.steps();
        if frames % duel.pace == 0 {
            duel.step();
            duel.step();
        }
        duel.h.frames(1);
        frames += 1;
        assert!(frames < 60 * 120 * duel.pace, "the replay ends");
        let Some((stage, pass, at)) = playing(duel.h.world()) else {
            panic!("the replay ended before its passes, at the frame {frames}");
        };
        if stage == Stage::Over {
            break;
        }
        // the view turns between two passes, for the frames compared to be of one view
        if pass > turned {
            assert_ne!(stage, Stage::Playing);
            turned = pass;
            if pass == 1 {
                duel.look_through_the_eyes();
            } else {
                duel.press(GameAction::SpectateNext);
            }
            continue;
        }
        let world = duel.h.world_mut();
        let Some(index) = compare(world, own, &window, &mut last, &names) else {
            continue;
        };
        compared[pass as usize].insert(index);
        let eyes = world.resource::<ReplayEyes>().0;
        seen_through[pass as usize].insert(eyes.map(|eyes| {
            let player = world.get::<Player>(eyes).unwrap().id;
            if player == DOUBLE {
                own
            } else {
                player
            }
        }));
        let pictured = pictures
            .iter()
            .position(|(_, moment)| (moment - at).abs() < 1e-5);
        if let Some((name, _)) = pictured.filter(|_| pass == 1).map(|i| pictures.remove(i)) {
            duel.shoot(&format!("{name}_replay"));
        } else if let (Some(picture), 0) = (pictured, pass) {
            duel.shoot(&format!("{}_auto", pictures[picture].0));
        }
    }
    for (pass, compared) in compared.iter().enumerate() {
        assert_eq!(
            compared.len(),
            window.len(),
            "the pass {} of the replay draws every frame of the game",
            pass + 1
        );
    }
    let views = [None, Some(own), Some(friend)];
    assert_eq!(
        seen_through,
        views.map(|eyes| BTreeSet::from([eyes])),
        "from the camera that places itself, then through the eyes of each player"
    );
    println!(
        "{variant:?}: {} frames of the game, each drawn again the same in the 3 passes of the replay",
        window.len()
    );

    // The last picture stays until the friend saw its passes too
    let over = |w: &World| playing(w).map(|(stage, ..)| stage);
    duel.frames(60);
    assert_eq!(
        over(duel.h.world()),
        Some(Stage::Over),
        "the friend watches"
    );
    duel.friend.say("/replayed over");
    let mut left = 0;
    duel.until("the end of the replay", |w| {
        left += 1;
        over(w).is_none()
    });
    assert!(left < 60, "over as both saw it: {left} frames");

    // The game goes on from the bases, the bridge gone
    duel.until("the next point", |w| {
        let mut players = w.query::<&Player>();
        on_their_bases(players.iter(w))
    });
    duel.frames(30);
    assert!(!duel.game.last().unwrap().players.contains_key(&DOUBLE));

    // The second goal is played again too, until both players saw enough of it
    duel.pictured.clear();
    duel.fight(variant);
    let window = duel.window();
    assert_the_window_holds_the_fight(&window, own, friend, variant);
    assert!(window.iter().any(|f| f.first_person) && window.iter().any(|f| !f.first_person));
    duel.frames(60);
    // the key of the next player goes round the two players, and no one else
    duel.look_through_the_eyes();
    let mut round = Vec::new();
    for _ in 0..3 {
        duel.frames(2);
        let world = duel.h.world();
        let eyes = world
            .resource::<ReplayEyes>()
            .0
            .expect("the eyes of a player");
        round.push(world.get::<Player>(eyes).unwrap().id);
        duel.press(GameAction::SpectateNext);
    }
    assert_eq!(round, [friend, DOUBLE, friend], "the scorer first");
    duel.h.click(&L::lang("replay.save"));
    duel.h.wait_until("the replay saved", SERVER, |w| {
        let playing = w.resource::<Replays>().playing.as_ref();
        playing.is_some_and(|playing| playing.saved.is_some())
    });
    let seen = duel.key_of(GameAction::ToggleReady);
    duel.tap(seen);
    let votes = |w: &mut World| {
        let playing = w.resource::<Replays>().playing.as_ref();
        playing.map(|playing| (playing.view.votes, playing.view.voters))
    };
    duel.until("the vote of the player", |w| votes(w) == Some((1, 2)));
    duel.frames(120);
    assert_eq!(
        votes(duel.h.world_mut()),
        Some((1, 2)),
        "one of two is not enough"
    );
    duel.friend.say("/replayed");
    let mut left = 0;
    duel.until("the replay skipped", |w| {
        left += 1;
        votes(w).is_none()
    });
    assert!(left < 60, "skipped at once by the last vote: {left} frames");

    // The replay saved plays again from the menu, every frame the same once more
    let Duel {
        mut h,
        friend,
        clock,
        pace,
        ..
    } = duel;
    clock.release();
    h.world_mut().insert_resource(TimeUpdateStrategy::Automatic);
    h.world_mut().trigger(crate::network::leave::LeaveGame);
    h.wait_for(&L::lang("home.replays"), SERVER);
    friend.leave();
    assert!(h.folder().join(REPLAYS_FOLDER).is_dir());
    h.click(&L::lang("home.replays"));
    h.wait_for(
        &L::marker::<crate::ui::menus::replays::ReplayFileButton>(),
        STARTUP,
    );
    h.click(&L::marker::<crate::ui::menus::replays::ReplayFileButton>());
    h.wait_for_game_state(GameState::Game, SERVER);
    // on a screen that draws more frames, or fewer, than the one of the game
    let pace = 3 - pace;
    h.world_mut()
        .insert_resource(TimeUpdateStrategy::ManualDuration(TICK / pace));
    // from its first pass, then through the eyes of the friend, then of the player
    let mut compared = vec![BTreeSet::new(); 3];
    let mut last = None;
    let mut turned = 0;
    let mut shot = false;
    for _ in 0..60 * 90 * pace {
        h.frames(1);
        let Some((_, pass, _)) = playing(h.world()) else {
            continue;
        };
        if pass == 3 {
            break;
        }
        if pass > turned {
            turned = pass;
            let actions: &[GameAction] = match pass {
                1 => &[GameAction::ToggleViewMode; 2],
                _ => &[GameAction::SpectateNext],
            };
            for action in actions {
                let key = h.world().resource::<KeyMap>().map[action][0];
                h.key_down(key);
                h.key_up(key);
            }
            continue;
        }
        let same = compare(h.world_mut(), own, &window, &mut last, &names);
        compared[pass as usize].extend(same);
        if pass == 0 && !shot && compared[0].len() > window.len() / 2 {
            shot = true;
            let world = h.world_mut();
            world.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
            h.snapshot("saved_replay");
            let world = h.world_mut();
            world.insert_resource(TimeUpdateStrategy::ManualDuration(TICK / pace));
        }
    }
    for (pass, compared) in compared.iter().enumerate() {
        assert_eq!(
            compared.len(),
            window.len(),
            "the pass {} of the replay saved draws every frame of the game",
            pass + 1
        );
    }
    println!(
        "{variant:?}: {} frames of the game, each drawn again the same in 3 passes of the replay saved",
        window.len()
    );
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn every_frame_of_a_duel_of_breach_is_played_again_at_each_goal() {
    every_frame_of_a_goal_is_played_again(Variant::Breach);
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn every_frame_of_a_duel_of_the_classic_pass_is_played_again_at_each_goal() {
    every_frame_of_a_goal_is_played_again(Variant::Classic);
}
