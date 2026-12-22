//! The worlds in the cloud: a world whose cloud the player turned on (off by default, and only
//! an admin may turn it on for now) is sent to the hub of the account once it was played and
//! saved, and every time the Singleplayer screen opens it is brought up to date. The worlds of
//! the cloud that this device does not have are listed there too, to be downloaded.
//!
//! Whatever the side that changed last, nothing is ever replaced in silence when both changed:
//! the player chooses which copy to keep ([`Conflict`]), and the copy of the device a download
//! replaces is kept aside (`saves/.cloud-backup/`). Nothing is sent of a world whose cloud is off.
//!
//! The work (archives, calls) runs on a thread of its own, one job at a time ([`CloudJobs`]),
//! and never touches the folder of a world a server has loaded ([`gate`]).

pub mod archive;
pub mod gate;
pub mod local;

use std::collections::VecDeque;
use std::fs;
use std::io;
use std::path::Path;
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;

use bevy::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use rustcraft_protocol::api::ErrorCode;
#[cfg(not(target_arch = "wasm32"))]
use rustcraft_protocol::cloud::CloudUpload;
use rustcraft_protocol::cloud::{CloudWorld, CloudWorldList};
use shared::GameFolderPaths;
use uuid::Uuid;
use web_time::Duration;

#[cfg(not(target_arch = "wasm32"))]
use crate::account::hub::{HubClient, HubError};
use crate::account::Account;
#[cfg(not(target_arch = "wasm32"))]
use crate::constants::SAVE_PATH;
use crate::network::prepare::{prepare_the_selected_world, Backstage};
use crate::network::status::InFlight;
use crate::network::LocalServerHandle;
use crate::state::GameState;
use crate::ui::menus::solo::SelectedWorld;

#[cfg(not(target_arch = "wasm32"))]
use gate::{Stage, Touching};
use gate::{WorldGate, WorldsLoaded};
use local::CloudFile;
#[cfg(not(target_arch = "wasm32"))]
use local::{decide, stamp, SyncAction};

/// Where a download keeps the copy of the device it replaces, under `saves`: a folder whose name
/// starts with a dot, which the list of the worlds never shows.
pub const BACKUP_FOLDER: &str = ".cloud-backup";

/// What the cloud of the account holds, as last listed, while the account is logged in.
#[derive(Resource, Default, Debug, Clone)]
pub struct CloudWorlds(pub Option<CloudWorldList>);

impl CloudWorlds {
    /// Whether the player may turn the cloud of a world on: an admin of a hub that keeps worlds.
    pub fn can_upload(&self) -> bool {
        self.0.as_ref().is_some_and(|list| list.can_upload)
    }

    /// The worlds of the cloud that no world of `saves` is synced with.
    pub fn missing_from(&self, saves: &Path) -> Vec<CloudWorld> {
        let Some(list) = &self.0 else {
            return Vec::new();
        };
        let here: Vec<Uuid> = fs::read_dir(saves)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .filter_map(|entry| CloudFile::load(&entry.path()))
            .map(|file| file.id)
            .collect();
        list.worlds
            .iter()
            .filter(|world| !here.contains(&world.id))
            .cloned()
            .collect()
    }
}

/// A job of the cloud.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CloudJob {
    /// Lists the cloud again.
    List,
    /// Brings the local world `name` and its copy in the cloud to the same state, if its cloud
    /// is on.
    Sync(String),
    /// Downloads the world `id` of the cloud, which this device does not have.
    Download(Uuid),
    /// Settles a conflict of the local world `name`: keeps this device's copy (`true`), or the
    /// cloud's.
    Settle { name: String, keep_local: bool },
}

impl CloudJob {
    /// The local world whose folder the job reads or replaces.
    fn world(&self) -> Option<&str> {
        match self {
            CloudJob::List | CloudJob::Download(_) => None,
            CloudJob::Sync(name) | CloudJob::Settle { name, .. } => Some(name),
        }
    }
}

/// A conflict waiting for the player: the local world `name` and its copy in the cloud both
/// changed since they were last synced.
#[derive(Event, Clone, Debug, PartialEq, Eq)]
pub struct Conflict {
    pub name: String,
    pub cloud: CloudWorld,
}

/// A job ended: the worlds may have changed on disk or in the cloud. `focus` is the world to
/// select, `message` a lang key to tell the player, `error` whether it says a failure.
#[derive(Event, Clone, Debug, Default)]
pub struct CloudDone {
    pub focus: Option<String>,
    pub message: Option<&'static str>,
    pub error: bool,
}

/// What a job brings back from its thread.
#[derive(Debug, Default)]
struct Outcome {
    list: Option<CloudWorldList>,
    conflict: Option<Conflict>,
    done: CloudDone,
    /// The session is no longer valid.
    unauthorized: bool,
    /// The hub cannot be reached: the jobs waiting would only fail too.
    unreachable: bool,
}

/// The job under way.
struct Running {
    job: CloudJob,
    gate: WorldGate,
    outcome: InFlight<Outcome>,
}

/// The jobs of the cloud: the one under way and those waiting.
#[derive(Resource, Default)]
pub struct CloudJobs {
    queue: VecDeque<CloudJob>,
    running: Option<Running>,
}

impl CloudJobs {
    /// Adds `job`, unless the same is waiting already.
    pub fn push(&mut self, job: CloudJob) {
        if !self.queue.contains(&job) {
            self.queue.push_back(job);
        }
    }

    /// Whether a job of the local world `name` waits or runs: the world is not prepared then,
    /// as it may be replaced.
    pub fn concerns(&self, name: &str) -> bool {
        self.queue
            .iter()
            .chain(self.running.as_ref().map(|running| &running.job))
            .any(|job| job.world() == Some(name))
    }

    /// Lets the local world `name` be loaded, for a player who chose Play `waited` ago. False
    /// while a job of it is worth waiting for, which then goes first; once true, no job touches
    /// its folder until a server no longer has it. What was left to do is done after it was
    /// played (`sync_after_play`).
    pub fn let_play(&mut self, name: &str, waited: Duration) -> bool {
        if let Some(running) = &self.running {
            if running.job.world() == Some(name) && !running.gate.take(waited) {
                return false;
            }
        }
        let of_the_world = |job: &CloudJob| job.world() == Some(name);
        let taken = (self.running.as_ref()).is_some_and(|running| of_the_world(&running.job));
        if !taken && waited < gate::ASKING_PATIENCE {
            if let Some(at) = self.queue.iter().position(of_the_world) {
                if let Some(job) = self.queue.remove(at) {
                    self.queue.push_front(job);
                }
                return false;
            }
        }
        self.queue.retain(|job| !of_the_world(job));
        true
    }

    /// Takes the first job waiting whose world no server has loaded.
    fn next(&mut self, loaded: &WorldsLoaded) -> Option<CloudJob> {
        let at = self
            .queue
            .iter()
            .position(|job| job.world().is_none_or(|name| !loaded.may_have(name)))?;
        self.queue.remove(at)
    }
}

pub fn cloud_plugin(app: &mut App) {
    app.init_resource::<CloudWorlds>()
        .init_resource::<CloudJobs>()
        .init_resource::<PlayedWorld>()
        .add_systems(OnEnter(GameState::Game), note_played_world)
        .add_systems(
            Update,
            (
                forget_on_logout,
                sync_after_play,
                // a job started in a frame is seen before a world is prepared in it
                run_jobs.before(prepare_the_selected_world),
            )
                .chain(),
        );
}

/// The solo world being played, to sync once its server saved it and stopped.
#[derive(Resource, Default)]
struct PlayedWorld(Option<String>);

fn note_played_world(
    selected: Option<Res<SelectedWorld>>,
    local_server: Option<Res<LocalServerHandle>>,
    mut played: ResMut<PlayedWorld>,
) {
    let solo = local_server.is_some_and(|handle| handle.0.is_some());
    played.0 = selected
        .and_then(|selected| selected.name.clone())
        .filter(|_| solo);
}

/// Syncs the world just played once back in the menu and its server stopped: the world on disk
/// is then whole.
fn sync_after_play(
    state: Res<State<GameState>>,
    local_server: Option<Res<LocalServerHandle>>,
    mut played: ResMut<PlayedWorld>,
    mut jobs: ResMut<CloudJobs>,
) {
    if *state.get() != GameState::Menu
        || played.0.is_none()
        || local_server.is_some_and(|handle| handle.0.is_some())
    {
        return;
    }
    if let Some(name) = played.0.take() {
        jobs.push(CloudJob::Sync(name));
    }
}

/// Forgets the cloud of an account that logged out.
fn forget_on_logout(account: Res<Account>, mut worlds: ResMut<CloudWorlds>) {
    if account.is_changed() && matches!(*account, Account::LoggedOut) && worlds.0.is_some() {
        worlds.0 = None;
    }
}

/// Starts the next job when none runs, and takes the outcome of the one that ran.
fn run_jobs(
    mut jobs: ResMut<CloudJobs>,
    mut worlds: ResMut<CloudWorlds>,
    account: Res<Account>,
    paths: Res<GameFolderPaths>,
    loaded: WorldsLoaded,
    (state, backstage): (Res<State<GameState>>, Option<Res<Backstage>>),
    mut commands: Commands,
) {
    if let Some(running) = &jobs.running {
        let Some(outcome) = running.outcome.take() else {
            return;
        };
        jobs.running = None;
        if let Some(list) = outcome.list {
            worlds.0 = Some(list);
        }
        if outcome.unauthorized || outcome.unreachable {
            jobs.queue.clear();
        }
        // asked in the menus only: a world being played is synced again after it, and any other
        // the next time the Singleplayer screen opens
        let in_menus = *state.get() == GameState::Menu || backstage.is_some();
        if let Some(conflict) = outcome.conflict.filter(|_| in_menus) {
            commands.trigger(conflict);
        }
        commands.trigger(outcome.done);
    }
    let Account::LoggedIn(file) = &*account else {
        jobs.queue.clear();
        return;
    };
    let Some(job) = jobs.next(&loaded) else {
        return;
    };
    // a page has no worlds of its own: no job runs there
    #[cfg(target_arch = "wasm32")]
    drop((job, file, paths));
    #[cfg(not(target_arch = "wasm32"))]
    {
        let gate = WorldGate::default();
        let context = Context {
            hub: HubClient::new(&file.hub),
            session: file.session.clone(),
            saves: paths.game_folder_path.join(SAVE_PATH),
            gate: gate.clone(),
        };
        let lost = Outcome {
            done: CloudDone {
                message: Some("cloud.failed"),
                error: true,
                ..default()
            },
            ..default()
        };
        let run = job.clone();
        jobs.running = Some(Running {
            job,
            gate,
            outcome: InFlight::spawn(lost, move || context.run(run)),
        });
    }
}

/// What a job works with, on its thread.
#[cfg(not(target_arch = "wasm32"))]
struct Context {
    hub: HubClient,
    session: String,
    saves: PathBuf,
    gate: WorldGate,
}

/// Why a job stopped.
#[cfg(not(target_arch = "wasm32"))]
enum Failure {
    Hub(HubError),
    Disk(io::Error),
    /// The player plays the world: the job leaves it alone.
    Played,
    /// The world changed on the disk since the job looked at it.
    Changed,
}

#[cfg(not(target_arch = "wasm32"))]
impl From<HubError> for Failure {
    fn from(error: HubError) -> Self {
        Failure::Hub(error)
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl From<io::Error> for Failure {
    fn from(error: io::Error) -> Self {
        Failure::Disk(error)
    }
}

/// The archive of a world, and the stamp its folder had before it was read: a change made since
/// shows, even one made while the archive was read or sent.
#[cfg(not(target_arch = "wasm32"))]
struct Packed {
    archive: Vec<u8>,
    stamp: Option<(u64, u64)>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Packed {
    fn of(folder: &Path) -> io::Result<Self> {
        let stamp = stamp(folder);
        Ok(Self {
            archive: archive::pack(folder)?,
            stamp,
        })
    }
}

/// The name of the device, kept with what it uploads.
#[cfg(not(target_arch = "wasm32"))]
fn device() -> String {
    std::env::consts::OS.to_string()
}

#[cfg(not(target_arch = "wasm32"))]
impl Context {
    fn run(&self, job: CloudJob) -> Outcome {
        let mut outcome = Outcome::default();
        let result = match &job {
            CloudJob::List => self.list(&mut outcome).map(drop),
            CloudJob::Sync(name) => self.sync(name, &mut outcome),
            CloudJob::Download(id) => self.download_missing(*id, &mut outcome),
            CloudJob::Settle { name, keep_local } => self.settle(name, *keep_local, &mut outcome),
        };
        if let Err(failure) = result {
            if matches!(failure, Failure::Played) {
                info!("The world is played: its cloud waits ({job:?})");
                return outcome;
            }
            outcome.done.error = true;
            outcome.done.message = Some(match failure {
                Failure::Hub(error) => {
                    warn!("A job of the cloud failed ({job:?}): {error}");
                    outcome.unauthorized = error.is_unauthorized();
                    outcome.unreachable = matches!(error, HubError::Unreachable(_));
                    match error {
                        HubError::Api {
                            code: ErrorCode::QuotaReached,
                            ..
                        } => "cloud.quota",
                        HubError::Api {
                            code: ErrorCode::Forbidden,
                            ..
                        } => "cloud.forbidden",
                        HubError::Unreachable(_) => "cloud.unreachable",
                        _ => "cloud.failed",
                    }
                }
                Failure::Disk(error) => {
                    warn!("A job of the cloud failed on the disk ({job:?}): {error}");
                    "cloud.failed"
                }
                Failure::Changed => {
                    warn!("The world changed while a job of the cloud ran ({job:?})");
                    "cloud.failed"
                }
                Failure::Played => unreachable!("told above"),
            });
        }
        outcome
    }

    fn list(&self, outcome: &mut Outcome) -> Result<CloudWorldList, Failure> {
        let list = self.hub.cloud_worlds(&self.session).wait()?;
        outcome.list = Some(list.clone());
        Ok(list)
    }

    fn folder(&self, name: &str) -> PathBuf {
        self.saves.join(name)
    }

    /// Holds the folder of the job's world, unless the player plays it.
    fn touch(&self) -> Result<Touching, Failure> {
        self.gate.touch().ok_or(Failure::Played)
    }

    /// Whether the world in `folder` changed since `file` was synced, and its archive when it
    /// had to be made to tell.
    fn changed(folder: &Path, file: &CloudFile) -> io::Result<(bool, Option<Packed>)> {
        if file.fingerprint.is_some() && stamp(folder) == file.stamp {
            return Ok((false, None));
        }
        let packed = Packed::of(folder)?;
        let changed = file.fingerprint.as_deref() != Some(&archive::fingerprint(&packed.archive));
        Ok((changed, Some(packed)))
    }

    fn sync(&self, name: &str, outcome: &mut Outcome) -> Result<(), Failure> {
        let folder = self.folder(name);
        if !is_enabled(&folder) {
            return Ok(());
        }
        let list = self.list(outcome)?;
        let touching = self.touch()?;
        let Some(mut file) = CloudFile::load(&folder).filter(|file| file.enabled) else {
            return Ok(());
        };
        let cloud = list.worlds.iter().find(|world| world.id == file.id);
        let (changed, packed) = Self::changed(&folder, &file)?;
        outcome.done.focus = Some(name.to_string());
        match decide(Some(&file), changed, cloud) {
            SyncAction::Nothing => {}
            SyncAction::Upload { base } => {
                let packed = match packed {
                    Some(packed) => packed,
                    None => Packed::of(&folder)?,
                };
                drop(touching);
                self.upload(name, &file, base, false, packed, outcome)?;
            }
            SyncAction::Download => {
                let cloud = cloud.expect("a download has a world in the cloud").clone();
                let seen = packed.map_or(file.stamp, |packed| packed.stamp);
                drop(touching);
                self.replace(name, &file, seen, &cloud)?;
                outcome.done.message = Some("cloud.downloaded");
            }
            SyncAction::Conflict => {
                outcome.conflict = Some(Conflict {
                    name: name.to_string(),
                    cloud: cloud.expect("a conflict has a world in the cloud").clone(),
                });
            }
            SyncAction::Gone => {
                file.enabled = false;
                file.revision = None;
                file.fingerprint = None;
                file.stamp = None;
                file.save(&folder)?;
                outcome.done.message = Some("cloud.gone");
            }
        }
        Ok(())
    }

    /// Sends the world `name`, `packed`, over `base`, and notes the revision it became. The
    /// world may be played meanwhile: its folder was read.
    fn upload(
        &self,
        name: &str,
        file: &CloudFile,
        base: Option<u64>,
        force: bool,
        packed: Packed,
        outcome: &mut Outcome,
    ) -> Result<(), Failure> {
        self.gate.stage(Stage::Uploading);
        let folder = self.folder(name);
        let upload = CloudUpload {
            name: name.to_string(),
            base,
            force,
            device: Some(device()),
        };
        match self
            .hub
            .upload_world(&self.session, file.id, &upload, packed.archive)
            .wait()
        {
            Ok(world) => {
                // as it is now: the player may have turned the cloud off, renamed the world or
                // deleted it meanwhile
                if let Some(mut now) = CloudFile::load(&folder).filter(|now| now.id == file.id) {
                    now.synced(&folder, world.revision, world.fingerprint);
                    // what was sent, not what the folder became since
                    now.stamp = packed.stamp;
                    now.save(&folder)?;
                }
                outcome.done.message = Some("cloud.uploaded");
                // the list as the hub has it now
                self.list(outcome)?;
                Ok(())
            }
            Err(HubError::Api {
                code: ErrorCode::CloudConflict,
                ..
            }) => {
                let list = self.list(outcome)?;
                if let Some(cloud) = list.worlds.iter().find(|world| world.id == file.id) {
                    outcome.conflict = Some(Conflict {
                        name: name.to_string(),
                        cloud: cloud.clone(),
                    });
                }
                Ok(())
            }
            Err(error) => Err(error.into()),
        }
    }

    /// Downloads the cloud's `world` whole into a folder of its own, which the list of the worlds
    /// never shows, with its `cloud.ron`. An archive that is not the one the hub listed is
    /// refused: it was cut short or damaged, or the cloud changed since.
    fn fetch(&self, world: &CloudWorld) -> Result<PathBuf, Failure> {
        self.gate.stage(Stage::Downloading);
        let bytes = self.hub.download_world(&self.session, world.id).wait()?;
        let fingerprint = archive::fingerprint(&bytes);
        if !fingerprint.eq_ignore_ascii_case(&world.fingerprint) {
            return Err(Failure::Disk(io::Error::new(
                io::ErrorKind::InvalidData,
                "the archive received is not the one the hub listed",
            )));
        }
        let incoming = self.saves.join(format!(".cloud-{}", world.id));
        let _ = fs::remove_dir_all(&incoming);
        archive::unpack(&bytes, &incoming)?;
        let mut file = CloudFile {
            enabled: true,
            id: world.id,
            ..CloudFile::default()
        };
        file.synced(&incoming, world.revision, fingerprint);
        if let Err(error) = file.save(&incoming) {
            let _ = fs::remove_dir_all(&incoming);
            return Err(error.into());
        }
        Ok(incoming)
    }

    /// Takes the cloud's `world` in place of the local world `name`, whose copy is kept aside,
    /// unless the world is no longer as the job saw it: its `file` and the `seen` stamp.
    fn replace(
        &self,
        name: &str,
        file: &CloudFile,
        seen: Option<(u64, u64)>,
        world: &CloudWorld,
    ) -> Result<(), Failure> {
        let incoming = self.fetch(world)?;
        let replaced = self.touch().and_then(|_touching| {
            let folder = self.folder(name);
            if CloudFile::load(&folder).as_ref() != Some(file) || stamp(&folder) != seen {
                return Err(Failure::Changed);
            }
            swap(&folder, &incoming, &self.saves.join(BACKUP_FOLDER))?;
            Ok(())
        });
        if replaced.is_err() {
            let _ = fs::remove_dir_all(&incoming);
        }
        replaced
    }

    fn download_missing(&self, id: Uuid, outcome: &mut Outcome) -> Result<(), Failure> {
        let list = self.list(outcome)?;
        let Some(world) = list.worlds.iter().find(|world| world.id == id) else {
            outcome.done.message = Some("cloud.gone");
            return Ok(());
        };
        // asked for twice: it came the first time
        if CloudWorlds(Some(list.clone()))
            .missing_from(&self.saves)
            .iter()
            .all(|missing| missing.id != id)
        {
            return Ok(());
        }
        let incoming = self.fetch(world)?;
        // named once it is there: a world made meanwhile keeps its folder
        let name = free_name(&self.saves, &world.name);
        if let Err(error) = fs::rename(&incoming, self.folder(&name)) {
            let _ = fs::remove_dir_all(&incoming);
            return Err(error.into());
        }
        outcome.done.focus = Some(name);
        outcome.done.message = Some("cloud.downloaded");
        Ok(())
    }

    fn settle(&self, name: &str, keep_local: bool, outcome: &mut Outcome) -> Result<(), Failure> {
        let folder = self.folder(name);
        let touching = self.touch()?;
        let Some(file) = CloudFile::load(&folder) else {
            return Ok(());
        };
        outcome.done.focus = Some(name.to_string());
        if keep_local {
            let packed = Packed::of(&folder)?;
            drop(touching);
            self.upload(name, &file, file.revision, true, packed, outcome)
        } else {
            let seen = stamp(&folder);
            drop(touching);
            let list = self.list(outcome)?;
            match list.worlds.iter().find(|world| world.id == file.id) {
                Some(world) => {
                    self.replace(name, &file, seen, world)?;
                    outcome.done.message = Some("cloud.downloaded");
                }
                None => outcome.done.message = Some("cloud.gone"),
            }
            Ok(())
        }
    }
}

/// Puts the world in `incoming` at `folder`, and the one that was there in `backups`, over an
/// older copy of it. When a step fails, everything is put back: the world stays in the list, and
/// its older copy where it was.
#[cfg(not(target_arch = "wasm32"))]
fn swap(folder: &Path, incoming: &Path, backups: &Path) -> io::Result<()> {
    let name = folder
        .file_name()
        .ok_or_else(|| io::Error::other("a world without a name"))?;
    fs::create_dir_all(backups)?;
    let backup = backups.join(name);
    let older = backups.join(format!(".older-{}", name.to_string_lossy()));
    let had_older = backup.exists();
    if had_older {
        let _ = fs::remove_dir_all(&older);
        fs::rename(&backup, &older)?;
    }
    let put_back = |from: &Path, to: &Path| {
        if let Err(error) = fs::rename(from, to) {
            error!("Could not put {from:?} back to {to:?}: {error}");
        }
    };
    let moved = fs::rename(folder, &backup)
        .and_then(|()| fs::rename(incoming, folder).inspect_err(|_| put_back(&backup, folder)));
    if had_older {
        if moved.is_ok() {
            let _ = fs::remove_dir_all(&older);
        } else {
            put_back(&older, &backup);
        }
    }
    moved
}

/// A name of a folder for a world named `wanted` in the cloud: what a folder of `saves` may be
/// named, and none of those there.
pub fn free_name(saves: &Path, wanted: &str) -> String {
    let cleaned: String = wanted
        .chars()
        .map(|c| {
            if c.is_control() || "/\\:*?\"<>|".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let cleaned = cleaned.trim().trim_start_matches('.').trim().to_string();
    let base = if cleaned.is_empty() {
        "World".to_string()
    } else {
        cleaned
    };
    let mut name = base.clone();
    let mut n = 2;
    while saves.join(&name).exists() {
        name = format!("{base} ({n})");
        n += 1;
    }
    name
}

/// Turns the cloud of the world in `folder` on or off: on, it gets an id the first time; off,
/// nothing of it goes to the cloud any more (what the cloud has stays there).
pub fn set_enabled(folder: &Path, enabled: bool) -> io::Result<()> {
    let mut file = CloudFile::load(folder).unwrap_or_default();
    file.enabled = enabled;
    file.save(folder)
}

/// Whether the cloud of the world in `folder` is on.
pub fn is_enabled(folder: &Path) -> bool {
    CloudFile::load(folder).is_some_and(|file| file.enabled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::account::test_hub::{Canned, TestHub};

    const LIMITS: &str = r#""limits":{"max_world_bytes":1000000,"max_worlds":5,"max_total_bytes":1000000,"used_bytes":0}"#;

    fn cloud_world(id: Uuid, revision: u64) -> String {
        format!(
            r#"{{"id":"{id}","name":"Home","size":10,"fingerprint":"{}","revision":{revision},"uploaded_at":1}}"#,
            "ab".repeat(32)
        )
    }

    fn listed(worlds: &[String]) -> Canned {
        Canned::ok(&format!(
            r#"{{"worlds":[{}],"can_upload":true,{LIMITS}}}"#,
            worlds.join(",")
        ))
    }

    /// A game folder with the world `Home`, and the context of a job on `hub`.
    fn played(hub: &TestHub) -> (tempfile::TempDir, Context) {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("Home");
        fs::create_dir_all(home.join("chunks")).unwrap();
        fs::write(home.join("world.ron"), "(seed: 1, time: 2)").unwrap();
        fs::write(home.join("chunks/0_0_0.region"), [1u8; 64]).unwrap();
        let context = Context {
            hub: HubClient::new(&hub.url),
            session: "token".into(),
            saves: dir.path().to_path_buf(),
            gate: WorldGate::default(),
        };
        (dir, context)
    }

    #[test]
    fn nothing_of_a_world_goes_to_the_cloud_until_its_box_is_ticked() {
        let hub = TestHub::routes(vec![("GET", "/v1/cloud/worlds".into(), vec![listed(&[])])]);
        let (dir, context) = played(&hub);
        let outcome = context.run(CloudJob::Sync("Home".into()));
        assert!(!outcome.done.error);
        // ticked, then unticked
        set_enabled(&dir.path().join("Home"), true).unwrap();
        set_enabled(&dir.path().join("Home"), false).unwrap();
        context.run(CloudJob::Sync("Home".into()));
        assert!(
            hub.requests().iter().all(|request| request.method != "PUT"),
            "nothing was sent"
        );
    }

    #[test]
    fn a_world_ticked_goes_up_once_and_not_again_while_unchanged() {
        // the id is made when the box is ticked: the hub answers with it
        let (dir, _) = played(&TestHub::routes(vec![]));
        let home = dir.path().join("Home");
        set_enabled(&home, true).unwrap();
        let id = CloudFile::load(&home).unwrap().id;
        let hub = TestHub::routes(vec![
            (
                "GET",
                "/v1/cloud/worlds".into(),
                vec![listed(&[]), listed(&[cloud_world(id, 1)])],
            ),
            (
                "PUT",
                format!("/v1/cloud/worlds/{id}"),
                vec![Canned {
                    status: 201,
                    body: cloud_world(id, 1),
                }],
            ),
        ]);
        let context = Context {
            hub: HubClient::new(&hub.url),
            session: "token".into(),
            saves: dir.path().to_path_buf(),
            gate: WorldGate::default(),
        };
        let outcome = context.run(CloudJob::Sync("Home".into()));
        assert!(!outcome.done.error, "{:?}", outcome.done);
        let puts: Vec<_> = hub
            .requests()
            .into_iter()
            .filter(|request| request.method == "PUT")
            .collect();
        assert_eq!(puts.len(), 1);
        assert!(!puts[0].path.contains("base="), "a first upload");
        assert_eq!(CloudFile::load(&home).unwrap().revision, Some(1));
        // played no more: nothing goes up again
        context.run(CloudJob::Sync("Home".into()));
        let again = hub
            .requests()
            .into_iter()
            .filter(|request| request.method == "PUT")
            .count();
        assert_eq!(again, 1);
    }

    #[test]
    fn a_world_changed_on_both_sides_is_left_as_it_is_for_the_player_to_choose() {
        let (dir, _) = played(&TestHub::routes(vec![]));
        let home = dir.path().join("Home");
        set_enabled(&home, true).unwrap();
        let mut file = CloudFile::load(&home).unwrap();
        file.synced(&home, 1, "00".repeat(32));
        file.save(&home).unwrap();
        // played here since
        fs::write(home.join("world.ron"), "(seed: 1, time: 900)").unwrap();
        let before = archive::pack(&home).unwrap();
        // and elsewhere: the cloud is at revision 2
        let hub = TestHub::routes(vec![(
            "GET",
            "/v1/cloud/worlds".into(),
            vec![listed(&[cloud_world(file.id, 2)])],
        )]);
        let context = Context {
            hub: HubClient::new(&hub.url),
            session: "token".into(),
            saves: dir.path().to_path_buf(),
            gate: WorldGate::default(),
        };
        let outcome = context.run(CloudJob::Sync("Home".into()));
        let conflict = outcome.conflict.expect("the player is asked");
        assert_eq!(conflict.name, "Home");
        assert!(hub
            .requests()
            .iter()
            .all(|request| request.method == "GET" && !request.path.contains("archive")));
        assert_eq!(
            archive::pack(&home).unwrap(),
            before,
            "the world is untouched"
        );
    }

    #[test]
    fn a_downloaded_world_never_takes_the_folder_of_another() {
        let dir = tempfile::tempdir().unwrap();
        let saves = dir.path();
        assert_eq!(free_name(saves, "Home"), "Home");
        fs::create_dir(saves.join("Home")).unwrap();
        let second = free_name(saves, "Home");
        assert_ne!(second, "Home");
        fs::create_dir(saves.join(&second)).unwrap();
        let third = free_name(saves, "Home");
        assert!(third != "Home" && third != second);
        // what cannot name a folder, or would hide it
        for wanted in ["../up", "a/b", ".hidden", "", "  "] {
            let name = free_name(saves, wanted);
            assert!(!name.is_empty() && !name.starts_with('.'), "{wanted:?}");
            assert!(!name.contains(['/', '\\']), "{wanted:?}");
        }
    }

    #[test]
    fn turning_the_cloud_on_and_off_keeps_the_id() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path();
        assert!(!is_enabled(folder), "off until turned on");
        set_enabled(folder, true).unwrap();
        assert!(is_enabled(folder));
        let id = CloudFile::load(folder).unwrap().id;
        set_enabled(folder, false).unwrap();
        assert!(!is_enabled(folder));
        set_enabled(folder, true).unwrap();
        assert_eq!(CloudFile::load(folder).unwrap().id, id);
    }

    #[test]
    fn the_worlds_missing_here_are_those_no_folder_is_synced_with() {
        let dir = tempfile::tempdir().unwrap();
        let saves = dir.path();
        let here = saves.join("Here");
        fs::create_dir(&here).unwrap();
        let file = CloudFile {
            enabled: true,
            ..CloudFile::default()
        };
        file.save(&here).unwrap();
        let world = |id| CloudWorld {
            id,
            name: "w".into(),
            size: 1,
            fingerprint: String::new(),
            revision: 1,
            game_version: None,
            device: None,
            uploaded_at: 0,
            backup: None,
        };
        let elsewhere = Uuid::new_v4();
        let worlds = CloudWorlds(Some(CloudWorldList {
            worlds: vec![world(file.id), world(elsewhere)],
            can_upload: true,
            limits: rustcraft_protocol::cloud::CloudLimits {
                max_world_bytes: 1,
                max_worlds: 1,
                max_total_bytes: 1,
                used_bytes: 0,
            },
        }));
        let missing: Vec<Uuid> = worlds.missing_from(saves).iter().map(|w| w.id).collect();
        assert_eq!(missing, vec![elsewhere]);
        assert!(CloudWorlds::default().missing_from(saves).is_empty());
    }

    /// The world `Home`, synced at revision 1 and unchanged since, and what the cloud holds of it
    /// at revision 2: its archive, and the list of the hub.
    fn behind(dir: &Path) -> (CloudFile, Vec<u8>, Canned) {
        let home = dir.join("Home");
        set_enabled(&home, true).unwrap();
        let mut file = CloudFile::load(&home).unwrap();
        let here = archive::pack(&home).unwrap();
        file.synced(&home, 1, archive::fingerprint(&here));
        file.save(&home).unwrap();
        let elsewhere = tempfile::tempdir().unwrap();
        fs::write(elsewhere.path().join("world.ron"), NEWER).unwrap();
        let newer = archive::pack(elsewhere.path()).unwrap();
        let listed = listed(&[
            cloud_world(file.id, 2).replace(&"ab".repeat(32), &archive::fingerprint(&newer))
        ]);
        (file, newer, listed)
    }

    const NEWER: &str = "(seed: 1, time: 9000)";

    /// A hub that lists `listed` and gives the archive of the world `id` by `archive`.
    fn hub_of(id: Uuid, listed: Canned, archive: impl Fn() -> Vec<u8> + Send + 'static) -> TestHub {
        TestHub::with_files(
            vec![("GET", "/v1/cloud/worlds".into(), vec![listed])],
            vec![(format!("/v1/cloud/worlds/{id}/archive"), Box::new(archive))],
        )
    }

    fn on(hub: &TestHub, dir: &Path) -> Context {
        Context {
            hub: HubClient::new(&hub.url),
            session: "token".into(),
            saves: dir.to_path_buf(),
            gate: WorldGate::default(),
        }
    }

    fn time_of(home: &Path) -> String {
        fs::read_to_string(home.join("world.ron")).unwrap()
    }

    /// The folders of `saves` a player never sees, but the one of the copies kept aside.
    fn left_behind(saves: &Path) -> Vec<String> {
        fs::read_dir(saves)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .filter(|name| name.starts_with('.') && name != BACKUP_FOLDER)
            .collect()
    }

    #[test]
    fn a_newer_world_of_the_cloud_replaces_the_one_here_which_is_kept_aside() {
        let (dir, _) = played(&TestHub::routes(vec![]));
        let home = dir.path().join("Home");
        let before = time_of(&home);
        let (file, newer, listed) = behind(dir.path());
        let hub = hub_of(file.id, listed, move || newer.clone());
        let outcome = on(&hub, dir.path()).run(CloudJob::Sync("Home".into()));
        assert!(!outcome.done.error, "{:?}", outcome.done);
        assert_eq!(time_of(&home), NEWER);
        assert_eq!(
            time_of(&dir.path().join(BACKUP_FOLDER).join("Home")),
            before
        );
        let synced = CloudFile::load(&home).unwrap();
        assert_eq!((synced.id, synced.revision), (file.id, Some(2)));
        assert!(!Context::changed(&home, &synced).unwrap().0);
        assert!(left_behind(dir.path()).is_empty());
    }

    #[test]
    fn an_archive_that_is_not_the_one_listed_replaces_nothing() {
        let (dir, _) = played(&TestHub::routes(vec![]));
        let home = dir.path().join("Home");
        let before = time_of(&home);
        let (file, _, listed) = behind(dir.path());
        // whole, but of another world
        let other = tempfile::tempdir().unwrap();
        fs::write(other.path().join("world.ron"), "(seed: 8)").unwrap();
        let other = archive::pack(other.path()).unwrap();
        let hub = hub_of(file.id, listed, move || other.clone());
        let outcome = on(&hub, dir.path()).run(CloudJob::Sync("Home".into()));
        assert!(outcome.done.error);
        assert_eq!(time_of(&home), before);
        assert_eq!(CloudFile::load(&home), Some(file));
        assert!(left_behind(dir.path()).is_empty());
    }

    #[test]
    fn a_world_played_while_its_newer_copy_comes_is_left_alone() {
        let (dir, _) = played(&TestHub::routes(vec![]));
        let home = dir.path().join("Home");
        let before = time_of(&home);
        let (file, newer, listed) = behind(dir.path());
        let gate = WorldGate::default();
        let player = gate.clone();
        let hub = hub_of(file.id, listed, move || {
            assert!(player.take(Duration::MAX));
            newer.clone()
        });
        let context = Context {
            gate,
            ..on(&hub, dir.path())
        };
        let outcome = context.run(CloudJob::Sync("Home".into()));
        assert!(!outcome.done.error, "nothing failed");
        assert_eq!(time_of(&home), before);
        assert_eq!(CloudFile::load(&home), Some(file), "still to be synced");
        assert!(left_behind(dir.path()).is_empty());
    }

    #[test]
    fn a_world_changed_or_deleted_while_its_newer_copy_comes_is_not_replaced() {
        for deleted in [false, true] {
            let (dir, _) = played(&TestHub::routes(vec![]));
            let home = dir.path().join("Home");
            let (file, newer, listed) = behind(dir.path());
            let folder = home.clone();
            let hub = hub_of(file.id, listed, move || {
                if deleted {
                    fs::remove_dir_all(&folder).unwrap();
                } else {
                    fs::write(folder.join("world.ron"), "(seed: 1, time: 77777)").unwrap();
                }
                newer.clone()
            });
            on(&hub, dir.path()).run(CloudJob::Sync("Home".into()));
            if deleted {
                assert!(!home.exists(), "a world deleted stays deleted");
            } else {
                assert_eq!(time_of(&home), "(seed: 1, time: 77777)");
            }
            assert!(left_behind(dir.path()).is_empty());
        }
    }

    #[test]
    fn a_change_made_while_the_world_is_sent_is_still_to_be_sent() {
        let (dir, _) = played(&TestHub::routes(vec![]));
        let home = dir.path().join("Home");
        set_enabled(&home, true).unwrap();
        let file = CloudFile::load(&home).unwrap();
        let packed = Packed::of(&home).unwrap();
        // played meanwhile
        fs::write(home.join("world.ron"), "(seed: 1, time: 77777)").unwrap();
        let world = cloud_world(file.id, 1);
        let hub = TestHub::routes(vec![
            (
                "GET",
                "/v1/cloud/worlds".into(),
                vec![listed(std::slice::from_ref(&world))],
            ),
            (
                "PUT",
                format!("/v1/cloud/worlds/{}", file.id),
                vec![Canned::ok(&world)],
            ),
        ]);
        let sent = on(&hub, dir.path()).upload(
            "Home",
            &file,
            None,
            false,
            packed,
            &mut Outcome::default(),
        );
        assert!(sent.is_ok());
        let synced = CloudFile::load(&home).unwrap();
        assert_eq!(synced.revision, Some(1));
        assert!(Context::changed(&home, &synced).unwrap().0);
    }

    #[test]
    fn a_world_that_cannot_be_replaced_stays_with_its_older_copy() {
        let dir = tempfile::tempdir().unwrap();
        let (home, backups) = (dir.path().join("Home"), dir.path().join(BACKUP_FOLDER));
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(backups.join("Home")).unwrap();
        fs::write(home.join("world.ron"), "here").unwrap();
        fs::write(backups.join("Home/world.ron"), "older").unwrap();
        // nothing to put in its place: the last step fails
        assert!(swap(&home, &dir.path().join("missing"), &backups).is_err());
        assert_eq!(time_of(&home), "here");
        assert_eq!(time_of(&backups.join("Home")), "older");
    }

    #[test]
    fn a_world_downloaded_twice_comes_once() {
        let dir = tempfile::tempdir().unwrap();
        let (home, id) = (dir.path().join("made"), Uuid::new_v4());
        fs::create_dir(&home).unwrap();
        fs::write(home.join("world.ron"), NEWER).unwrap();
        let bytes = archive::pack(&home).unwrap();
        let saves = tempfile::tempdir().unwrap();
        let world = cloud_world(id, 1).replace(&"ab".repeat(32), &archive::fingerprint(&bytes));
        let hub = hub_of(id, listed(&[world]), move || bytes.clone());
        for _ in 0..2 {
            let outcome = on(&hub, saves.path()).run(CloudJob::Download(id));
            assert!(!outcome.done.error);
        }
        assert_eq!(fs::read_dir(saves.path()).unwrap().count(), 1);
    }

    fn running(job: CloudJob) -> Running {
        Running {
            job,
            gate: WorldGate::default(),
            outcome: InFlight::ready(Outcome::default()),
        }
    }

    #[test]
    fn play_waits_for_the_sync_of_its_world_alone_and_never_for_ever() {
        let sync = |name: &str| CloudJob::Sync(name.into());
        let mut jobs = CloudJobs {
            queue: [sync("Other"), sync("Home")].into(),
            running: Some(running(CloudJob::List)),
        };
        assert!(jobs.let_play("Free", Duration::ZERO), "no cloud: at once");
        assert!(jobs.concerns("Home") && !jobs.concerns("Free"));
        // it goes first, then runs
        assert!(!jobs.let_play("Home", Duration::ZERO));
        assert_eq!(jobs.queue.front(), Some(&sync("Home")));
        jobs.running = jobs.queue.pop_front().map(running);
        assert!(!jobs.let_play("Home", Duration::ZERO));
        // the hub does not answer
        assert!(jobs.let_play("Home", gate::ASKING_PATIENCE));
        let taken = &jobs.running.as_ref().unwrap().gate;
        assert!(taken.touch().is_none(), "the job may not touch it any more");
        assert_eq!(jobs.queue, [sync("Other")]);
        // nor is one still waiting its turn waited for longer
        assert!(!jobs.let_play("Other", Duration::ZERO));
        assert!(jobs.let_play("Other", gate::ASKING_PATIENCE));
        assert!(!jobs.concerns("Other"), "synced again once played");
    }
}
