//! The launcher's window: its state, and what its buttons do. The pages are drawn in the
//! modules beside this one: the frame (side bar, header, tabs) in `shell.rs`, then a module per
//! tab or page.

mod account;
pub mod assets;
mod dialogs;
mod disk;
mod installations;
mod keys;
pub mod motion;
mod news;
mod older;
mod play;
mod settings;
mod shell;
mod signin;
mod snapshots;
mod startup;
pub mod theme;
mod widgets;

use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::{atomic::Ordering, mpsc, Arc},
    thread,
    time::{Duration, Instant},
};

use crate::{
    config::{self, AfterLaunch, Config, WorldPolicy},
    friends,
    i18n::{self, Texts},
    index::{Build, Channel, Index},
    install::{self, Progress, Stage},
    launch::{self, Exit, Running},
    notes::Notes,
    official::{self, Official, Server},
    paths::{self, Layout},
    selfupdate, storage, worlds,
};

/// Work done on a thread, polled each frame.
pub struct Job<T> {
    receiver: mpsc::Receiver<T>,
}

impl<T: Send + 'static> Job<T> {
    pub fn spawn(ctx: &egui::Context, work: impl FnOnce() -> T + Send + 'static) -> Self {
        let (sender, receiver) = mpsc::channel();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let _ = sender.send(work());
            ctx.request_repaint();
        });
        Self { receiver }
    }
    fn poll(&self) -> Option<T> {
        self.receiver.try_recv().ok()
    }
}

/// The pages of the side bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Page {
    /// The game, with its tabs.
    Game,
    Settings,
    /// The account page, opened by the account at the top of the side bar.
    Account,
}

/// The tabs of the game's page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tab {
    Play,
    Installations,
    PatchNotes,
}

/// A download under way.
pub struct Download {
    pub version: String,
    pub installation: Option<String>,
    pub progress: Arc<Progress>,
    job: Job<Result<PathBuf, String>>,
    /// Launch this installation once installed.
    launch: bool,
}

/// A game that runs.
pub struct Game {
    pub installation: String,
    pub version: String,
    pub folder: PathBuf,
    running: Running,
    /// When it was started: "Launching…" for a moment, then for how long it runs.
    pub started: Instant,
}

/// How long a friend chosen with "Join" waits for its installation to be ready (downloaded,
/// worlds checked) before the launcher forgets it.
const JOIN_WAIT: Duration = Duration::from_secs(15 * 60);

/// The friend the next game joins at start, on the official server.
pub struct JoinFriend {
    pub account: String,
    pub name: String,
    /// The version that speaks the official server's protocol: only its game joins.
    version: String,
    asked: Instant,
}

pub enum Dialog {
    Worlds(dialogs::WorldsCheck),
    Crash(dialogs::Crash),
    Delete(dialogs::Delete),
    Confirm(dialogs::Confirm),
    FreeSpace(dialogs::FreeSpace),
    /// The installations of old nightlies, to remove.
    RemoveNightlies(Vec<String>),
}

/// A new launcher downloaded and checked for the next start, while this one runs.
pub struct Update {
    pub version: String,
    pub progress: Arc<Progress>,
    job: Job<Result<String, String>>,
    /// Asked with the button: shown in the side bar, and its failure said.
    pub manual: bool,
}

pub struct Toast {
    pub text: String,
    pub error: bool,
    pub since: Instant,
    pub until: Instant,
}

pub struct App {
    pub layout: Layout,
    pub config: Config,
    pub t: &'static Texts,
    pub page: Page,
    pub tab: Tab,
    /// The installation being made or changed, in place of the list.
    pub form: Option<installations::Draft>,
    pub dialog: Option<Dialog>,
    pub index: Option<Index>,
    pub index_offline: bool,
    pub index_error: Option<String>,
    pub index_read: Option<Instant>,
    index_job: Option<Job<Result<(Index, bool), String>>>,
    /// The status of each server, once its hub answered.
    pub servers: HashMap<Server, Official>,
    server_jobs: HashMap<Server, Job<Result<Official, String>>>,
    official_read: Option<Instant>,
    pub notes: HashMap<String, Result<Notes, String>>,
    notes_jobs: HashMap<String, Job<Result<Notes, String>>>,
    /// What installing each version downloads, counted once (`install::download_size`) and
    /// counted again when the installed versions change.
    download_sizes: std::cell::RefCell<HashMap<String, Option<u64>>>,
    pub downloads: Vec<Download>,
    pub games: Vec<Game>,
    pub toast: Option<Toast>,
    pub installed: Vec<String>,
    /// The launcher's own updates: what replaces this binary, and how.
    pub updater: selfupdate::Updater,
    /// The update screen, in place of the window while it is open: at start, or after the
    /// button that restarts to update.
    pub startup: Option<startup::Startup>,
    pub update: Option<Update>,
    /// The version of the launcher prepared for the next start.
    pub prepared: Option<String>,
    /// The versions whose preparation failed: not tried again until the next start.
    pub update_failed: HashSet<String>,
    /// Started by an old launcher that waits for this file, written after the first frame.
    ready: Option<PathBuf>,
    frames: u64,
    /// The list of installations: what is searched, its order, and the channels shown.
    pub search: String,
    pub list_stable: bool,
    pub list_nightly: bool,
    pub list_older: bool,
    /// The list of the older versions is open in the Installations tab.
    pub older_open: bool,
    /// The older version chosen in that list.
    pub older_selected: Option<String>,
    /// That list shows the versions that do not run too.
    pub older_unavailable: bool,
    /// The version whose notes are open in the Patch notes tab.
    pub notes_open: Option<String>,
    /// What the list of the patch notes shows: its channels and the words searched.
    pub notes_stable: bool,
    pub notes_nightly: bool,
    pub notes_older: bool,
    pub notes_search: String,
    /// The section of the open notes asked from their contents, scrolled to at the next frame.
    pub notes_jump: Option<usize>,
    /// When the index was last read from the network, in seconds since 1970.
    pub index_checked: Option<u64>,
    /// The window's last size and place, saved a moment after it stops changing.
    window_moved: Option<Instant>,
    pub copied: Option<Instant>,
    /// The friends, read from the hub with the game's session.
    pub friends: friends::FriendsFeed,
    /// The friend "Join" chose, until its game starts.
    pub join_friend: Option<JoinFriend>,
    /// The sign-in screen, over the main area while it is open.
    pub sign_in: Option<signin::SignIn>,
    /// The account page: what the hub told of the account, and the changes on their way.
    pub account: account::AccountPage,
    /// What the versions, game folders and backups take on the disk.
    pub disk: disk::Disk,
    snapshots: Option<snapshots::Snapshots>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, layout: Layout) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        theme::install(&cc.egui_ctx);
        let first_run = !layout.config().exists();
        let config = Config::load(&layout);
        if first_run {
            let _ = config.save(&layout);
        }
        let _ = crate::desktop::install_entry(first_run);
        let swept = layout.clone();
        std::thread::spawn(move || install::remove_unfinished(&swept));
        let mut app = Self::idle(layout, config);
        // An old launcher that put this one in place waits for its sign of life; the games it
        // starts need not know
        app.ready = std::env::var_os(selfupdate::READY_VARIABLE).map(PathBuf::from);
        std::env::remove_var(selfupdate::READY_VARIABLE);
        // The game's default folder too: an account made in the game before the launcher
        let mut folders = crate::account::folders(&app.config, &app.layout);
        folders.push(paths::default_game_folder());
        if app.snapshots.is_some() {
            snapshots::sample_account(&mut app);
        } else if first_run && friends::read_account(&folders).is_none() {
            // The first start offers the account; "Play without an account" closes it
            signin::open(&mut app, crate::account::Form::LogIn);
        }
        app.refresh_index(&cc.egui_ctx);
        app.refresh_official(&cc.egui_ctx);
        startup::begin(&mut app, &cc.egui_ctx);
        app
    }

    /// The launcher on `layout` before it reads or asks anything: no thread, no request.
    fn idle(layout: Layout, config: Config) -> Self {
        let updater = selfupdate::Updater::new(&layout);
        Self {
            t: i18n::texts(config.settings.language),
            installed: install::installed(&layout),
            layout,
            config,
            page: Page::Game,
            tab: Tab::Play,
            form: None,
            dialog: None,
            index: None,
            index_offline: false,
            index_error: None,
            index_read: None,
            index_job: None,
            servers: HashMap::new(),
            server_jobs: HashMap::new(),
            official_read: None,
            notes: HashMap::new(),
            notes_jobs: HashMap::new(),
            download_sizes: Default::default(),
            downloads: Vec::new(),
            games: Vec::new(),
            toast: None,
            prepared: updater.prepared().map(|p| p.version),
            updater,
            startup: None,
            update: None,
            update_failed: HashSet::new(),
            ready: None,
            frames: 0,
            search: String::new(),
            list_stable: true,
            list_nightly: true,
            list_older: true,
            older_open: false,
            older_selected: None,
            older_unavailable: false,
            notes_open: None,
            notes_stable: true,
            notes_nightly: true,
            notes_older: true,
            notes_search: String::new(),
            notes_jump: None,
            index_checked: None,
            window_moved: None,
            copied: None,
            friends: friends::FriendsFeed::default(),
            join_friend: None,
            sign_in: None,
            account: account::AccountPage::default(),
            disk: disk::Disk::default(),
            snapshots: snapshots::Snapshots::from_env(),
        }
    }

    /// Whether this launcher replaces itself with new ones, at start and for the next start.
    pub fn updates_itself(&self) -> bool {
        self.config.settings.check_updates && self.updater.can_replace()
    }

    pub fn language(&self) -> crate::config::Language {
        crate::config::Language::resolve(self.config.settings.language)
    }

    pub fn save(&mut self) {
        if let Err(e) = self.config.save(&self.layout) {
            self.error(format!("{}: {e}", self.t.save_failed));
        }
    }

    pub fn info(&mut self, text: impl Into<String>) {
        self.toast(text.into(), false, Duration::from_secs(5));
    }

    pub fn error(&mut self, text: impl Into<String>) {
        self.toast(text.into(), true, Duration::from_secs(8));
    }

    fn toast(&mut self, text: String, error: bool, length: Duration) {
        let now = Instant::now();
        self.toast = Some(Toast {
            text,
            error,
            since: now,
            until: now + length,
        });
    }

    /// Opens a folder or a file in the player's application, saying so when it cannot.
    pub fn reveal(&mut self, path: &std::path::Path) {
        if let Err(e) = crate::reveal::reveal(path) {
            self.error(format!("{} {}: {e}", self.t.open_failed, path.display()));
        }
    }

    pub fn refresh_index(&mut self, ctx: &egui::Context) {
        if self.index_job.is_none() {
            let cache = self.layout.cache();
            self.index_job = Some(Job::spawn(ctx, move || {
                crate::index::fetch(&cache).map_err(|e| e.to_string())
            }));
        }
    }

    /// Asks the hub of each server for its status.
    pub fn refresh_official(&mut self, ctx: &egui::Context) {
        for server in Server::ALL {
            self.server_jobs.entry(server).or_insert_with(|| {
                Job::spawn(ctx, move || {
                    official::fetch(server).map_err(|e| e.to_string())
                })
            });
        }
    }

    pub fn index_loading(&self) -> bool {
        self.index_job.is_some()
    }

    /// The notes of `build`, asked for once.
    pub fn notes_of(
        &mut self,
        ctx: &egui::Context,
        build: &Build,
    ) -> Option<&Result<Notes, String>> {
        if !self.notes.contains_key(&build.version) && !self.notes_jobs.contains_key(&build.version)
        {
            if let Some(url) = build.notes_url.clone() {
                let cache = self.layout.cache();
                let version = build.version.clone();
                self.notes_jobs.insert(
                    build.version.clone(),
                    Job::spawn(ctx, move || {
                        crate::notes::fetch(&url, &cache, &version).map_err(|e| e.to_string())
                    }),
                );
            }
        }
        self.notes.get(&build.version)
    }

    /// What installing `version` downloads: from the Forge, only the files no installed version
    /// has.
    pub fn download_size(&self, version: &str) -> Option<u64> {
        if let Some(size) = self.download_sizes.borrow().get(version) {
            return *size;
        }
        let size = self
            .build(version)
            .and_then(|build| install::download_size(&self.layout, &build));
        self.download_sizes
            .borrow_mut()
            .insert(version.to_string(), size);
        size
    }

    /// The build of `version`: from the index, else as installed.
    pub fn build(&self, version: &str) -> Option<Build> {
        self.index
            .as_ref()
            .and_then(|i| i.find(version).cloned())
            .or_else(|| install::build_of(&self.layout, version))
    }

    /// Every build the launcher knows, newest first: those of the index, and those installed it
    /// no longer lists. The nightlies only while the settings show them.
    pub fn builds(&self) -> Vec<Build> {
        let mut builds: Vec<Build> = self
            .index
            .as_ref()
            .map(|i| i.versions.clone())
            .unwrap_or_default()
            .into_iter()
            .chain(
                self.installed
                    .iter()
                    .filter(|v| self.index.as_ref().is_none_or(|i| i.find(v).is_none()))
                    .filter_map(|v| install::build_of(&self.layout, v)),
            )
            .filter(|b| self.config.settings.show_nightly || b.channel != Channel::Nightly)
            .collect();
        builds.sort_by(|a, b| crate::index::compare_versions(&b.version, &a.version));
        builds
    }

    /// Opens the notes of `version` in the Patch notes tab.
    pub fn open_notes(&mut self, version: &str) {
        self.page = Page::Game;
        self.tab = Tab::PatchNotes;
        self.notes_open = Some(version.to_string());
    }

    /// Whether `version` is an older version of the game (`Index::is_older`), from the index,
    /// else from what was kept of it when it was installed.
    pub fn is_older_version(&self, version: &str) -> bool {
        if let Some(build) = self.index.as_ref().and_then(|index| index.find(version)) {
            return self
                .index
                .as_ref()
                .is_some_and(|index| index.is_older(build));
        }
        crate::install::build_of(&self.layout, version).is_some_and(|b| b.keeps_apart())
    }

    /// Whether installation `id` runs an older version: solo only, its folder and settings
    /// apart.
    pub fn is_older_installation(&self, id: &str) -> bool {
        self.config.get(id).is_some_and(|i| self.runs_older(i))
    }

    /// Whether `installation` (saved or not) runs an older version.
    pub fn runs_older(&self, installation: &config::Installation) -> bool {
        match &installation.track {
            config::Track::Fixed(version) => self.is_older_version(version),
            _ => false,
        }
    }

    /// The hint of a friend's "Join": the server the selected installation plays on.
    pub fn join_hint(&self) -> &'static str {
        match self.config.get(&self.selected()).map(|i| i.server()) {
            Some(Server::Test) => self.t.join_hint_test,
            _ => self.t.join_hint,
        }
    }

    /// The status of the server installation `id` plays on.
    pub fn status_of(&self, id: &str) -> Option<&Official> {
        self.servers.get(&self.config.get(id)?.server())
    }

    /// The version installation `id` would run now.
    pub fn version_of(&self, id: &str) -> Option<String> {
        let installation = self.config.get(id)?;
        config::resolve(installation, self.index.as_ref())
    }

    pub fn download_of(&self, version: &str) -> Option<&Download> {
        self.downloads.iter().find(|d| d.version == version)
    }

    pub fn game_of(&self, id: &str) -> Option<&Game> {
        self.games.iter().find(|g| g.installation == id)
    }

    pub fn selected(&self) -> String {
        self.config
            .selected
            .clone()
            .filter(|id| self.config.get(id).is_some())
            .or_else(|| self.config.installations.first().map(|i| i.id.clone()))
            .unwrap_or_default()
    }

    /// Downloads `version`; `launch` plays installation `installation` once it is there.
    pub fn download(
        &mut self,
        ctx: &egui::Context,
        version: &str,
        installation: Option<String>,
        launch: bool,
    ) {
        if let Some(existing) = self.downloads.iter_mut().find(|d| d.version == version) {
            existing.launch |= launch;
            if launch {
                existing.installation = installation;
            }
            return;
        }
        let Some(build) = self.build(version) else {
            self.error(format!(
                "{} {}",
                self.t.unknown_version,
                crate::index::version_label(version)
            ));
            return;
        };
        if build.file().is_none() {
            self.error(self.t.no_build_for_system);
            return;
        }
        let progress = Arc::new(Progress::default());
        let (layout, shared, t) = (self.layout.clone(), progress.clone(), self.t);
        let job = Job::spawn(ctx, move || {
            let folder = install::install(&layout, &build, &shared).map_err(|e| e.text(t))?;
            install::takes_official_flag(&folder);
            Ok(folder)
        });
        self.downloads.push(Download {
            version: version.to_string(),
            installation,
            progress,
            job,
            launch,
        });
    }

    pub fn cancel_download(&mut self, version: &str) {
        if let Some(download) = self.downloads.iter().find(|d| d.version == version) {
            download.progress.cancel.store(true, Ordering::Relaxed);
            self.join_friend = None;
        }
    }

    /// The Play button of installation `id`: download what is missing, check the worlds, run.
    /// A shortcut plays the installation fixed on its version, made the first time.
    pub fn play(&mut self, ctx: &egui::Context, id: &str) {
        let Some(version) = self.version_of(id) else {
            self.error(if self.index.is_none() {
                self.t.no_index_yet
            } else {
                self.t.no_version_for_installation
            });
            return;
        };
        let id = match self.config.get(id).filter(|i| i.is_shortcut()) {
            Some(_) => match self.config.pin(id, &version) {
                Some(pinned) => {
                    self.save();
                    pinned
                }
                None => return,
            },
            None => id.to_string(),
        };
        if self.game_of(&id).is_some() {
            self.info(self.t.already_running);
            return;
        }
        self.play_version(ctx, &id, &version);
    }

    /// Plays the older version `version` on its own installation, made the first time: what
    /// the list of the older versions and the release notes do.
    pub fn play_older(&mut self, ctx: &egui::Context, version: &str) {
        let id = self.config.older_installation(version);
        self.save();
        self.tab = Tab::Play;
        self.play(ctx, &id);
    }

    /// Installs the older version `version` on its own installation, made the first time,
    /// without playing it.
    pub fn install_older(&mut self, ctx: &egui::Context, version: &str) {
        let id = self.config.older_installation(version);
        self.config.selected = Some(id.clone());
        self.save();
        self.tab = Tab::Play;
        self.install(ctx, &id);
    }

    /// Installs `build` without playing it, on the installation fixed on it, made the first time:
    /// a version of no installation would go with the next game played.
    pub fn install_version(&mut self, ctx: &egui::Context, build: &Build) {
        let shortcut = self.config.shortcut(build.channel).map(|s| s.id.clone());
        let id = shortcut.and_then(|shortcut| self.config.pin(&shortcut, &build.version));
        self.save();
        self.download(ctx, &build.version, id, false);
    }

    /// The Install button of installation `id`: downloads its version, without playing it.
    pub fn install(&mut self, ctx: &egui::Context, id: &str) {
        match self.version_of(id) {
            Some(version) => self.download(ctx, &version, Some(id.to_string()), false),
            None => self.error(if self.index.is_none() {
                self.t.no_index_yet
            } else {
                self.t.no_version_for_installation
            }),
        }
    }

    /// The nightlies' installations not played for two weeks, but those that play now.
    pub fn stale_nightlies(&self) -> Vec<String> {
        self.config
            .stale_nightlies(config::now())
            .into_iter()
            .filter(|id| self.game_of(id).is_none())
            .collect()
    }

    /// Plays `version` on installation `id`'s folder: download it if missing, check the worlds,
    /// run.
    fn play_version(&mut self, ctx: &egui::Context, id: &str, version: &str) {
        self.config.selected = Some(id.to_string());
        if !install::is_installed(&self.layout, version) {
            self.download(ctx, version, Some(id.to_string()), true);
            return;
        }
        self.check_worlds(ctx, id, version);
    }

    /// Before a build opens a folder: worlds of an older format are copied first, or the
    /// player is asked.
    pub fn check_worlds(&mut self, ctx: &egui::Context, id: &str, version: &str) {
        let Some(installation) = self.config.get(id).cloned() else {
            return;
        };
        let folder = self.config.game_folder(&self.layout, &installation);
        let format = self.build(version).and_then(|b| b.world_format);
        let all = worlds::scan(&folder);
        let (older, newer): (Vec<worlds::World>, usize) = match format {
            Some(format) => (
                worlds::older_than(&all, format)
                    .into_iter()
                    .cloned()
                    .collect(),
                worlds::newer_than(&all, format).len(),
            ),
            None => (Vec::new(), 0),
        };
        if newer > 0 {
            self.info(i18n::fill(self.t.worlds_too_new, &[&newer.to_string()]));
        }
        if older.is_empty() {
            self.launch_now(ctx, id, version);
            return;
        }
        match installation.world_policy {
            WorldPolicy::Ask => {
                self.dialog = Some(Dialog::Worlds(dialogs::WorldsCheck::new(
                    id, version, older,
                )))
            }
            WorldPolicy::Backup => self.back_up_then_launch(ctx, id, version, older),
            WorldPolicy::Play => self.launch_now(ctx, id, version),
        }
    }

    /// Copies the worlds `older` of installation `id`, then runs `version`. When a copy fails, the
    /// game does not start, as it would rewrite a world nothing keeps: the player is asked about
    /// the worlds not copied, to try again or to play without.
    pub fn back_up_then_launch(
        &mut self,
        ctx: &egui::Context,
        id: &str,
        version: &str,
        older: Vec<worlds::World>,
    ) {
        let backups = self.layout.backups();
        let mut left = Vec::new();
        for world in older {
            if let Err(e) = worlds::backup(&backups, id, &world, 3) {
                self.error(format!("{} {}: {e}", self.t.backup_failed, world.name));
                left.push(world);
            }
        }
        if left.is_empty() {
            self.launch_now(ctx, id, version);
        } else {
            self.dialog = Some(Dialog::Worlds(dialogs::WorldsCheck::new(id, version, left)));
        }
    }

    /// Runs `version` on installation `id`'s folder now.
    pub fn launch_now(&mut self, ctx: &egui::Context, id: &str, version: &str) {
        let Some(installation) = self.config.get(id).cloned() else {
            return;
        };
        let folder = self.config.game_folder(&self.layout, &installation);
        // An older version keeps its settings to itself: their files had other formats
        if self.config.settings.share_settings && !self.is_older_installation(id) {
            // What the last game changed (closed while the launcher was not watching it)
            let last = self
                .config
                .installations
                .iter()
                .filter(|i| i.last_played.is_some())
                .filter(|i| !self.is_older_installation(&i.id))
                .max_by_key(|i| i.last_played)
                .map(|i| self.config.game_folder(&self.layout, i));
            let shared = self.layout.shared();
            if let Some(last) = last.filter(|_| shared.exists()) {
                let _ = launch::settings_out(&shared, &last);
            }
            if let Err(e) = launch::settings_in(&shared, &paths::default_game_folder(), &folder) {
                self.error(format!("{}: {e}", self.t.settings_sync_failed));
            }
        }
        let install = self.layout.version(version);
        let mut args = installation.args.clone();
        let mut extra = Vec::new();
        let join = self
            .join_friend
            .take()
            .filter(|j| j.version == version && j.asked.elapsed() < JOIN_WAIT);
        let joins = join.is_some();
        match join {
            Some(join) if install::takes_join_friend_flag(&install) => {
                extra = vec![
                    "--join-friend".to_string(),
                    join.account,
                    "--join-friend-name".to_string(),
                    join.name,
                ];
            }
            Some(_) => {
                self.info(self.t.join_needs_newer);
                if install::takes_official_flag(&install) {
                    args.push_str(" --official");
                }
            }
            None => {}
        }
        match launch::launch(&self.layout, &install, &folder, id, &args, &extra) {
            Ok(running) => {
                self.games.push(Game {
                    installation: id.to_string(),
                    version: version.to_string(),
                    folder,
                    running,
                    started: Instant::now(),
                });
                if let Some(i) = self.config.get_mut(id) {
                    i.last_played = Some(config::now());
                    // The version of a Join is not the installation's own
                    if !joins {
                        i.last_version = Some(version.to_string());
                    }
                }
                self.save();
                self.prune();
                match self.config.settings.after_launch {
                    AfterLaunch::KeepOpen => {}
                    AfterLaunch::Minimize => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true))
                    }
                    AfterLaunch::Close => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                }
            }
            Err(e) => self.error(format!("{}: {e}", self.t.launch_failed)),
        }
    }

    /// The versions on disk that no installation runs, nor plays, nor downloads.
    pub fn unused_versions(&self) -> Vec<String> {
        let busy: Vec<String> = self
            .games
            .iter()
            .map(|g| g.version.clone())
            .chain(self.downloads.iter().map(|d| d.version.clone()))
            .collect();
        unused_versions(&self.config, self.index.as_ref(), &busy, &self.installed)
    }

    /// Removes the versions no installation runs, nor plays, nor downloads.
    pub fn prune(&mut self) -> usize {
        let mut removed = 0;
        for version in self.unused_versions() {
            if install::remove(&self.layout, &version).is_ok() {
                removed += 1;
            }
        }
        self.installed = install::installed(&self.layout);
        self.download_sizes.borrow_mut().clear();
        self.disk.changed();
        removed
    }

    /// Empties the cache; the unfinished downloads too, unless one is under way.
    pub fn clear_cache(&mut self) {
        match storage::clear_cache(&self.layout, self.downloads.is_empty()) {
            Ok(()) => self.info(self.t.cache_cleared),
            Err(e) => self.error(format!("{}: {e}", self.t.save_failed)),
        }
        self.disk.changed();
    }

    /// What a bug report needs to know of this launcher, to paste.
    pub fn diagnostics(&self) -> String {
        let mut text = format!(
            "rustcraft launcher {}\nSystem: {} {}\nIndex: {}{}\n",
            selfupdate::VERSION,
            std::env::consts::OS,
            std::env::consts::ARCH,
            self.index
                .as_ref()
                .map(|i| i.generated_at.as_str())
                .unwrap_or("not read"),
            if self.index_offline { " (offline)" } else { "" },
        );
        text.push_str(&format!("Installed: {}\n", self.installed.join(", ")));
        for installation in &self.config.installations {
            text.push_str(&format!(
                "Installation {}: {:?}, runs {}, worlds {:?}\n",
                installation.id,
                installation.track,
                self.version_of(&installation.id)
                    .unwrap_or_else(|| "?".into()),
                installation.worlds,
            ));
        }
        let s = &self.config.settings;
        text.push_str(&format!(
            "Settings: after launch {:?}, shared settings {}, self-update {} (can replace: {}), nightlies {}, reduced motion {}\n",
            s.after_launch,
            s.share_settings,
            s.check_updates,
            self.updater.can_replace(),
            s.show_nightly,
            s.reduced_motion,
        ));
        text
    }

    /// The newest stable version with notes: what the mark of the patch notes tells of.
    pub fn latest_news(&self) -> Option<Build> {
        self.builds()
            .into_iter()
            .find(|b| b.channel == Channel::Stable && b.notes_url.is_some())
    }

    /// Whether the patch notes hold a stable version the player has not seen.
    pub fn news_unseen(&self) -> bool {
        news_unseen(
            self.latest_news().as_ref(),
            self.config.settings.news_seen.as_deref(),
        )
    }

    /// The patch notes were seen: their mark goes until a newer stable version comes.
    pub fn saw_news(&mut self) {
        let Some(latest) = self.latest_news() else {
            return;
        };
        if self.config.settings.news_seen.as_deref() != Some(latest.version.as_str()) {
            self.config.settings.news_seen = Some(latest.version);
            if self.snapshots.is_none() {
                self.save();
            }
        }
    }

    /// Keeps the window's size and place, to open there next time: saved once it has not
    /// changed for a moment, and when the launcher closes.
    fn track_window(&mut self, ctx: &egui::Context) {
        if self.snapshots.is_some() {
            return;
        }
        let seen = ctx.input(|i| {
            let viewport = i.viewport();
            let inner = viewport.inner_rect?;
            Some(config::Window {
                width: inner.width(),
                height: inner.height(),
                x: viewport.outer_rect.map(|r| r.min.x),
                y: viewport.outer_rect.map(|r| r.min.y),
                maximized: viewport.maximized.unwrap_or(false),
            })
        });
        if let Some(window) = seen {
            let window = keep_window(self.config.window, window);
            if self.config.window != Some(window) {
                self.config.window = Some(window);
                self.window_moved = Some(Instant::now());
            }
        }
        if let Some(moved) = self.window_moved {
            let rest = Duration::from_secs(2);
            if moved.elapsed() >= rest {
                self.window_moved = None;
                self.save();
            } else {
                ctx.request_repaint_after(rest - moved.elapsed());
            }
        }
    }

    /// The "Join" of a friend: plays the version that speaks the official server's protocol on
    /// the selected installation's folder (its account and settings), and its game joins the
    /// friend at start.
    pub fn join(&mut self, ctx: &egui::Context, account: &str, name: &str) {
        let id = self.selected();
        if self.is_older_installation(&id) {
            self.info(self.t.older_solo_only);
            return;
        }
        let Some(index) = self.index.as_ref() else {
            self.error(self.t.no_index_yet);
            return;
        };
        let server = self
            .config
            .get(&id)
            .map_or(Server::Official, |i| i.server());
        let hash = self.servers.get(&server).and_then(Official::protocol_hash);
        let Some(version) = config::official_version(index, server, hash) else {
            self.error(match server {
                Server::Official => self.t.official_plays_stable,
                Server::Test => self.t.no_build_for_test,
            });
            return;
        };
        if self.game_of(&id).is_some() {
            self.info(self.t.already_running);
            return;
        }
        self.join_friend = Some(JoinFriend {
            account: account.to_string(),
            name: name.to_string(),
            version: version.clone(),
            asked: Instant::now(),
        });
        self.play_version(ctx, &id, &version);
    }

    /// The launcher of the index newer than this one, if any.
    pub fn launcher_offered(&self) -> Option<&crate::index::LauncherEntry> {
        self.index
            .as_ref()
            .filter(|_| !self.index_offline)
            .and_then(|index| self.updater.offered(index))
    }

    /// Downloads and checks the new launcher for the next start; `manual` when the button asked.
    pub fn start_update(&mut self, ctx: &egui::Context, manual: bool) {
        if self.update.is_some() {
            return;
        }
        let Some(entry) = self.launcher_offered().cloned() else {
            return;
        };
        if self.prepared.as_ref() == Some(&entry.version) {
            return;
        }
        let progress = Arc::new(Progress::default());
        let (updater, shared, t) = (self.updater.clone(), progress.clone(), self.t);
        self.update = Some(Update {
            version: entry.version.clone(),
            progress,
            job: Job::spawn(ctx, move || {
                updater
                    .prepare(&entry, &shared)
                    .map(|p| p.version)
                    .map_err(|e| e.text(t))
            }),
            manual,
        });
    }

    /// After each reading of the index, a newer launcher is prepared for the next start,
    /// without a word: the side bar then offers to restart.
    fn prepare_newer(&mut self, ctx: &egui::Context) {
        if self.startup.is_some() || !self.updates_itself() || self.snapshots.is_some() {
            return;
        }
        // Nothing newer, or it failed already in this session
        let nothing = self
            .launcher_offered()
            .is_none_or(|entry| self.update_failed.contains(&entry.version));
        if !nothing {
            self.start_update(ctx, false);
        }
    }

    /// Reads what the threads finished.
    fn poll(&mut self, ctx: &egui::Context) {
        if let Some(result) = self.index_job.as_ref().and_then(Job::poll) {
            self.index_job = None;
            // the releases it read are known now: what they download too
            self.download_sizes.borrow_mut().clear();
            self.index_read = Some(Instant::now());
            match result {
                Ok((index, offline)) => {
                    if !offline {
                        self.index_checked = Some(config::now());
                    }
                    self.index = Some(index);
                    self.index_offline = offline;
                    self.index_error = None;
                    self.prepare_newer(ctx);
                }
                Err(e) => self.index_error = Some(e),
            }
        }
        let answered: Vec<(Server, Result<Official, String>)> = self
            .server_jobs
            .iter()
            .filter_map(|(server, job)| job.poll().map(|status| (*server, status)))
            .collect();
        for (server, result) in answered {
            self.server_jobs.remove(&server);
            self.official_read = Some(Instant::now());
            // A hub that cannot be reached keeps the status it gave last
            if let Ok(status) = result {
                self.servers.insert(server, status);
            }
        }
        let finished: Vec<String> = self
            .notes_jobs
            .iter()
            .filter_map(|(version, job)| job.poll().map(|notes| (version.clone(), notes)))
            .map(|(version, notes)| {
                self.notes.insert(version.clone(), notes);
                version
            })
            .collect();
        for version in finished {
            self.notes_jobs.remove(&version);
        }

        let mut done = Vec::new();
        for (n, download) in self.downloads.iter().enumerate() {
            if let Some(result) = download.job.poll() {
                done.push((n, result));
            }
        }
        for (n, result) in done.into_iter().rev() {
            let download = self.downloads.remove(n);
            self.installed = install::installed(&self.layout);
            self.download_sizes.borrow_mut().clear();
            self.disk.changed();
            match result {
                Ok(_) => {
                    if let (true, Some(id)) = (download.launch, download.installation.as_deref()) {
                        self.check_worlds(ctx, id, &download.version);
                    }
                }
                Err(_) if download.progress.stage() == Stage::Cancelled => {}
                Err(e) => self.error(format!(
                    "{} {}: {e}",
                    self.t.install_failed,
                    crate::index::version_label(&download.version)
                )),
            }
        }

        let mut ended = Vec::new();
        for (n, game) in self.games.iter().enumerate() {
            if let Ok(exit) = game.running.finished.try_recv() {
                ended.push((n, exit));
            }
        }
        if !ended.is_empty() {
            // The game may have logged in or out, and saved its worlds
            self.friends.refresh_soon();
            self.disk.changed();
            // Minimized when the game started, the launcher comes back when the last one ends
            let s = &self.config.settings;
            if s.after_launch == AfterLaunch::Minimize
                && s.reopen_after_game
                && self.games.len() == ended.len()
            {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
        }
        for (n, exit) in ended.into_iter().rev() {
            let game = self.games.remove(n);
            if self.config.settings.share_settings
                && !self.is_older_installation(&game.installation)
            {
                let _ = launch::settings_out(&self.layout.shared(), &game.folder);
            }
            if launch::failed(&exit, &launch::tail(&exit.log, 60)) {
                let tail = launch::crash_lines(&exit.log, 60);
                let build = rustcraft_protocol::telemetry::Build {
                    version: game.version.clone(),
                    commit: (self.build(&game.version))
                        .map_or_else(|| "unknown".into(), |build| build.commit.clone()),
                    dirty: false,
                    profile: "release".into(),
                };
                let (ended, folder) = (exit.clone(), game.folder.clone());
                std::thread::spawn(move || crate::crash_report::send(&ended, build, &folder));
                self.crashed(game, exit, tail);
            }
        }

        if let Some(result) = self.update.as_ref().and_then(|u| u.job.poll()) {
            let update = self.update.take().expect("polled");
            match result {
                Ok(version) => self.prepared = Some(version),
                Err(e) => {
                    self.update_failed.insert(update.version);
                    if update.manual {
                        self.error(format!("{}: {e}", self.t.update_failed));
                    }
                }
            }
        }

        // The index every half hour, the official server's version every ten minutes
        if self
            .index_read
            .is_some_and(|t| t.elapsed() > Duration::from_secs(1800))
        {
            self.refresh_index(ctx);
        }
        if self
            .official_read
            .is_some_and(|t| t.elapsed() > Duration::from_secs(600))
        {
            self.refresh_official(ctx);
        }
    }

    /// The newest installed version before `version` that can play on the same folder.
    fn previous_to(&self, version: &str) -> Option<String> {
        self.installed
            .iter()
            .filter(|v| crate::index::compare_versions(v, version).is_lt())
            .find(|v| !self.build(v).is_some_and(|build| build.keeps_apart()))
            .cloned()
    }

    fn crashed(&mut self, game: Game, exit: Exit, tail: Vec<String>) {
        let previous = self.previous_to(&game.version);
        self.dialog = Some(Dialog::Crash(dialogs::Crash {
            installation: game.installation,
            version: game.version,
            exit,
            tail,
            previous,
        }));
    }

    pub fn crash_report(&self, crash: &dialogs::Crash) -> String {
        let build = self.build(&crash.version);
        format!(
            "rustcraft {} (commit {})\nSystem: {} {}\nLauncher: {}\nExit code: {}\nPlayed: {} s\n\nEnd of the log:\n```\n{}\n```\n",
            crash.version,
            build.as_ref().map(|b| b.commit.as_str()).unwrap_or("?"),
            std::env::consts::OS,
            std::env::consts::ARCH,
            selfupdate::VERSION,
            crash
                .exit
                .code
                .map(|c| c.to_string())
                .unwrap_or_else(|| "signal".into()),
            crash.exit.seconds,
            crash.tail.join("\n"),
        )
    }
}

/// The installed versions (`installed`) nothing needs: no installation of `config` runs one now
/// or ran it last, and none is `busy` (a game that plays it, a download).
pub fn unused_versions(
    config: &Config,
    index: Option<&Index>,
    busy: &[String],
    installed: &[String],
) -> Vec<String> {
    let keep = config.versions_in_use(index);
    installed
        .iter()
        .filter(|v| !keep.contains(v) && !busy.contains(v))
        .cloned()
        .collect()
}

/// Whether `latest`, the newest stable version with notes, is newer than the one seen last.
pub fn news_unseen(latest: Option<&Build>, seen: Option<&str>) -> bool {
    match (latest, seen) {
        (None, _) => false,
        (Some(_), None) => true,
        (Some(latest), Some(seen)) => crate::index::compare_versions(&latest.version, seen).is_gt(),
    }
}

/// The window to remember from `seen`: a maximized window keeps the size and place it had
/// before, to come back to them when it is restored.
fn keep_window(before: Option<config::Window>, seen: config::Window) -> config::Window {
    match before {
        Some(before) if seen.maximized => config::Window {
            maximized: true,
            ..before
        },
        _ => seen,
    }
}

impl eframe::App for App {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.window_moved.take().is_some() {
            self.save();
        }
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        snapshots::pointer(self, ctx, raw_input);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // The first frame is on screen: the old launcher that waits may quit
        self.frames += 1;
        if self.frames == 2 {
            if let Some(ready) = self.ready.take() {
                selfupdate::signal_ready(&ready);
            }
        } else if self.frames == 1 && self.ready.is_some() {
            ctx.request_repaint();
        }
        motion::set_reduced(&ctx, self.config.settings.reduced_motion);
        self.poll(&ctx);
        self.track_window(&ctx);
        startup::poll(self, &ctx);
        signin::poll(self);
        account::poll(self, &ctx);
        disk::poll(self, &ctx);
        keys::handle(self, &ctx);
        let id = self.selected();
        if let Some(installation) = self.config.get(&id).cloned() {
            let version = self.version_of(&id);
            let (config, layout) = (&self.config, &self.layout);
            self.friends.update(&ctx, || {
                friends::Source::of(
                    config,
                    layout,
                    &installation,
                    version.as_deref(),
                    config.settings.language,
                )
            });
        }
        if !self.downloads.is_empty()
            || self.update.is_some()
            || self.startup.is_some()
            || !self.games.is_empty()
        {
            ctx.request_repaint_after(Duration::from_millis(250));
        } else {
            ctx.request_repaint_after(Duration::from_secs(5));
        }
        shell::window(self, ui);
        dialogs::show(self, &ctx);
        shell::toast(self, &ctx);
        snapshots::run(self, &ctx);
        widgets::pointing_cursor(&ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        config::{Installation, Track},
        index::tests::sample,
    };

    #[test]
    fn making_room_never_removes_a_version_an_installation_or_a_game_uses() {
        let index = Index::parse(&sample("http://x")).unwrap();
        let mut config = Config::default();
        let fixed = |id: &str, version: &str| Installation {
            id: id.into(),
            track: Track::Fixed(version.into()),
            ..config.installations[0].clone()
        };
        let pinned = index.versions.last().unwrap().version.clone();
        config.installations.push(fixed("pinned", &pinned));
        // Nightly ran an older build last: what it runs offline
        let ran = "0.1.0-nightly.1".to_string();
        config.get_mut("nightly").unwrap().last_version = Some(ran.clone());
        let playing = "0.0.9".to_string();
        let downloading = "0.0.8".to_string();
        let stray = "0.0.1".to_string();
        let mut installed: Vec<String> = index.versions.iter().map(|b| b.version.clone()).collect();
        installed.extend([ran, playing.clone(), downloading.clone(), stray.clone()]);
        let busy = [playing, downloading];

        let unused = unused_versions(&config, Some(&index), &busy, &installed);
        let used: Vec<String> = config
            .installations
            .iter()
            .flat_map(|i| [config::resolve(i, Some(&index)), i.last_version.clone()])
            .flatten()
            .chain(busy.iter().cloned())
            .collect();
        for version in &unused {
            assert!(!used.contains(version), "{version} is used");
            assert!(installed.contains(version));
        }
        assert!(unused.contains(&stray), "what nothing uses goes");
        // Offline, an installation keeps what it ran last
        let offline = unused_versions(&config, None, &[], &installed);
        assert!(!offline.iter().any(|i| i == "0.1.0-nightly.1"));
    }

    /// The launcher on a folder of its own, where the installation `nightly` copies its worlds
    /// before a newer version, with a world older than the version `9.0.0` installed.
    #[cfg(unix)]
    fn with_an_older_world(dir: &std::path::Path) -> App {
        use std::{fs, os::unix::fs::PermissionsExt};
        let layout = Layout::new(dir.join("launcher"));
        let archive = install::tests::game_archive(dir, "");
        let build = Build {
            version: "9.0.0".into(),
            world_format: Some(9),
            ..install::tests::build_for(&archive, String::new())
        };
        let version = layout.version(&build.version);
        let game = paths::game_binary(&version);
        fs::create_dir_all(game.parent().unwrap()).unwrap();
        fs::write(&game, "#!/bin/sh\n").unwrap();
        fs::set_permissions(&game, fs::Permissions::from_mode(0o755)).unwrap();
        fs::write(
            version.join("build.json"),
            serde_json::to_string(&build).unwrap(),
        )
        .unwrap();
        fs::write(version.join(".complete"), "").unwrap();
        let mut config = Config::default();
        config.settings.share_settings = false;
        let nightly = config.get_mut("nightly").unwrap();
        nightly.world_policy = WorldPolicy::Backup;
        nightly.worlds = config::Worlds::Own;
        let folder = config.game_folder(&layout, config.get("nightly").unwrap());
        assert!(folder.starts_with(dir), "a folder of the test");
        let world = folder.join("saves/Home");
        fs::create_dir_all(&world).unwrap();
        fs::write(world.join("world.ron"), "(format_version: 8)").unwrap();
        App::idle(layout, config)
    }

    #[cfg(unix)]
    #[test]
    fn a_world_is_never_opened_by_a_newer_version_when_its_copy_failed() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = with_an_older_world(dir.path());
        let ctx = egui::Context::default();
        // a file where the copies go: none can be made
        std::fs::write(app.layout.backups(), "").unwrap();
        app.check_worlds(&ctx, "nightly", "9.0.0");
        assert!(app.games.is_empty(), "the game started without a copy");
        assert!(app.toast.as_ref().is_some_and(|toast| toast.error));
        let Some(Dialog::Worlds(check)) = app.dialog.take() else {
            panic!("the player is not asked");
        };
        // the button of the window goes the same way: asked again, not launched
        app.back_up_then_launch(&ctx, "nightly", "9.0.0", check.worlds);
        assert!(app.games.is_empty());
        let Some(Dialog::Worlds(check)) = app.dialog.take() else {
            panic!("the player is not asked again");
        };

        // room made for the copies, the world is copied and the game starts
        std::fs::remove_file(app.layout.backups()).unwrap();
        app.back_up_then_launch(&ctx, "nightly", "9.0.0", check.worlds);
        assert_eq!(app.games.len(), 1);
        assert!(app.dialog.is_none());
        assert_eq!(storage::backups(&app.layout.backups()).len(), 1);
    }

    #[test]
    fn after_a_crash_no_version_that_keeps_its_own_folder_is_offered() {
        let dir = tempfile::tempdir().unwrap();
        let layout = Layout::new(dir.path());
        let install = |build: serde_json::Value| {
            let folder = layout.version(build["version"].as_str().unwrap());
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("build.json"), build.to_string()).unwrap();
            std::fs::write(folder.join(".complete"), "").unwrap();
        };
        install(serde_json::json!({"version": "9.2.0", "channel": "stable"}));
        install(serde_json::json!({
            "version": "0.7.0", "channel": "older", "launch": {"binary": "bin/minecraft-rust"},
        }));
        let app = App::idle(layout.clone(), Config::default());
        assert_eq!(app.previous_to("9.2.0"), None);

        install(serde_json::json!({"version": "9.1.0", "channel": "stable"}));
        let app = App::idle(layout.clone(), Config::default());
        assert_eq!(app.previous_to("9.2.0").as_deref(), Some("9.1.0"));
    }

    #[test]
    fn a_version_installed_from_its_notes_is_not_removed_as_unused() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = App::idle(Layout::new(dir.path()), Config::default());
        // files that are not there: the download ends at once, and asks no network
        let nowhere = dir.path().join("nowhere").display().to_string();
        app.index = Some(Index::parse(&sample(&nowhere)).unwrap());
        let nightlies: Vec<Build> = app
            .builds()
            .into_iter()
            .filter(|b| b.channel == Channel::Nightly)
            .collect();
        // the newest is the Nightly shortcut's
        let older = nightlies.last().unwrap();
        assert_ne!(older.version, nightlies[0].version);
        app.install_version(&egui::Context::default(), older);
        app.downloads.clear();
        app.installed = vec![older.version.clone()];
        assert!(app.unused_versions().is_empty());
    }

    #[test]
    fn an_index_read_from_the_cache_is_not_a_check_for_updates() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = App::idle(Layout::new(dir.path()), Config::default());
        let ctx = egui::Context::default();
        for offline in [true, false] {
            let (sender, receiver) = mpsc::channel();
            sender.send(Ok((Index::default(), offline))).unwrap();
            app.index_job = Some(Job { receiver });
            app.poll(&ctx);
            assert!(app.index.is_some());
            assert_eq!(app.index_checked.is_none(), offline);
        }
    }

    #[test]
    fn the_news_mark_stays_until_the_newest_stable_is_seen() {
        let index = crate::index::Index::parse(&crate::index::tests::sample("http://x")).unwrap();
        let latest = index.latest(Channel::Stable).cloned();
        assert!(news_unseen(latest.as_ref(), None));
        let version = latest.as_ref().unwrap().version.clone();
        assert!(!news_unseen(latest.as_ref(), Some(&version)));
        // A newer stable comes: marked again
        assert!(news_unseen(latest.as_ref(), Some("0.1.0")));
        // Seen with a launcher that knew a newer one: nothing to mark
        assert!(!news_unseen(latest.as_ref(), Some("99.0.0")));
        assert!(!news_unseen(None, None));
    }

    #[test]
    fn a_maximized_window_remembers_its_size_before() {
        let before = config::Window {
            width: 1200.0,
            height: 760.0,
            x: Some(30.0),
            y: Some(40.0),
            maximized: false,
        };
        let full = config::Window {
            width: before.width * 2.0,
            height: before.height * 2.0,
            x: Some(0.0),
            y: Some(0.0),
            maximized: true,
        };
        let kept = keep_window(Some(before), full);
        assert!(kept.maximized);
        assert_eq!(
            (kept.width, kept.height, kept.x),
            (before.width, before.height, before.x)
        );
        // Restored, it takes the size it is given
        let moved = config::Window {
            x: Some(90.0),
            ..before
        };
        assert_eq!(keep_window(Some(kept), moved), moved);
    }
}
