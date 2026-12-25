//! The replays of the rounds of the mini-games (`ServerToClientMessage::Replay`): the client plays
//! again, in its own world, what it drew over the window the server names, as it drew it.
//!
//! The client keeps each of its frames (`tape`), then, for a replay, takes the world back to the
//! start of the window and plays the frames again, at the replay's speed, through the code that
//! drew them in the game (`network::world::update_world_from_network`, `Replays::feed`): the same
//! players, mobs, projectiles, items, effects and blocks, in the same order. The others are drawn
//! at the tick they were drawn at then (`RemoteClock::staged`), and the player of this client,
//! which its own prediction drew, where that put it: it plays as another player, its double
//! (`tape::DOUBLE`), its own body hidden. The virtual clock of the game goes at the speed of the
//! replay, and with it all that lasts a time: a strike of an arm, a flash, a burst.
//!
//! Each pass starts from the scene as it was: the players, mobs, items and effects drawn are taken
//! away (`reset_the_scene`), the map goes back over its changes (`Playing::turn_the_map`), the
//! scene is told again (`Replica::opening`), and what happened in the two seconds before the window
//! plays in short steps, silent and under a cover, until its first picture is whole
//! (`Stage::Lead`): so the smoke of a blast just before is there, as old as it was. After the last
//! frame, the last picture stays until the next pass, or until the server ends the replay.
//!
//! What the server sends of the world while a replay plays does not change what it draws
//! (`Replays::hold`): the state of the world goes on apart (`Reel::closing`), which the game goes
//! back to once the replay ends, then the changes of the map are applied, in order. The camera
//! places itself (`director`), follows a player of the replay, behind it or through its eyes
//! (`view`), or is flown by the player that watches (`fly`).

pub mod director;
pub mod file;
pub mod fly;
pub mod hands;
pub mod hud;
pub mod offline;
pub mod tape;
pub mod view;

use bevy::prelude::*;
use shared::gravity::Gravity;
use shared::messages::{
    DroppedItemsUpdate, ItemRemoval, PlayerId, PlayerMotion, PlayerSnapshot, PlayerStateView,
    ReplayView, ServerToClientMessage,
};
use shared::players::constants::EYE_HEIGHT;
use shared::players::{Player, ViewMode};
use shared::world::{
    global_block_to_chunk_pos, to_local_pos, BlockData, Crack, RemovedChunk, SIX_OFFSETS,
};
use std::collections::HashSet;
use std::time::Duration;

use crate::camera::CameraController;
use crate::mob::{ClientMobs, MobEntities};
use crate::network::buffered_client::PlayerTickInputsBuffer;
use crate::player::accessories::WornAccessories;
use crate::player::armour::Worn;
use crate::player::hand::HeldItem;
use crate::player::interpolation::{RemoteClock, Shown, Staged};
use crate::player::off_hand::OffHandItem;
use crate::player::sim_clock::SimClock;
use crate::player::{CurrentPlayerMarker, PlayerBody};
use crate::state::{GameSet, GameState};
use crate::world::time::{ClientTime, DayStill};
use crate::world::{
    BlockChanged, ChunkLoadEvent, ClientWorldMap, MeshBacklog, WorldRenderRequestUpdateEvent,
};

use tape::{
    Frame, MapChanges, OwnSeen, Picture, Reel, Role, Stood, Tape, Unloaded, DOUBLE, LEAD_NEAR,
};

/// How long the end of the window holds before the next pass, in seconds.
const HOLD_SECONDS: f64 = 0.6;

/// The most of the game a frame of the lead plays, in seconds: far from the window, where the age
/// of a smoke may be a little off, then near it (`tape::LEAD_NEAR`), a tick of the server.
const LEAD_STEP: f64 = 0.05;
const LEAD_STEP_NEAR: f64 = 1.0 / shared::REALTIME_TICKS_PER_SECOND as f64;

/// The speed of the lead: any frame of any screen lasts long enough to play a step of it.
const LEAD_SPEED: f64 = 100.0;

/// What the sums of the times may be off by, in seconds: the clock of the scene counts in
/// nanoseconds. A frame is due at its time whatever that is.
const ROUNDING: f64 = 1e-6;

/// How long before the window the lead stops until the first picture is whole, in seconds.
const LEAD_STOP: f64 = 0.001;

/// The longest a scene led to its window stays covered until its terrain is shown, in seconds.
const LEAD_SECONDS_MOST: f64 = 1.0;

/// How long the game goes on after a replay is asked for, until the tape holds all of its
/// window, in seconds: past it, what the tape holds plays.
const WAIT_SECONDS: f64 = 10.0;

/// The passes of a replay that plays until it is left (`offline`).
pub const ENDLESS: u8 = u8::MAX;

/// The replay the server asked for last, none once it ended it.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct ReplaySent(pub Option<ReplayView>);

/// The tape, and the replay that plays.
#[derive(Resource, Default)]
pub struct Replays {
    pub tape: Tape,
    pub playing: Option<Playing>,
    /// The messages that came while a replay played and change the map, in order: applied once
    /// it ended.
    held: Vec<ServerToClientMessage>,
    /// What the network applies next, before what came: the frames of the replay due, or the
    /// world given back and the changes of its map that waited.
    feed: Vec<ServerToClientMessage>,
    /// When the replay sent was asked for, while the tape does not hold its window yet.
    asked: Option<f64>,
    /// Whether the map was turned back or given back this frame: its changes are not heard.
    pub turning: bool,
}

impl Replays {
    /// Whether a replay plays: the messages of the world wait meanwhile.
    pub fn plays(&self) -> bool {
        self.playing.is_some()
    }

    /// The messages to apply before those that came.
    pub fn take_feed(&mut self) -> Vec<ServerToClientMessage> {
        std::mem::take(&mut self.feed)
    }

    /// What of `message`, which came from the server, is applied now: all of it, but while a
    /// replay plays, when what it tells of the world is kept for its end.
    pub fn hold(&mut self, message: ServerToClientMessage) -> Option<ServerToClientMessage> {
        use ServerToClientMessage as M;
        let Some(playing) = &mut self.playing else {
            return Some(message);
        };
        match tape::role(&message) {
            Role::Screen => Some(message),
            Role::Event => None,
            Role::Time => {
                playing.live_time.tell(&message);
                self.held.push(message);
                None
            }
            Role::Map => {
                self.held.push(message);
                None
            }
            Role::State => {
                // the player of this client keeps its own state, which its prediction needs
                if matches!(&message, M::PlayerState(view) if view.id == playing.reel.own) {
                    return Some(message);
                }
                playing.reel.closing.apply(&message);
                match message {
                    M::PlayerSnapshot(snapshot) if snapshot.own.is_some() => {
                        Some(M::PlayerSnapshot(PlayerSnapshot {
                            others: Vec::new(),
                            ..snapshot
                        }))
                    }
                    _ => None,
                }
            }
        }
    }
}

/// What the camera shows of a replay.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Eyes {
    /// From where the action is best seen, the camera placing itself (`director`).
    #[default]
    Auto,
    /// Behind the player followed, a little above it.
    Behind,
    /// Through the eyes of the player followed, what it holds in its hand.
    Own,
    /// From where the player that watches flies (`fly`).
    Free,
}

/// Where a replay is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    /// The chunks of a saved replay are laid, then shown, before it starts (`offline`).
    Laying,
    /// The scene is taken back to the start of the window, then told again.
    Rewind,
    /// The frames before the window play, quick, silent and under a cover (`Playing::covered`), so
    /// that its first picture has the smoke and the shake of what came just before; then the scene
    /// waits to be whole.
    Lead,
    /// The frames play.
    Playing,
    /// Every pass played: the last picture stays.
    Over,
    /// The world goes back to the end of the tape, then the replay is over.
    Closing,
}

/// The time of the day of the game while a replay shows another one, in ticks, and whether it
/// stands still.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct LiveTime {
    ticks: f64,
    still: bool,
}

impl LiveTime {
    fn tell(&mut self, message: &ServerToClientMessage) {
        match message {
            ServerToClientMessage::TimeSet(tick) => self.ticks = *tick as f64,
            ServerToClientMessage::DayFrozen(frozen) => {
                self.still = frozen.is_some();
                if let Some(tick) = frozen {
                    self.ticks = *tick as f64;
                }
            }
            _ => {}
        }
    }
}

/// A replay that plays: its reel, the view the server sent, where it is, its passes, the player
/// the camera follows and how.
pub struct Playing {
    pub reel: Reel,
    pub view: ReplayView,
    pub stage: Stage,
    /// The frames whose messages are applied.
    pub next: usize,
    /// The frames whose changes the map holds.
    pub turned: usize,
    /// The chunks the game had unloaded that the map holds again for the replay.
    borrowed: HashSet<IVec3>,
    /// Since when its scene, led to the window, waits for its terrain.
    led: Option<f64>,
    /// The moment shown, in seconds of the reel.
    pub at: f64,
    pub pass: u32,
    pub follow: usize,
    pub eyes: Eyes,
    /// The ways of the camera that places itself.
    ways: director::Ways,
    /// The camera as last shown.
    shown: Option<Transform>,
    /// Where the camera that places itself was given back, and for how long it still comes from
    /// there, in seconds of the player.
    given_back: Option<(Transform, f32)>,
    /// How far the stick of the fingers is pushed, to the right and down.
    stick: Vec2,
    /// The file the replay was saved to.
    pub saved: Option<std::path::PathBuf>,
    live_time: LiveTime,
}

impl Playing {
    /// The replay of `reel` as `view` says, from a map that holds the changes of its first
    /// `turned` frames.
    fn new(reel: Reel, view: ReplayView, turned: usize) -> Self {
        Self {
            at: reel.window().0,
            reel,
            view,
            stage: Stage::Rewind,
            next: 0,
            turned,
            borrowed: HashSet::default(),
            led: None,
            pass: 0,
            follow: 0,
            eyes: Eyes::default(),
            ways: director::Ways::default(),
            shown: None,
            given_back: None,
            stick: Vec2::ZERO,
            saved: None,
            live_time: LiveTime::default(),
        }
    }

    /// Whether the scene is being set for a pass: nothing of it is shown, as a cut between two
    /// shots, until its first picture is whole.
    pub fn covered(&self) -> bool {
        match self.stage {
            Stage::Laying | Stage::Lead => true,
            // asked at the end of a pass, whose last picture is still shown
            Stage::Rewind => self.pass == 0,
            Stage::Playing | Stage::Over | Stage::Closing => false,
        }
    }

    /// The pass the picture shown is of.
    fn shown_pass(&self) -> u32 {
        let pass = match self.stage {
            Stage::Rewind => self.pass.saturating_sub(1),
            _ => self.pass,
        };
        pass.min(u32::from(self.view.passes).saturating_sub(1))
    }

    /// The picture shown.
    pub fn picture(&self) -> Picture {
        self.reel.picture(self.at)
    }

    /// The speed the replay plays at.
    fn speed(&self) -> f64 {
        f64::from(self.view.speed).clamp(0.05, 4.0)
    }

    /// Where the lead stops, just before the window.
    fn lead_end(&self) -> f64 {
        self.reel.window().0 - LEAD_STOP
    }

    /// The speed the scene goes at, and the most of it that the next frame plays, in seconds, however
    /// long that frame: a frame of the game that brought something at a time, as it was drawn in the
    /// game, and in the lead a step of it. A screen too slow for that slows the replay down, rather
    /// than have it skip anything; none when the scene stands still.
    fn pace(&self) -> Option<(f64, f64)> {
        let told = (self.reel.frames[..self.reel.end].iter().skip(self.next))
            .filter(|frame| !frame.messages.is_empty())
            .map(|frame| frame.at)
            .take(2)
            .collect::<Vec<_>>();
        let one = match told[..] {
            [first, second] => ((second - 2.0 * ROUNDING).max(first) - self.at).max(ROUNDING),
            _ => f64::INFINITY,
        };
        if self.stage != Stage::Lead {
            return Some((self.speed(), one));
        }
        let left = self.lead_end() - self.at;
        let step = if left > LEAD_NEAR {
            LEAD_STEP
        } else {
            LEAD_STEP_NEAR.min(one)
        };
        (left > 0.0).then_some((LEAD_SPEED, left.min(step)))
    }

    /// Leads the scene on by `delta` seconds, to just before its window at most, and gives whether
    /// it is there: every frame before the window is played then, and none of the window.
    fn lead_on(&mut self, delta: f64) -> bool {
        let end = self.lead_end();
        if self.at + delta >= end - ROUNDING {
            self.at = end;
        } else {
            self.at += delta;
        }
        self.at == end
    }

    /// The players the camera may follow among those `shown`, the local one left out: those the
    /// server named first, this client's own as its double, then the others by their ids.
    pub fn followed(&self, mut shown: Vec<PlayerId>) -> Vec<PlayerId> {
        shown.sort_unstable();
        let own = self.reel.own;
        let id = |player: PlayerId| if player == own { DOUBLE } else { player };
        let mut players: Vec<PlayerId> = self.view.focus.iter().map(|&p| id(p)).collect();
        for &player in &shown {
            if !players.contains(&player) {
                players.push(player);
            }
        }
        players.retain(|player| shown.contains(player));
        players
    }

    /// The player the camera follows among `followed`.
    pub fn current(&self, followed: &[PlayerId]) -> Option<PlayerId> {
        (followed.get(self.follow % followed.len().max(1))).copied()
    }

    /// Applies the messages of the frames up to `until`.
    fn apply_frames(&mut self, until: usize, feed: &mut Vec<ServerToClientMessage>) {
        let until = until.min(self.reel.end);
        for index in self.next..until {
            let messages = self.reel.frames[index].messages.iter();
            feed.extend(messages.map(|message| tape::retarget(message, self.reel.own)));
        }
        self.next = self.next.max(until);
    }

    /// Plays the frames whose moment came: what the server sent in each, and what the map changed.
    fn play_what_is_due(&mut self, world: &mut World, feed: &mut Vec<ServerToClientMessage>) {
        let frames = &self.reel.frames;
        let due = frames.partition_point(|frame| frame.at <= self.at + ROUNDING);
        let due = match self.stage {
            Stage::Lead if self.at == self.lead_end() => self.reel.start,
            Stage::Lead => due.min(self.reel.start),
            _ => due.min(self.reel.end),
        };
        self.apply_frames(due, feed);
        self.turn_the_map(world, due.max(self.turned));
    }

    /// Brings the map to the state it was in after the first `frames` frames: undoes the changes
    /// of those after, from the last, or makes those it does not hold yet again. A chunk unloaded
    /// is laid again as the map goes back, and stays as it goes on: the game had it no more, but
    /// the replay may look there from the eyes of another.
    fn turn_the_map(&mut self, world: &mut World, frames: usize) {
        let frames = frames.min(self.reel.frames.len());
        while self.turned > frames {
            self.turned -= 1;
            let map = &mut self.reel.frames[self.turned].map;
            for unloaded in map.unloaded.iter_mut().rev() {
                let at = unloaded.removed.at;
                unloaded.since = lay_chunk(world, unloaded.removed.clone());
                if unloaded.since.is_none() {
                    self.borrowed.insert(at);
                }
            }
            set_blocks(world, map.blocks.iter().rev().map(|c| (c.at, c.before)));
            set_cracks(world, map.cracks.iter().map(|c| (c.at, c.before)));
        }
        while self.turned < frames {
            let map = &self.reel.frames[self.turned].map;
            set_blocks(world, map.blocks.iter().map(|c| (c.at, c.after)));
            set_cracks(world, map.cracks.iter().map(|c| (c.at, c.after)));
            for unloaded in &map.unloaded {
                if let Some(since) = &unloaded.since {
                    lay_chunk(world, since.clone());
                }
            }
            self.turned += 1;
        }
    }
}

pub fn replay_plugin(app: &mut App) {
    app.init_resource::<Replays>()
        .init_resource::<ReplaySent>()
        .add_systems(OnEnter(GameState::PreGameLoading), forget_the_replays)
        .add_systems(OnExit(GameState::Game), forget_the_replays)
        .add_systems(OnEnter(GameState::Menu), offline::stop_watching)
        .add_systems(
            PreUpdate,
            run_the_replay
                .before(crate::network::setup::poll_network_messages)
                .run_if(in_state(GameState::Game)),
        )
        .add_systems(Last, keep_the_frame.run_if(in_state(GameState::Game)))
        .add_message::<hud::ReplayAsk>()
        .add_systems(
            Update,
            (
                offline::start_watching,
                hud::replay_keys,
                hud::answer_the_asks,
                fly::fly_the_camera,
            )
                .chain()
                // whether the chat has the keys, known for this frame
                .after(GameSet::UiMode)
                .run_if(in_state(GameState::Game)),
        )
        // once the frame has its players: their hearts are those of the moment it draws
        .add_systems(
            PostUpdate,
            (
                hud::draw_the_panel,
                hud::cover_the_scene,
                fly::lay_the_drag_surface,
            )
                .before(bevy::ui::UiSystems::Prepare)
                .run_if(in_state(GameState::Game)),
        )
        .add_plugins(view::view_plugin);
}

/// Forgets the tape and the replay of a session that ended.
fn forget_the_replays(
    mut replays: ResMut<Replays>,
    mut sent: ResMut<ReplaySent>,
    mut time: ResMut<Time<Virtual>>,
    mut clock: ResMut<RemoteClock>,
) {
    if replays.plays() {
        set_the_pace(&mut time, None);
        clock.staged = None;
    }
    *replays = Replays::default();
    sent.0 = None;
}

/// Sets the clock of the scene at the pace of a replay: its speed and the most a frame plays, in
/// seconds (`Playing::pace`); at that of the game without one.
fn set_the_pace(time: &mut Time<Virtual>, pace: Option<(f64, f64)>) {
    let (speed, most) = pace.unwrap_or((1.0, f64::INFINITY));
    let usual = Time::<Virtual>::default().max_delta();
    time.set_relative_speed_f64(speed);
    // Bevy 0.20 bounds what the clock makes of the frame, its length times the speed (0.19
    // bounded the length): at most `most`, and the usual bound of a frame at this speed. A
    // still clock (a speed of 0) makes nothing to bound.
    let bound = most.min(usual.as_secs_f64() * speed);
    time.set_max_delta(
        Duration::try_from_secs_f64(bound)
            .ok()
            .filter(|bound| !bound.is_zero())
            .unwrap_or(usual),
    );
}

/// What the frame drew of the player of this client (`keep_the_frame`).
type OwnDrawn<'a> = (
    &'a Player,
    &'a Transform,
    &'a Children,
    &'a HeldItem,
    &'a OffHandItem,
    &'a Worn,
    &'a WornAccessories,
);

/// Keeps the frame that ends on the tape. While a replay plays, nothing is kept: what changes is
/// the replay's.
#[allow(clippy::too_many_arguments)]
fn keep_the_frame(
    (mut replays, mut world): (ResMut<Replays>, ResMut<ClientWorldMap>),
    target: Res<crate::network::TargetServer>,
    (now, time, remote): (Res<Time<Real>>, Res<ClientTime>, Res<RemoteClock>),
    (inputs, clock): (Option<Res<PlayerTickInputsBuffer>>, Option<Res<SimClock>>),
    own: Query<OwnDrawn, With<CurrentPlayerMarker>>,
    bodies: Query<&Transform, With<PlayerBody>>,
    camera: Query<(&Transform, &Projection), With<CameraController>>,
    models: Query<(
        &Player,
        &crate::player::model::PlayerAnimation,
        &Transform,
        &Children,
    )>,
    (view_mode, away, hurt, frost, hands): (
        Res<ViewMode>,
        Res<crate::camera::staging::CameraAway>,
        Res<crate::player::HurtFeedback>,
        Res<crate::scenery::frost::FrostOnScreen>,
        hands::ViewModelHands,
    ),
) {
    world.blocks.keep_journal(true);
    world.blocks.keep_removed();
    let blocks = world.blocks.take_journal();
    let removed = world.blocks.take_removed();
    let cracks = world.blocks.take_unsent_cracks();
    if replays.plays() {
        return;
    }
    let map = &world.blocks;
    let map = MapChanges {
        // a block changed in the frame its chunk went is as it went with it
        blocks: tape::changes(blocks, |at| {
            let chunk = global_block_to_chunk_pos(&at);
            match removed.iter().rfind(|removed| removed.at == chunk) {
                Some(removed) if !map.is_chunk_loaded(chunk) => {
                    removed.chunk.get(to_local_pos(&at)).copied()
                }
                _ => map.get_block(at).copied(),
            }
        }),
        cracks: tape::changes(cracks, |at| map.crack(at)),
        unloaded: (removed.into_iter())
            .map(|removed| Unloaded {
                removed,
                since: None,
            })
            .collect(),
    };
    let replays = replays.as_mut();
    replays.tape.own = target.session_token;
    let mut seen = None;
    if let Ok((player, transform, children, held, off_hand, worn, accessories)) = own.single() {
        replays.tape.record_view(PlayerStateView {
            id: player.id,
            health: player.health,
            game_mode: player.game_mode,
            death_cause: player.death_cause,
            held: held.0,
            worn: worn.armour,
            passives: accessories.0,
            wings: worn.wings,
            cape: worn.cape,
            off_hand: off_hand.0,
        });
        let look = player.camera_transform.rotation;
        let body = bodies.iter_many(children).matched().next();
        let eye = Transform::from_translation(eye_of(transform, body, player.gravity))
            .with_rotation(look);
        let at_its_eyes = view_mode.is_first_person() && !away.0;
        let (camera, fov) = match camera.single() {
            Ok((camera, Projection::Perspective(lens))) => (*camera, lens.fov),
            Ok((camera, _)) => (*camera, 0.0),
            Err(_) => (eye, 0.0),
        };
        seen = Some(OwnSeen {
            motion: PlayerMotion::of(player),
            position: transform.translation,
            look,
            eye: if at_its_eyes { camera } else { eye },
            fov,
            hurt: hurt.elapsed,
            frost: [frost.strength, frost.flash],
            burns: player.is_burning(),
            hands: at_its_eyes.then(|| hands.seen()),
        });
    }
    let at = now.elapsed_secs_f64();
    replays.tape.end_frame(Frame {
        at,
        drawn: remote.render_tick(at),
        movers: inputs
            .and_then(|inputs| crate::world::movers::live_tick(&inputs, clock.as_deref())),
        time: time.0,
        map,
        own: seen,
        stood: (models.iter())
            .map(|(player, model, transform, children)| {
                let body = bodies.iter_many(children).matched().next();
                let stood = Stood {
                    pose: model.pose,
                    lowered: body.map_or(1.0, |body| body.scale.y),
                    turn: transform.rotation,
                };
                (player.id, stood)
            })
            .collect(),
        ..default()
    });
}

/// Where the eyes of a player drawn at `transform` are, its body (`PlayerBody`) lowered as it
/// sneaks or rolls, in `gravity`.
pub fn eye_of(transform: &Transform, body: Option<&Transform>, gravity: Gravity) -> Vec3 {
    let eyes = body.map_or(Vec3::Y * EYE_HEIGHT, |body| {
        body.translation + Vec3::Y * EYE_HEIGHT * body.scale.y
    });
    transform.translation + gravity.to_world(eyes)
}

/// Starts the replay the server asked for once the tape holds its window, plays its frames as
/// they come due, and gives the world back once it ended.
fn run_the_replay(world: &mut World) {
    let sent = world.resource::<ReplaySent>().0.clone();
    let (now, real) = {
        let time = world.resource::<Time<Real>>();
        (time.elapsed_secs_f64(), time.delta_secs_f64())
    };
    let delta = world.resource::<Time<Virtual>>().delta_secs_f64();
    world.resource_scope(|world, mut replays: Mut<Replays>| {
        let replays = replays.as_mut();
        replays.turning = false;
        match (&sent, &mut replays.playing) {
            (Some(view), None) => {
                let asked = *replays.asked.get_or_insert(now);
                // the window may end a little after it is asked for: the game goes on until then
                if replays.tape.tick() <= view.to && now - asked < WAIT_SECONDS {
                    return;
                }
                replays.asked = None;
                let Some(reel) = replays.tape.reel(view.from, view.to) else {
                    warn!(
                        "The replay of the ticks {} to {} is no longer on the tape",
                        view.from, view.to
                    );
                    // the others do not wait for this client
                    world.write_message(hud::REPLAYED_OVER_COMMAND);
                    world.resource_mut::<ReplaySent>().0 = None;
                    return;
                };
                let held = reel.frames.len();
                replays.playing = Some(Playing::new(reel, view.clone(), held));
            }
            (Some(view), Some(playing)) => {
                if (view.from, view.to) == (playing.reel.from, playing.reel.to) {
                    playing.view = view.clone();
                } else {
                    // another window: the world goes back first
                    playing.stage = Stage::Closing;
                }
            }
            (None, Some(playing)) => playing.stage = Stage::Closing,
            (None, None) => {
                replays.asked = None;
                return;
            }
        }
        let Some(playing) = replays.playing.as_mut() else {
            return;
        };
        if playing.pass == 0 && playing.stage == Stage::Rewind {
            playing.live_time = LiveTime {
                ticks: world.resource::<ClientTime>().0 as f64,
                still: world.get_resource::<DayStill>().is_some_and(|day| day.0),
            };
        }
        if !playing.live_time.still {
            playing.live_time.ticks += real * shared::TICKS_PER_SECOND as f64;
        }
        match playing.stage {
            Stage::Laying => {
                // its chunks are in the map once the network took them
                if replays.feed.is_empty() && offline::chunks_shown(world, playing, now) {
                    playing.stage = Stage::Rewind;
                }
            }
            Stage::Rewind => {
                replays.turning = true;
                reset_the_scene(world);
                replays.feed.extend(playing.reel.forget());
                playing.turn_the_map(world, 0);
                let opening = playing.reel.opening.opening();
                let own = playing.reel.own;
                (replays.feed).extend(opening.iter().map(|message| tape::retarget(message, own)));
                playing.next = 0;
                playing.at = 0.0;
                playing.led = None;
                playing.stage = Stage::Lead;
            }
            Stage::Lead => {
                // once there for a frame: what that frame changed is being meshed
                let shown = playing.led.is_some_and(|since| {
                    let backlog = world.get_resource::<MeshBacklog>();
                    backlog.is_none_or(|backlog| backlog.0 == 0) || now - since > LEAD_SECONDS_MOST
                });
                if shown {
                    playing.stage = Stage::Playing;
                    // the first picture is the first frame of the window, whole
                    playing.at = playing.reel.window().0;
                } else if playing.lead_on(delta) {
                    playing.led.get_or_insert(now);
                }
                playing.play_what_is_due(world, &mut replays.feed);
            }
            Stage::Playing => {
                playing.at += delta;
                playing.play_what_is_due(world, &mut replays.feed);
                if playing.at > playing.reel.window().1 + HOLD_SECONDS * playing.speed() {
                    let passes = playing.view.passes;
                    playing.pass += 1;
                    playing.stage = if passes == ENDLESS || playing.pass < u32::from(passes) {
                        Stage::Rewind
                    } else {
                        // this client played every pass: the server waits for no more of it
                        world.write_message(hud::REPLAYED_OVER_COMMAND);
                        Stage::Over
                    };
                }
            }
            Stage::Over => {}
            Stage::Closing => {
                replays.turning = true;
                reset_the_scene(world);
                replays.feed.extend(playing.reel.forget());
                let frames = playing.reel.frames.len();
                playing.turn_the_map(world, frames);
                // the chunks the game had unloaded go again
                let borrowed = playing.borrowed.drain().collect();
                (replays.feed).push(ServerToClientMessage::ChunkUnloads(borrowed));
                world.resource_mut::<ClientTime>().0 = playing.live_time.ticks as u64;
                let closing = std::mem::take(&mut playing.reel.closing);
                let own = playing.reel.own;
                // the local player never left
                let own_state = |message: &ServerToClientMessage| match message {
                    ServerToClientMessage::PlayerSpawn(spawn) => spawn.id == own,
                    ServerToClientMessage::PlayerState(view) => view.id == own,
                    _ => false,
                };
                let opening = closing.opening();
                (replays.feed).extend(opening.into_iter().filter(|m| !own_state(m)));
                // the time goes on as it was told, not back to when it was
                let held = std::mem::take(&mut replays.held);
                replays.feed.extend(
                    held.into_iter()
                        .filter(|message| !matches!(message, ServerToClientMessage::TimeSet(_))),
                );
                replays.tape.restart(closing);
                replays.playing = None;
                set_the_pace(&mut world.resource_mut(), None);
                world.resource_mut::<RemoteClock>().staged = None;
                // another window starts at the next frame
            }
        }
        if let Some(playing) = &replays.playing {
            let picture = playing.picture();
            world.resource_mut::<ClientTime>().0 = picture.time;
            let pace = playing.pace().unwrap_or((0.0, f64::INFINITY));
            set_the_pace(&mut world.resource_mut(), Some(pace));
            world.resource_mut::<RemoteClock>().staged = Some(Staged {
                tick: picture.drawn.unwrap_or(playing.reel.from as f64),
                frame: picture.frame.unwrap_or(playing.reel.from as f64),
                movers: picture.movers,
                player: picture.own.map(|own| (DOUBLE, shown(&own))),
            });
        }
        // what the replay did to the map is not kept on the tape
        let blocks = &mut world.resource_mut::<ClientWorldMap>().blocks;
        blocks.take_journal();
        blocks.take_unsent_cracks();
        blocks.take_removed();
    });
}

/// How the double of the player of this client is drawn.
fn shown(own: &OwnSeen) -> Shown {
    Shown {
        position: own.position,
        orientation: own.look,
        pose: own.motion.pose,
    }
}

/// Puts a chunk and its cracks in the map, as one the server sends (`network::world`), and gives
/// the one that was there.
fn lay_chunk(world: &mut World, laid: RemovedChunk) -> Option<RemovedChunk> {
    let at = laid.at;
    let mut map = world.resource_mut::<ClientWorldMap>();
    let before = map.blocks.chunk(at).cloned().map(|chunk| RemovedChunk {
        at,
        chunk,
        cracks: map.blocks.cracks_of(at),
    });
    map.blocks.insert_chunk(at, laid.chunk);
    for &(cell, _) in before.iter().flat_map(|before| &before.cracks) {
        map.blocks.set_crack(cell, 0, None);
    }
    for (cell, crack) in laid.cracks {
        map.blocks.set_crack(cell, crack.progress, crack.miner);
    }
    map.chunk_arrived(at);
    world.write_message(ChunkLoadEvent::Loaded(at));
    let around = SIX_OFFSETS.iter().map(|&offset| at + offset);
    world.write_message_batch(
        std::iter::once(at)
            .chain(around)
            .map(WorldRenderRequestUpdateEvent::ChunkToReload),
    );
    before
}

/// Sets each block of `changes`, as an update of the server would (`apply_block_update`): its
/// chunk meshed again, its sounds and its dust.
fn set_blocks(world: &mut World, changes: impl Iterator<Item = (IVec3, Option<BlockData>)>) {
    let mut changed = Vec::new();
    {
        let mut map = world.resource_mut::<ClientWorldMap>();
        for (at, to) in changes {
            let before = map.blocks.get_block(at).copied();
            match to {
                Some(block) => map.blocks.set_block(at, block),
                None => {
                    map.blocks.remove_block(at);
                }
            }
            let after = map.blocks.get_block(at).copied();
            if after != before {
                changed.push(BlockChanged {
                    position: at,
                    before,
                    after,
                    by_local_player: false,
                });
            }
        }
    }
    world.write_message_batch(changed);
}

/// Sets each crack of `changes`, none mending the block.
fn set_cracks(world: &mut World, changes: impl Iterator<Item = (IVec3, Option<Crack>)>) {
    let mut map = world.resource_mut::<ClientWorldMap>();
    for (at, crack) in changes {
        let (progress, miner) = crack.map_or((0, None), |crack| (crack.progress, crack.miner));
        map.blocks.set_crack(at, progress, miner);
    }
}

/// Takes away what is drawn of the world but its blocks and what its opening tells whole
/// (`Replica::opening`): the other players, the mobs, the dropped items, the marks and the ice
/// the mods lay, the pieces of the deaths in flight, the smoke and the light of the blasts and the
/// shake of the camera. The local player stays.
fn reset_the_scene(world: &mut World) {
    let players: Vec<PlayerId> = {
        let mut query = world.query_filtered::<&Player, Without<CurrentPlayerMarker>>();
        query.iter(world).map(|player| player.id).collect()
    };
    for id in players {
        crate::player::remove_player(world, id);
    }
    let mobs = world.resource_mut::<MobEntities>().take_all();
    for entity in mobs {
        if let Ok(entity) = world.get_entity_mut(entity) {
            entity.despawn();
        }
    }
    world.resource_mut::<ClientMobs>().clear();
    let items = world
        .resource::<crate::dropped_items::DroppedItemEntities>()
        .ids();
    if !items.is_empty() {
        world.write_message(DroppedItemsUpdate {
            tick: 0,
            upserts: Vec::new(),
            removals: items
                .into_iter()
                .map(|id| (id, ItemRemoval::Gone))
                .collect(),
        });
    }
    *world.resource_mut::<crate::scenery::Scenery>() = default();
    let mut effects = world.query_filtered::<Entity, Or<(
        With<crate::player::burst::Shard>,
        With<crate::portal::particles::Particle>,
        With<crate::player::burst::Flash>,
        With<crate::mob::dying::Corpse>,
        With<crate::portal::shot::Bolt>,
        With<crate::portal::shot::Trail>,
        With<crate::world::tnt::Flash>,
    )>>();
    let effects: Vec<Entity> = effects.iter(world).collect();
    for effect in effects {
        world.despawn(effect);
    }
    world.insert_resource(crate::world::tnt::CameraShake::default());
    world
        .resource_mut::<crate::player::PlayerNews>()
        .snapshots
        .clear();
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use bevy::time::TimeUpdateStrategy;
    use shared::world::{BlockDirection, BlockId, Chunk};
    use tape::Replica;

    /// The scene is led to its window in the same steps whatever the length of the frames, those of
    /// the game and those of the replay, even uneven, and none of the frames before it is left for
    /// its first picture. Then no frame plays two of those that brought something.
    #[test]
    fn a_pass_is_led_to_its_window_at_any_pace() {
        let screens: [&[u64]; 4] = [&[143], &[16], &[4, 40], &[7, 7, 7, 400]];
        for (recorded, shown) in [30.0, 60.0, 240.0]
            .into_iter()
            .flat_map(|r| screens.map(|s| (r, s)))
        {
            let lead = (tape::LEAD_SECONDS * recorded) as usize;
            let mut playing = playing_of(vec![default(); lead + 10]);
            for (index, frame) in playing.reel.frames.iter_mut().enumerate() {
                frame.at = index as f64 / recorded;
                frame.messages = vec![ServerToClientMessage::TimeSet(0)];
            }
            playing.reel.start = lead;
            playing.stage = Stage::Lead;
            playing.at = 0.0;
            // the clock of the scene, as the game runs it
            let mut app = App::new();
            app.add_plugins(bevy::time::TimePlugin);
            app.update();
            let mut lengths = shown.iter().cycle();
            let mut next = |playing: &Playing| {
                let length = Duration::from_millis(*lengths.next().unwrap());
                app.insert_resource(TimeUpdateStrategy::ManualDuration(length));
                set_the_pace(&mut app.world_mut().resource_mut(), playing.pace());
                app.update();
                app.world().resource::<Time>().delta_secs_f64()
            };
            let (mut world, mut steps) = (a_world(), 0);
            loop {
                let delta = next(&playing);
                assert!(delta <= LEAD_STEP + ROUNDING, "{delta} s in a frame");
                let there = playing.lead_on(delta);
                playing.play_what_is_due(&mut world, &mut Vec::new());
                if there {
                    break;
                }
                steps += 1;
                assert!(steps < 100, "{recorded} frames a second led at {shown:?}");
            }
            assert_eq!(playing.next, lead, "the frames before the window, all told");
            playing.stage = Stage::Playing;
            playing.at = playing.reel.window().0;
            while playing.next < playing.reel.end {
                playing.at += next(&playing);
                let mut told = Vec::new();
                playing.play_what_is_due(&mut world, &mut told);
                assert!(told.len() <= 1, "{} frames in one", told.len());
            }
        }
    }

    #[test]
    fn a_scene_reset_takes_the_trail_of_a_portal_bolt_away() {
        let mut world = World::new();
        world.init_resource::<MobEntities>();
        world.init_resource::<ClientMobs>();
        world.init_resource::<crate::dropped_items::DroppedItemEntities>();
        world.init_resource::<crate::scenery::Scenery>();
        world.init_resource::<crate::player::PlayerNews>();
        let trail = world.spawn(crate::portal::shot::Trail).id();
        reset_the_scene(&mut world);
        assert!(world.get_entity(trail).is_err());
    }

    const CHUNK: IVec3 = IVec3::new(4, 1, 0);
    /// A block of that chunk.
    const THERE: IVec3 = IVec3::new(65, 17, 1);

    fn a_world() -> World {
        let mut world = World::new();
        world.init_resource::<ClientWorldMap>();
        world.init_resource::<Messages<BlockChanged>>();
        world.init_resource::<Messages<ChunkLoadEvent>>();
        world.init_resource::<Messages<WorldRenderRequestUpdateEvent>>();
        let map = &mut world.resource_mut::<ClientWorldMap>().blocks;
        map.insert_chunk(CHUNK, Chunk::new());
        map.set_block(THERE, stone());
        map.keep_journal(true);
        map.keep_removed();
        world
    }

    fn stone() -> BlockData {
        BlockData::new(BlockId::Stone, BlockDirection::Front)
    }

    /// What unloading the chunk is to a frame.
    fn unload(world: &mut World) -> MapChanges {
        let map = &mut world.resource_mut::<ClientWorldMap>().blocks;
        map.remove_chunk(CHUNK);
        let removed = map.take_removed().into_iter();
        MapChanges {
            unloaded: removed
                .map(|removed| Unloaded {
                    removed,
                    since: None,
                })
                .collect(),
            ..default()
        }
    }

    /// A replay of a frame for each of `changes`, whose map holds them all.
    fn playing_of(changes: Vec<MapChanges>) -> Playing {
        let count = changes.len();
        let frames = (changes.into_iter().enumerate())
            .map(|(tick, map)| Frame {
                at: tick as f64,
                tick: tick as u64,
                map,
                ..default()
            })
            .collect();
        let reel = Reel {
            own: 1,
            from: 0,
            to: count as u64 - 1,
            opening: Replica::default(),
            frames,
            start: 0,
            end: count,
            closing: Replica::default(),
        };
        let view = ReplayView {
            from: 0,
            to: count as u64 - 1,
            speed: 1.0,
            focus: Vec::new(),
            passes: 3,
            votes: 0,
            voters: 0,
            voted: false,
            caption: default(),
        };
        Playing::new(reel, view, count)
    }

    /// A replay whose player had `frost` over its screen.
    pub(crate) fn seen_with_frost(frost: [f32; 2]) -> Playing {
        let mut playing = playing_of(vec![default()]);
        playing.reel.frames[0].own = Some(OwnSeen {
            frost,
            ..tape::tests::own_at(0.0)
        });
        playing
    }

    /// What the map holds at `THERE`, none without its chunk, and whether it is cracked.
    fn there(world: &World) -> (Option<Option<BlockData>>, bool) {
        let map = &world.resource::<ClientWorldMap>().blocks;
        let block = (map.is_chunk_loaded(CHUNK)).then(|| map.get_block(THERE).copied());
        (block, map.crack(THERE).is_some())
    }

    /// A chunk the game unloaded in a round, where another player still was, is there again in
    /// its replay, as it was at each moment, and gone once the replay ends.
    #[test]
    fn a_chunk_unloaded_since_is_back_in_the_replay_as_it_was() {
        let mut world = a_world();
        // the game: the block of the chunk is broken, then the chunk goes
        let blocks = {
            let map = &mut world.resource_mut::<ClientWorldMap>().blocks;
            map.remove_block(THERE);
            tape::changes(map.take_journal(), |at| map.get_block(at).copied())
        };
        let broken = MapChanges {
            blocks,
            ..default()
        };
        let mut playing = playing_of(vec![default(), broken, unload(&mut world)]);
        for _ in 0..3 {
            playing.turn_the_map(&mut world, 1);
            assert_eq!(there(&world).0, Some(Some(stone())), "before it is broken");
            playing.turn_the_map(&mut world, 2);
            assert_eq!(there(&world).0, Some(None), "broken, its chunk still there");
            playing.turn_the_map(&mut world, 3);
            assert!(there(&world).0.is_some(), "still seen from another player");
        }
        assert!(
            playing.borrowed.contains(&CHUNK),
            "given back as the replay ends"
        );
    }

    /// A block cracked as its chunk went, whole as the chunk came again, is cracked in the replay
    /// until then, and whole after, and in the game the replay gives back.
    #[test]
    fn a_chunk_that_came_again_is_rid_of_its_old_cracks() {
        let mut world = a_world();
        let map = &mut world.resource_mut::<ClientWorldMap>().blocks;
        map.set_crack(THERE, 90, None);
        let gone = unload(&mut world);
        let map = &mut world.resource_mut::<ClientWorldMap>().blocks;
        map.insert_chunk(CHUNK, Chunk::new());
        map.set_block(THERE, stone());
        let mut playing = playing_of(vec![default(), gone, default()]);
        for _ in 0..3 {
            playing.turn_the_map(&mut world, 0);
            assert_eq!(there(&world), (Some(Some(stone())), true));
            playing.turn_the_map(&mut world, 3);
            assert_eq!(there(&world), (Some(Some(stone())), false));
        }
        assert!(playing.borrowed.is_empty(), "the game has it");
    }
}
