//! The bench of `/claude`: requests a player types (`cases.ron`), each run in a world generated
//! from a fixed seed by a server with no game, with the Claude Code of the computer (or a
//! stand-in), then scored: whether its goal was reached (checks read on the world), the time and
//! the tokens it took (the traces of its threads, `super::trace`), and what a judge sees of the
//! work (three pictures drawn by the server, `super::sketch`, compared with the brief of the
//! request by Claude Code given images). It writes `report.json` and `report.md`, with the
//! pictures and the traces of each request. So that each change of a prompt, a tool or a model
//! becomes a number: `just claude-bench`, docs/how-to/run-the-claude-bench.md.
//!
//! The game of the player is played by the bench: it sends the inputs of a player who stands,
//! or those of Claude's hand while Claude plays the player (`ClaudeNews::Pilot`, as the game plays
//! them), and answers the `look` of the threads with pictures of the server (the game draws them
//! otherwise).

mod judge;
#[cfg(all(test, unix))]
mod tests;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use bevy::math::{IVec3, Vec3};
use bevy::prelude::{App, Transform};
use bevy_renet::{RenetClient, RenetServer};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use shared::claude::{ClaudeNews, ClaudeOrder, ThreadTrace};
use shared::features::FeatureCodec;
use shared::messages::{ChatConversation, PlayerFrameInput, ServerToClientMessage};
use shared::players::game_mode::GameMode;
use shared::players::{Player, PLAYER_HEIGHT};
use shared::world::{BlockId, ChunkMap, WorldSeed};
use shared::{GameFolderPaths, GameServerConfig, SoloHost, CHUNK_SIZE, DAY_DURATION_IN_TICKS};

pub use judge::Verdict;

use super::roles::{Models, Settings, SETTINGS_FILE};
use super::sketch::{self, Palette};
use super::AgentBridge;
use crate::modules::FeatureMessageRouter;
use crate::testing::{connect_local, send_input, tick_app};
use crate::world::data::ServerWorldMap;
use crate::world::generation::WorldGenerator;
use crate::world::simulation::LoadedGenerator;

/// The seed of the world of the bench.
pub const SEED: u32 = 20_261_214;
/// The player who types the requests.
const HOST: u64 = 1;
/// The chunks generated around the origin before a request: the others come as a body walks.
const READY_CHUNKS: i32 = 3;
/// How far the bench looks for dry land, in rings of two chunks around the origin.
const DRY_RINGS: i32 = 12;
/// How far around the player the checks read the world, across and up and down.
const AROUND: i32 = 48;
const BELOW: i32 = 24;
const ABOVE: i32 = 48;
/// The time between two inputs of the game.
const INPUT_MS: u64 = 50;
/// The size of the pictures the threads are answered, as the game draws them.
const LOOK_SIZE: (u32, u32) = (512, 320);

/// A request of the bench, as `cases.ron` writes it.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Case {
    pub id: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub prompt: String,
    /// What a good result looks like, for the judge; none for a request that builds nothing.
    #[serde(default)]
    pub brief: Option<String>,
    #[serde(default)]
    pub mode: Mode,
    #[serde(default)]
    pub time: TimeOfDay,
    /// Where the player stands at the start, in a generated world.
    #[serde(default)]
    pub start: Start,
    /// The seed of the world, `SEED` for none: that of a game a case was made from.
    #[serde(default)]
    pub seed: Option<u32>,
    pub checks: Vec<Check>,
    /// The longest it runs, in minutes of real time.
    #[serde(default = "default_minutes")]
    pub minutes: f32,
    /// The least it runs, in ticks of the world.
    #[serde(default)]
    pub ticks: u64,
    /// Whether it runs on after the threads ended until its checks hold.
    #[serde(default)]
    pub until_checks: bool,
}

fn default_minutes() -> f32 {
    10.0
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Creative,
    Survival,
}

/// Where a request starts, in a generated world.
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
pub enum Start {
    /// The dry land nearest the origin: on the seed of the bench, a sandy islet out at sea,
    /// with no tree near (what the requests of building were made on, and the survival from an
    /// islet).
    #[default]
    Dry,
    /// Dry land in a wood, the nearest to the origin: a request of survival tests the play, not
    /// a crossing of the sea.
    Woods,
    /// The cell of the feet of the player, as it stood in a game (`just claude-run <N> --case`).
    At(i32, i32, i32),
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
pub enum TimeOfDay {
    Morning,
    #[default]
    Noon,
    Dusk,
    Midnight,
    /// The tick of the world of a game.
    Tick(u64),
}

impl TimeOfDay {
    /// The tick of the world: the night is the first half of a day.
    fn tick(self) -> u64 {
        match self {
            Self::Dusk => 0,
            Self::Midnight => DAY_DURATION_IN_TICKS / 4,
            Self::Morning => DAY_DURATION_IN_TICKS / 2,
            Self::Noon => DAY_DURATION_IN_TICKS * 3 / 4,
            Self::Tick(tick) => tick,
        }
    }
}

/// What is read on the world at the end of a request.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub enum Check {
    Changed { min: u32 },
    Laid { block: String, min: u32 },
    Tall { min: i32 },
    Wide { min: i32 },
    Holds { item: String, count: u32 },
    HoldsLike { text: String, count: u32 },
    Alive,
    BodiesAlive,
    Answered,
    Unchanged,
}

/// The requests of `cases.ron`.
pub fn cases() -> Result<Vec<Case>, String> {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/agent/bench/cases.ron");
    let text =
        std::fs::read_to_string(&file).map_err(|err| format!("{}: {err}", file.display()))?;
    ron::de::from_str(&text).map_err(|err| format!("{}: {err}", file.display()))
}

/// The requests named in `pick` by their ids or tags, all for none.
pub fn pick(cases: Vec<Case>, pick: &[String]) -> Vec<Case> {
    if pick.is_empty() {
        return cases;
    }
    cases
        .into_iter()
        .filter(|case| pick.iter().any(|p| *p == case.id || case.tags.contains(p)))
        .collect()
}

/// The world of the bench.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Land {
    /// Generated from `SEED`.
    Generated,
    /// A floor of stone at y = 0, quick to make: for the tests of the bench.
    Flat,
}

/// How the bench runs.
pub struct Options {
    /// The program run instead of the `claude` of the computer: a stand-in, in the tests.
    pub program: Option<PathBuf>,
    /// The model of each part (`claude --model`), none for the default of the CLI.
    pub models: Models,
    /// The model of the judge; none for the default of the CLI.
    pub judge_model: Option<String>,
    /// Whether the judge looks at the work.
    pub judge: bool,
    /// Whether an inspector looks at the work of each agent.
    pub inspection: bool,
    /// The fewest blocks of a work inspected, and the largest build of Claude itself; none for
    /// the defaults of the game (`Settings`).
    pub inspect_from: Option<u64>,
    pub direct_cells: Option<u64>,
    /// How many ticks of the world go by in a second: 1 for real time, 0 as fast as it can.
    pub speed: f32,
    pub land: Land,
    /// The folder of the report.
    pub out: PathBuf,
    /// The assets of the game: the textures of the pictures, the catalogues of `search`.
    pub assets: PathBuf,
}

/// How a check went.
#[derive(Debug, Clone, Serialize)]
pub struct Checked {
    pub check: Check,
    pub ok: bool,
    /// What was found, in words.
    pub got: String,
}

/// How a request went.
#[derive(Debug, Clone, Serialize, Default)]
pub struct Outcome {
    pub id: String,
    pub prompt: String,
    /// Whether every check held.
    pub reached: bool,
    pub checks: Vec<Checked>,
    /// The time it took, in seconds of real time, and in ticks of the world.
    pub seconds: f32,
    pub ticks: u64,
    /// The tokens and the cost of all its threads, its calls of tools and their refusals.
    pub tokens: u64,
    pub output_tokens: u64,
    pub cost_usd: f64,
    pub calls: u32,
    pub refused: u32,
    pub threads: u32,
    /// The verdict of the judge, if it looked.
    pub judge: Option<Verdict>,
    /// From 0 to 100: half the checks that held, half the judge's mark (all the checks when no
    /// judge looked).
    pub score: f32,
    /// What went wrong with the run itself.
    pub error: Option<String>,
    /// It ran out of time with threads at work.
    pub timed_out: bool,
    /// What Claude said in the chat.
    pub said: Vec<String>,
    /// The skills its scripts gave the library, once it reached its goal.
    pub skills: Vec<String>,
    /// The folder of its session of the black box of /claude (`agent::blackbox`), which
    /// `just claude-run --dir <its parent>` reads.
    pub session: Option<PathBuf>,
}

/// Runs `cases`, writes the report in `options.out`, and returns how each went.
pub fn run(cases: &[Case], options: &Options) -> Vec<Outcome> {
    let _ = std::fs::create_dir_all(&options.out);
    let palette = Palette::load(&options.assets);
    let mut outcomes = Vec::new();
    for case in cases {
        println!("BENCH {}: {}", case.id, case.prompt);
        let outcome = run_case(case, options, &palette);
        println!(
            "BENCH {}: {} score {:.0}, {:.0} s, {} tokens, ${:.3}{}",
            case.id,
            if outcome.reached {
                "reached"
            } else {
                "not reached"
            },
            outcome.score,
            outcome.seconds,
            outcome.tokens,
            outcome.cost_usd,
            outcome
                .error
                .as_deref()
                .map(|e| format!(", {e}"))
                .unwrap_or_default(),
        );
        outcomes.push(outcome);
        write_report(&outcomes, options);
    }
    outcomes
}

/// The top block of the column `(x, z)` of `chunks`, from `top` down, and its height.
fn top_block(chunks: &ChunkMap, x: i32, z: i32, top: i32) -> Option<(i32, BlockId)> {
    let bottom = shared::world::depths::WORLD_BOTTOM;
    (bottom..=top)
        .rev()
        .find_map(|y| Some((y, chunks.get_block(IVec3::new(x, y, z))?.id)))
}

/// The corner of the chunk nearest the origin whose column stands dry, in chunks: a request
/// typed at the bottom of the sea tests the water, not the request. The origin if none is near.
pub(crate) fn dry_spot(generator: &WorldGenerator) -> (i32, i32) {
    let bottom = shared::world::depths::WORLD_BOTTOM.div_euclid(CHUNK_SIZE);
    let top = 160 / CHUNK_SIZE;
    let rings = (0..=DRY_RINGS).flat_map(|ring| {
        (-ring..=ring).flat_map(move |x| {
            (-ring..=ring)
                .filter(move |z| x.abs() == ring || z.abs() == ring)
                .map(move |z| (x * 2, z * 2))
        })
    });
    for (x, z) in rings {
        let mut column = ChunkMap::default();
        for y in bottom..=top {
            let at = IVec3::new(x, y, z);
            column.insert_chunk(at, generator.generate_chunk(at));
        }
        let corner = (x * CHUNK_SIZE, z * CHUNK_SIZE);
        let top = top_block(&column, corner.0, corner.1, (top + 1) * CHUNK_SIZE);
        let visibility = top.map(|(_, block)| block.get_visibility());
        if visibility == Some(shared::world::BlockTransparency::Solid) {
            return (x, z);
        }
    }
    (0, 0)
}

/// How far from the origin the woods are looked for along each axis, in blocks: a seed may put it
/// out at sea.
const WOODS_FAR: i32 = 1024;
/// How far around the spot of the woods the land is wooded too, in blocks.
const WOODS_AROUND: i32 = 24;

/// The place nearest the origin in the midst of the woods (by the lie of the land, `horizon`):
/// wooded, and all around it too, for a rock out at sea may bear a single tree. The origin, at
/// the height of the sea, if none is near.
pub(crate) fn woods_spot(generator: &WorldGenerator) -> IVec3 {
    const STEP: i32 = 8;
    let (unloaded, terrain) = (ChunkMap::default(), generator.terrain());
    let sea = shared::world::SEA_LEVEL;
    let wooded = |x, z| {
        crate::agent::brain::horizon::column(&unloaded, Some(terrain), x, z, sea)
            .filter(|column| column.wooded)
    };
    let reach = WOODS_FAR / STEP;
    let mut spots: Vec<(i32, i32)> = (-reach..=reach)
        .flat_map(|x| (-reach..=reach).map(move |z| (x * STEP, z * STEP)))
        .collect();
    spots.sort_by_key(|(x, z)| x * x + z * z);
    spots
        .into_iter()
        .find_map(|(x, z)| {
            let here = wooded(x, z)?;
            let sides = [-WOODS_AROUND, 0, WOODS_AROUND];
            sides
                .iter()
                .all(|dx| sides.iter().all(|dz| wooded(x + dx, z + dz).is_some()))
                .then_some(IVec3::new(x, here.top + 1, z))
        })
        .unwrap_or(IVec3::new(0, sea, 0))
}

/// The column nearest `at` whose top is dry ground to stand on, not a tree: a spot found on
/// the lie of the land may be a trunk or a pond.
fn dry_ground_near(chunks: &ChunkMap, at: IVec3) -> Option<IVec3> {
    let mut near: Vec<IVec3> = (-16..=16)
        .flat_map(|x| (-16..=16).map(move |z| at + IVec3::new(x, 0, z)))
        .collect();
    near.sort_by_key(|cell| (*cell - at).length_squared());
    near.into_iter().find(|cell| {
        top_block(chunks, cell.x, cell.z, 200).is_some_and(|(_, block)| {
            block.get_visibility() == shared::world::BlockTransparency::Solid
                && !crate::agent::brain::horizon::of_tree(block)
        })
    })
}

/// A world for `case`: the land of `options`, the player standing at the origin (the dry land
/// nearest it, in a generated world), looking north.
fn world(case: &Case, options: &Options) -> (ServerWorldMap, Option<Arc<WorldGenerator>>) {
    let mut corner = IVec3::ZERO;
    let (chunks, generator) = match options.land {
        Land::Flat => {
            let mut chunks =
                ChunkMap::with_loaded_region(IVec3::new(-64, -16, -64), IVec3::new(63, 47, 63));
            chunks.fill_box(
                IVec3::new(-64, -16, -64),
                IVec3::new(63, 0, 63),
                BlockId::Stone,
            );
            chunks.take_changed_blocks();
            (chunks, None)
        }
        Land::Generated => {
            crate::testing::generation_at_full_priority();
            let generator = Arc::new(WorldGenerator::new(case.seed.unwrap_or(SEED)));
            let (dry_x, dry_z, at) = match case.start {
                Start::At(x, y, z) => (
                    x.div_euclid(CHUNK_SIZE),
                    z.div_euclid(CHUNK_SIZE),
                    IVec3::new(x, y, z),
                ),
                Start::Dry => {
                    let (x, z) = dry_spot(&generator);
                    (x, z, IVec3::new(x * CHUNK_SIZE, 0, z * CHUNK_SIZE))
                }
                Start::Woods => {
                    let at = woods_spot(&generator);
                    (at.x.div_euclid(CHUNK_SIZE), at.z.div_euclid(CHUNK_SIZE), at)
                }
            };
            corner = at;
            let mut chunks = ChunkMap::default();
            let bottom = shared::world::depths::WORLD_BOTTOM.div_euclid(CHUNK_SIZE);
            let top = 160 / CHUNK_SIZE;
            for x in dry_x - READY_CHUNKS..dry_x + READY_CHUNKS {
                for z in dry_z - READY_CHUNKS..dry_z + READY_CHUNKS {
                    for y in bottom..=top {
                        let at = IVec3::new(x, y, z);
                        chunks.insert_chunk(at, generator.generate_chunk(at));
                    }
                }
            }
            if case.start == Start::Woods {
                corner = dry_ground_near(&chunks, corner).unwrap_or(corner);
            }
            (chunks, Some(generator))
        }
    };
    let ground = match case.start {
        // where the player stood, whatever is under it
        Start::At(_, y, _) if options.land == Land::Generated => y - 1,
        _ => top_block(&chunks, corner.x, corner.z, 200).map_or(0, |(y, _)| y),
    };
    let game_mode = match case.mode {
        Mode::Creative => GameMode::Creative,
        Mode::Survival => GameMode::Survival,
    };
    let mut world_map = ServerWorldMap {
        name: "bench".into(),
        chunks,
        game_mode,
        ..Default::default()
    };
    let center = Vec3::new(
        corner.x as f32 + 0.5,
        ground as f32 + 1.0 + PLAYER_HEIGHT / 2.0,
        corner.z as f32 + 0.5,
    );
    let eyes = center + Vec3::Y * PLAYER_HEIGHT / 3.0;
    let camera = Transform::from_translation(eyes).looking_to(Vec3::new(0.0, -0.3, -1.0), Vec3::Y);
    let mut player = Player::new(HOST, format!("player {HOST}"), center, camera);
    player.game_mode = game_mode;
    world_map.spawn = center;
    world_map.players.insert(HOST, player);
    (world_map, generator)
}

/// The blocks around the origin, to tell what changed.
struct Before {
    min: IVec3,
    size: IVec3,
    blocks: Vec<Option<BlockId>>,
}

impl Before {
    fn read(chunks: &ChunkMap, origin: IVec3) -> Self {
        let min = origin - IVec3::new(AROUND, BELOW, AROUND);
        let size = IVec3::new(AROUND * 2 + 1, BELOW + ABOVE + 1, AROUND * 2 + 1);
        let blocks = cells(min, size)
            .map(|at| chunks.get_block(at).map(|block| block.id))
            .collect();
        Self { min, size, blocks }
    }

    /// The cells that changed, and the block each holds now.
    fn changes(&self, chunks: &ChunkMap) -> Vec<(IVec3, Option<BlockId>)> {
        cells(self.min, self.size)
            .zip(&self.blocks)
            .filter_map(|(at, was)| {
                let now = chunks.get_block(at).map(|block| block.id);
                (now != *was).then_some((at, now))
            })
            .collect()
    }
}

fn cells(min: IVec3, size: IVec3) -> impl Iterator<Item = IVec3> {
    (0..size.y).flat_map(move |y| {
        (0..size.z).flat_map(move |z| (0..size.x).map(move |x| min + IVec3::new(x, y, z)))
    })
}

/// The game of the player, played by the bench.
struct Game {
    app: App,
    host: RenetClient,
    time_ms: u64,
    /// What the server told it of the threads.
    news: Vec<ClaudeNews>,
    /// The last frame of Claude's hand (`ClaudeNews::Pilot`) and the ticks since it came: played
    /// in place of the player's own input, as the game plays it (`ui/hud/claude/pilot.rs` of the
    /// client), for Claude to play the player's body in the bench too.
    pilot: Option<(PlayerFrameInput, u32)>,
}

/// The ticks a frame of Claude's hand is played for when no other comes, as the client's
/// `STALE_STEPS`: then the player stands rather than go on holding keys.
const PILOT_STALE_TICKS: u32 = 3;

impl Game {
    /// A tick: the input of a player who stands, the update of the server, then what it told.
    fn tick(&mut self, palette: &Palette) {
        self.time_ms += INPUT_MS;
        let piloted = match &mut self.pilot {
            Some((frame, idle)) if *idle < PILOT_STALE_TICKS => {
                let mut input = frame.clone();
                // what a frame does once is played once, the actions as many in an input as the
                // server takes
                let sent = frame
                    .inventory_actions
                    .len()
                    .min(shared::MAX_INVENTORY_ACTIONS_PER_INPUT);
                input.inventory_actions = frame.inventory_actions.drain(..sent).collect();
                frame.cast = None;
                *idle += 1;
                input.seq = 0;
                input.time_ms = self.time_ms;
                input.delta_ms = INPUT_MS;
                input.remote_tick = None;
                input.sim_tick = None;
                Some(input)
            }
            _ => None,
        };
        let input = piloted.unwrap_or_else(|| {
            let world_map = self.app.world().resource::<ServerWorldMap>();
            let player = &world_map.players[&HOST];
            PlayerFrameInput {
                time_ms: self.time_ms,
                delta_ms: INPUT_MS,
                camera: player.camera_transform,
                hotbar_slot: player.hotbar_slot,
                ..Default::default()
            }
        });
        send_input(&mut self.app, HOST, input);
        self.app.update();
        let mut server = self.app.world_mut().resource_mut::<RenetServer>();
        if let Ok(packets) = server.get_packets_to_send(HOST) {
            for packet in packets {
                self.host.process_packet(&packet);
            }
        }
        for channel in shared::STC_CHANNELS {
            while let Some(payload) = self.host.receive_message(channel) {
                if let Ok(ServerToClientMessage::Feature(message)) =
                    shared::payload_to_game_message(&payload)
                {
                    match ClaudeNews::decode(&message) {
                        Ok(ClaudeNews::Pilot(mut frame)) => {
                            // the server may make several frames in one tick of the bench: what
                            // the earlier ones did once is kept, not lost under the last one
                            if let Some((earlier, _)) = self.pilot.take() {
                                let mut actions = earlier.inventory_actions;
                                actions.append(&mut frame.inventory_actions);
                                frame.inventory_actions = actions;
                                frame.cast = frame.cast.or(earlier.cast);
                            }
                            self.pilot = Some((*frame, 0));
                        }
                        Ok(ClaudeNews::Piloting(false)) => self.pilot = None,
                        Ok(news) => self.news.push(news),
                        Err(_) => {}
                    }
                }
            }
        }
        // the pictures the threads ask for, drawn here
        for news in std::mem::take(&mut self.news) {
            if let ClaudeNews::Look {
                ticket, from, at, ..
            } = news
            {
                let jpeg = self.picture(palette, from, at);
                let order = ClaudeOrder::Picture {
                    ticket,
                    jpeg: Some(jpeg),
                };
                if let Ok(order) = order.encode() {
                    FeatureMessageRouter::route(self.app.world_mut(), HOST, &order);
                }
            }
        }
    }

    fn picture(&self, palette: &Palette, from: Option<[f32; 3]>, at: Option<[f32; 3]>) -> Vec<u8> {
        let world_map = self.app.world().resource::<ServerWorldMap>();
        let camera = world_map.players[&HOST].camera_transform;
        let from = from.map_or(camera.translation, Vec3::from_array);
        let at = at.map_or(from + camera.forward() * 16.0, Vec3::from_array);
        let picture = sketch::perspective(&world_map.chunks, palette, (from, at), LOOK_SIZE, 70.0);
        let mut jpeg = picture.jpeg();
        jpeg.truncate(shared::claude::PICTURE_BYTES);
        jpeg
    }

    fn bridge(&self) -> &AgentBridge {
        self.app.world().resource::<AgentBridge>()
    }
}

/// Runs `case` and scores it.
fn run_case(case: &Case, options: &Options, palette: &Palette) -> Outcome {
    let mut outcome = Outcome {
        id: case.id.clone(),
        prompt: case.prompt.clone(),
        ..Default::default()
    };
    let dir = options.out.join(&case.id);
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::create_dir_all(&dir);
    let game_folder = dir.join("game");
    let (world_map, generator) = world(case, options);
    let origin = {
        let player = &world_map.players[&HOST];
        (player.position - Vec3::Y * PLAYER_HEIGHT / 2.0)
            .floor()
            .as_ivec3()
    };
    let before = Before::read(&world_map.chunks, origin);
    let mut app = tick_app(world_map, case.time.tick());
    if let Some(generator) = generator {
        app.insert_resource(WorldSeed(case.seed.unwrap_or(SEED)))
            .insert_resource(LoadedGenerator(generator));
    }
    {
        let mut config = app.world_mut().resource_mut::<GameServerConfig>();
        config.is_solo = true;
        config.solo_host = Some(SoloHost::new(HOST));
    }
    *app.world_mut().resource_mut::<GameFolderPaths>() = GameFolderPaths {
        game_folder_path: game_folder.clone(),
        assets_folder_path: options.assets.clone(),
    };
    // the models of the parts, the inspection and the direct mode
    let defaults = Settings::default();
    let settings = Settings {
        models: options.models.clone(),
        inspection: options.inspection,
        inspect_from: options.inspect_from.unwrap_or(defaults.inspect_from),
        direct_cells: options.direct_cells.unwrap_or(defaults.direct_cells),
        // a case measures what was asked: the watch would wake Claude on its own
        initiative: false,
        routines: false,
        watch_minutes: defaults.watch_minutes,
    };
    let agent_dir = game_folder.join(super::AGENT_DIR);
    let written = std::fs::create_dir_all(&agent_dir).and_then(|()| {
        let text = serde_json::to_string_pretty(&settings).unwrap_or_default();
        std::fs::write(agent_dir.join(SETTINGS_FILE), text)
    });
    if let Err(err) = written {
        outcome.error = Some(format!("the settings: {err}"));
        return outcome;
    }
    let host = connect_local(&mut app, HOST);
    app.world_mut()
        .resource_mut::<AgentBridge>()
        .threads
        .program = options.program.clone();
    let mut game = Game {
        app,
        host,
        time_ms: 0,
        news: Vec::new(),
        pilot: None,
    };
    game.app
        .world_mut()
        .resource_mut::<ServerWorldMap>()
        .claude_messages
        .push((HOST, case.prompt.clone()));

    // the run, paced as `speed` asks
    let start = Instant::now();
    let limit = Duration::from_secs_f32(case.minutes * 60.0);
    let mut deaths: HashMap<u64, u32> = HashMap::new();
    let mut dead: HashMap<u64, bool> = HashMap::new();
    let mut ticks = 0u64;
    let mut idle_since: Option<u64> = None;
    loop {
        game.tick(palette);
        ticks += 1;
        {
            let world_map = game.app.world().resource::<ServerWorldMap>();
            for (id, player) in &world_map.players {
                let now = player.is_dead();
                if now && !dead.get(id).copied().unwrap_or_default() {
                    *deaths.entry(*id).or_default() += 1;
                }
                dead.insert(*id, now);
            }
        }
        let working = game.bridge().threads.any_working();
        idle_since = match (working, idle_since) {
            (true, _) => None,
            (false, None) => Some(ticks),
            (false, since) => since,
        };
        let ran = idle_since.is_some_and(|since| ticks - since >= case.ticks.max(20));
        // read every 5 seconds of the world: the checks read some 700 000 cells
        let held = !case.until_checks
            || ticks.is_multiple_of(100) && {
                let checks = check(case, &game, &before, &deaths);
                checks.iter().all(|checked| checked.ok)
            };
        if ran && held {
            break;
        }
        if start.elapsed() > limit {
            outcome.timed_out = working;
            break;
        }
        if options.speed > 0.0 {
            let due = Duration::from_secs_f32(
                ticks as f32 / (shared::TICKS_PER_SECOND as f32 * options.speed),
            );
            if let Some(wait) = due.checked_sub(start.elapsed()) {
                std::thread::sleep(wait);
            }
        }
    }
    outcome.seconds = start.elapsed().as_secs_f32();
    outcome.ticks = ticks;

    // the checks, the traces, the pictures, the judge
    outcome.checks = check(case, &game, &before, &deaths);
    outcome.reached = outcome.checks.iter().all(|checked| checked.ok);
    outcome.said = said(&game);
    let traces = game.bridge().threads.traces();
    let traces: Vec<&ThreadTrace> = traces.iter().map(|(_, _, _, trace)| trace).collect();
    outcome.threads = traces.len() as u32;
    for trace in &traces {
        outcome.tokens += trace.tokens();
        outcome.output_tokens += trace.output_tokens;
        outcome.cost_usd += trace.cost_usd;
        let (calls, refused) = trace.calls();
        outcome.calls += calls;
        outcome.refused += refused;
    }
    let changes = before.changes(&game.app.world().resource::<ServerWorldMap>().chunks);
    let pictures = match area(&changes) {
        Some(area) => {
            let chunks = &game.app.world().resource::<ServerWorldMap>().chunks;
            let views = sketch::views(chunks, palette, area);
            views
                .into_iter()
                .map(|(name, picture)| {
                    let jpeg = picture.jpeg();
                    let _ = std::fs::write(dir.join(format!("{name}.jpg")), &jpeg);
                    (name, jpeg)
                })
                .collect()
        }
        None => Vec::new(),
    };
    // the threads stop: their traces are written whole
    // the scripts of a request reached join the library of every world
    let mut bridge = game.app.world_mut().resource_mut::<AgentBridge>();
    outcome.skills = bridge.keep_skills(None, outcome.reached, "bench");
    let file = game.bridge().threads.trace_file().map(Path::to_path_buf);
    game.app
        .world_mut()
        .resource_mut::<AgentBridge>()
        .threads
        .stop_all();
    if let Some(file) = file {
        let _ = std::fs::copy(file, dir.join("trace.jsonl"));
    }
    outcome.session = newest_session(&game_folder.join(super::AGENT_DIR));
    drop(game);
    if let (true, Some(brief), false) = (options.judge, &case.brief, pictures.is_empty()) {
        match judge::judge(options, &case.prompt, brief, &pictures) {
            Ok(verdict) => outcome.judge = Some(verdict),
            Err(why) => outcome.error = Some(format!("the judge: {why}")),
        }
    }
    outcome.score = score(&outcome);
    let _ = std::fs::write(
        dir.join("outcome.json"),
        serde_json::to_string_pretty(&outcome).unwrap_or_default(),
    );
    // the world itself is not kept: it is big, and the pictures show it
    let _ = std::fs::remove_dir_all(dir.join("game").join("saves"));
    outcome
}

/// The newest session of the black box in the folder `agent_dir` of the bridge.
fn newest_session(agent_dir: &Path) -> Option<PathBuf> {
    let root = agent_dir.join(super::blackbox::SESSIONS_DIR);
    let mut sessions: Vec<PathBuf> = std::fs::read_dir(root)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    sessions.sort();
    sessions.pop()
}

/// What Claude wrote in the chat.
fn said(game: &Game) -> Vec<String> {
    let chat = game.app.world().resource::<ChatConversation>();
    chat.messages
        .iter()
        .filter(|line| line.author == super::claude::NAME)
        .map(|line| line.content.clone())
        .collect()
}

/// The box around the changes, if any.
fn area(changes: &[(IVec3, Option<BlockId>)]) -> Option<(IVec3, IVec3)> {
    let mut cells = changes.iter().map(|(at, _)| *at);
    let first = cells.next()?;
    Some(cells.fold((first, first), |(min, max), at| (min.min(at), max.max(at))))
}

/// The score of `outcome`: half its checks, half its judge's mark, or all its checks without a
/// judge.
fn score(outcome: &Outcome) -> f32 {
    let checks = outcome.checks.len().max(1) as f32;
    let held = outcome.checks.iter().filter(|checked| checked.ok).count() as f32 / checks;
    match &outcome.judge {
        Some(verdict) => 50.0 * held + 5.0 * verdict.score.clamp(0.0, 10.0),
        None => 100.0 * held,
    }
}

/// The items every player and body holds, by name.
fn held(world_map: &ServerWorldMap) -> HashMap<String, u32> {
    let mut held = HashMap::new();
    for player in world_map.players.values() {
        let stacks = player
            .inventory
            .inner
            .values()
            .chain(&player.inventory.floating);
        for stack in stacks {
            *held.entry(stack.item_id.name()).or_default() += stack.nb;
        }
    }
    held
}

/// The checks of `case` on the world of `game`.
fn check(case: &Case, game: &Game, before: &Before, deaths: &HashMap<u64, u32>) -> Vec<Checked> {
    let world_map = game.app.world().resource::<ServerWorldMap>();
    let changes = before.changes(&world_map.chunks);
    let laid = |text: &str| {
        let named = changes.iter().filter_map(|(_, now)| now.as_ref());
        named
            .filter(|block| block.name().unwrap_or_default().contains(text))
            .count() as u32
    };
    let area = area(&changes);
    let size = area.map_or(IVec3::ZERO, |(min, max)| max - min + IVec3::ONE);
    let held = held(world_map);
    let bodies: Vec<u64> = {
        let bodies = &game.bridge().bodies;
        let agents = bodies.agent_bodies().map(|(_, id)| id);
        bodies.claude().into_iter().chain(agents).collect()
    };
    let body_deaths: u32 = bodies.iter().filter_map(|id| deaths.get(id)).sum();
    case.checks
        .iter()
        .map(|check| {
            let (ok, got) = match check {
                Check::Changed { min } => (
                    changes.len() as u32 >= *min,
                    format!("{} changed", changes.len()),
                ),
                Check::Laid { block, min } => {
                    let count = laid(block);
                    (count >= *min, format!("{count} {block}"))
                }
                Check::Tall { min } => (size.y >= *min, format!("{} tall", size.y)),
                Check::Wide { min } => {
                    let wide = size.x.max(size.z);
                    (wide >= *min, format!("{wide} wide"))
                }
                Check::Holds { item, count } => {
                    let has = held.get(item).copied().unwrap_or_default();
                    (has >= *count, format!("{has} {item}"))
                }
                Check::HoldsLike { text, count } => {
                    let has: u32 = held
                        .iter()
                        .filter(|(name, _)| name.contains(text.as_str()))
                        .map(|(_, count)| count)
                        .sum();
                    (has >= *count, format!("{has} *{text}*"))
                }
                Check::Alive => {
                    let died = deaths.get(&HOST).copied().unwrap_or_default();
                    (died == 0, format!("{died} deaths"))
                }
                Check::BodiesAlive => (body_deaths == 0, format!("{body_deaths} deaths of bodies")),
                Check::Answered => {
                    let lines = said(game).len();
                    (lines > 0, format!("{lines} lines in the chat"))
                }
                Check::Unchanged => (changes.is_empty(), format!("{} changed", changes.len())),
            };
            Checked {
                check: check.clone(),
                ok,
                got,
            }
        })
        .collect()
}

/// Writes `report.json` and `report.md` of `outcomes` in `options.out`.
fn write_report(outcomes: &[Outcome], options: &Options) {
    let report = json!({
        "seed": SEED,
        "models": options.models,
        "judge_model": options.judge_model,
        "inspection": options.inspection,
        "inspect_from": options.inspect_from,
        "direct_cells": options.direct_cells,
        "speed": options.speed,
        "cases": outcomes,
        "totals": totals(outcomes),
    });
    let _ = std::fs::write(
        options.out.join("report.json"),
        serde_json::to_string_pretty(&report).unwrap_or_default(),
    );
    let _ = std::fs::write(options.out.join("report.md"), markdown(outcomes, options));
}

fn totals(outcomes: &[Outcome]) -> Value {
    let count = outcomes.len().max(1) as f32;
    let judged = outcomes.iter().filter_map(|o| o.judge.as_ref());
    let (judge_tokens, judge_cost) = judged.fold((0, 0.0), |(tokens, cost), verdict| {
        (tokens + verdict.tokens, cost + verdict.cost_usd)
    });
    let cost: f64 = outcomes.iter().map(|o| o.cost_usd).sum();
    json!({
        "cases": outcomes.len(),
        "reached": outcomes.iter().filter(|o| o.reached).count(),
        "score": outcomes.iter().map(|o| o.score).sum::<f32>() / count,
        "seconds": outcomes.iter().map(|o| o.seconds).sum::<f32>(),
        "tokens": outcomes.iter().map(|o| o.tokens).sum::<u64>(),
        "cost_usd": cost,
        "judge_tokens": judge_tokens,
        "judge_cost_usd": judge_cost,
        "total_cost_usd": cost + judge_cost,
    })
}

/// The report in Markdown: a line per request, then the details of each.
pub fn markdown(outcomes: &[Outcome], options: &Options) -> String {
    let totals = totals(outcomes);
    let mut out = format!(
        "# Bench of /claude\n\nSeed {SEED}, models {}, judge {}, inspection {}, speed {}.\n\n\
         {} of {} reached, mean score {:.0}, {:.0} s, {} tokens, ${:.3}; the judge {} tokens, \
         ${:.3}; ${:.3} in all.\n\n\
         | request | reached | score | judge | time | ticks | tokens | cost | calls (refused) | threads |\n\
         |---|---|---|---|---|---|---|---|---|---|\n",
        models_named(&options.models),
        if options.judge {
            options.judge_model.as_deref().unwrap_or("default")
        } else {
            "none"
        },
        options.inspection,
        options.speed,
        totals["reached"],
        totals["cases"],
        totals["score"].as_f64().unwrap_or_default(),
        totals["seconds"].as_f64().unwrap_or_default(),
        totals["tokens"],
        totals["cost_usd"].as_f64().unwrap_or_default(),
        totals["judge_tokens"],
        totals["judge_cost_usd"].as_f64().unwrap_or_default(),
        totals["total_cost_usd"].as_f64().unwrap_or_default(),
    );
    for o in outcomes {
        out.push_str(&format!(
            "| {} | {} | {:.0} | {} | {:.0} s{} | {} | {} | ${:.3} | {} ({}) | {} |\n",
            o.id,
            if o.reached { "yes" } else { "no" },
            o.score,
            o.judge
                .as_ref()
                .map_or("-".to_string(), |v| format!("{:.1}", v.score)),
            o.seconds,
            if o.timed_out { " (timed out)" } else { "" },
            o.ticks,
            o.tokens,
            o.cost_usd,
            o.calls,
            o.refused,
            o.threads,
        ));
    }
    for o in outcomes {
        out.push_str(&format!("\n## {}\n\n> {}\n\n", o.id, o.prompt));
        for checked in &o.checks {
            let mark = if checked.ok { "ok" } else { "FAILED" };
            out.push_str(&format!(
                "- {mark} `{:?}`: {}\n",
                checked.check, checked.got
            ));
        }
        if !o.skills.is_empty() {
            out.push_str(&format!("- skills kept: {}\n", o.skills.join(", ")));
        }
        if let Some(verdict) = &o.judge {
            out.push_str(&format!(
                "- judge: {:.1}/10, {} ({} tokens, ${:.3})\n",
                verdict.score, verdict.reason, verdict.tokens, verdict.cost_usd
            ));
        }
        if let Some(error) = &o.error {
            out.push_str(&format!("- error: {error}\n"));
        }
        if !o.said.is_empty() {
            out.push_str(&format!("- Claude said: {}\n", o.said.join(" ")));
        }
        if Path::new(&options.out).join(&o.id).join("top.jpg").exists() {
            out.push_str(&format!(
                "\n![top]({0}/top.jpg) ![south-east]({0}/south-east.jpg) ![north-west]({0}/north-west.jpg)\n",
                o.id
            ));
        }
    }
    out
}

/// The models of the parts, for the report: `claude opus, agents sonnet, inspector default`.
fn models_named(models: &Models) -> String {
    let name = |model: &Option<String>| model.clone().unwrap_or_else(|| "default".to_string());
    format!(
        "claude {}, agents {}, inspector {}",
        name(&models.claude),
        name(&models.agents),
        name(&models.inspector)
    )
}

/// The models of the parts: `every` for each (`CLAUDE_BENCH_MODEL`), but those `parts` names,
/// as `claude=opus,agents=sonnet,inspector=haiku` (`CLAUDE_BENCH_MODELS`). An error names a part
/// that is none, or a part given no model.
pub fn models_of(every: Option<String>, parts: Option<&str>) -> Result<Models, String> {
    let mut models = Models {
        claude: every.clone(),
        agents: every.clone(),
        inspector: every,
    };
    for part in parts.unwrap_or_default().split([',', ' ']) {
        if part.is_empty() {
            continue;
        }
        let (name, model) = part
            .split_once('=')
            .filter(|(_, model)| !model.is_empty())
            .ok_or_else(|| format!("{part:?}: write a part and its model, `agents=sonnet`"))?;
        let slot = match name {
            "claude" => &mut models.claude,
            "agents" | "agent" => &mut models.agents,
            "inspector" => &mut models.inspector,
            _ => {
                return Err(format!(
                    "{name:?}: the parts are claude, agents and inspector"
                ))
            }
        };
        *slot = Some(model.to_string());
    }
    Ok(models)
}

/// What the environment asks of a run of `just claude-bench`: `CLAUDE_BENCH_CASES` (ids or tags,
/// by commas), `CLAUDE_BENCH_MODEL` (every part's), `CLAUDE_BENCH_MODELS` (a part's,
/// `claude=opus,agents=sonnet,inspector=haiku`), `CLAUDE_BENCH_JUDGE_MODEL`,
/// `CLAUDE_BENCH_NO_JUDGE`, `CLAUDE_BENCH_NO_INSPECTION`, `CLAUDE_BENCH_INSPECT_FROM`,
/// `CLAUDE_BENCH_DIRECT_CELLS`, `CLAUDE_BENCH_SPEED`, `CLAUDE_BENCH_OUT`, `CLAUDE_BENCH_PROGRAM`
/// (a stand-in for `claude`).
pub fn options_from_env() -> (Vec<String>, Options) {
    let var = |name: &str| {
        std::env::var(name)
            .ok()
            .filter(|value| !value.trim().is_empty())
    };
    let picked = var("CLAUDE_BENCH_CASES")
        .map(|cases| {
            cases
                .split([',', ' '])
                .filter(|c| !c.is_empty())
                .map(String::from)
                .collect()
        })
        .unwrap_or_default();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let stamp = super::memory::stamp(shared::utils::unix_time_ms());
    let stamp: String = stamp
        .trim_end_matches(" UTC")
        .chars()
        .map(|c| if c.is_ascii_digit() { c } else { '-' })
        .collect();
    let options = Options {
        program: var("CLAUDE_BENCH_PROGRAM").map(PathBuf::from),
        models: models_of(
            var("CLAUDE_BENCH_MODEL"),
            var("CLAUDE_BENCH_MODELS").as_deref(),
        )
        .unwrap_or_else(|why| panic!("CLAUDE_BENCH_MODELS: {why}")),
        judge_model: var("CLAUDE_BENCH_JUDGE_MODEL"),
        judge: var("CLAUDE_BENCH_NO_JUDGE").is_none(),
        inspection: var("CLAUDE_BENCH_NO_INSPECTION").is_none(),
        inspect_from: var("CLAUDE_BENCH_INSPECT_FROM").and_then(|blocks| blocks.parse().ok()),
        direct_cells: var("CLAUDE_BENCH_DIRECT_CELLS").and_then(|cells| cells.parse().ok()),
        speed: var("CLAUDE_BENCH_SPEED")
            .and_then(|speed| speed.parse().ok())
            .unwrap_or(1.0),
        land: Land::Generated,
        out: var("CLAUDE_BENCH_OUT")
            .map(PathBuf::from)
            .unwrap_or_else(|| root.join("target/claude-bench").join(stamp)),
        assets: root.join("assets"),
    };
    (picked, options)
}

/// The bench itself, with the Claude Code of the computer: `just claude-bench`.
#[test]
#[ignore = "runs the Claude Code of the computer, signed in: `just claude-bench`"]
fn claude_bench() {
    let (picked, options) = options_from_env();
    let cases = pick(cases().expect("the cases of the bench"), &picked);
    assert!(!cases.is_empty(), "no request named {picked:?}");
    let outcomes = run(&cases, &options);
    println!("BENCH report: {}", options.out.join("report.md").display());
    println!(
        "{}",
        markdown(&outcomes, &options)
            .lines()
            .take(6 + outcomes.len())
            .collect::<Vec<_>>()
            .join("\n")
    );
}
