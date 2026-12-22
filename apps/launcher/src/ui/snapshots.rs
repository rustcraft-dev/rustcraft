//! Review snapshots: with `RUSTCRAFT_LAUNCHER_SNAPSHOTS=<folder>`, the launcher shows each
//! screen and window in turn, saves a picture of each in that folder, and quits. For a person
//! or an agent to look at the interface (`tools/dev/headless.sh`); no test compares them.
//! `RUSTCRAFT_LAUNCHER_SNAPSHOTS_ONLY=<step>,<step>` takes those steps only (each takes a few
//! seconds, and many more under a software renderer).

use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};

use super::{
    account, dialogs, installations, signin,
    startup::{Phase, Startup},
    App, Dialog, Download, Job, Page, Tab,
};
use crate::install::{Progress, Stage};

pub const VARIABLE: &str = "RUSTCRAFT_LAUNCHER_SNAPSHOTS";
/// The steps to take, separated by commas; all of them without it.
const ONLY: &str = "RUSTCRAFT_LAUNCHER_SNAPSHOTS_ONLY";

/// The version of a sample new launcher.
const SAMPLE_LAUNCHER: &str = "0.3";

const STEPS: &[&str] = &[
    "play",
    "hover-play",
    "update-ready",
    "download",
    "tooltip",
    "download-elsewhere",
    "installations",
    "edit",
    "new",
    "patch-notes",
    "notes-open",
    "settings",
    "signed-out",
    "worlds",
    "worlds-not-copied",
    "crash",
    "sign-in",
    "sign-up",
    "signing-in",
    "sign-in-error",
    "sign-in-offline",
    "recovery",
    "account",
    "account-open",
    "account-requests",
    "account-blocked",
    "account-confirm",
    "account-signed-out",
    "startup-checking",
    "startup-download",
    "startup-verify",
    "startup-restart",
    // Play, installations, windows (finish pass B1)
    "play-launching",
    "play-in-game",
    "play-selector",
    "profile-hover",
    "friends-hover",
    "friends-menu",
    "friends-title-hover",
    "friends-offline",
    "installations-hover",
    "installations-menu",
    "installations-sort",
    "edit-changed",
    "edit-delete",
    "new-folder",
    "free-space",
    "toast",
    // Notes, news, settings, sign-in (finish pass B2)
    "notes-row-hover",
    "notes-stable-only",
    "notes-search",
    "notes-contents",
    "news-mark",
    "settings-storage",
    "settings-bottom",
    "keyboard-focus",
    "sign-in-password-shown",
    "account-loading",
    "loading-index",
    // Shortcuts and the nightlies to remove
    "installations-cleanup",
    // The test server, and the older versions
    "play-nightly",
    "older-shortcut",
    "older-list",
    "older-list-unavailable",
    "older-play",
    "notes-older",
    "new-older",
];

pub struct Snapshots {
    folder: PathBuf,
    step: usize,
    since: Instant,
    asked: bool,
    saved: Arc<AtomicBool>,
    /// Where the pointer is put for this step, to see a hover or a tooltip.
    target: Option<Target>,
    /// Where it was put last.
    pointer: Option<egui::Pos2>,
    /// How far the click of a `Target::Click` went: 0 moved there, 1 pressed, 2 released.
    click: u8,
    /// How far down the page is scrolled at the start of this step, and Tab presses to send.
    scroll: f32,
    tabs: usize,
    /// The index, kept aside while a step shows the launcher reading it.
    index: Option<crate::index::Index>,
    /// The steps asked for, `None` for all.
    only: Option<Vec<String>>,
}

/// What the pointer rests on in a step.
#[derive(Clone, Copy)]
enum Target {
    /// The big button: its glow and its rise.
    Play,
    /// The Cancel of a download: its tooltip.
    Cancel,
    /// A point the interface marked (see [`mark`]): rested on.
    Hover(&'static str),
    /// A point the interface marked: clicked once, then rested on.
    Click(&'static str),
}

fn mark_id(key: &str) -> egui::Id {
    egui::Id::unique(("snapshot-mark", key))
}

/// Notes where `key` is this frame (the first card, the selector...), for a step of the
/// snapshots to put the pointer there.
pub fn mark(ctx: &egui::Context, key: &str, at: egui::Pos2) {
    ctx.data_mut(|d| d.insert_temp(mark_id(key), at));
}

fn marked(ctx: &egui::Context, key: &str) -> Option<egui::Pos2> {
    ctx.data(|d| d.get_temp::<egui::Pos2>(mark_id(key)))
}

/// Puts the pointer where the step wants it: a move, when it changes.
pub fn pointer(app: &mut App, ctx: &egui::Context, input: &mut egui::RawInput) {
    let Some(snapshots) = &mut app.snapshots else {
        return;
    };
    let at = match snapshots.target {
        None => None,
        Some(Target::Play) => ctx
            .read_response(egui::Id::unique("play-button"))
            .map(|r| r.rect.center()),
        Some(Target::Cancel) => ctx
            .data(|d| d.get_temp::<egui::Rect>(egui::Id::unique("download-bar")))
            .map(|r| egui::pos2(r.right() - 42.0, r.center().y)),
        Some(Target::Hover(key) | Target::Click(key)) => marked(ctx, key),
    };
    // A scroll asked by the step: the wheel turned over the middle of the page
    if snapshots.scroll != 0.0 {
        let middle = ctx.content_rect().center() + egui::vec2(120.0, 0.0);
        input.events.push(egui::Event::PointerMoved(middle));
        input.events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -snapshots.scroll),
            phase: egui::TouchPhase::Move,
            modifiers: egui::Modifiers::NONE,
            source: egui::MouseWheelSource::Wheel,
        });
        snapshots.scroll = 0.0;
        snapshots.pointer = Some(middle);
    }
    if snapshots.tabs > 0 {
        snapshots.tabs -= 1;
        for pressed in [true, false] {
            input.events.push(egui::Event::Key {
                key: egui::Key::Tab,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            });
        }
    }
    if at != snapshots.pointer {
        input.events.push(match at {
            Some(at) => egui::Event::PointerMoved(at),
            // Away from the window
            None => egui::Event::PointerGone,
        });
        snapshots.pointer = at;
        return;
    }
    // A click: pressed a frame after the pointer came, released the next
    if let (Some(Target::Click(_)), Some(at)) = (snapshots.target, at) {
        if snapshots.click < 2 {
            snapshots.click += 1;
            input.events.push(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed: snapshots.click == 1,
                modifiers: egui::Modifiers::NONE,
            });
        }
    }
}

impl Snapshots {
    pub fn from_env() -> Option<Self> {
        let folder = PathBuf::from(std::env::var_os(VARIABLE)?);
        std::fs::create_dir_all(&folder).ok()?;
        let only = std::env::var(ONLY).ok().map(|list| {
            list.split(',')
                .map(|step| step.trim().to_string())
                .filter(|step| !step.is_empty())
                .collect::<Vec<_>>()
        });
        // The first step unwanted: skipped at the first frame, as if taken
        let skip_first = only
            .as_ref()
            .is_some_and(|only| !only.iter().any(|s| s == STEPS[0]));
        Some(Self {
            folder,
            step: 0,
            since: Instant::now(),
            asked: false,
            saved: Arc::new(AtomicBool::new(skip_first)),
            target: None,
            pointer: None,
            click: 0,
            scroll: 0.0,
            tabs: 0,
            index: None,
            only,
        })
    }
}

/// Moves to the next step once the picture of this one is saved.
pub fn run(app: &mut App, ctx: &egui::Context) {
    let Some(mut snapshots) = app.snapshots.take() else {
        return;
    };
    ctx.request_repaint_after(Duration::from_millis(100));
    // An index read after the step began comes without them
    sample_older(app);
    if snapshots.saved.swap(false, Ordering::Relaxed) {
        snapshots.step += 1;
        while let (Some(only), Some(step)) = (&snapshots.only, STEPS.get(snapshots.step)) {
            if only.iter().any(|s| s == step) {
                break;
            }
            snapshots.step += 1;
        }
        snapshots.asked = false;
        snapshots.since = Instant::now();
        snapshots.target = match STEPS.get(snapshots.step) {
            Some(&"hover-play") => Some(Target::Play),
            Some(&"tooltip") => Some(Target::Cancel),
            Some(&"play-selector") => Some(Target::Click("selector")),
            Some(&"profile-hover") => Some(Target::Hover("profile")),
            Some(&"friends-hover") => Some(Target::Hover("friend")),
            Some(&"friends-menu") => Some(Target::Click("friend")),
            Some(&"friends-title-hover") => Some(Target::Hover("friends-title")),
            Some(&"installations-hover") => Some(Target::Hover("card")),
            Some(&"installations-menu") => Some(Target::Click("card-more")),
            Some(&"installations-sort") => Some(Target::Click("sort")),
            Some(&"notes-row-hover") => Some(Target::Hover("notes-row")),
            _ => None,
        };
        snapshots.click = 0;
        snapshots.scroll = match STEPS.get(snapshots.step) {
            Some(&"settings-storage") => 560.0,
            Some(&"settings-bottom") => 4000.0,
            _ => 0.0,
        };
        snapshots.tabs = match STEPS.get(snapshots.step) {
            Some(&"keyboard-focus") => 6,
            _ => 0,
        };
        // The index comes back after the step that shows it read
        if let Some(index) = snapshots.index.take() {
            app.index = Some(index);
            app.index_job = None;
        }
        if STEPS.get(snapshots.step) == Some(&"loading-index") {
            snapshots.index = app.index.take();
            app.index_job = Some(Job::spawn(ctx, || loop {
                std::thread::sleep(Duration::from_secs(3600));
            }));
        }
        app.dialog = None;
        app.toast = None;
        app.games.clear();
        egui::Popup::close_all(ctx);
        for download in &app.downloads {
            download.progress.cancel.store(true, Ordering::Relaxed);
        }
        let Some(step) = STEPS.get(snapshots.step) else {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        };
        enter(app, ctx, step);
    }
    // Time for the pictures, the index and the notes to arrive
    if !snapshots.asked && snapshots.since.elapsed() > Duration::from_secs(4) {
        snapshots.asked = true;
        let path = snapshots.folder.join(format!(
            "{:02}-{}.png",
            snapshots.step, STEPS[snapshots.step]
        ));
        let saved = snapshots.saved.clone();
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
            egui::ScreenshotCallback::new(move |image| {
                let [w, h] = image.resolution();
                let saving = image::save_buffer(
                    &path,
                    image.as_raw(),
                    w as u32,
                    h as u32,
                    image::ExtendedColorType::Rgba8,
                );
                if let Err(e) = saving {
                    eprintln!("snapshot {}: {e}", path.display());
                }
                saved.store(true, Ordering::Relaxed);
            }),
        ));
    }
    app.snapshots = Some(snapshots);
}

/// A download that only pretends, at a steady pace from a third of the way: the pictures show a
/// bar part filled whatever the network does.
fn simulate_download(app: &mut App, ctx: &egui::Context, version: &str, installation: &str) {
    const TOTAL: u64 = 212_000_000;
    let progress = Arc::new(Progress::default());
    progress.total.store(TOTAL, Ordering::Relaxed);
    progress.done.store(TOTAL / 3, Ordering::Relaxed);
    progress.set(Stage::Downloading);
    let shared = progress.clone();
    let job = Job::spawn(ctx, move || {
        while !shared.cancel.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(100));
            let done = shared.done.load(Ordering::Relaxed);
            shared
                .done
                .store((done + 850_000).min(TOTAL - 1), Ordering::Relaxed);
        }
        shared.set(Stage::Cancelled);
        Err("cancelled".to_string())
    });
    app.downloads.push(Download {
        version: version.to_string(),
        installation: Some(installation.to_string()),
        progress,
        job,
        launch: false,
    });
}

/// A sample player and friends, for the side bar to show its list.
pub fn sample_account(app: &mut App) {
    use crate::friends::{Friend, Friends};
    let friend = |name: &str, activity: Option<&str>, joinable| Friend {
        account: name.to_lowercase(),
        name: name.into(),
        online: activity.is_some(),
        activity: activity.map(str::to_string),
        joinable,
    };
    app.friends.show_requests(
        Friends::Ready(vec![
            friend("Alder", Some("Bed Wars"), true),
            friend("Brindle", Some("Skyblock"), true),
            friend("Corvid", Some("Lobby"), false),
            friend("Dunmore", None, false),
            friend("Sable", None, false),
        ]),
        Some("Emberline".into()),
        1,
    );
    // The face of the game's first skin, as with no build installed
    let head = crate::profile::skin(&[], None).map(|skin| skin.head());
    app.friends.show_head(head);
}

/// A sample account page: a staff account with friends everywhere, requests both ways and two
/// worlds in the cloud. Its skin is the game's first, from an installed build.
fn sample_page(app: &mut App, step: &str) {
    use crate::profile::Page as Sample;
    let data = app
        .installed
        .first()
        .map(|version| app.layout.version(version).join("data"));
    let skin = crate::profile::skin(&[], data.as_deref());
    let names = crate::friends::GameNames::read(data.as_deref(), app.language());
    let now = crate::config::now();
    fn json<T: serde::de::DeserializeOwned>(text: &str) -> T {
        serde_json::from_str(text).expect("a sample of the hub")
    }
    let page = Sample {
        me: json(&format!(
            r#"{{"username":"Emberline","roles":["admin","host"],"created_at":{}}}"#,
            now - 94 * 86_400
        )),
        record: Ok(json(r#"{"coins":1240,"played":87,"wins":23}"#)),
        friends: Ok(json(
            r#"{"friends":[
                {"account":"a","name":"Alder","presence":{"state":"lobby"},"joinable":true,"level":12,"friends_for_secs":3000000},
                {"account":"b","name":"Brindle","presence":{"state":"game","game":"bedwars","phase":"playing"},"joinable":false,"level":31,"friends_for_secs":900000},
                {"account":"c","name":"Corvid","presence":{"state":"hosting","guests":1,"max":4},"joinable":true,"friends_for_secs":86400},
                {"account":"d","name":"Dunmore_the_builder","presence":{"state":"offline","seen_secs":10800},"level":4,"friends_for_secs":5000000},
                {"account":"e","name":"Sable","presence":{"state":"offline"},"friends_for_secs":100}
            ],
            "incoming":[{"player":{"account":"f","name":"Jordan"},"sent_secs":600}],
            "outgoing":[{"player":{"account":"g","name":"Taylor"},"sent_secs":180000}],
            "blocked":[{"account":"h","name":"Griefer42"}],
            "settings":{"accept_requests":true,"appear_offline":false}}"#,
        )),
        cloud: Ok(json(&format!(
            r#"{{"worlds":[
                {{"id":"w1","name":"Riverside","size":17500000,"uploaded_at":{},"device":"desktop","backup":{{"size":1,"revision":1,"uploaded_at":1}}}},
                {{"id":"w2","name":"Creative tests","size":2200000,"uploaded_at":{},"device":"laptop"}}
            ],"can_upload":true,"limits":{{"max_worlds":10,"max_total_bytes":2000000000,"used_bytes":37000000}}}}"#,
            now - 5 * 3600,
            now - 12 * 86_400
        ))),
    };
    app.page = Page::Account;
    app.account
        .show(account::State::Ready(Box::new(page)), skin, names);
    app.account.tab = match step {
        "account-requests" => account::FriendsTab::Requests,
        "account-blocked" => account::FriendsTab::Blocked,
        _ => account::FriendsTab::Friends,
    };
    app.account.open = (step == "account-open").then(|| "b".to_string());
}

/// The first of the player's installations: not a shortcut, which has no form.
fn first_installation(app: &App) -> Option<crate::config::Installation> {
    app.config
        .installations
        .iter()
        .find(|i| !i.is_shortcut())
        .cloned()
}

/// Sample installations, made once the index is read, as playing the shortcuts makes them: the
/// newest release played two days ago, a nightly played a month ago (offered for removal), and
/// an older release whose version is not on the disk. Never saved.
fn sample_installations(app: &mut App) {
    use crate::{config::now, index::Channel};
    if app.config.get("sample-release").is_some() {
        return;
    }
    let builds = app.builds();
    let runnable: Vec<_> = builds.iter().filter(|b| b.file().is_some()).collect();
    let release = runnable.iter().find(|b| b.channel == Channel::Stable);
    let nightly = runnable
        .iter()
        .rev()
        .find(|b| b.channel == Channel::Nightly);
    let absent = runnable
        .iter()
        .rev()
        .find(|b| b.channel == Channel::Stable && !app.installed.contains(&b.version));
    let day = 86_400;
    for (id, build, shortcut, played) in [
        ("sample-release", release, "stable", Some(now() - 2 * day)),
        ("sample-nightly", nightly, "nightly", Some(now() - 30 * day)),
        ("sample-absent", absent, "stable", None),
    ] {
        let Some(build) = build else { continue };
        let Some(made) = app.config.pin(shortcut, &build.version) else {
            continue;
        };
        if let Some(installation) = app.config.get_mut(&made) {
            installation.last_played = played;
        }
        // Its id, for the next frame to know it is done
        if made != id {
            if let Some(installation) = app.config.get_mut(&made) {
                installation.id = id.to_string();
            }
        }
    }
}

/// The older versions of the fixtures (`tests/fixtures/older/`), when the Forge lists none yet,
/// with their notes: read from the sources, so only where they are.
fn sample_older(app: &mut App) {
    use crate::index::{Build, Channel};
    let Some(index) = app.index.as_mut() else {
        return;
    };
    if index.versions.iter().any(|b| b.channel == Channel::Older) {
        return;
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/older");
    let read = |path: PathBuf| -> Option<serde_json::Value> {
        serde_json::from_slice(&std::fs::read(path).ok()?).ok()
    };
    let Some(channel) = read(root.join("channels/older.json")) else {
        return;
    };
    for entry in channel["releases"].as_array().cloned().unwrap_or_default() {
        let version = entry["version"].as_str().unwrap_or_default().to_string();
        let release = read(root.join(format!("releases/{version}.json"))).unwrap_or_default();
        let mut build = serde_json::json!({
            "version": version, "channel": "older", "built_at": entry["built_at"],
            "commit": entry["commit"], "notes_url": "sample:", "launch": release["launch"],
            "files": {},
        });
        for (key, archive) in entry["archives"].as_object().cloned().unwrap_or_default() {
            build["files"][key] = serde_json::json!({
                "url": "sample:", "size": archive["size"], "sha256": archive["sha256"],
            });
        }
        if let Ok(build) = serde_json::from_value::<Build>(build) {
            let notes = crate::notes::parse(release["notes"].as_str().unwrap_or_default());
            app.notes.insert(build.version.clone(), Ok(notes));
            index.versions.push(build);
        }
    }
    index.sort();
}

fn enter(app: &mut App, ctx: &egui::Context, step: &str) {
    sample_older(app);
    sample_installations(app);
    app.older_open = false;
    let nightly = app
        .index
        .as_ref()
        .and_then(|i| i.latest(crate::index::Channel::Nightly))
        .map(|b| b.version.clone())
        .unwrap_or_default();
    app.form = None;
    app.sign_in = None;
    app.startup = None;
    app.prepared = None;
    app.page = Page::Game;
    match step {
        "play" | "hover-play" => app.tab = Tab::Play,
        "download" | "tooltip" => {
            app.tab = Tab::Play;
            app.config.selected = Some("nightly".into());
            simulate_download(app, ctx, &nightly, "nightly");
        }
        // The same download, seen from another tab: the foot of the side bar
        "download-elsewhere" => {
            app.tab = Tab::Installations;
            app.config.selected = Some("nightly".into());
            simulate_download(app, ctx, &nightly, "nightly");
        }
        "installations" => app.tab = Tab::Installations,
        "play-nightly" => {
            app.tab = Tab::Play;
            app.config.selected = Some("nightly".into());
        }
        "older-shortcut" => app.tab = Tab::Installations,
        "older-list" | "older-list-unavailable" => {
            app.tab = Tab::Installations;
            app.older_open = true;
            app.older_unavailable = step == "older-list-unavailable";
            app.older_selected = Some("0.7.0".into());
        }
        "older-play" => {
            let id = app.config.older_installation("0.7.0");
            app.config.selected = Some(id);
            app.tab = Tab::Play;
        }
        "notes-older" => {
            app.tab = Tab::PatchNotes;
            app.open_notes("0.7.0");
        }
        "new-older" => {
            app.tab = Tab::Installations;
            let mut draft = installations::Draft::new(app);
            draft.fixed = "0.7.0".into();
            draft.name = "v0.7".into();
            app.form = Some(draft);
        }
        "edit" => {
            app.tab = Tab::Installations;
            if let Some(installation) = first_installation(app) {
                app.form = Some(installations::Draft::edit(app, &installation));
            }
        }
        "new" => {
            app.tab = Tab::Installations;
            let mut draft = installations::Draft::new(app);
            draft.more = true;
            app.form = Some(draft);
        }
        "patch-notes" => {
            app.tab = Tab::PatchNotes;
            app.notes_open = None;
        }
        "notes-open" => {
            let newest = app.builds().into_iter().find(|b| b.notes_url.is_some());
            if let Some(build) = newest {
                app.open_notes(&build.version);
            }
        }
        "settings" => app.page = Page::Settings,
        "signed-out" => {
            app.tab = Tab::Play;
            app.friends.show(crate::friends::Friends::NoAccount, None);
        }
        // Sample worlds and a sample crash, to see the windows
        "worlds" => {
            app.tab = Tab::Play;
            let sample = |name: &str, format| crate::worlds::World {
                name: name.into(),
                path: PathBuf::new(),
                format: Some(format),
                size: 48_000_000,
            };
            app.dialog = Some(Dialog::Worlds(dialogs::WorldsCheck::new(
                "nightly",
                &nightly,
                vec![
                    sample("Home", 8),
                    sample("Abyss run", 8),
                    sample("Creative", 7),
                ],
            )));
        }
        "worlds-not-copied" => {
            app.tab = Tab::Play;
            // a world that is nowhere: its copy fails
            let world = crate::worlds::World {
                name: "Home".into(),
                path: PathBuf::new(),
                format: Some(8),
                size: 48_000_000,
            };
            app.back_up_then_launch(ctx, "nightly", &nightly, vec![world]);
        }
        "crash" => {
            app.dialog = Some(Dialog::Crash(dialogs::Crash {
                installation: "nightly".into(),
                version: nightly.clone(),
                exit: crate::launch::Exit {
                    run: uuid::Uuid::nil(),
                    success: false,
                    code: Some(101),
                    log: app.layout.logs().join("nightly-sample.log"),
                    seconds: 720,
                },
                tail: vec![
                    "18:02:13 INFO client::world entering chunk (12, -3, 40)".into(),
                    "18:02:14 WARN client::audio sound not found: space/air_hiss".into(),
                    "thread 'Compute Task Pool (3)' panicked at crates/client/src/world/rendering/meshing.rs:412:17:".into(),
                    "index out of bounds: the len is 4096 but the index is 4096".into(),
                    "18:02:14 ERROR rustcraft the game stopped: exit code 101".into(),
                ],
                previous: Some("0.27.0-nightly.20261210".into()),
            }));
        }
        "sign-in" | "sign-up" | "signing-in" | "sign-in-error" | "sign-in-offline" | "recovery" => {
            app.tab = Tab::Play;
            app.friends.show(crate::friends::Friends::NoAccount, None);
            sign_in_step(app, ctx, step);
        }
        "account" | "account-open" | "account-requests" | "account-blocked" => {
            sample_account(app);
            sample_page(app, step);
        }
        // Removing a friend asks first
        "account-confirm" => {
            sample_account(app);
            sample_page(app, step);
            let t = app.t;
            app.dialog = Some(Dialog::Confirm(dialogs::Confirm {
                title: crate::i18n::fill(t.remove_title, &["Brindle"]),
                body: t.remove_body.into(),
                button: t.remove.into(),
                action: crate::profile::Action::Remove(crate::profile::Player {
                    account: "b".into(),
                    name: "Brindle".into(),
                }),
            }));
        }
        "notes-row-hover" | "notes-stable-only" | "notes-search" => {
            app.tab = Tab::PatchNotes;
            app.notes_open = None;
            app.notes_nightly = step != "notes-stable-only";
            app.notes_search = if step == "notes-search" {
                "launcher".into()
            } else {
                String::new()
            };
        }
        // A version's notes, read down to their second section
        "notes-contents" => {
            app.notes_search.clear();
            app.notes_nightly = true;
            let newest = app.builds().into_iter().find(|b| b.notes_url.is_some());
            if let Some(build) = newest {
                app.open_notes(&build.version);
                app.notes_jump = Some(1);
            }
        }
        // A stable version not seen yet: the mark of the Release notes tab
        "news-mark" => {
            app.tab = Tab::Play;
            app.config.settings.news_seen = None;
        }
        // The keyboard's ring, Tab after Tab from the top of the window
        "keyboard-focus" => {
            app.tab = Tab::PatchNotes;
            app.notes_open = None;
        }
        "settings-storage" | "settings-bottom" => app.page = Page::Settings,
        "sign-in-password-shown" => {
            app.tab = Tab::Play;
            app.friends.show(crate::friends::Friends::NoAccount, None);
            sign_in_step(app, ctx, "sign-in");
            if let Some(screen) = app.sign_in.as_mut() {
                screen.shown = true;
            }
        }
        "account-loading" => {
            sample_account(app);
            app.page = Page::Account;
            app.account.show(
                account::State::Loading,
                None,
                crate::friends::GameNames::default(),
            );
        }
        "loading-index" => {
            app.tab = Tab::PatchNotes;
            app.notes_open = None;
        }
        "account-signed-out" => {
            app.friends.show(crate::friends::Friends::NoAccount, None);
            app.page = Page::Account;
            app.account.show(
                account::State::SignedOut,
                None,
                crate::friends::GameNames::default(),
            );
        }
        // A launcher prepared for the next start: the button of the side bar
        "update-ready" => {
            app.tab = Tab::Play;
            app.prepared = Some(SAMPLE_LAUNCHER.into());
        }
        // The update screen at start, in each of its states
        "startup-checking" => app.startup = Some(Startup::new(Phase::Checking)),
        "startup-download" | "startup-verify" => {
            let progress = std::sync::Arc::new(Progress::default());
            progress.total.store(14_200_000, Ordering::Relaxed);
            progress.done.store(6_100_000, Ordering::Relaxed);
            progress.set(if step == "startup-download" {
                Stage::Downloading
            } else {
                Stage::Verifying
            });
            app.startup = Some(Startup::new(Phase::Installing {
                version: SAMPLE_LAUNCHER.into(),
                progress,
                job: None,
            }));
        }
        "startup-restart" => {
            app.startup = Some(Startup::new(Phase::Restarting {
                version: SAMPLE_LAUNCHER.into(),
                handoff: None,
            }))
        }
        _ => finish_pass_b1(app, ctx, step),
    }
}

/// A game of the selected installation that runs, started `ago` seconds back: the states of the
/// big button. It never ends.
fn sample_game(app: &mut App, ago: u64) {
    let id = app.selected();
    let Some(version) = app.version_of(&id) else {
        return;
    };
    let (_, finished) = std::sync::mpsc::channel();
    app.games.push(super::Game {
        installation: id.clone(),
        version,
        folder: app.layout.profile(&id),
        running: crate::launch::Running { finished },
        started: Instant::now() - Duration::from_secs(ago),
    });
}

/// The steps of the Play tab, the installations and the windows (finish pass B1). Nothing here
/// is saved: the snapshots run on the player's own launcher folder.
fn finish_pass_b1(app: &mut App, ctx: &egui::Context, step: &str) {
    let sample_draft = |app: &App| {
        first_installation(app).map(|installation| installations::Draft::edit(app, &installation))
    };
    sample_account(app);
    match step {
        "play-launching" => {
            app.tab = Tab::Play;
            sample_game(app, 1);
        }
        "play-in-game" => {
            app.tab = Tab::Play;
            sample_game(app, 12 * 60 + 5);
        }
        "play-selector"
        | "profile-hover"
        | "friends-hover"
        | "friends-menu"
        | "friends-title-hover" => app.tab = Tab::Play,
        "friends-offline" => {
            app.tab = Tab::Play;
            ctx.data_mut(|d| d.insert_temp(egui::Id::unique("friends-offline-open"), true));
        }
        "installations-hover" | "installations-menu" | "installations-sort" => {
            app.tab = Tab::Installations;
        }
        "edit-changed" => {
            app.tab = Tab::Installations;
            app.form = sample_draft(app).map(|mut draft| {
                draft.name.push_str(" 2");
                draft.icon = crate::config::BlockIcon::Ice;
                draft
            });
        }
        "edit-delete" => {
            app.tab = Tab::Installations;
            app.form = sample_draft(app).map(|mut draft| {
                draft.confirm_delete = true;
                draft.reveal_delete = true;
                draft
            });
        }
        // An installation that plays in another's folder: its worlds listed
        "new-folder" => {
            app.tab = Tab::Installations;
            let mut draft = installations::Draft::new(app);
            draft.worlds = installations::WorldsKind::Share;
            draft.share_with = "nightly".into();
            app.form = Some(draft);
        }
        "free-space" => {
            app.tab = Tab::Installations;
            let mut versions = app.unused_versions();
            if versions.is_empty() {
                versions = vec![
                    "0.26.0".into(),
                    "0.27.0-nightly.20261201".into(),
                    "0.27.0-nightly.20261205".into(),
                ];
            }
            app.dialog = Some(Dialog::FreeSpace(dialogs::FreeSpace { versions }));
        }
        "toast" => {
            app.tab = Tab::Play;
            app.info(app.t.report_copied);
        }
        "installations-cleanup" => {
            app.tab = Tab::Installations;
            let stale = app.stale_nightlies();
            if !stale.is_empty() {
                app.dialog = Some(Dialog::RemoveNightlies(stale));
            }
        }
        _ => {}
    }
}

/// The sign-in screen in each of its states, with sample values.
fn sign_in_step(app: &mut App, ctx: &egui::Context, step: &str) {
    use crate::account::{Failure, Field, Form};
    let mut screen = signin::SignIn::new(if step == "sign-up" {
        Form::SignUp
    } else {
        Form::LogIn
    });
    screen.username = "Emberline".into();
    screen.password = "hunter2hunter2".into();
    match step {
        // What the form says before asking the hub
        "sign-up" => {
            screen.username = "Ember line".into();
            screen.password = "short".into();
            screen.confirm = "shorter".into();
            screen.touched = [true; 3];
        }
        // A request on its way that never ends
        "signing-in" => {
            screen.job = Some(Job::spawn(ctx, || loop {
                std::thread::sleep(Duration::from_secs(3600));
            }));
        }
        "sign-in-error" => {
            let wrong = Failure::Refused {
                code: "bad_credentials".into(),
                message: String::new(),
            };
            screen.refused = Some((
                Some(Field::Password),
                signin::failure_text(app.t, &wrong, &screen.hub),
            ));
            app.sign_in = Some(screen);
            return;
        }
        "sign-in-offline" => {
            let text = signin::failure_text(app.t, &Failure::Unreachable, &screen.hub);
            screen.refused = Some((None, text));
        }
        "recovery" => {
            app.friends
                .show(crate::friends::Friends::Loading, Some("Emberline".into()));
            screen.recovery = Some("RCV-7K2QF-M9XWA-4HTPE".into());
        }
        _ => {}
    }
    app.sign_in = Some(screen);
}
