//! The journal of a server: what it takes to play the same game again (`docs/rfcs/reruns.md`).
//!
//! A server that keeps one ([`start`]) writes how it started, the seed of its dice
//! (`shared::dice`) and, tick after tick, all it heard from outside ([`tape::heard`]). [`rerun`]
//! starts the same server on that file, with no network, as fast as the machine goes, and tells
//! the first tick that did not come out as recorded: none, on the build that recorded it.

mod file;
mod fingerprint;
mod report;
mod tape;

use std::net::{Ipv4Addr, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread::JoinHandle;

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use bevy_renet::RenetServer;
use rustcraft_protocol::api::RealmConfig;
use serde::{Deserialize, Serialize};
use shared::{
    dice, ContentSource, GameFolderPaths, GameServerConfig, HubTrust, ModSource, NewWorldSettings,
    ServerAuth, SoloHost, PROTOCOL_HASH, REALTIME_TICK, REALTIME_TICKS_PER_SECOND,
};
use uuid::Uuid;

use crate::hub::{RealmLink, RealmWatch};
use crate::init::ServerOptions;
use crate::world::data::world_dir;
use crate::world::format::WORLD_FILE;

pub use file::{Keep, JOURNALS_DIR, JOURNAL_EXTENSION};
pub use fingerprint::Fingerprint;
pub(crate) use report::report;
pub use tape::Parting;
pub(crate) use tape::{end_tick_system, heard, heard_as_text, rerunning, Source};

/// Set to 0, no server of the process keeps a journal.
pub const JOURNAL_VARIABLE: &str = "RUSTCRAFT_JOURNAL";

/// The address of the hub in a rerun, which asks it nothing.
const NO_HUB: &str = "http://127.0.0.1:9";

/// How the server of a journal started: the first thing in it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Header {
    pub version: String,
    pub commit: String,
    /// Whether the sources had changes no commit holds.
    pub dirty: bool,
    /// What a client and a server compare: two builds of the same one speak the same messages.
    pub protocol: u64,
    pub os: String,
    pub started_unix_ms: u64,
    /// The seed of the dice (`shared::dice::seed`).
    pub dice: u64,
    pub world: String,
    /// Whether the world is saved: when it existed already, a copy of it goes with the journal.
    pub saved: bool,
    /// What the world is made with, its seed among them.
    pub new_world: NewWorldSettings,
    pub solo: bool,
    /// The player of a solo world.
    pub host: Option<u64>,
    pub max_render_distance: u32,
    pub max_players: usize,
    /// The hub whose accounts it takes.
    pub hub: Option<String>,
    pub content: ContentSource,
    pub mods: ModSource,
    pub network_packs: Vec<String>,
    pub bench: bool,
    pub habitants: bool,
    pub spawn_at_rim: Option<String>,
    pub vehicle_showground: bool,
    /// Its realm on the hub, without the key of its transport.
    pub realm: Option<RealmConfig>,
    /// Whether that realm had one, and its players leave with tokens.
    pub tokens: bool,
}

/// The journal a server keeps, until it is dropped on the thread of the server: its end is then
/// written, even as the server crashes.
pub(crate) struct Journal {
    path: PathBuf,
    writer: Option<JoinHandle<()>>,
}

impl Journal {
    /// Removes the journal: the world was made ready, and never played.
    pub fn discard(mut self) {
        self.close();
        if let Err(err) = file::remove(&self.path) {
            warn!("Could not remove {}: {err}", self.path.display());
        }
    }

    fn close(&mut self) {
        // the tick under way is told only when it crashes: a rerun goes into it
        tape::stop(std::thread::panicking());
        if let Some(writer) = self.writer.take() {
            let _ = writer.join();
        }
    }
}

impl Drop for Journal {
    fn drop(&mut self) {
        self.close();
    }
}

/// Seeds the dice of this thread, and starts the journal of the server about to run on it, if it
/// keeps one: a solo world, or a server whose world is never saved (the games of the network, the
/// bench), which starts from nothing but `config` and `options`. A new world is given its seed.
pub(crate) fn start(
    config: &mut GameServerConfig,
    options: &ServerOptions,
    realm: Option<&RealmConfig>,
    paths: &GameFolderPaths,
) -> Option<Journal> {
    if rerunning() {
        return None;
    }
    // from the machine: they seed the dice, and the world
    #[allow(clippy::disallowed_methods)]
    let (dice, seed) = (rand::random(), rand::random());
    dice::seed(Some(dice));
    let off = std::env::var(JOURNAL_VARIABLE).is_ok_and(|kept| kept == "0");
    if off || !(options.ephemeral || config.is_solo) {
        return None;
    }
    let dir = paths.game_folder_path.join(JOURNALS_DIR);
    // the game folder of a server of the official network is a few megabytes of memory, but for the
    // volume mounted there for its journals (`apps/hub/realm-agent/src/spec.rs`)
    if realm.is_some() && !options.bench && !dir.is_dir() {
        return None;
    }
    let world = (world_dir(paths, &config.world_name).ok())
        .filter(|dir| !options.ephemeral && dir.join(WORLD_FILE).exists());
    if world.is_none() {
        config.new_world.seed.get_or_insert(seed);
    }
    let name = match options.network_packs.first() {
        Some((game, _)) => game,
        None => &config.world_name,
    };
    let path = file::new_path(&dir, name);
    let keep = match config.is_solo {
        true => Keep::PLAYER,
        false => Keep::SERVER,
    };
    if !config.is_solo {
        report::sweep(&paths.game_folder_path);
    }
    let header = header(dice, config, options, realm);
    let started = (world.map_or(Ok(()), |world| {
        file::copy_world(&world, &file::world_of(&path))
    }))
    .and_then(|()| file::create(&path, &header, keep));
    match started {
        Ok((to, writer)) => {
            info!("Keeping the journal {}", path.display());
            tape::write(to);
            Some(Journal {
                path,
                writer: Some(writer),
            })
        }
        Err(err) => {
            warn!(
                "No journal is kept of this server, {}: {err}",
                path.display()
            );
            let _ = std::fs::remove_dir_all(file::world_of(&path));
            None
        }
    }
}

fn header(
    dice: u64,
    config: &GameServerConfig,
    options: &ServerOptions,
    realm: Option<&RealmConfig>,
) -> Header {
    let (version, commit, dirty) = crate::perf::telemetry::build();
    Header {
        version: version.to_string(),
        commit: commit.to_string(),
        dirty,
        protocol: PROTOCOL_HASH,
        os: std::env::consts::OS.to_string(),
        started_unix_ms: shared::utils::unix_time_ms(),
        dice,
        world: config.world_name.clone(),
        saved: !options.ephemeral,
        new_world: config.new_world.clone(),
        solo: config.is_solo,
        host: config.solo_host.as_ref().map(|solo| solo.host),
        max_render_distance: config.max_render_distance,
        max_players: config.max_players,
        hub: match &config.auth {
            ServerAuth::Offline => None,
            ServerAuth::Hub(trust) => Some(trust.url.clone()),
        },
        content: config.content,
        mods: config.mods.clone(),
        network_packs: (options.network_packs.iter())
            .map(|(name, _)| name.clone())
            .collect(),
        bench: options.bench,
        habitants: options.habitants,
        spawn_at_rim: options.spawn_at_rim.clone(),
        vehicle_showground: options.vehicle_showground,
        realm: realm.map(|realm| RealmConfig {
            netcode: None,
            ..realm.clone()
        }),
        tokens: realm.is_some_and(|realm| realm.netcode.is_some()),
    }
}

/// Ends the journal of the server of this thread where it is: `why` is something it cannot play
/// again, such as mods read anew.
pub(crate) fn end(why: &str) {
    if !rerunning() && tape::writing() {
        warn!("The journal of this server ends here: {why}");
        tape::stop(false);
    }
}

/// How a rerun went.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rerun {
    /// The real-time ticks played.
    pub ticks: u64,
    /// Where it parted from the journal, if it did.
    pub parting: Option<Parting>,
    /// Why the server crashed in the tick after those, if it did.
    pub crash: Option<String>,
    /// Whether the server recorded had crashed in that tick.
    pub crash_recorded: bool,
}

impl Rerun {
    /// Whether the rerun came out as recorded.
    pub fn is_the_same(&self) -> bool {
        self.parting.is_none() && self.crash.is_some() == self.crash_recorded
    }

    /// The time played, as a clock shows it.
    pub fn clock(ticks: u64) -> String {
        let seconds = ticks / REALTIME_TICKS_PER_SECOND;
        format!("{}:{:02}", seconds / 60, seconds % 60)
    }
}

/// How the server of the journal `path` started.
pub fn read_header(path: &Path) -> Result<Header, String> {
    file::open(path).map(|(header, _)| header)
}

/// Plays the journal `path` again on the thread that calls this, with the content and the mods of
/// the folder `assets`, until its end or a crash. Its world is saved beside the journal, in
/// `<the journal>.rerun/`, removed at the end.
pub fn rerun(path: &Path, assets: &Path) -> Result<Rerun, String> {
    let folder = path.with_extension("rerun");
    let clear = || match std::fs::remove_dir_all(&folder) {
        Err(err) if err.kind() != std::io::ErrorKind::NotFound => {
            Err(format!("{}: {err}", folder.display()))
        }
        _ => Ok(()),
    };
    clear()?;
    let paths = GameFolderPaths {
        game_folder_path: folder.clone(),
        assets_folder_path: assets.to_path_buf(),
    };
    let rerun = rerun_in(paths, path);
    clear()?;
    rerun
}

fn rerun_in(paths: GameFolderPaths, path: &Path) -> Result<Rerun, String> {
    let (header, frames) = file::open(path)?;
    if header.protocol != PROTOCOL_HASH {
        return Err(format!(
            "This build speaks another protocol than that of the journal, of the commit {}",
            header.commit
        ));
    }
    let world = file::world_of(path);
    if header.saved && world.is_dir() {
        file::copy_world(&world, &world_dir(&paths, &header.world)?)
            .map_err(|err| format!("{}: {err}", world.display()))?;
    }
    let mut options =
        ServerOptions::network_packs(&paths, &header.network_packs).map(|network_packs| {
            ServerOptions {
                network_packs,
                ephemeral: !header.saved,
                bench: header.bench,
                habitants: header.habitants,
                vehicle_showground: header.vehicle_showground,
                ..Default::default()
            }
        })?;
    options.spawn_at_rim.clone_from(&header.spawn_at_rim);
    let config = GameServerConfig {
        world_name: header.world.clone(),
        is_solo: header.solo,
        solo_host: header.host.map(SoloHost::new),
        saves: None,
        max_render_distance: header.max_render_distance,
        max_players: header.max_players,
        new_world: header.new_world.clone(),
        auth: match &header.hub {
            None => ServerAuth::Offline,
            Some(url) => ServerAuth::Hub(HubTrust {
                url: url.clone(),
                addresses: Vec::new(),
                keys: Vec::new(),
                revoked: Default::default(),
            }),
        },
        content: header.content,
        mods: header.mods.clone(),
    };
    let realm = header.realm.clone().map(|initial| RealmWatch {
        initial,
        events: mpsc::channel().1,
        link: RealmLink::new(NO_HUB, Uuid::nil(), String::new()),
    });
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).map_err(|err| err.to_string())?;
    let tokens = header.tokens;
    dice::seed(Some(header.dice));
    tape::read(Box::new(frames), tokens);
    let run = std::panic::AssertUnwindSafe(|| {
        crate::init_with_options(socket, None, config, paths, realm, options)
    });
    let ended = std::panic::catch_unwind(run);
    let read = tape::stop(false).unwrap_or_default();
    dice::seed(None);
    let crash = match ended {
        Ok(ended) => {
            ended?;
            None
        }
        Err(panic) => Some(
            (panic.downcast_ref::<String>().cloned())
                .or_else(|| panic.downcast_ref::<&str>().map(ToString::to_string))
                .unwrap_or_else(|| "a panic".to_string()),
        ),
    };
    Ok(Rerun {
        ticks: read.played,
        parting: read.parting,
        crash,
        crash_recorded: read.crash_recorded,
    })
}

/// Runs `app`, the server of a rerun, to the end of its journal: a tick a turn, on a clock of its
/// own, whatever time each takes.
pub(crate) fn run_to_the_end(app: &mut App) {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(REALTIME_TICK))
        .add_systems(Last, forget_what_is_sent_system);
    app.finish();
    app.cleanup();
    while app.should_exit().is_none() {
        app.update();
    }
}

/// What the server of a rerun sends goes nowhere, and would fill its channels: each client
/// starts over with empty ones.
fn forget_what_is_sent_system(mut server: ResMut<RenetServer>) {
    for client in server.clients_id() {
        server.remove_connection(client);
        server.add_connection(client);
    }
}

/// The transport of a rerun: none, its clients come and go as the tape says.
pub(crate) fn add_no_network(app: &mut App) {
    app.insert_resource(RenetServer::new(shared::get_shared_renet_config()));
    if tape::with_tokens() {
        app.insert_resource(crate::network::transfer::PendingTransfers::with_tokens());
    }
}

/// The journals of `paths`, the last first.
pub fn journals(paths: &GameFolderPaths) -> Vec<PathBuf> {
    file::list(&paths.game_folder_path.join(JOURNALS_DIR))
}
