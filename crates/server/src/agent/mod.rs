//! The agent bridge (`docs/rfcs/agent-bridge.md`): `/agent on` opens a solo world to a program on
//! the computer of its player, an agent such as Claude Code, which acts in it as that player
//! while it plays. The bridge listens on 127.0.0.1 (`http`) and writes where and with which
//! token in `<game folder>/agent/session.json`; the agent POSTs JSON requests (`api::Request`):
//! where the player is and looks, the blocks of a box, builds that are edits of the player
//! (one step of its undo each, `crate::world_edit`), commands run as the player typed them,
//! and lines of the chat. `/agent off`, or the end of the world's server, closes it.
//!
//! The requests are taken at each world tick (`agent_requests_system`), before the edits run;
//! a build or an undo is answered once its edit ended (`agent_replies_system`), a command once
//! the dispatcher ran it, at the start of the next tick, and once the edit or the search it
//! ordered ended (`errands`).
//!
//! The agent acts with the hands of the player too (`hands`): its inventory, its buttons aimed at
//! a block or a mob, its keys, merged into its inputs before the server simulates them. What it
//! would walk the player to see or to fill is done at a distance: the land and what it holds
//! (`survey`), pictures drawn by the game of the player, chests and signs (`furnish`). The
//! threads of `/claude` never move the player, who asks for it or stays where it is
//! (`command_refusal`, `Request::Teleport`).
//!
//! The same requests are the tools of an MCP client on `/mcp` (`mcp`), whose configuration the
//! bridge writes beside the session file. `/claude <message>` opens the bridge and hands the
//! message to Claude, a conversation with Claude Code, the CLI of the player's computer
//! (`claude`); Claude directs agents, conversations too, that do the work in the world with the
//! tools of the bridge (`threads`). The player follows them all in the threads of the game
//! (`shared::claude`), which `/claude` alone opens, and writes to them or stops them there.

pub mod activity;
pub mod api;
pub mod bench;
pub mod blackbox;
pub mod body;
pub mod brain;
pub mod builds;
pub mod claude;
pub mod errands;
pub mod friends;
pub mod furnish;
pub mod guide;
pub mod hands;
pub mod heightmap;
mod http;
pub mod invent;
pub mod land;
#[cfg(test)]
mod land_tests;
pub mod mcp;
pub mod memory;
pub mod plan;
pub mod propose;
pub mod roads;
pub mod roles;
pub mod scatter;
pub mod script;
pub mod shapes;
pub mod sketch;
pub mod skills;
pub mod style;
pub mod survey;
pub mod terraform;
#[cfg(test)]
mod tests;
pub mod threads;
pub mod trace;
pub mod views;
pub mod watch;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use bevy::ecs::system::SystemParam;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy_renet::RenetServer;
use rand::Rng;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};
use shared::claude::{
    ActivityKind, ClaudeNews, ClaudeOrder, FriendRight, Selection, ThreadId, MAIN_THREAD,
    MESSAGE_CHARS, PICTURE_BYTES, PROPOSAL_VARIANTS,
};
use shared::features::FeatureCodec;
use shared::messages::{
    ChatConversation, FeatureMessage, FullChatMessage, LangText, PlayerId, ServerToClientMessage,
};
use shared::world::world_edit::{EditNews, EditOrder};
use shared::world::{TerrainNoises, WeatherKind, WorldSeed};
use shared::{GameFolderPaths, GameServerConfig, TICKS_PER_SECOND};

use self::api::{error, ok, Request};
use self::errands::Errands;
use self::http::{Call, Listener, Reply};
use self::threads::{Anchor, Desk, Pose, Threads, Turn};
use crate::init::{ServerLobby, ServerTime};
use crate::modules::ServerModule;
use crate::network::broadcast_chat::record_chat_message;
use crate::network::commands::{hour_at, SERVER_AUTHOR};
use crate::network::extensions::SendGameMessageExtension;
use crate::world::data::ServerWorldMap;
use crate::world::generation::WorldGeneration;
use crate::world::weather::ServerWeather;
use crate::world_edit::{chat_answer, CellEdit, Origin};

/// The folder of the game folder the session file is written in.
pub const AGENT_DIR: &str = "agent";
/// The file that tells the agent where the bridge listens, and its token.
pub const SESSION_FILE: &str = "session.json";
/// The configuration of an MCP client for the bridge (`claude --mcp-config <file>`).
pub const MCP_CONFIG_FILE: &str = "mcp.json";

/// The session file of the game folder `game_folder`.
pub fn session_file(game_folder: &Path) -> PathBuf {
    game_folder.join(AGENT_DIR).join(SESSION_FILE)
}

/// The MCP configuration file of the game folder `game_folder`.
pub fn mcp_config_file(game_folder: &Path) -> PathBuf {
    game_folder.join(AGENT_DIR).join(MCP_CONFIG_FILE)
}

/// The commands that move a player, or send it away: no thread of `/claude` runs them.
const MOVES_PLAYERS: [&str; 2] = ["tp", "transfer"];
/// What Claude is answered for a build larger than it may lay itself (`Settings::direct_cells`).
const DIRECT_TOO_LARGE: &str = "too large to build yourself: hand it to an agent with \
    `start_agent`, its task saying what and where";
/// How long the game of the player has to draw a picture, past which the server sketches it
/// (`sketch`): a shown window draws one in a few seconds, a hidden one never.
const PICTURE_TIME: Duration = Duration::from_secs(10);
/// The size of a sketch, and how wide it sees, in degrees, as the game's pictures.
const SKETCH_SIZE: (u32, u32) = (512, 320);
const SKETCH_FOV: f32 = 70.0;
/// What a sketch is told with.
const SKETCH_NOTE: &str = "the game of the player drew no picture in time (its window may be \
    hidden): this is a coarse sketch drawn by the server, each block the mean colour of its \
    texture, without light, mobs or players";
/// How far ahead of the eyes of the player a `look` of a thread aims by default, in blocks: only
/// its direction matters.
const LOOK_AHEAD: f32 = 16.0;
/// The longest a `wait` lasts, in seconds.
const LONGEST_WAIT: f32 = 120.0;
/// What Claude is told when the player takes their hand back.
/// How a line about the bodies Claude plays starts, in its conversation (`body::Bodies::
/// take_events`).
pub const BODY_NEWS: &str = "[Corps] ";
/// Why a call that cheats is refused while Claude plays the hand of the player in survival.
const CHEATS: &str = "refused: you play the hand of the player in survival, by the rules of a \
    player (what the player types themselves is theirs). Play it with the body (`body_goal`, the \
    `body_*` tools), or give the hand back (`body_control give_back`) and ask the player";
const TAKEN_BACK: &str = "[Game: the player took their hand back (a move key held or a click \
    of their own): you no longer play them, and their order was stopped and kept. Do not take it \
    again unless they ask you to; when they ask you to go on (\"reprends\", \"go on\"), \
    `body_control take_hand` takes the hand again and the order goes on where it was]";

/// The agent bridge of the server: closed until its player types `/agent on`.
#[derive(Resource, Default)]
pub struct AgentBridge {
    link: Option<Link>,
    /// The requests waiting for their edits to end, by the tickets of their orders, with what
    /// their answers tell besides the edit.
    edits: HashMap<u32, (Reply, Value)>,
    /// The threads whose builds rise, by the tickets of their orders, with the box of each.
    building: HashMap<u32, (ThreadId, Option<(IVec3, IVec3)>)>,
    /// The requests of commands under way.
    errands: Errands,
    /// The `act`s under way, done by the hands of the player.
    pub(crate) hands: hands::Hands,
    /// The requests waiting for their `act`s to end, by ticket.
    acts: HashMap<u32, Act>,
    /// The pictures the game of the player draws, by ticket.
    looks: HashMap<u32, Look>,
    /// The colours of the blocks for the sketches, loaded at the first.
    palette: Option<sketch::Palette>,
    /// The requests that wait, and the ticks they still wait for.
    waits: Vec<(Reply, u32)>,
    /// The terrain of the world, which tells the biomes: made once, the first time.
    terrain: Option<TerrainNoises>,
    next_ticket: u32,
    /// The threads of `/claude`, which act through the bridge.
    pub threads: Threads,
    /// The player who talks with Claude, told of its threads.
    claude_host: Option<PlayerId>,
    /// What the players ordered from the threads in the tick, with their authors.
    orders: Vec<(PlayerId, ClaudeOrder)>,
    /// The bodies Claude plays: the player, whose hand it takes, and the Claude player.
    pub(crate) bodies: body::Bodies,
    /// The goals of the bodies, which they play to the end by themselves.
    pub(crate) goals: brain::goal::Goals,
    /// The scripts under way (`run_script`).
    scripts: script::Scripts,
    /// The calls of the scripts left for the next ticks (`script::CALLS_PER_TICK`).
    script_calls: Vec<Call>,
    /// The scripts that did their work, named, by thread: kept in the library once checked.
    candidates: Vec<(Option<ThreadId>, skills::Candidate)>,
    /// The edit proposed to the player (`propose`), shown until they choose.
    proposals: propose::Proposals,
    /// The choices of the player to tell the threads whose calls no longer waited.
    proposals_told: Vec<(Option<ThreadId>, String)>,
    /// The boxes looked at from three sides (`look_box`), and their pictures of before.
    box_looks: views::BoxLooks,
    /// The builds being undone by name (`undo_build`), by the tickets of their edits: the id of
    /// each, which the memory forgets once its edit is done.
    undoing: HashMap<u32, String>,
    /// What the server watches by itself, and the routines the player asked for (`watch`).
    pub(crate) watcher: watch::Watcher,
    /// The friends of the host of a world opened to friends, and what each may have Claude do.
    pub(crate) friends: friends::Friends,
    /// The friends in the world as the host was last told of them.
    friends_told: Option<Vec<String>>,
    /// What the edits of the threads did, for the black box.
    effects: blackbox::effects::Effects,
    /// The tool of the call being taken (`Request::op`), which the edit it orders is told by.
    acting: &'static str,
    /// The host as it was at the last tick, for the black box to tell when they leave.
    last_host: Option<PlayerId>,
    /// What each body noted last that its incidents tell (`blackbox::incident`).
    witnesses: HashMap<body::Body, blackbox::incident::Witness>,
}

/// A picture asked of the game of the player: the call it answers, since when, and what it shows,
/// for the server to sketch it if the game does not draw it.
struct Look {
    reply: Reply,
    since: Instant,
    from: Option<[f32; 3]>,
    at: Option<[f32; 3]>,
    ortho: Option<f32>,
    /// A view of a `look_box`, which gathers the pictures of its views.
    of_box: bool,
}

impl Look {
    fn new(
        reply: Reply,
        (from, at, ortho): (Option<[f32; 3]>, Option<[f32; 3]>, Option<f32>),
    ) -> Self {
        Self {
            reply,
            since: Instant::now(),
            from,
            at,
            ortho,
            of_box: false,
        }
    }

    /// Its sketch by the server, from the world's `chunks`, the eyes of the player at `camera`
    /// when it does not say where from.
    fn sketch(
        &self,
        chunks: &shared::world::ChunkMap,
        palette: &sketch::Palette,
        camera: Transform,
    ) -> Value {
        let from = self.from.map_or(camera.translation, Vec3::from_array);
        let at = self
            .at
            .map_or(from + camera.forward() * LOOK_AHEAD, Vec3::from_array);
        // a view without perspective, `ortho` its half height: seen from as far as frames as much
        let (from, fov) = match self.ortho {
            Some(half) => {
                let fov = SKETCH_FOV.max((half / 120.0).atan().to_degrees() * 2.0);
                let away = (from - at).normalize_or(Vec3::Y);
                (at + away * half / (fov.to_radians() / 2.0).tan(), fov)
            }
            None => (from, SKETCH_FOV),
        };
        let drawn = sketch::perspective(chunks, palette, (from, at), SKETCH_SIZE, fov);
        let mut answer = picture(Some(drawn.jpeg()));
        if answer["ok"] != true {
            return answer;
        }
        answer["sketch"] = true.into();
        if self.of_box {
            return answer;
        }
        // told in words beside the image
        let jpeg = answer[mcp::JPEG].take();
        ok(json!({
            "sketch": true,
            "note": SKETCH_NOTE,
            mcp::IMAGES: [{ "label": "sketch of the server", mcp::JPEG: jpeg }],
        }))
    }
}

/// An `act` under way: what it takes to answer it.
struct Act {
    reply: Reply,
    /// What the inventory held before.
    before: BTreeMap<u32, String>,
    /// The thread that asked for it.
    thread: Option<ThreadId>,
}

/// An open bridge: the listener, the calls it hands over and the files it wrote.
struct Link {
    /// The player the agent acts as: the one who opened the bridge.
    host: PlayerId,
    /// Behind a lock for the resource to be `Sync`: only the requests system takes them.
    calls: Mutex<Receiver<Call>>,
    /// Where the scripts hand their calls: with those of the listener.
    calls_tx: Sender<Call>,
    listener: Listener,
    /// Where it listens, and its token.
    url: String,
    token: String,
    /// The folder of the files it wrote.
    dir: PathBuf,
    /// What Claude remembers of the world, in the folder of the world.
    memory: Option<memory::Store>,
}

impl Drop for Link {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(self.dir.join(SESSION_FILE));
        let _ = std::fs::remove_file(self.dir.join(MCP_CONFIG_FILE));
        let _ = std::fs::remove_dir_all(self.dir.join(threads::THREADS_DIR));
    }
}

/// A token no one guesses: 32 hexadecimal digits.
fn new_token() -> String {
    // the machine's chance, not the dice, whose seed the journal keeps
    #[allow(clippy::disallowed_methods)]
    let bytes: [u8; 16] = rand::thread_rng().gen();
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The configuration of an MCP client for the bridge at `url`, bearing `token`, which waits for
/// a tool as long as the bridge may take to answer it (`claude::TOOL_TIMEOUT`, which Claude Code
/// reads in `timeout`).
fn mcp_config(url: &str, token: &str) -> Value {
    json!({
        "mcpServers": {
            mcp::SERVER_NAME: {
                "type": "http",
                "url": url,
                "headers": { "Authorization": format!("Bearer {token}") },
                "timeout": claude::TOOL_TIMEOUT.as_millis() as u64,
            },
        },
    })
}

/// Writes `bytes` to `file`, readable by its owner only if `private`, through a file beside it
/// renamed over it: it is never read half written.
fn write_whole(file: &Path, bytes: impl AsRef<[u8]>, private: bool) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let partial = file.with_extension("partial");
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    if private {
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    }
    #[cfg(not(unix))]
    let _ = private;
    options.open(&partial)?.write_all(bytes.as_ref())?;
    std::fs::rename(&partial, file)
}

/// What the JSON of `file` holds, the default if it is missing or unreadable.
fn load_json<T: DeserializeOwned + Default>(file: &Path) -> T {
    std::fs::read_to_string(file)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// Saves `value` in `file` as JSON (`write_whole`).
fn save_json(file: &Path, value: &impl Serialize) -> std::io::Result<()> {
    let text = serde_json::to_string(value).map_err(std::io::Error::other)?;
    write_whole(file, text, false)
}

impl Link {
    /// Listens and writes the session file of `game_folder` for the agent of `host`.
    fn open(
        host: PlayerId,
        host_name: &str,
        world: &str,
        paths: &GameFolderPaths,
    ) -> Result<Self, String> {
        crate::journal::end("an agent acts in this world");
        let game_folder = paths.game_folder_path.as_path();
        let token = new_token();
        let (calls_tx, calls) = mpsc::channel();
        let listener =
            Listener::start(token.clone(), calls_tx.clone()).map_err(|err| err.to_string())?;
        let url = format!("http://127.0.0.1:{}", listener.port());
        let session = session_file(game_folder);
        let text = json!({
            "url": url,
            "token": token,
            "world": world,
            "player": host_name,
            "pid": std::process::id(),
        })
        .to_string();
        write_whole(&session, &text, true)
            .map_err(|err| format!("{}: {err}", session.display()))?;
        let mcp_file = mcp_config_file(game_folder);
        let mcp = mcp_config(&format!("{url}{}", http::MCP_PATH), &token).to_string();
        let link = Self {
            host,
            calls: Mutex::new(calls),
            calls_tx,
            listener,
            url,
            token,
            dir: game_folder.join(AGENT_DIR),
            memory: crate::world::data::world_dir(paths, world)
                .ok()
                .map(|dir| memory::Store::new(memory::dir_of(&dir), world)),
        };
        write_whole(&mcp_file, &mcp, true)
            .map_err(|err| format!("{}: {err}", mcp_file.display()))?;
        Ok(link)
    }

    /// What starting a thread of `/claude` takes, for the player `player` of the world `world`.
    fn desk<'a>(&'a self, player: &'a str, world: &'a str) -> Desk<'a> {
        Desk {
            player,
            world,
            dir: &self.dir,
            url: &self.url,
            token: &self.token,
            memory: self.memory.as_ref(),
        }
    }
}

impl AgentBridge {
    /// Whether Claude may lay `edit` itself: `direct_cells` cells at most, and twice that since
    /// the player's last message, so that a large work cut in small builds goes to an agent too.
    fn may_build_directly(&self, edit: &CellEdit) -> bool {
        let Some(link) = self.link.as_ref() else {
            return false;
        };
        let most = roles::Settings::load(&link.dir).direct_cells;
        let cells = edit.len() as u64;
        let since = self.threads.built_by(MAIN_THREAD).blocks;
        cells <= most && since + cells <= 2 * most
    }

    /// The library of skills: the world's, then the bridge's for every world.
    pub fn library(&self) -> skills::Library {
        let link = self.link.as_ref();
        let memory = link.and_then(|link| link.memory.as_ref());
        skills::Library::new(
            memory.map(|store| store.dir.as_path()),
            link.map(|link| link.dir.as_path()),
        )
    }

    /// Keeps in the library the scripts of `agent` (all of them for none) whose work `by`
    /// checked, when it `passed`; forgets them else. The names of the skills kept.
    pub fn keep_skills(&mut self, agent: Option<ThreadId>, passed: bool, by: &str) -> Vec<String> {
        let library = self.library();
        let mut kept = Vec::new();
        self.candidates.retain(|(thread, candidate)| {
            if agent.is_some() && *thread != agent {
                return true;
            }
            if passed {
                match library.keep(candidate, by) {
                    Ok(skill) => kept.push(skill.name),
                    Err(err) => warn!("the skill {} is not kept: {err}", candidate.name),
                }
            }
            false
        });
        kept
    }

    /// The black box of the threads of `/claude` (`blackbox`): what writes to it takes it here.
    pub fn blackbox(&self) -> &blackbox::BlackBox {
        self.threads.blackbox()
    }

    /// Whether an agent may act in the world.
    pub fn is_open(&self) -> bool {
        self.link.is_some()
    }

    /// The player the agent acts as, while the bridge is open.
    pub fn host(&self) -> Option<PlayerId> {
        self.link.as_ref().map(|link| link.host)
    }

    fn ticket(&mut self) -> u32 {
        self.next_ticket = self.next_ticket.wrapping_add(1);
        self.next_ticket
    }

    /// Closes the bridge: the requests still waiting are told it closed, and Claude and its
    /// agents stop.
    fn close(&mut self) {
        self.threads.close();
        self.scripts.stop_all();
        self.script_calls.clear();
        self.candidates.clear();
        self.link = None;
        self.edits.clear();
        self.building.clear();
        self.errands = Errands::default();
        self.hands.clear();
        self.acts.clear();
        self.looks.clear();
        self.waits.clear();
        self.proposals.clear();
        self.box_looks.clear();
        self.undoing.clear();
        self.effects.clear();
    }

    /// Stops the thread `id` where it is, and what it does with the hands of its player;
    /// `by_player` as for `Threads::stop`. Whether it was at work.
    fn stop_thread(&mut self, id: ThreadId, by_player: bool) -> bool {
        let of_thread = |act: &Act| act.thread == Some(id);
        let acts = self.acts.iter().filter(|(_, act)| of_thread(act));
        let tickets: Vec<u32> = acts.map(|(ticket, _)| *ticket).collect();
        self.hands.forget(&tickets);
        self.acts.retain(|_, act| !of_thread(act));
        self.errands.forget(id);
        self.threads.stop(id, by_player)
    }

    /// Why the last edit of the player is not to be undone for `thread`, if it is not: it may be
    /// another agent's.
    fn undo_refusal(&self, thread: Option<ThreadId>) -> Option<&'static str> {
        self.threads.another_agent_works(thread).then_some(
            "another agent works in the world, and the last edit may be its own: put the blocks \
             back with `build` or /fill, or wait for it to end",
        )
    }

    /// Why the thread `thread` may not run the command `line`, if it may not; `fair` while
    /// Claude plays the hand of the player in survival (`plays_fair`).
    fn command_refusal(&self, thread: Option<ThreadId>, line: &str, fair: bool) -> Option<String> {
        match errands::command_of(line) {
            // the agent may be Claude itself, run by `/claude`
            "claude" => Some("an agent does not run /claude".to_string()),
            // the player's hand plays by the rules of a player: an operator's command cheats
            name if fair && !crate::network::commands::OPEN_COMMANDS.contains(&name) => {
                Some(format!("{CHEATS}: /{name} is an operator's command"))
            }
            "undo" | "redo" => self.undo_refusal(thread).map(str::to_string),
            // the player stays where it is, whatever the model makes of its instructions
            name if thread.is_some() && MOVES_PLAYERS.contains(&name) => Some(
                "the player is never moved unless they asked for it: everything here works at a \
                 distance. When they did ask, the tool `teleport` does it, with their words"
                    .to_string(),
            ),
            _ => None,
        }
    }

    /// Whether Claude plays the hand of the player `host` in survival: then it plays by the
    /// rules of a player, and the server refuses it what cheats (the commands of an operator,
    /// the tools that build, move or edit the world from nothing). What the player types
    /// themselves is theirs.
    fn plays_fair(&self, world_map: &ServerWorldMap, host: PlayerId) -> bool {
        self.bodies.piloting()
            && world_map.players.get(&host).is_some_and(|player| {
                player.game_mode != shared::players::game_mode::GameMode::Creative
            })
    }

    /// The next command of the agent the dispatcher runs: its ticket, the player it runs as, its
    /// line as that player typed it, and where the player stands for it (`stand_at`), when its
    /// thread knows where they asked for its work. It is answered with `answer_command`.
    pub fn next_command(&mut self) -> Option<(u32, PlayerId, String, Option<Pose>)> {
        self.errands.next_line()
    }

    /// Takes what the server answered its player to the command of `ticket`, none when it did
    /// not run; `edits` when it ordered an edit, whose outcome answers it once it ended.
    pub fn answer_command(&mut self, ticket: u32, answer: Option<String>, edits: bool) {
        self.errands.ran(ticket, answer, edits);
    }

    /// Takes the answer of a `/locate` of `player`, if the agent asked for it: whether it did.
    pub fn take_located(&mut self, player: PlayerId, answer: &str) -> bool {
        self.errands.located(player, answer)
    }
}

/// A line of the server to the player `id`.
fn tell(server: &mut RenetServer, id: PlayerId, content: String) {
    let line = FullChatMessage {
        author: SERVER_AUTHOR.to_string(),
        content,
        timestamp: shared::utils::unix_time_ms(),
    };
    server.send_game_message(id, ServerToClientMessage::ChatMessage(line));
}

/// A line of the language files to the player `id`, in its language.
fn tell_lang(server: &mut RenetServer, id: PlayerId, text: LangText) {
    server.send_game_message(id, ServerToClientMessage::ModLangChat(text));
}

/// The line `key` of the language files, which takes no argument.
fn lang(key: &str) -> LangText {
    LangText {
        key: key.to_string(),
        args: Vec::new(),
    }
}

/// Tells the player `id` of the work of Claude, in its threads.
fn tell_news(server: &mut RenetServer, id: PlayerId, news: ClaudeNews) {
    match news.encode() {
        Ok(msg) => server.send_game_message(id, ServerToClientMessage::Feature(msg)),
        Err(err) => warn!("{err}"),
    }
}

/// Writes `line` in the chat of every player, kept in the history.
fn broadcast(
    server: &mut RenetServer,
    lobby: &ServerLobby,
    chat: &mut ChatConversation,
    author: &str,
    line: String,
) {
    if let Some(line) = record_chat_message(chat, author, line, shared::utils::unix_time_ms()) {
        for &id in lobby.players.keys() {
            server.send_game_message(id, ServerToClientMessage::ChatMessage(line.clone()));
        }
    }
}

/// The name of the player `id`.
fn name_of(lobby: &ServerLobby, id: PlayerId) -> &str {
    lobby
        .players
        .get(&id)
        .map_or("?", |player| player.name.as_str())
}

/// Carries out what the player ordered from the threads of `/claude` in the tick, hands Claude
/// its messages, opening the bridge for them, and tells what the threads did: to the player's
/// threads, and what Claude wrote in the chat of every player.
pub fn claude_system(
    mut bridge: ResMut<AgentBridge>,
    mut world_map: ResMut<ServerWorldMap>,
    mut server: ResMut<RenetServer>,
    lobby: Res<ServerLobby>,
    (time, config, paths, mut chat, seed): (
        Res<ServerTime>,
        Res<GameServerConfig>,
        Res<GameFolderPaths>,
        ResMut<ChatConversation>,
        Option<Res<WorldSeed>>,
    ),
    sky: Sky,
) {
    let bridge = &mut *bridge;
    // the clock of the lines of the black box, and the world its next session tells
    let blackbox = bridge.threads.blackbox();
    blackbox.clock(time.0, time.0 as f64 / shared::DAY_DURATION_IN_TICKS as f64);
    if !blackbox.knows_world() {
        blackbox.set_world(blackbox::WorldInfo {
            seed: seed.map(|seed| seed.0),
            mode: format!("{:?}", world_map.game_mode),
            difficulty: format!("{:?}", world_map.difficulty),
            solo: config.is_solo,
        });
    }
    let world_dir = crate::world::data::world_dir(&paths, &config.world_name).ok();
    let memory_dir = world_dir.as_deref().map(memory::dir_of);
    bridge.friends.attach(memory_dir.as_deref());
    // the messages, with the box the player drew with the wand, if any
    let mut messages: Vec<(PlayerId, ThreadId, String, Option<Selection>)> =
        std::mem::take(&mut world_map.claude_messages)
            .into_iter()
            .map(|(author, message)| (author, MAIN_THREAD, message, None))
            .collect();
    for (author, order) in std::mem::take(&mut bridge.orders) {
        match order {
            ClaudeOrder::Stop(id) if bridge.claude_host == Some(author) => {
                bridge.stop_thread(id, true);
            }
            ClaudeOrder::Stop(_) => {}
            ClaudeOrder::Tell { thread, message } if !message.trim().is_empty() => {
                messages.push((author, thread, message, None));
            }
            ClaudeOrder::Tell { .. } => {}
            ClaudeOrder::Picture { ticket, jpeg } if bridge.host() == Some(author) => {
                if let Some(look) = bridge.looks.remove(&ticket) {
                    look.reply.send(picture(jpeg));
                }
            }
            ClaudeOrder::Picture { .. } => {}
            // the player plays again: Claude lets go at once, and is told
            ClaudeOrder::TakeBack if bridge.host() == Some(author) => {
                if bridge.bodies.take_back(&mut world_map, author) {
                    tell_news(&mut server, author, ClaudeNews::Piloting(false));
                    let fields = json!({ "held": false, "by": "player" });
                    let blackbox = bridge.threads.blackbox();
                    blackbox.record(blackbox::Src::Claude, "hand", Some(MAIN_THREAD), fields);
                    let fields = json!({ "how": "take_back" });
                    blackbox.record(
                        blackbox::Src::Player,
                        "hand_taken",
                        Some(MAIN_THREAD),
                        fields,
                    );
                }
            }
            ClaudeOrder::TakeBack => {}
            ClaudeOrder::Choose { proposal, variant } if bridge.host() == Some(author) => {
                choose(
                    bridge,
                    &mut world_map,
                    &mut server,
                    author,
                    (proposal, variant),
                );
            }
            ClaudeOrder::Choose { .. } => {}
            ClaudeOrder::Ask { message, selection } if !message.trim().is_empty() => {
                messages.push((author, MAIN_THREAD, message, selection));
            }
            ClaudeOrder::Ask { .. } => {}
            // the rights of the friends: the host's alone, never Claude's
            ClaudeOrder::Friend { name, right, quota } if is_host(&config, author) => {
                bridge.friends.set(&name, right, quota);
                show_friends(bridge, &mut server, &lobby, &config, author);
            }
            ClaudeOrder::ShowFriends if is_host(&config, author) => {
                show_friends(bridge, &mut server, &lobby, &config, author);
            }
            ClaudeOrder::Friend { .. } | ClaudeOrder::ShowFriends => {}
        }
    }
    // the host is told of the friends who join and leave
    if let Some(host) = lobby
        .players
        .keys()
        .copied()
        .find(|id| is_host(&config, *id))
    {
        let here = friends_here(&lobby, &config);
        let told = bridge.friends_told.as_ref();
        if told.map_or(!here.is_empty(), |told| *told != here) {
            show_friends(bridge, &mut server, &lobby, &config, host);
        }
    }
    if let Some(link) = bridge.link.as_ref() {
        let host = link.host;
        let desk = link.desk(name_of(&lobby, host), &config.world_name);
        for event in bridge.threads.poll(&desk) {
            match event {
                // Claude says nothing to a watch not worth telling
                claude::Event::Text(text) if is_silence(&text) => {}
                claude::Event::Text(text) => {
                    for line in claude::chat_lines(&text) {
                        broadcast(&mut server, &lobby, &mut chat, claude::NAME, line);
                    }
                }
                claude::Event::Failed(failure) => tell_lang(&mut server, host, failure.lang()),
                _ => {}
            }
        }
        if bridge.bodies.take_taken_back() {
            let told = bridge.threads.tell_claude(TAKEN_BACK, &desk);
            if let Err(failure) = told {
                tell_lang(&mut server, host, failure.lang());
            }
        }
        // the choices of proposals whose calls no longer waited
        for (thread, line) in std::mem::take(&mut bridge.proposals_told) {
            let told = match thread {
                Some(id) if id != MAIN_THREAD && bridge.threads.is_working(id) => {
                    bridge.threads.tell_thread(id, &line, &desk)
                }
                _ => bridge.threads.tell_claude(&line, &desk),
            };
            if let Err(failure) = told {
                tell_lang(&mut server, host, failure.lang());
            }
        }
        // what happened to the bodies, pushed to Claude as the reports of its agents are
        // (an agent hears of its own body, while it works; Claude of the others)
        let mut to_claude = Vec::new();
        for (agent, line, answers) in bridge.bodies.take_events() {
            match agent.filter(|agent| bridge.threads.is_working(*agent)) {
                Some(agent) => {
                    let line = format!("{BODY_NEWS}{line}]");
                    let _ = bridge.threads.tell_thread(agent, &line, &desk);
                }
                // what befell a body on its way goes through the cap of the watch
                None if !answers => bridge.watcher.note(watch::Kind::Body, line),
                None => to_claude.push(format!("{BODY_NEWS}{line}]")),
            }
        }
        if !to_claude.is_empty() {
            let told = bridge.threads.tell_claude(&to_claude.join("\n"), &desk);
            if let Err(failure) = told {
                tell_lang(&mut server, host, failure.lang());
            }
        }
    }
    for (author, thread, message, selection) in messages {
        if !is_host(&config, author) {
            friend_message(
                bridge,
                (&mut world_map, &mut server, &lobby, &mut chat),
                (author, thread, message, selection),
                (time.0, &config, &paths),
                &sky,
            );
            continue;
        }
        // alone, `/claude` opens the threads
        if message.is_empty() {
            tell_news(&mut server, author, ClaudeNews::Show);
            continue;
        }
        let name = name_of(&lobby, author);
        if !open_link(
            bridge,
            &mut server,
            (author, name),
            &config.world_name,
            &paths,
        ) {
            continue;
        }
        let Some(link) = bridge.link.as_ref() else {
            continue;
        };
        bridge.claude_host = Some(author);
        let desk = link.desk(name, &config.world_name);
        let message: String = message.trim().chars().take(MESSAGE_CHARS).collect();
        // where the player is as they write: the work they ask for is placed from there
        let sky = sky.of(&mut bridge.terrain);
        let mut anchor = anchor_of(&world_map, author, &lobby, time.0, sky);
        if let Some(anchor) = anchor.as_mut() {
            with_selection(anchor, selection);
        }
        if thread != MAIN_THREAD {
            // one that could not go on says so in its thread
            let told = bridge
                .threads
                .tell_agent(thread, &message, Some(anchor), &desk);
            if let Err(why) = told {
                tell_lang(&mut server, author, claude::Failure::Other(why).lang());
            }
            continue;
        }
        // the message, for every player to read what Claude answers to
        for line in claude::chat_lines(&format!("@{} {message}", claude::NAME)) {
            broadcast(&mut server, &lobby, &mut chat, name, line);
        }
        bridge.watcher.player_wrote();
        if let Err(failure) = bridge.threads.ask(&message, anchor, &desk) {
            tell_lang(&mut server, author, failure.lang());
        }
    }
    watch_step(
        bridge,
        &world_map,
        &mut server,
        &lobby,
        (time.0, &config, &paths),
    );
    // what Claude's work for friends cost, counted in their quotas
    let spent = bridge.threads.take_spent();
    let now = shared::utils::unix_time_ms();
    for (name, usd) in &spent {
        bridge.friends.spend(name, *usd, now);
    }
    let news = bridge.threads.take_news();
    if let Some(host) = bridge.claude_host {
        if !spent.is_empty() {
            show_friends(bridge, &mut server, &lobby, &config, host);
        }
        for news in news {
            tell_news(&mut server, host, news);
        }
    }
}

/// Whether `id` is the host of the world: the player of a solo world, who alone talks to Claude
/// as themselves. Never on a dedicated server.
fn is_host(config: &GameServerConfig, id: PlayerId) -> bool {
    config.is_solo && config.is_owner(id)
}

/// The players of a solo world opened to friends who are not its host, by name: none on a world
/// closed to them, and on a dedicated server.
fn friends_here(lobby: &ServerLobby, config: &GameServerConfig) -> Vec<String> {
    let open = config.is_solo
        && config
            .solo_host
            .as_ref()
            .is_some_and(shared::SoloHost::is_open);
    if !open {
        return Vec::new();
    }
    let mut here: Vec<String> = lobby
        .players
        .iter()
        .filter(|(id, _)| !config.is_owner(**id))
        .map(|(_, player)| player.name.clone())
        .collect();
    here.sort();
    here
}

/// Tells the host `host` what each friend may have Claude do (`ClaudeNews::Friends`).
fn show_friends(
    bridge: &mut AgentBridge,
    server: &mut RenetServer,
    lobby: &ServerLobby,
    config: &GameServerConfig,
    host: PlayerId,
) {
    let here = friends_here(lobby, config);
    let view = bridge.friends.view(&here, shared::utils::unix_time_ms());
    bridge.friends_told = Some(here);
    tell_news(server, host, ClaudeNews::Friends(view));
}

/// Hands Claude of the host the message of `author`, who is not the host: only on a solo world
/// opened to friends, to a friend the host gave a right, within their quota, and only to Claude
/// (`MAIN_THREAD`). The bridge stays the host's, opened for them if it was not.
fn friend_message(
    bridge: &mut AgentBridge,
    (world_map, server, lobby, chat): (
        &mut ServerWorldMap,
        &mut RenetServer,
        &ServerLobby,
        &mut ChatConversation,
    ),
    (author, thread, message, selection): (PlayerId, ThreadId, String, Option<Selection>),
    (time, config, paths): (u64, &GameServerConfig, &GameFolderPaths),
    sky: &Sky,
) {
    let host = lobby
        .players
        .keys()
        .copied()
        .find(|id| is_host(config, *id));
    let name = name_of(lobby, author).to_string();
    let open = friends_here(lobby, config).contains(&name);
    let (Some(host), true, MAIN_THREAD) = (host, open, thread) else {
        tell_lang(server, author, lang("claude.solo_only"));
        return;
    };
    let host_name = name_of(lobby, host).to_string();
    let with_host = |key: &str| LangText {
        key: key.to_string(),
        args: vec![host_name.clone()],
    };
    // alone, `/claude` tells a friend who may use it how
    if message.is_empty() && bridge.friends.right_of(&name) != FriendRight::None {
        tell_lang(server, author, with_host("claude.friend_usage"));
        return;
    }
    let right = match bridge.friends.admit(&name, shared::utils::unix_time_ms()) {
        Ok(right) => right,
        Err(friends::Refusal::NoRight) => {
            tell_lang(server, author, with_host("claude.friend_no_right"));
            return;
        }
        Err(_) => {
            tell_lang(server, author, with_host("claude.friend_quota"));
            if bridge.friends.tell_host_once(&name) {
                let text = LangText {
                    key: "claude.friend_quota_host".to_string(),
                    args: vec![name.clone()],
                };
                tell_lang(server, host, text);
                show_friends(bridge, server, lobby, config, host);
            }
            return;
        }
    };
    if !open_link(
        bridge,
        server,
        (host, &host_name),
        &config.world_name,
        paths,
    ) {
        tell_lang(server, author, with_host("claude.friend_unavailable"));
        return;
    }
    let Some(link) = bridge.link.as_ref() else {
        return;
    };
    bridge.claude_host = Some(host);
    let desk = link.desk(&host_name, &config.world_name);
    let message: String = message.trim().chars().take(MESSAGE_CHARS).collect();
    // the work a friend asks for is placed from where they are
    let sky = sky.of(&mut bridge.terrain);
    let mut anchor = anchor_of(world_map, author, lobby, time, sky);
    if let Some(anchor) = anchor.as_mut() {
        with_selection(anchor, selection);
    }
    for line in claude::chat_lines(&format!("@{} {message}", claude::NAME)) {
        broadcast(server, lobby, chat, &name, line);
    }
    tell_lang(server, author, with_host("claude.friend_working"));
    let asked = bridge
        .threads
        .ask_as_friend((&name, right), &message, anchor, &desk);
    if let Err(failure) = asked {
        tell_lang(server, host, failure.lang());
        tell_lang(server, author, with_host("claude.friend_unavailable"));
    }
    show_friends(bridge, server, lobby, config, host);
}

/// Does `work` on the world's pack of `files` for the thread `thread`, then reads the content
/// again: refused to an agent the player runs, and on a server without files or world folder.
fn invention<T>(
    files: Option<&mut crate::content::ContentFiles>,
    paths: &GameFolderPaths,
    thread: Option<ThreadId>,
    work: impl FnOnce(&invent::Place) -> Result<T, String>,
) -> Result<T, String> {
    if thread.is_none() {
        return Err("only Claude and its agents, in /claude, invent".into());
    }
    let Some(files) = files else {
        return Err("this world reads no content files: nothing can be invented".into());
    };
    let Some(pack) = files.world_pack().map(Path::to_path_buf) else {
        return Err("this world has no folder for a pack of its own".into());
    };
    let textures = paths.assets_folder_path.join("graphics/base_textures");
    let base = files.folder().to_path_buf();
    let place = invent::Place {
        base: &base,
        enabled: files.enabled_packs(),
        pack: &pack,
        textures: &textures,
    };
    let done = work(&place)?;
    files.ask_reload();
    Ok(done)
}

/// The longest side of a box drawn with the wand that Claude is told of, in blocks.
const SELECTION_SIDE: i32 = 512;

/// Adds to `anchor` the box `selection` the player drew with Claude's wand, its corners in order,
/// as `selection` of the line [Game] (`guide::ANCHOR`): none too large.
fn with_selection(anchor: &mut Anchor, selection: Option<Selection>) {
    let Some((a, b)) = selection else {
        return;
    };
    let (a, b) = (IVec3::from(a), IVec3::from(b));
    let (min, max) = (a.min(b), a.max(b));
    if (max - min).max_element() >= SELECTION_SIDE {
        return;
    }
    if let Some(here) = anchor.here.as_object_mut() {
        let size = max - min + IVec3::ONE;
        here.insert(
            "selection".into(),
            json!({ "min": min.to_array(), "max": max.to_array(), "size": size.to_array() }),
        );
    }
}

/// Whether Claude says nothing: its answer to a watch not worth telling.
fn is_silence(text: &str) -> bool {
    matches!(text.trim(), "" | "—" | "–" | "-" | "--")
}

/// Opens the bridge for Claude, for the player `author` named `name`, unless it is open: whether
/// it is open, a failure told to the player.
fn open_link(
    bridge: &mut AgentBridge,
    server: &mut RenetServer,
    (author, name): (PlayerId, &str),
    world: &str,
    paths: &GameFolderPaths,
) -> bool {
    if bridge.is_open() {
        return true;
    }
    match Link::open(author, name, world, paths) {
        Ok(link) => {
            info!(
                "Agent bridge open for Claude on port {}",
                link.listener.port()
            );
            // the models of the parts and the inspection, for the player to change
            if let Err(err) = roles::Settings::write_default(&link.dir) {
                warn!("{}: {err}", roles::SETTINGS_FILE);
            }
            bridge.link = Some(link);
            tell_lang(server, author, lang("claude.opened"));
            true
        }
        Err(err) => {
            let failure = claude::Failure::Other(err);
            tell_lang(server, author, failure.lang());
            false
        }
    }
}

/// Counts a tick for the watch (`watch`), and every `watch::WATCH_EVERY` looks at the world of
/// the solo player and wakes Claude when something is worth it: a message of the watch only if
/// the player started Claude in the session, a routine they asked for even if not (which opens
/// the bridge).
fn watch_step(
    bridge: &mut AgentBridge,
    world_map: &ServerWorldMap,
    server: &mut RenetServer,
    lobby: &ServerLobby,
    (time, config, paths): (u64, &GameServerConfig, &GameFolderPaths),
) {
    bridge.watcher.tick();
    if !config.is_solo || !bridge.watcher.looks_now() {
        return;
    }
    let world_dir = crate::world::data::world_dir(paths, &config.world_name).ok();
    let memory_dir = world_dir.as_deref().map(memory::dir_of);
    bridge.watcher.attach(memory_dir.as_deref());
    let host = bridge.host().or_else(|| {
        lobby
            .players
            .keys()
            .copied()
            .find(|id| config.is_owner(*id))
    });
    let Some(host) = host else {
        return;
    };
    let settings = roles::Settings::load(&paths.game_folder_path.join(AGENT_DIR));
    let state = watch::State {
        claude_started: bridge.threads.has_claude(),
        busy: bridge.threads.any_working(),
        initiative: settings.initiative,
        routines: settings.routines,
        gap: watch::minutes(settings.watch_minutes.max(1)),
    };
    let routines = state.routines && !bridge.watcher.routines().is_empty();
    if !routines && !(state.initiative && state.claude_started) {
        return;
    }
    let player = world_map.players.get(&host);
    let position = player.map(|player| player.position);
    let base = memory_dir
        .as_ref()
        .map(|dir| memory::Store::new(dir.clone(), &config.world_name).load())
        .and_then(|memory| watch::base_of(&memory.places));
    let ores = match position {
        Some(position) => watch::ores_near(&world_map.chunks, position, &watch::rare_ores()),
        None => Vec::new(),
    };
    let others = lobby
        .players
        .iter()
        .filter(|(id, _)| **id != host)
        .map(|(id, player)| (*id, player.name.clone()))
        .collect();
    let seen = watch::Seen {
        // the hour of where the player is
        day_tick: position.map_or(world_map.day_tick(time), |at| {
            world_map.day_tick_at(time, at)
        }),
        health: player.map(|player| player.health),
        position,
        base,
        hostiles: watch::hostiles_of(world_map.mobs.iter()),
        ores,
        others,
    };
    bridge.watcher.look(&seen);
    // the simple events, told by the server itself in the player's language: no model woken
    for said in bridge.watcher.take_said(state) {
        let text = LangText {
            key: said.key.to_string(),
            args: said.args,
        };
        tell_lang(server, host, text);
    }
    let Some(wake) = bridge.watcher.next(state) else {
        return;
    };
    let name = name_of(lobby, host).to_string();
    let (text, turn) = match wake {
        watch::Wake::Watch(text) => (text, Turn::Watch),
        watch::Wake::Routine(routine, text) => (text, Turn::Routine(routine)),
    };
    // a routine the player asked for may start Claude; a watch never does (`next`)
    if !open_link(bridge, server, (host, &name), &config.world_name, paths) {
        return;
    }
    bridge.claude_host = Some(host);
    let Some(link) = bridge.link.as_ref() else {
        return;
    };
    let desk = link.desk(&name, &config.world_name);
    if let Err(failure) = bridge.threads.wake(&text, turn, &desk) {
        tell_lang(server, host, failure.lang());
    }
}

/// Opens and closes the bridge as `/agent` asked in the tick, and answers its author; closes it
/// once its player left.
pub fn agent_switch_system(
    mut bridge: ResMut<AgentBridge>,
    mut world_map: ResMut<ServerWorldMap>,
    mut server: ResMut<RenetServer>,
    lobby: Res<ServerLobby>,
    (config, paths): (Res<GameServerConfig>, Res<GameFolderPaths>),
) {
    if bridge
        .host()
        .is_some_and(|host| !lobby.players.contains_key(&host))
    {
        let host = bridge.host();
        bridge.bodies.close(&mut world_map, host);
        bridge.close();
        info!("Agent bridge closed: its player left");
    }
    for (author, on) in std::mem::take(&mut world_map.agent_switches) {
        let name = name_of(&lobby, author);
        let others = |server: &mut RenetServer, content: &str| {
            for &id in lobby.players.keys().filter(|id| **id != author) {
                tell(server, id, content.to_string());
            }
        };
        if !config.is_solo || !config.is_owner(author) {
            tell(
                &mut server,
                author,
                "Only the player of a solo world opens it to an agent".to_string(),
            );
            continue;
        }
        match (on, bridge.is_open()) {
            (true, true) => tell(
                &mut server,
                author,
                "An agent may already act in this world (/agent off closes it)".to_string(),
            ),
            (true, false) => match Link::open(author, name, &config.world_name, &paths) {
                Ok(link) => {
                    let session = session_file(&paths.game_folder_path);
                    let session = session.display().to_string();
                    info!("Agent bridge open on port {}", link.listener.port());
                    bridge.link = Some(link);
                    tell(
                        &mut server,
                        author,
                        format!(
                            "An agent on this computer may now act in this world as you, \
                                 with {session}. /agent off closes it"
                        ),
                    );
                    others(
                        &mut server,
                        &format!("{name} let an agent act in this world"),
                    );
                }
                Err(err) => tell(
                    &mut server,
                    author,
                    format!("The agent bridge could not open: {err}"),
                ),
            },
            (false, true) => {
                let (host, piloting) = (bridge.host(), bridge.bodies.piloting());
                bridge.bodies.close(&mut world_map, host);
                if piloting {
                    tell_news(&mut server, author, ClaudeNews::Piloting(false));
                }
                bridge.close();
                info!("Agent bridge closed");
                tell(
                    &mut server,
                    author,
                    "No agent may act in this world any more".to_string(),
                );
                others(&mut server, "The agent no longer acts in this world");
            }
            (false, false) => tell(
                &mut server,
                author,
                "No agent may act in this world".to_string(),
            ),
        }
    }
}

/// What the sky and the terrain of the world are, for `here` and `search`.
#[derive(SystemParam)]
pub struct Sky<'w> {
    weather: Option<Res<'w, ServerWeather>>,
    seed: Option<Res<'w, WorldSeed>>,
    generation: Option<Res<'w, WorldGeneration>>,
}

/// The sky of `Sky` over the terrain kept by the bridge.
#[derive(Clone, Copy)]
struct SkyOver<'a> {
    weather: Option<WeatherKind>,
    terrain: Option<&'a TerrainNoises>,
    generation: Option<&'a WorldGeneration>,
}

impl Sky<'_> {
    /// What is natural ground in this world (`land::Nature`).
    fn nature(&self) -> land::Nature {
        match self.generation.as_deref() {
            Some(generation) => land::Nature::new(&generation.biomes),
            None => land::Nature::new(&shared::world::biome::Biomes::classic()),
        }
    }

    /// The sky, with the terrain `kept` since the first time it was asked.
    fn of<'a>(&'a self, kept: &'a mut Option<TerrainNoises>) -> SkyOver<'a> {
        let generation = self.generation.as_deref();
        if let (None, Some(seed), Some(generation)) = (&*kept, self.seed.as_deref(), generation) {
            let biomes = generation.biomes.clone();
            *kept = Some(TerrainNoises::with(seed.0, &generation.settings, biomes));
        }
        SkyOver {
            weather: self.weather.as_ref().map(|weather| weather.kind),
            terrain: kept.as_ref(),
            generation,
        }
    }
}

/// Takes the agent's requests of the tick: answers at once those that read the world, write in
/// the chat or furnish a block, orders its builds and undos as edits of its player, answered
/// once they ended, and hands its commands to the dispatcher and its pictures to the game of
/// the player.
pub fn agent_requests_system(
    mut bridge: ResMut<AgentBridge>,
    mut world_map: ResMut<ServerWorldMap>,
    mut server: ResMut<RenetServer>,
    lobby: Res<ServerLobby>,
    (time, config, paths, mut chat): (
        Res<ServerTime>,
        Res<GameServerConfig>,
        Res<GameFolderPaths>,
        ResMut<ChatConversation>,
    ),
    sky: Sky,
    mut files: Option<ResMut<crate::content::ContentFiles>>,
) {
    let bridge = &mut *bridge;
    let Some(link) = bridge.link.as_ref() else {
        return;
    };
    let host = link.host;
    let calls: Vec<Call> = match link.calls.lock() {
        Ok(calls) => calls.try_iter().collect(),
        Err(_) => Vec::new(),
    };
    // the scripts of the threads stopped stop; theirs take their turns
    let threads = &bridge.threads;
    let stopped = |thread: Option<ThreadId>| thread.is_some_and(|id| !threads.is_working(id));
    bridge.scripts.stop_of(stopped);
    let calls = script::budget(calls, &mut bridge.script_calls);
    for Call {
        thread,
        request,
        reply,
        script: from_script,
    } in calls
    {
        bridge.acting = request.op();
        // the last call of a thread stopped meanwhile
        if thread.is_some_and(|id| !bridge.threads.is_working(id)) {
            reply.send(error("this thread was stopped"));
            continue;
        }
        // woken by the watch, Claude only tells: it acts for the player, or a routine they asked
        if thread == Some(MAIN_THREAD)
            && *bridge.threads.turn() == Turn::Watch
            && !request.only_tells()
        {
            reply.send(error(
                "a watch only lets you tell the player: act only when they ask, or for a \
                 routine they asked for",
            ));
            continue;
        }
        // an inspector reads, and writes to its agent
        let inspector = thread.filter(|id| bridge.threads.is_inspector(*id));
        if inspector.is_some()
            && !request.only_reads()
            && !matches!(request, Request::TellAgent { .. })
        {
            reply.send(error(
                "an inspector only reads, and writes to the agent it inspects",
            ));
            continue;
        }
        // working for a friend of the host, a thread does what their right allows, and no more
        let friend = thread.and_then(|id| bridge.threads.for_friend(id));
        if let Some(name) = friend {
            let right = bridge.friends.right_of(name);
            let refused = friends::may(&request, right, name)
                .err()
                .or_else(|| match &request {
                    // the agents started for them, not the host's
                    Request::TellAgent { agent, .. } | Request::StopAgent { agent }
                        if bridge.threads.for_friend(*agent) != Some(name) =>
                    {
                        Some(format!("agent {agent} does not work for {name}: leave it"))
                    }
                    _ => None,
                });
            if let Some(why) = refused {
                reply.send(error(why));
                continue;
            }
        }
        // the hand of the player in survival plays by its rules: nothing made from nothing
        if request.cheats_in_survival() && bridge.plays_fair(&world_map, host) {
            reply.send(error(format!(
                "{CHEATS}: this tool builds, moves or edits the world from nothing"
            )));
            continue;
        }
        // the bodies: Claude plays the player and the Claude player, an agent its own body
        if request.is_body() {
            if thread.is_none() {
                reply.send(error("only Claude and its agents, in /claude, play bodies"));
                continue;
            }
            body_request(
                bridge,
                &mut world_map,
                (&mut server, &lobby, &mut chat),
                (host, thread),
                request,
                reply,
            );
            continue;
        }
        let Some(player) = world_map.players.get(&host) else {
            reply.send(error("the player is not in the world"));
            continue;
        };
        // where a search that names no place starts from
        let from = |near: Option<[i32; 3]>| match near {
            Some(near) => IVec3::from(near).as_vec3() + 0.5,
            None => player.position,
        };
        // where a thread of `/claude` works, for the game to show it
        if let Some(id) = thread {
            let anchor = bridge.threads.anchor(id).map(|anchor| anchor.pose);
            let body = anchor.map_or(player.position, |pose| pose.position);
            let around = activity::Around {
                chunks: &world_map.chunks,
                mobs: &world_map.mobs,
                searched_from: from(None),
                feet_y: body.y - player.height / 2.0,
            };
            if let Some(place) = activity::place_of(&request, &around) {
                bridge.threads.activity(id, place);
            }
        }
        // where the player stood as they asked for the work: what it is placed from
        let origin = {
            let anchor = thread.and_then(|id| bridge.threads.anchor(id));
            let body = anchor.map_or(player.position, |anchor| anchor.pose.position);
            (body - Vec3::Y * player.height / 2.0).floor().as_ivec3()
        };
        let chunks = &world_map.chunks;
        match request {
            Request::Ping => reply.send(ok(json!({
                "world": config.world_name,
                "player": lobby.players.get(&host).map(|player| player.name.as_str()),
            }))),
            Request::Here => {
                let sky = sky.of(&mut bridge.terrain);
                reply.send(match here_fields(&world_map, host, &lobby, time.0, sky) {
                    Some(mut fields) => {
                        // where the player was as they asked: what the work is placed from
                        let anchor = thread.and_then(|id| bridge.threads.anchor(id));
                        if let Some(anchor) = anchor {
                            fields["asked"] = anchor.asked();
                        }
                        // the places the player named
                        let memory = bridge.link.as_ref().and_then(|link| link.memory.as_ref());
                        if let Some(store) = memory.filter(|_| thread.is_some()) {
                            let places = store.load().places_view();
                            if places.as_array().is_some_and(|places| !places.is_empty()) {
                                fields["places"] = places;
                            }
                        }
                        ok(fields)
                    }
                    None => error("the player is not in the world"),
                });
            }
            Request::Blocks { min, max } => reply.send(api::read_blocks(chunks, min, max)),
            Request::CopyStyle { min, max } => {
                reply.send(style::copy_style(chunks, &sky.nature(), min, max));
            }
            Request::Terrain {
                min,
                max,
                step,
                top,
                picture,
            } => {
                let mut answer = survey::terrain(chunks, min, max, step, top);
                if picture && answer["ok"] == true {
                    if let Some(columns) = heightmap::columns_of(&answer) {
                        use base64::Engine;
                        let png = heightmap::picture(&columns);
                        let png = base64::engine::general_purpose::STANDARD.encode(png);
                        answer[mcp::IMAGES] =
                            json!([{ "label": "height map, north up", "png": png }]);
                    }
                }
                reply.send(answer);
            }
            Request::LookBox { min, max } => {
                let (low, high) = (
                    IVec3::from(min).min(max.into()),
                    IVec3::from(min).max(max.into()),
                );
                if (high - low).max_element() >= views::WIDEST_BOX {
                    let widest = views::WIDEST_BOX;
                    reply.send(error(format!("a box of at most {widest} blocks a side")));
                    continue;
                }
                let mut gathered = Vec::new();
                for view in views::views_of(low, high) {
                    let (drawn, answer) = Reply::new();
                    let ticket = bridge.ticket();
                    let mut look = Look::new(
                        drawn,
                        (
                            Some(view.from.to_array()),
                            Some(view.at.to_array()),
                            Some(view.ortho),
                        ),
                    );
                    look.of_box = true;
                    bridge.looks.insert(ticket, look);
                    let look = ClaudeNews::Look {
                        ticket,
                        from: Some(view.from.to_array()),
                        at: Some(view.at.to_array()),
                        thread,
                        ortho: Some(view.ortho),
                    };
                    tell_news(&mut server, host, look);
                    gathered.push((view.name.to_string(), answer));
                }
                bridge.box_looks.start((low, high), reply, gathered);
            }
            Request::Find {
                block,
                near,
                radius,
                count,
            } => reply.send(survey::find(chunks, from(near), &block, radius, count)),
            Request::Mobs { kind, near, radius } => reply.send(survey::mobs(
                &world_map.mobs,
                from(near),
                kind.as_deref(),
                radius,
            )),
            Request::Inspect { at } => reply.send(survey::inspect(&world_map, at)),
            Request::Search { what, text } => {
                let biomes: Vec<String> = sky
                    .generation
                    .as_ref()
                    .map(|generation| generation.biomes.defs().iter())
                    .into_iter()
                    .flatten()
                    .map(|biome| biome.key.clone())
                    .collect();
                let folders = (
                    paths.game_folder_path.as_path(),
                    paths.assets_folder_path.as_path(),
                );
                reply.send(survey::search(what, &text, &biomes, folders));
            }
            Request::Recipe { item } => reply.send(survey::recipe(&item)),
            Request::Inventory => reply.send(api::inventory_view(player)),
            Request::Furnish(order) => {
                reply.send(furnish::furnish(&mut world_map, &order));
            }
            Request::Wait { seconds } => match seconds {
                0.0..=LONGEST_WAIT => {
                    let ticks = (seconds * TICKS_PER_SECOND as f32).ceil() as u32;
                    bridge.waits.push((reply, ticks));
                }
                _ => reply.send(error(format!("a wait lasts 0 to {LONGEST_WAIT} seconds"))),
            },
            Request::Look { from, at, ortho } => {
                if ortho.is_some_and(|ortho| !(0.5..=256.0).contains(&ortho)) {
                    reply.send(error("`ortho` is 0.5 to 256 blocks"));
                    continue;
                }
                if from.is_some() && at.is_none() {
                    reply.send(error("say what to look `at` from there"));
                    continue;
                }
                // a thread sees by default what the player saw as they asked
                let anchor = thread.and_then(|id| bridge.threads.anchor(id));
                let (from, at) = match (from, at, anchor) {
                    (None, None, Some(anchor)) => {
                        let eyes = anchor.pose.camera.translation;
                        let ahead = eyes + anchor.pose.camera.forward() * LOOK_AHEAD;
                        (Some(eyes.to_array()), Some(ahead.to_array()))
                    }
                    (from, at, _) => (from, at),
                };
                if let Some(id) = thread {
                    let camera = player.camera_transform;
                    let ahead = camera.translation + camera.forward() * LOOK_AHEAD;
                    let place = activity::Place {
                        kind: ActivityKind::Look,
                        at: at.map_or(ahead, Vec3::from_array),
                        area: None,
                    };
                    bridge.threads.activity(id, place);
                }
                let ticket = bridge.ticket();
                bridge
                    .looks
                    .insert(ticket, Look::new(reply, (from, at, ortho)));
                let look = ClaudeNews::Look {
                    ticket,
                    from,
                    at,
                    thread,
                    ortho,
                };
                tell_news(&mut server, host, look);
            }
            Request::Build {
                palette,
                cells,
                shapes,
            } => match api::cell_edit(chunks, &palette, &cells, &shapes) {
                Ok(edit) if thread == Some(MAIN_THREAD) && !bridge.may_build_directly(&edit) => {
                    reply.send(error(DIRECT_TOO_LARGE))
                }
                Ok(edit) => order_edit(
                    bridge,
                    &mut world_map,
                    (host, thread),
                    reply,
                    (edit, json!({})),
                ),
                Err(why) => reply.send(error(why)),
            },
            Request::Propose { about, variants } => {
                let edits: Result<Vec<(String, CellEdit)>, String> = variants
                    .iter()
                    .enumerate()
                    .map(|(index, variant)| {
                        let label = variant
                            .label
                            .clone()
                            .unwrap_or_else(|| format!("variant {}", index + 1));
                        match api::cell_edit(
                            chunks,
                            &variant.palette,
                            &variant.cells,
                            &variant.shapes,
                        ) {
                            Ok(mut edit) => {
                                edit.complete();
                                Ok((label, edit))
                            }
                            Err(why) => Err(format!("{label}: {why}")),
                        }
                    })
                    .collect();
                match edits {
                    Err(why) => reply.send(error(why)),
                    Ok(edits) if edits.is_empty() || edits.len() > PROPOSAL_VARIANTS => {
                        reply.send(error(format!("give 1 to {PROPOSAL_VARIANTS} `variants`")))
                    }
                    Ok(edits) if edits.iter().all(|(_, edit)| edit.is_empty()) => {
                        reply.send(error("the variants change nothing"))
                    }
                    Ok(edits) => {
                        let across = player.camera_transform.right().as_vec3();
                        let about = about.unwrap_or_else(|| "a proposal".to_string());
                        let news = bridge
                            .proposals
                            .propose(chunks, thread, about, edits, across, reply);
                        tell_news(
                            &mut server,
                            host,
                            ClaudeNews::Proposal(Some(Box::new(news))),
                        );
                    }
                }
            }
            Request::Terraform(order) => {
                let nature = sky.nature();
                let mut land = land::Land::new(chunks);
                match terraform::terraform(&mut land, &nature, &order, origin) {
                    Ok(done) => order_edit(bridge, &mut world_map, (host, thread), reply, done),
                    Err(why) => reply.send(error(why)),
                }
            }
            Request::Path(order) => {
                let nature = sky.nature();
                let mut land = land::Land::new(chunks);
                match roads::path(&mut land, &nature, &order, origin) {
                    Ok(done) => order_edit(bridge, &mut world_map, (host, thread), reply, done),
                    Err(why) => reply.send(error(why)),
                }
            }
            Request::Scatter(order) => {
                let nature = sky.nature();
                let mut land = land::Land::new(chunks);
                match scatter::scatter(&mut land, &nature, &order, origin) {
                    Ok(done) => order_edit(bridge, &mut world_map, (host, thread), reply, done),
                    Err(why) => reply.send(error(why)),
                }
            }
            Request::StartAgent { .. }
            | Request::TellAgent { .. }
            | Request::StopAgent { .. }
            | Request::Remember { .. } => {
                reply.send(if thread == Some(MAIN_THREAD) {
                    direct(bridge, request, name_of(&lobby, host), &config.world_name)
                } else if let (Some(id), Request::TellAgent { agent, message }) =
                    (inspector, &request)
                {
                    let player = name_of(&lobby, host);
                    match bridge.link.as_ref() {
                        Some(link) => {
                            let desk = link.desk(player, &config.world_name);
                            let told = bridge.threads.inspector_tells(id, *agent, message, &desk);
                            told.map_or_else(error, ok)
                        }
                        None => error("the bridge is closed"),
                    }
                } else {
                    error("only Claude, in the conversation of /claude, directs agents")
                });
            }
            Request::RunScript {
                source,
                params,
                name,
                description,
                skill,
            } => {
                let started = start_script(
                    bridge,
                    &world_map,
                    (host, thread, from_script),
                    script::Asked {
                        source,
                        params,
                        name,
                        description,
                        skill,
                    },
                );
                match started {
                    Ok(start) => {
                        let Some(link) = bridge.link.as_ref() else {
                            reply.send(error("the bridge is closed"));
                            continue;
                        };
                        let calls = link.calls_tx.clone();
                        let undo_before = world_map.world_edit.history_kept(host);
                        bridge.scripts.start(start, calls, reply, undo_before);
                    }
                    Err(why) => reply.send(error(why)),
                }
            }
            Request::SkillSearch { text } => reply.send(ok(bridge.library().search(&text))),
            Request::SkillRead { name } => reply.send(match bridge.library().get(&name) {
                Some((scope, skill)) => ok(json!({
                    "name": skill.name,
                    "description": skill.description,
                    "source": skill.source,
                    "params": skill.params,
                    "scope": scope.name(),
                    "checks": skill.checks,
                    "runs": skill.runs,
                    "failures": skill.failures,
                })),
                None => error(format!("no skill {name} in the library: skill_search it")),
            }),
            Request::StopScript { script } => {
                reply.send(match bridge.scripts.stop(script, thread) {
                    Ok(()) => ok(json!({ "stopped": script })),
                    Err(why) => error(why),
                });
            }
            Request::Plan { steps } => {
                reply.send(match thread {
                    Some(MAIN_THREAD) => bridge.threads.plan(&steps).map_or_else(error, ok),
                    _ => error("only Claude, in the conversation of /claude, writes the plan"),
                });
            }
            Request::Routine {
                name,
                when,
                act,
                asked,
                forget,
            } => {
                if thread != Some(MAIN_THREAD) {
                    reply.send(error(
                        "only Claude, in the conversation of /claude, keeps routines",
                    ));
                    continue;
                }
                let routine = match (forget, when, act, asked) {
                    (true, ..) => None,
                    (false, Some(when), Some(act), Some(asked)) => {
                        if !bridge.threads.was_asked(MAIN_THREAD, &asked) {
                            reply.send(error(
                                "the player did not write that to you: a routine is kept only \
                                 when they ask for it, with their words quoted in `asked`",
                            ));
                            continue;
                        }
                        Some(watch::Routine {
                            name: name.clone(),
                            when,
                            act,
                            asked,
                        })
                    }
                    _ => {
                        reply.send(error("a routine takes `when`, `do` and `asked`"));
                        continue;
                    }
                };
                let line = routine.as_ref().map(|routine| {
                    format!("routine: when {}, {}", routine.when.name(), routine.act)
                });
                let kept = bridge.watcher.set_routine(&name, routine);
                // Claude sees its routines in its memory as the world opens again
                if let (Ok(_), Some(store)) =
                    (&kept, bridge.link.as_ref().and_then(|l| l.memory.as_ref()))
                {
                    let key = format!("routine {name}");
                    let written = store.change(|memory| {
                        let _ =
                            memory.remember(memory::Section::Ongoing, &key, line.as_deref(), None);
                    });
                    if let Err(err) = written {
                        warn!("The routine {name} is not written in the memory: {err}");
                    }
                }
                reply.send(kept.map_or_else(error, ok));
            }
            Request::Watch { on, off } => {
                reply.send(match thread {
                    Some(MAIN_THREAD) => {
                        bridge.watcher.set_watches(&on, &off).map_or_else(error, ok)
                    }
                    _ => error("only Claude, in the conversation of /claude, sets its watches"),
                });
            }
            Request::Invent {
                name,
                ron,
                textures,
            } => {
                let invented = invention(files.as_deref_mut(), &paths, thread, |place| {
                    invent::invent(place, &name, &ron, &textures)
                });
                reply.send(match invented {
                    Ok(invented) => ok(json!({
                        "blocks": invented.blocks,
                        "items": invented.items,
                        "recipes": invented.recipes,
                        "textures": invented.textures,
                        "next": "read again at once: /give one to try it",
                    })),
                    Err(why) => error(why),
                });
            }
            Request::Uninvent { name } => {
                let taken = invention(files.as_deref_mut(), &paths, thread, |place| {
                    invent::uninvent(place, &name)
                });
                reply.send(taken.map_or_else(error, |()| {
                    ok(json!({ "note": "taken out: its blocks laid are placeholders now" }))
                }));
            }
            Request::UndoBuild { name } => {
                if thread != Some(MAIN_THREAD) {
                    reply.send(error(
                        "only Claude, in the conversation of /claude, undoes builds",
                    ));
                    continue;
                }
                undo_build(bridge, &mut world_map, host, reply, &name);
            }
            Request::Undo | Request::Redo => {
                if let Some(why) = bridge.undo_refusal(thread) {
                    reply.send(error(why));
                    continue;
                }
                let order = match request {
                    Request::Undo => EditOrder::Undo,
                    _ => EditOrder::Redo,
                };
                let ticket = bridge.ticket();
                bridge.edits.insert(ticket, (reply, json!({})));
                let blackbox = bridge.threads.blackbox().clone();
                let order_of = (ticket, thread, bridge.acting);
                bridge
                    .effects
                    .ordered(&blackbox, order_of, (0, None), blackbox.tick());
                world_map
                    .world_edit
                    .order(host, order, Origin::Agent(ticket));
            }
            Request::Command { line, lines } => {
                let listed = line.is_none();
                let lines: Vec<String> = line.into_iter().chain(lines).collect();
                if lines.is_empty() || lines.len() > errands::MOST_LINES {
                    let most = errands::MOST_LINES;
                    reply.send(error(format!("give a `line`, or 1 to {most} `lines`")));
                    continue;
                }
                // none runs when one may not
                let fair = bridge.plays_fair(&world_map, host);
                let refused = lines
                    .iter()
                    .find_map(|line| bridge.command_refusal(thread, line, fair));
                if let Some(why) = &refused {
                    let fields = json!({ "lines": lines, "why": why, "fair": fair });
                    let blackbox = bridge.threads.blackbox();
                    blackbox.record(blackbox::Src::Claude, "command_refused", thread, fields);
                }
                if let Some(why) = refused {
                    reply.send(error(why));
                    continue;
                }
                let lines = lines.iter().map(|line| errands::typed(line)).collect();
                let ticket = bridge.ticket();
                let pose = thread
                    .and_then(|id| bridge.threads.anchor(id))
                    .map(|anchor| anchor.pose);
                bridge
                    .errands
                    .start(ticket, (host, pose), thread, (lines, listed), reply);
            }
            Request::Teleport { to, asked } => {
                if thread.is_some_and(|id| !bridge.threads.was_asked(id, &asked)) {
                    reply.send(error(
                        "the player did not write that to you: they are moved only when they \
                         ask for it, with their words quoted in `asked`",
                    ));
                    continue;
                }
                let ticket = bridge.ticket();
                // `~` from where the player is: they asked to be moved from there
                let lines = vec![format!("/tp {}", to.trim())];
                bridge
                    .errands
                    .start(ticket, (host, None), thread, (lines, false), reply);
            }
            Request::Say { text, name } => {
                let name = name.unwrap_or_else(|| api::DEFAULT_SAY_NAME.to_string());
                reply.send(say(&mut server, &lobby, &mut chat, &name, text));
            }
            Request::BodyControl { .. }
            | Request::BodyGo { .. }
            | Request::BodyLook { .. }
            | Request::BodyBreak { .. }
            | Request::BodyPlace { .. }
            | Request::BodyStrike { .. }
            | Request::BodyUse { .. }
            | Request::BodyInventory { .. }
            | Request::BodySay { .. }
            | Request::BodyState { .. }
            | Request::BodyGoal { .. }
            | Request::BodyPlan { .. }
            | Request::BodyMemory { .. }
            | Request::BodyDoctrine { .. }
            | Request::TeamBoard { .. }
            | Request::BodyBuild { .. } => reply.send(error("taken above")),
            Request::Act { steps } => {
                if steps.is_empty() || steps.len() > hands::MAX_STEPS {
                    reply.send(error(format!("an act has 1 to {} steps", hands::MAX_STEPS)));
                    continue;
                }
                let checked = steps.iter().enumerate().try_for_each(|(index, step)| {
                    step.check(player, &world_map.mobs)
                        .map_err(|why| format!("step {}: {why}", index + 1))
                });
                if let Err(why) = checked {
                    reply.send(error(why));
                    continue;
                }
                let before = api::slots_of(player);
                let ticket = bridge.ticket();
                let act = Act {
                    reply,
                    before,
                    thread,
                };
                bridge.acts.insert(ticket, act);
                bridge.hands.order(ticket, host, steps);
            }
        }
    }
    // the pictures of the black box: before the edits of the tick are laid
    let blackbox = bridge.threads.blackbox().clone();
    if bridge.effects.pictures_due(&blackbox) {
        let palette = bridge
            .palette
            .get_or_insert_with(|| sketch::Palette::load(&paths.assets_folder_path));
        bridge.effects.draw(&blackbox, &world_map.chunks, palette);
    }
}

/// Counts the run of a skill of the library, and makes a script named that did its work a
/// candidate of the library, once its work is checked.
fn skill_of_script(bridge: &mut AgentBridge, running: script::Running, done: bool) {
    let library = bridge.library();
    let from = running.skill.as_ref().and_then(|skill| library.get(skill));
    if let Some(skill) = &running.skill {
        library.ran(skill, !done);
    }
    let named = match (running.name, running.description, from) {
        (Some(name), Some(description), _) => Some((name, description)),
        (_, _, Some((_, skill))) => Some((skill.name, skill.description)),
        _ => None,
    };
    if let (true, Some((name, description))) = (done, named) {
        let candidate = skills::Candidate {
            name,
            description,
            source: running.source,
            params: running.params,
        };
        bridge.candidates.retain(|(thread, kept)| {
            !(*thread == running.thread
                && skills::slug(&kept.name) == skills::slug(&candidate.name))
        });
        bridge.candidates.push((running.thread, candidate));
    }
}

/// What the script asked of `thread` starts with: its source, given or of the library, checked,
/// and the tools of its thread. A script does not start another.
fn start_script(
    bridge: &AgentBridge,
    world_map: &ServerWorldMap,
    (host, thread, from_script): (PlayerId, Option<ThreadId>, Option<u32>),
    asked: script::Asked,
) -> Result<script::Start, String> {
    if from_script.is_some() {
        return Err("a script does not start another".into());
    }
    if thread == Some(MAIN_THREAD) {
        return Err("only the agents run scripts: hand them the work".into());
    }
    if !world_map.players.contains_key(&host) {
        return Err("the player is not in the world".into());
    }
    let source = match (asked.source, &asked.skill) {
        (Some(source), None) => source,
        (None, Some(skill)) => match bridge.library().get(skill) {
            Some((_, kept)) => kept.source,
            None => return Err(format!("no skill {skill} in the library: skill_search it")),
        },
        _ => return Err("give the `source` of a script, or the name of a `skill`".into()),
    };
    script::check(&source)?;
    let kit = thread.and_then(|id| bridge.threads.kit_of(id));
    let tools = mcp::tools_of(thread, kit.unwrap_or(mcp::Kit::Builder))
        .iter()
        .filter_map(|tool| tool["name"].as_str().map(str::to_string))
        .collect();
    Ok(script::Start {
        thread,
        source,
        params: asked.params.unwrap_or_else(|| json!({})),
        tools,
        name: asked.name,
        description: asked.description,
        skill: asked.skill,
    })
}

/// Does the request `request` about the bodies Claude plays (`body`), for the player `host`.
fn body_request(
    bridge: &mut AgentBridge,
    world_map: &mut ServerWorldMap,
    (server, lobby, chat): (&mut RenetServer, &ServerLobby, &mut ChatConversation),
    (host, thread): (PlayerId, Option<ThreadId>),
    request: Request,
    reply: Reply,
) {
    if let Request::BodyGoal {
        body,
        have,
        count,
        reach_y,
        kill,
        farm,
        doctrine,
        wake_me,
        finish,
    } = request
    {
        let order = brain::goal::GoalOrder {
            have,
            count,
            reach_y,
            kill,
            farm,
            doctrine,
            wake_me,
            finish,
        };
        let bridge = &mut *bridge;
        reply.send(match body.resolve(thread) {
            Ok(body) => bridge
                .goals
                .start(&mut bridge.bodies, world_map, host, body, order),
            Err(why) => error(why),
        });
        return;
    }
    if let Request::BodyPlan { body } = request {
        reply.send(match body.resolve(thread) {
            Ok(body) => bridge.goals.view(body),
            Err(why) => error(why),
        });
        return;
    }
    let bodies = &mut bridge.bodies;
    // the body named, as the thread that asks may play it
    let resolve = |body: body::Body| body.resolve(thread);
    if let Some((body, order, queue)) = request.body_order() {
        reply.send(match resolve(body) {
            Ok(body) => bodies.order(world_map, host, body, order, queue),
            Err(why) => error(why),
        });
        return;
    }
    let body = match &request {
        Request::BodyControl { body, .. }
        | Request::BodyState { body, .. }
        | Request::BodyDoctrine { body, .. }
        | Request::BodySay { body, .. } => Some(*body),
        Request::BodyMemory { body, .. } => *body,
        _ => None,
    };
    let body = match body.map(resolve).transpose() {
        Ok(body) => body,
        Err(why) => {
            reply.send(error(why));
            return;
        }
    };
    match (request, body) {
        (Request::BodyControl { action, .. }, Some(body)) => {
            let (answer, told) = bodies.control(world_map, host, body, action);
            if let Some(body::Told::Piloting(on)) = told {
                tell_news(server, host, ClaudeNews::Piloting(on));
                let fields = json!({ "held": on, "by": "claude" });
                let blackbox = bridge.threads.blackbox();
                blackbox.record(blackbox::Src::Claude, "hand", thread, fields);
            }
            reply.send(answer);
        }
        (Request::BodyState { wait, .. }, Some(body)) => {
            bodies.state(world_map, host, body, wait, reply)
        }
        (
            Request::BodyDoctrine {
                posture,
                protect,
                engage,
                retreat,
                eat,
                weapon,
                never_hit,
                after,
                ..
            },
            Some(body),
        ) => {
            let change = body::DoctrineChange {
                posture,
                protect,
                engage,
                retreat,
                eat,
                weapon,
                never_hit,
                after,
            };
            reply.send(bodies.doctrine(host, body, change));
        }
        (
            Request::BodyMemory {
                kind, within, base, ..
            },
            body,
        ) => {
            if let Some(base) = base {
                bodies.set_base(IVec3::from_array(base));
            }
            reply.send(bodies.memory_view(world_map, host, body, kind, within));
        }
        (
            Request::TeamBoard {
                doing,
                chest,
                missing,
                note,
            },
            _,
        ) => {
            let who = match thread {
                Some(MAIN_THREAD) | None => claude::NAME.to_string(),
                Some(thread) => match bodies.agent_bodies().find(|(of, _)| *of == thread) {
                    Some((_, id)) => world_map
                        .players
                        .get(&id)
                        .map_or(format!("agent {thread}"), |player| player.name.clone()),
                    None => format!("agent {thread}"),
                },
            };
            bodies.board.write(&who, doing, chest, missing, note);
            reply.send(ok(json!({ "board": bodies.board.view(world_map) })));
        }
        (Request::BodySay { text, .. }, Some(body)) => {
            let speaker = match body {
                body::Body::Player => Err("the player speaks for themselves".to_string()),
                body::Body::Claude => bodies.claude().ok_or_else(|| {
                    "there is no Claude player: spawn it first with `body_control` `spawn`"
                        .to_string()
                }),
                body::Body::Agent(thread) => bodies
                    .agent_bodies()
                    .find(|(of, _)| *of == thread)
                    .map(|(_, id)| id)
                    .ok_or_else(|| "you have no body".to_string()),
                body::Body::Own => Err("no such body".to_string()),
            };
            let answer = match speaker {
                Err(why) => error(why),
                Ok(id) => {
                    let name = world_map
                        .players
                        .get(&id)
                        .map_or(claude::NAME.to_string(), |player| player.name.clone());
                    let now = shared::utils::unix_time_ms();
                    match record_chat_message(chat, &name, text, now) {
                        Some(line) => {
                            for &id in lobby.players.keys() {
                                let message = ServerToClientMessage::ChatMessage(line.clone());
                                server.send_game_message(id, message);
                            }
                            ok(json!({}))
                        }
                        None => error("the text is empty or too long for the chat"),
                    }
                }
            };
            reply.send(answer);
        }
        _ => reply.send(error("not about the bodies")),
    }
}

/// Sends the game of each player Claude plays the input of its pilot (`bots::Bots::pilot`)
/// made at this real-time tick, which it plays as its own (`ClaudeNews::Pilot`). Right after
/// the bots made their inputs.
pub fn pilot_frames_system(
    mut world_map: ResMut<ServerWorldMap>,
    server: Option<ResMut<RenetServer>>,
) {
    let frames = world_map.bots.take_pilot_frames();
    let Some(mut server) = server else {
        return;
    };
    for (id, input) in frames {
        tell_news(&mut server, id, ClaudeNews::Pilot(Box::new(input)));
    }
}

/// Tells the game of the player what the bodies of Claude play, when it changes: the quest card
/// of a goal (`ClaudeNews::Quest`) and the ghost of a build (`ClaudeNews::Ghost`), sent whole once
/// it starts, the game hiding each block as it is laid.
pub fn body_news_system(
    bridge: Res<AgentBridge>,
    world_map: Res<ServerWorldMap>,
    server: Option<ResMut<RenetServer>>,
    mut told: Local<(
        Option<shared::claude::Quest>,
        std::collections::HashSet<IVec3>,
    )>,
) {
    let (Some(mut server), Some(host)) = (server, bridge.host()) else {
        return;
    };
    let quest = bridge.goals.quest(&bridge.bodies, &world_map, host);
    if quest != told.0 {
        tell_news(
            &mut server,
            host,
            ClaudeNews::Quest(quest.clone().map(Box::new)),
        );
        told.0 = quest;
    }
    let ghost = brain::goal::ghost(&bridge.bodies);
    let cells: std::collections::HashSet<IVec3> = ghost
        .iter()
        .map(|cell| IVec3::from_array(cell.at))
        .collect();
    // a new build, or the last one ended
    let renewed = !cells.is_subset(&told.1) || (cells.is_empty() && !told.1.is_empty());
    if renewed {
        tell_news(&mut server, host, ClaudeNews::Ghost(ghost));
        told.1 = cells;
    }
}

/// Orders `edit` as one edit of the player `host`, answered to `reply` once it ended with what
/// `told` says besides: the edit of a thread of `/claude` is laid layer by layer, from the bottom
/// up, or from the top down when it digs, each layer told as it is laid.
fn order_edit(
    bridge: &mut AgentBridge,
    world_map: &mut ServerWorldMap,
    (host, thread): (PlayerId, Option<ThreadId>),
    reply: Reply,
    (edit, told): (CellEdit, Value),
) {
    if edit.is_empty() {
        let mut answer = json!({ "changed": 0 });
        if let (Some(answer), Value::Object(told)) = (answer.as_object_mut(), told) {
            answer.extend(told);
        }
        reply.send(ok(answer));
        return;
    }
    // two agents at work never build in the same place
    if let (Some(id), Some(area)) = (thread, edit.area()) {
        if let Err(why) = bridge.threads.claim(id, (area.min, area.max)) {
            reply.send(error(why));
            return;
        }
    }
    let ticket = bridge.ticket();
    bridge.edits.insert(ticket, (reply, told));
    // the undo of a build by name is Claude's, from its conversation
    let by = thread.or((bridge.acting == "undo_build").then_some(MAIN_THREAD));
    let blackbox = bridge.threads.blackbox().clone();
    let area = edit.area().map(|area| (area.min, area.max));
    let tick = blackbox.tick();
    bridge.effects.ordered(
        &blackbox,
        (ticket, by, bridge.acting),
        (edit.len() as u64, area),
        tick,
    );
    let edit = match thread {
        Some(id) => {
            let area = edit.area().map(|area| (area.min, area.max));
            bridge.building.insert(ticket, (id, area));
            edit.layered()
        }
        None => edit,
    };
    world_map
        .world_edit
        .order_cells(host, edit, Origin::Agent(ticket));
}

/// Undoes the build `name` of the memory (`builds`): one edit of the player, which puts back
/// what was there where the build is still there, answered to `reply` once done, and the build
/// forgotten then.
fn undo_build(
    bridge: &mut AgentBridge,
    world_map: &mut ServerWorldMap,
    host: PlayerId,
    reply: Reply,
    name: &str,
) {
    let Some(store) = bridge.link.as_ref().and_then(|link| link.memory.clone()) else {
        reply.send(error("this world keeps no memory"));
        return;
    };
    let memory = store.load();
    let Some(build) = memory.build(name) else {
        let names: Vec<&str> = memory.builds.iter().map(|(key, _)| key.as_str()).collect();
        reply.send(error(format!(
            "no build is named \"{name}\"; the builds: {}",
            names.join(", ")
        )));
        return;
    };
    if bridge.threads.builds_now(&build.id) || bridge.undoing.values().any(|id| *id == build.id) {
        reply.send(error(
            "its agent still works on it, or it is being undone: wait for it to end",
        ));
        return;
    }
    if !build.undo {
        reply.send(error(
            "this build changed too many blocks to be kept for its undo: take it back with \
             /fill, or an agent",
        ));
        return;
    }
    let Some(record) = builds::load(&store.dir, &build.id) else {
        reply.send(error(
            "the file of this build is gone: it can no longer be undone",
        ));
        return;
    };
    let (edit, restored, kept) = record.undo_edit(&world_map.chunks);
    let told = json!({ "build": name, "restored": restored, "kept_changed": kept });
    let blackbox = bridge.threads.blackbox().clone();
    bridge
        .effects
        .build_undone(&blackbox, &build.id, Some(MAIN_THREAD));
    if edit.is_empty() {
        forget_build(&store, &build.id);
    } else {
        bridge
            .undoing
            .insert(bridge.next_ticket.wrapping_add(1), build.id.clone());
    }
    // at once, as an undo of the player, and of no thread: no zone holds it back
    order_edit(bridge, world_map, (host, None), reply, (edit, told));
}

/// Forgets the build `id` of the memory `store`, and its file.
fn forget_build(store: &memory::Store, id: &str) {
    let forgotten = store.change(|memory| memory.builds.retain(|(_, build)| build.id != id));
    if let Err(err) = forgotten.and_then(|()| builds::remove(&store.dir, id)) {
        warn!("The build {id} is not forgotten: {err}");
    }
}

/// Carries out the player's choice of the proposal shown: the variant accepted built as one
/// edit of the player (one step of its undo), the hologram taken away, and Claude told, by the
/// answer of its call if it still waits, else by a line of its thread.
fn choose(
    bridge: &mut AgentBridge,
    world_map: &mut ServerWorldMap,
    server: &mut RenetServer,
    host: PlayerId,
    (proposal, variant): (u32, Option<u8>),
) {
    let Some(decision) = bridge.proposals.choose(proposal, variant) else {
        return;
    };
    tell_news(server, host, ClaudeNews::Proposal(None));
    let line = decision.line();
    let propose::Decision {
        id,
        thread,
        reply,
        accepted,
        ..
    } = decision;
    let waited = reply.is_some();
    // a call no longer waiting is told by a line: its answer goes nowhere
    let reply = reply.unwrap_or_else(|| Reply::new().0);
    let blackbox = bridge.threads.blackbox().clone();
    let fields = json!({
        "tool": "propose",
        "proposal": id,
        "chosen": accepted.as_ref().map_or(json!(false), |(label, _)| json!(label)),
        "refused": accepted.is_none(),
        "waited": waited,
    });
    blackbox.record(blackbox::Src::Tool, "effect", thread, fields);
    if accepted.is_none() {
        let fields = json!({ "proposal": id });
        blackbox.record(blackbox::Src::Player, "proposal_refused", thread, fields);
    }
    match accepted {
        Some((label, edit)) => {
            let told = json!({ "proposal": id, "accepted": label });
            bridge.acting = "propose";
            order_edit(bridge, world_map, (host, thread), reply, (edit, told));
        }
        None => reply.send(ok(json!({
            "proposal": id,
            "refused": true,
            "state": "the player refused every variant: nothing was built",
        }))),
    }
    if !waited {
        bridge.proposals_told.push((thread, line));
    }
}

/// The answer to `look`: the picture the game drew, which the MCP endpoint gives as an image.
fn picture(jpeg: Option<Vec<u8>>) -> Value {
    match jpeg {
        Some(jpeg) if jpeg.len() <= PICTURE_BYTES => {
            use base64::Engine;
            let text = base64::engine::general_purpose::STANDARD.encode(jpeg);
            let mut answer = json!({});
            answer[mcp::JPEG] = text.into();
            ok(answer)
        }
        _ => error("the game of the player could not draw the picture"),
    }
}

/// Does what Claude asks of its agents (`Request::StartAgent` and the two others), in the world
/// `world` of the player `player`.
fn direct(bridge: &mut AgentBridge, request: Request, player: &str, world: &str) -> Value {
    let done = match request {
        Request::StopAgent { agent }
            if agent == MAIN_THREAD || !bridge.stop_thread(agent, false) =>
        {
            Err(format!("no agent {agent} at work"))
        }
        Request::StopAgent { .. } => Ok(json!({})),
        Request::StartAgent {
            title,
            task,
            body,
            role,
            at,
            resume,
            zone,
        } => match bridge.link.as_ref() {
            Some(_) if body && bridge.bodies.agent_bodies().count() >= threads::MAX_AGENTS => {
                Err(format!(
                    "{} agents have a body already, the most at once",
                    threads::MAX_AGENTS
                ))
            }
            Some(link) => {
                let task = match body {
                    true => format!("{task}\n{}", guide::agent_body(role)),
                    false => task,
                };
                let zone = zone.map(|zone| (IVec3::from(zone.min), IVec3::from(zone.max)));
                let started = bridge.threads.start_agent(
                    (&title, &task),
                    (body, resume, zone),
                    &link.desk(player, world),
                );
                started.and_then(|agent| {
                    let mut answer = json!({ "agent": agent });
                    if body {
                        answer["body"] = json!(bridge.bodies.ask_body(
                            agent,
                            role,
                            &title,
                            at.map(IVec3::from_array),
                        )?);
                    }
                    Ok(answer)
                })
            }
            None => Err("the bridge is closed".to_string()),
        },
        Request::TellAgent { agent, message } => match bridge.link.as_ref() {
            Some(link) => bridge
                .threads
                .tell_agent(agent, &message, None, &link.desk(player, world))
                .map(|()| json!({})),
            None => Err("the bridge is closed".to_string()),
        },
        Request::Remember {
            section,
            key,
            text,
            at,
            forget,
        } => match bridge.link.as_ref() {
            Some(link) => bridge.threads.remember(
                (section, &key),
                (text.as_deref(), at),
                forget,
                &link.desk(player, world),
            ),
            None => Err("the bridge is closed".to_string()),
        },
        _ => Err("not about the agents".to_string()),
    };
    done.map_or_else(error, ok)
}

/// Where the player `id` stands and looks, and what `here` tells, for the work it asks for.
fn anchor_of(
    world_map: &ServerWorldMap,
    id: PlayerId,
    lobby: &ServerLobby,
    time: u64,
    sky: SkyOver,
) -> Option<Anchor> {
    let player = world_map.players.get(&id)?;
    let pose = Pose {
        position: player.position,
        camera: player.camera_transform,
    };
    let here = here_fields(world_map, id, lobby, time, sky)?;
    Some(Anchor { pose, here })
}

/// Puts the body and the eyes of the player `id` at `pose`, for a command of a thread to run from
/// where the player was as they asked for its work: `~` and what is ahead are taken from there.
/// Returns where they were, which `stand_back` puts them again.
pub fn stand_at(world_map: &mut ServerWorldMap, id: PlayerId, pose: Pose) -> Option<Pose> {
    let player = world_map.players.get_mut(&id)?;
    let was = Pose {
        position: player.position,
        camera: player.camera_transform,
    };
    player.position = pose.position;
    player.camera_transform = pose.camera;
    Some(was)
}

/// Puts the player `id` back where it `was` once the command ran from `pose`, unless the command
/// moved it.
pub fn stand_back(world_map: &mut ServerWorldMap, id: PlayerId, pose: Pose, was: Pose) {
    let Some(player) = world_map.players.get_mut(&id) else {
        return;
    };
    if player.position == pose.position {
        player.position = was.position;
    }
    if player.camera_transform == pose.camera {
        player.camera_transform = was.camera;
    }
}

/// What `here` tells: the view of the player the agent acts as, its health and its effects, the
/// hour, the weather, the biome, the other players, the mobs near it. None when the player is not
/// in the world.
fn here_fields(
    world_map: &ServerWorldMap,
    host: PlayerId,
    lobby: &ServerLobby,
    time: u64,
    sky: SkyOver,
) -> Option<Value> {
    let player = world_map.players.get(&host)?;
    let mut view = api::player_view(&world_map.chunks, player);
    let mobs = api::mobs_near(player, &world_map.mobs);
    let others: Vec<Value> = lobby
        .players
        .keys()
        .filter(|id| **id != host)
        .filter_map(|id| world_map.players.get(id))
        .map(api::other_player)
        .collect();
    let biome = sky
        .terrain
        .zip(sky.generation)
        .map(|(terrain, generation)| {
            let at = player.position.floor().as_ivec3();
            let biome = terrain.column_shape(at.x, at.z).biome;
            generation.biomes.get(biome).key.clone()
        });
    let hour = hour_at(world_map.day_tick_at(time, player.position));
    if let Some(map) = view.as_object_mut() {
        map.insert("health".into(), json!(player.health));
        map.insert("food".into(), json!(player.food));
        map.insert("effects".into(), survey::effects_of(player));
        map.insert("time".into(), json!(time));
        map.insert("hour".into(), json!((hour * 10.0).round() / 10.0));
        map.insert("weather".into(), json!(sky.weather.map(WeatherKind::name)));
        map.insert("biome".into(), json!(biome));
        map.insert("difficulty".into(), json!(world_map.difficulty.name()));
        map.insert("others".into(), Value::Array(others));
        map.insert("mobs".into(), mobs);
    }
    Some(view)
}

/// Writes `text` in the chat of every player under `name`, kept in its history as a player's
/// line; refused under a name a player or the server has.
fn say(
    server: &mut RenetServer,
    lobby: &ServerLobby,
    chat: &mut ChatConversation,
    name: &str,
    text: String,
) -> Value {
    let taken = lobby
        .players
        .values()
        .map(|player| player.name.as_str())
        .chain([SERVER_AUTHOR]);
    if !api::say_name_allowed(name, taken) {
        return error(format!(
            "{name} is no name to speak under: 1 to {} letters, digits, spaces, _ or -, \
             and no player's",
            api::SAY_NAME_CHARS
        ));
    }
    let Some(line) = record_chat_message(chat, name, text, shared::utils::unix_time_ms()) else {
        return error("the text is empty or too long for the chat");
    };
    for &id in lobby.players.keys() {
        server.send_game_message(id, ServerToClientMessage::ChatMessage(line.clone()));
    }
    ok(json!({}))
}

/// Answers the agent's builds, undos and redos whose edits ended in the tick, its `act`s done or
/// given up, its waits over and the pictures that never came.
pub fn agent_replies_system(
    mut bridge: ResMut<AgentBridge>,
    mut world_map: ResMut<ServerWorldMap>,
    time: Option<Res<ServerTime>>,
    paths: Option<Res<GameFolderPaths>>,
    generator: Option<Res<crate::world::simulation::LoadedGenerator>>,
) {
    if bridge.bodies.horizon.is_none() {
        bridge.bodies.horizon = generator.map(|generator| generator.0.terrain().clone());
    }
    // a call of `propose` waits for the player's choice only so long
    bridge.proposals.expire(Instant::now());
    bridge.box_looks.poll();
    // the orders of the bodies Claude plays, for their pilots' next inputs
    let host = bridge.host();
    let memory_dir = bridge
        .link
        .as_ref()
        .and_then(|link| link.memory.as_ref())
        .map(|store| store.dir.clone());
    bridge.bodies.attach_memory(memory_dir);
    // the builds of the memory, which the legs of the bodies never break into
    if bridge.bodies.zones_due() {
        if let Some(store) = bridge.link.as_ref().and_then(|link| link.memory.as_ref()) {
            let zones = store
                .load()
                .builds
                .iter()
                .map(|(_, build)| (IVec3::from_array(build.min), IVec3::from_array(build.max)))
                .collect();
            bridge.bodies.build_zones = zones;
        }
    }
    let split = &mut *bridge;
    let threads = &split.threads;
    split
        .bodies
        .retire_agents(&mut world_map, |thread| threads.is_working(thread));
    bridge.bodies.tick(&mut world_map, host);
    if bridge.last_host.is_some() && host.is_none() {
        let blackbox = bridge.blackbox();
        blackbox.record(blackbox::Src::Player, "left", Some(MAIN_THREAD), json!({}));
    }
    bridge.last_host = host;
    // the hour of where the player the bodies serve is
    let now = time.map_or(0, |time| time.0);
    let day_tick = host
        .and_then(|host| world_map.players.get(&host))
        .map_or(world_map.day_tick(now), |player| {
            world_map.day_tick_at(now, player.position)
        });
    let bridge_ref = &mut *bridge;
    bridge_ref.goals.tick(&mut bridge_ref.bodies, day_tick);
    // what the bodies decided and met, in the black box under the thread each plays for
    let blackbox = bridge_ref.blackbox().clone();
    for (body, note) in bridge_ref.bodies.take_notes() {
        let thread = match body {
            body::Body::Agent(thread) => thread,
            _ => MAIN_THREAD,
        };
        let witness = bridge_ref.witnesses.entry(body).or_default();
        witness.read(&note);
        // a body stuck or dead: an incident, with the blocks around it
        let incident = blackbox::incident::Witness::incident_of(&note)
            .zip(host.and_then(|host| bridge_ref.bodies.player_of(body, host).ok()))
            .and_then(|(kind, id)| Some((kind, world_map.players.get(&id)?)));
        if let Some((kind, player)) = incident.filter(|_| blackbox.is_open()) {
            let feet = brain::skills::feet_cell(player);
            let held = player
                .inventory
                .inner
                .get(&player.hotbar_slot)
                .map(|stack| api::item_name(stack.item_id));
            let state = json!({
                "feet": feet.to_array(),
                "health": player.health,
                "food": player.food,
                "held": held,
            });
            let told = witness.incident(kind, None, 0, &note.2, state);
            let cells = blackbox::incident::cells_ron(&world_map.chunks, feet, witness.target());
            blackbox.incident(thread, kind, told, &cells);
        }
        let (src, ev, mut fields) = note;
        if let Value::Object(fields) = &mut fields {
            fields.insert("body".into(), json!(body.name()));
        }
        blackbox.record(src, ev, Some(thread), fields);
    }
    bridge_ref
        .goals
        .restore(&mut bridge_ref.bodies, &mut world_map, host);
    // what the edits of the agents changed, for each to be undone by its name
    for (ticket, records) in std::mem::take(&mut world_map.world_edit.agent_records) {
        let building = bridge.building.get(&ticket).map(|(id, _)| *id);
        let errand = bridge.errands.thread_of(ticket);
        let Some(id) = building.or(errand) else {
            continue;
        };
        let mut record = builds::Record::default();
        for chunk in &records {
            for (at, before) in chunk.cells() {
                record.add(at, before, world_map.chunks.get_block(at).copied());
            }
        }
        // a command's edit counts in what the agent built too
        if building.is_none() {
            bridge.threads.built(id, record.area(), record.blocks());
            let blackbox = bridge.threads.blackbox().clone();
            let done = (record.area(), record.blocks());
            bridge.effects.command_edit(&blackbox, id, done);
        }
        bridge.threads.record(id, record);
    }
    for (ticket, layer, area) in std::mem::take(&mut world_map.world_edit.agent_layers) {
        if let Some(&(id, _)) = bridge.building.get(&ticket) {
            let place = activity::Place {
                kind: ActivityKind::Build,
                at: activity::middle_of(layer.min, layer.max),
                area: Some((area.min, area.max)),
            };
            bridge.threads.activity(id, place);
        }
    }
    let blackbox = bridge.threads.blackbox().clone();
    // the undos of the player take back the last edit, which may be a request's
    for (player, kind, _) in std::mem::take(&mut world_map.world_edit.player_undos) {
        if Some(player) != host {
            continue;
        }
        let ev = match kind {
            shared::world::world_edit::EditKind::Undo => "undo",
            _ => "redo",
        };
        blackbox.record(blackbox::Src::Player, ev, Some(MAIN_THREAD), json!({}));
        if ev == "undo" {
            bridge.effects.undone(&blackbox, "player", None);
        }
    }
    for (ticket, news) in std::mem::take(&mut world_map.world_edit.agent_news) {
        bridge
            .effects
            .ended(&blackbox, ticket, &news, blackbox.tick());
        if let Some(build) = bridge.undoing.remove(&ticket) {
            let store = bridge.link.as_ref().and_then(|link| link.memory.as_ref());
            if let (Some(store), EditNews::Done { .. }) = (store, &news) {
                forget_build(store, &build);
            }
        }
        if let Some((id, area)) = bridge.building.remove(&ticket) {
            if let EditNews::Done { changed, .. } = &news {
                bridge.threads.built(id, area, *changed);
            }
        }
        match bridge.edits.remove(&ticket) {
            Some((reply, told)) => reply.send(api::edit_answer(&news, told)),
            None => {
                let outcome = chat_answer(&news).unwrap_or_default();
                bridge.errands.edited(ticket, outcome);
            }
        }
    }
    // the scripts that ended: their edits one step of the undo, and their answers
    if let Some(host) = host {
        for (mut running, ended) in bridge.scripts.take_ended() {
            let steps = world_map.world_edit.merge_since(host, running.undo_before);
            if let Some(reply) = running.reply.take() {
                reply.send(script::answer(running.id, &ended, steps));
            }
            skill_of_script(&mut bridge, running, ended.result.is_ok());
        }
    }
    // the verdicts of the inspectors: the scripts of the work they passed join the library
    for (agent, passed) in bridge.threads.take_verdicts() {
        bridge.keep_skills(Some(agent), passed, "inspector");
    }
    for (reply, ticks) in std::mem::take(&mut bridge.waits) {
        match ticks.checked_sub(1) {
            Some(left) => bridge.waits.push((reply, left)),
            None => reply.send(ok(json!({}))),
        }
    }
    // the pictures the game did not draw in time: sketched by the server
    let now = Instant::now();
    let late = bridge.looks.iter();
    let late = late.filter(|(_, look)| now.saturating_duration_since(look.since) > PICTURE_TIME);
    let late: Vec<u32> = late.map(|(ticket, _)| *ticket).collect();
    let host = bridge.host();
    let camera = host
        .and_then(|host| world_map.players.get(&host))
        .map(|player| player.camera_transform);
    for ticket in late {
        let Some(look) = bridge.looks.remove(&ticket) else {
            continue;
        };
        let (Some(camera), Some(paths)) = (camera, paths.as_ref()) else {
            look.reply.send(error("the player is not in the world"));
            continue;
        };
        let palette = bridge
            .palette
            .get_or_insert_with(|| sketch::Palette::load(&paths.assets_folder_path));
        let answer = look.sketch(&world_map.chunks, palette, camera);
        look.reply.send(answer);
    }
    for done in bridge.hands.take_finished() {
        let Some(Act { reply, before, .. }) = bridge.acts.remove(&done.ticket) else {
            continue;
        };
        match host.and_then(|host| world_map.players.get(&host)) {
            Some(player) => reply.send(api::act_answer(player, &before, done.notes)),
            None => reply.send(error("the player is not in the world")),
        }
    }
    for ticket in bridge.hands.take_stalled(Instant::now()) {
        if let Some(act) = bridge.acts.remove(&ticket) {
            act.reply.send(error(format!(
                "the game of the player sent no input for {} s: is it paused?",
                hands::STALL.as_secs()
            )));
        }
    }
}

/// The agent's module: it takes the orders of the threads of `/claude` (`ClaudeOrder`), always
/// on (only the player of a solo world has threads).
pub struct AgentModule;

impl ServerModule for AgentModule {
    fn id(&self) -> &'static str {
        "agent"
    }

    fn build(&self, app: &mut App) {
        crate::modules::gate_sets(app, self.sets(), self.feature());
    }

    fn handle_feature_message(
        &self,
        client_id: u64,
        msg: &FeatureMessage,
        world: &mut World,
    ) -> bool {
        if msg.feature != ClaudeOrder::FEATURE {
            return false;
        }
        match ClaudeOrder::decode(msg) {
            Ok(order) => {
                if let Some(mut bridge) = world.get_resource_mut::<AgentBridge>() {
                    bridge.orders.push((client_id, order));
                }
            }
            Err(err) => debug!("{err}"),
        }
        true
    }
}
