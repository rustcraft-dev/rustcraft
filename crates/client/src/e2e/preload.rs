//! Preloading in the background (Video → "Preload in the background"): the session of the world
//! selected on the Singleplayer screen is loaded behind the screen before Play, and left without
//! writing anything once another world is selected.

use std::fs;
use std::path::Path;
use web_time::{Duration, Instant, SystemTime};

use accesskit::Role;
use server::{WorldMeta, WORLD_FILE};

use super::harness::{Harness, Options, SCREEN, SERVER, STARTUP};
use super::locator::Locator as L;
use super::seed::GameFolder;
use crate::account::test_hub::{Canned, TestHub};
use crate::cloud::{archive, local::CloudFile, CloudJob, CloudJobs};
use crate::constants::{ACCOUNT_PATH, SAVE_PATH};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::State;

use super::solo::selected_world;
use crate::network::prepare::{Backstage, DiscardedServers, PreparedWorld};
use crate::network::session::{ConnectStep, ConnectWatch};
use crate::network::{LocalServerAddress, LocalServerHandle};
use crate::state::GameState;
use crate::ui::menus::connecting::{ConnectingCard, SYNCING_CLOUD};
use crate::ui::menus::solo::{SelectedWorld, WORLDS_TITLE};

const DAY: Duration = Duration::from_secs(24 * 60 * 60);

fn two_worlds() -> GameFolder {
    GameFolder::new()
        .with_seeded_world("First", 3, 0, DAY)
        .with_seeded_world("Second", 5, 0, 2 * DAY)
}

fn world_list() -> Harness {
    let options = Options {
        preload: Some(true),
        ..Options::default()
    };
    let mut h = Harness::start(two_worlds(), options);
    h.wait_for(&L::lang("home.singleplayer"), STARTUP);
    h.click(&L::lang("home.singleplayer"));
    h.wait_for(&L::lang(WORLDS_TITLE), SCREEN);
    h
}

/// Waits until the session of `world` is loaded behind the screen: its server ready, the player
/// spawned in it and the terrain around them received.
#[track_caller]
fn wait_until_staged(h: &mut Harness, world: &str) {
    h.wait_until(
        &format!("the world {world} loaded behind the menus"),
        SERVER,
        |w| {
            w.get_resource::<Backstage>()
                .is_some_and(|backstage| backstage.name == world)
                && w.get_resource::<ConnectWatch>()
                    .is_some_and(|watch| watch.step == ConnectStep::Spawning)
        },
    );
}

/// Waits until the session behind the screen is left and its server stopped.
#[track_caller]
fn wait_until_left(h: &mut Harness) {
    h.wait_until("the session behind the menus left", SERVER, |w| {
        w.get_resource::<Backstage>().is_none()
            && *w.resource::<State<GameState>>().get() == GameState::Menu
            && w.get_resource::<LocalServerHandle>()
                .is_none_or(|server| server.0.as_ref().is_none_or(|handle| handle.is_finished()))
            && w.resource::<DiscardedServers>().0.is_empty()
    });
}

/// Every file of the folder `dir`, with its size and the time it was last written.
fn files(dir: &Path) -> Vec<(String, u64, SystemTime)> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let meta = entry.metadata().unwrap();
        if meta.is_dir() {
            found.extend(files(&entry.path()));
        } else {
            let name = entry.path().display().to_string();
            found.push((name, meta.len(), meta.modified().unwrap()));
        }
    }
    found.sort();
    found
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn the_selected_world_loads_behind_the_screen_and_play_shows_it() {
    let mut h = world_list();
    let folder = h.folder().join(SAVE_PATH).join("First");
    let before = files(&folder);
    wait_until_staged(&mut h, "First");
    // the screen covers the session, which waits for Play, its world frozen and unwritten
    h.frames(20);
    assert_eq!(h.game_state(), GameState::PreGameLoading);
    assert!(h.is_visible(&L::lang(WORLDS_TITLE)));
    assert!(!h.is_visible(&L::marker::<ConnectingCard>()));
    assert_eq!(files(&folder), before);
    let addr = h.world().resource::<LocalServerAddress>().0;

    h.click(&L::role(Role::Button, "Play"));
    h.wait_for_game_state(GameState::Game, SERVER);
    assert_eq!(h.world().resource::<LocalServerAddress>().0, addr);
    assert!(!h.is_visible(&L::lang(WORLDS_TITLE)));
    assert_eq!(
        h.world().resource::<SelectedWorld>().name.as_deref(),
        Some("First")
    );
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn another_world_selected_leaves_the_first_unwritten_and_loads_the_other() {
    let mut h = world_list();
    let folder = h.folder().join(SAVE_PATH).join("First");
    let before = files(&folder);
    wait_until_staged(&mut h, "First");

    h.click(&L::role(Role::ListItem, "Second"));
    wait_until_left(&mut h);
    assert_eq!(files(&folder), before);
    // the screen stayed as it was, the other world selected
    assert_eq!(selected_world(&mut h).as_deref(), Some("Second"));

    wait_until_staged(&mut h, "Second");
    h.click(&L::role(Role::Button, "Play"));
    h.wait_for_game_state(GameState::Game, SERVER);
    assert_eq!(
        h.world().resource::<SelectedWorld>().name.as_deref(),
        Some("Second")
    );
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn escape_leaves_the_session_behind_the_screen_for_the_main_menu() {
    let mut h = world_list();
    let folder = h.folder().join(SAVE_PATH).join("First");
    let before = files(&folder);
    wait_until_staged(&mut h, "First");
    h.press(KeyCode::Escape);
    wait_until_left(&mut h);
    h.wait_for(&L::lang("home.singleplayer"), SCREEN);
    assert_eq!(files(&folder), before);
    assert!(h.world().get_resource::<PreparedWorld>().is_none());
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn without_preloading_nothing_starts_before_play() {
    let mut h = Harness::start(two_worlds(), Options::default());
    h.wait_for(&L::lang("home.singleplayer"), STARTUP);
    h.click(&L::lang("home.singleplayer"));
    h.wait_for(&L::lang(WORLDS_TITLE), SCREEN);
    h.frames(60);
    assert!(h.world().get_resource::<PreparedWorld>().is_none());
    assert_eq!(h.game_state(), GameState::Menu);
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn the_world_behind_the_screen_stays_frozen_until_play() {
    let mut h = world_list();
    wait_until_staged(&mut h, "First");
    // 60 ticks of the server's, had it run
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(3) {
        h.frames(1);
    }
    h.click(&L::role(Role::Button, "Play"));
    h.wait_for_game_state(GameState::Game, SERVER);
    h.press(KeyCode::Escape);
    h.click(&L::role(Role::Button, "Save and quit to title"));
    h.wait_until("the world saved and closed", SERVER, |w| {
        *w.resource::<State<GameState>>().get() == GameState::Menu
            && w.get_resource::<LocalServerHandle>()
                .is_none_or(|server| server.0.is_none())
    });
    let path = h.folder().join(SAVE_PATH).join("First").join(WORLD_FILE);
    let meta: WorldMeta = ron::de::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    assert!(
        meta.time < 40,
        "the world ran behind the screen: {} ticks",
        meta.time
    );
}

/// The world time the cloud's copy was saved at, far past what a test plays.
const NEWER: u64 = 100_000;

/// A hub whose copy of the world `First` is newer, given only once the sender returned is dropped
/// or sends, and the game folder of a player whose world is behind it.
fn behind_the_cloud() -> (TestHub, GameFolder, std::sync::mpsc::Sender<()>) {
    let elsewhere = GameFolder::new().with_seeded_world("First", 3, NEWER, DAY);
    let newer = archive::pack(&elsewhere.path().join(SAVE_PATH).join("First")).unwrap();
    let mut file = CloudFile {
        enabled: true,
        ..CloudFile::default()
    };
    let listed = format!(
        r#"{{"worlds":[{{"id":"{}","name":"First","size":10,"fingerprint":"{}","revision":2,"uploaded_at":1}}],"can_upload":true,"limits":{{"max_world_bytes":1000000,"max_worlds":5,"max_total_bytes":1000000,"used_bytes":0}}}}"#,
        file.id,
        archive::fingerprint(&newer)
    );
    let (release, held) = std::sync::mpsc::channel::<()>();
    let hub = TestHub::with_files(
        vec![("GET", "/v1/cloud/worlds".into(), vec![Canned::ok(&listed)])],
        vec![(
            format!("/v1/cloud/worlds/{}/archive", file.id),
            Box::new(move || {
                let _ = held.recv();
                newer.clone()
            }),
        )],
    );
    let folder = super::account::logged_in_folder(&hub.url)
        .with_seeded_world("First", 3, 0, DAY)
        .with_seeded_world("Second", 5, 0, 2 * DAY);
    let first = folder.path().join(SAVE_PATH).join("First");
    file.synced(
        &first,
        1,
        archive::fingerprint(&archive::pack(&first).unwrap()),
    );
    file.save(&first).unwrap();
    (hub, folder, release)
}

fn solo_of(folder: GameFolder, hub: &str, preload: bool) -> Harness {
    let options = Options {
        player_name: None,
        hub: Some(hub.to_string()),
        preload: Some(preload),
        ..Options::default()
    };
    let mut h = Harness::start(folder, options);
    h.wait_for(&L::lang("home.singleplayer"), STARTUP);
    h.click(&L::lang("home.singleplayer"));
    h.wait_for(&L::lang(WORLDS_TITLE), SCREEN);
    h
}

fn saved_time(h: &Harness) -> u64 {
    let path = h.folder().join(SAVE_PATH).join("First").join(WORLD_FILE);
    let meta: WorldMeta = ron::de::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    meta.time
}

fn wait_until_downloading(h: &mut Harness, hub: &TestHub) {
    h.wait_until("the download asked for", SERVER, |_| {
        hub.requests().iter().any(|r| r.path.ends_with("/archive"))
    });
}

/// Leaves the world and waits until its server saved it.
fn save_and_quit(h: &mut Harness) {
    h.press(KeyCode::Escape);
    h.click(&L::role_lang(Role::Button, "pause.save_quit"));
    h.wait_until("the world saved and closed", SERVER, |w| {
        *w.resource::<State<GameState>>().get() == GameState::Menu
            && w.get_resource::<LocalServerHandle>()
                .is_none_or(|server| server.0.is_none())
    });
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn a_world_its_cloud_replaces_is_preloaded_after_and_played_as_the_cloud_has_it() {
    let (hub, folder, release) = behind_the_cloud();
    let mut h = solo_of(folder, &hub.url, true);
    wait_until_downloading(&mut h, &hub);
    // longer than a world stays selected before it is prepared
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(1) {
        h.frames(1);
        assert!(h.world().get_resource::<PreparedWorld>().is_none());
    }
    release.send(()).unwrap();
    wait_until_staged(&mut h, "First");
    assert_eq!(saved_time(&h), NEWER);
    h.click(&L::role_lang(Role::Button, "worlds.play"));
    h.wait_for_game_state(GameState::Game, SERVER);
    save_and_quit(&mut h);
    assert!(saved_time(&h) >= NEWER, "an older world was saved over it");
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn a_world_loaded_behind_the_screen_is_left_before_the_copy_chosen_replaces_it() {
    let (hub, folder, release) = behind_the_cloud();
    // changed here too: the player is asked which copy to keep. Of another size: written in the
    // same millisecond as the first, it would pass for it (`cloud::local::stamp`)
    let folder = folder.with_seeded_world("First", 3, 7_000, DAY);
    let mut h = solo_of(folder, &hub.url, true);
    let keep_cloud = L::role_lang(Role::Button, "cloud.keep_cloud");
    h.wait_for(&keep_cloud, SERVER);
    h.press(KeyCode::Escape);
    wait_until_staged(&mut h, "First");
    // chosen once the world is loaded, as from a dialog opened over it
    h.world_mut()
        .resource_mut::<CloudJobs>()
        .push(CloudJob::Settle {
            name: "First".into(),
            keep_local: false,
        });
    wait_until_downloading(&mut h, &hub);
    assert!(h.world().get_resource::<Backstage>().is_none());
    assert!(h.world().get_resource::<PreparedWorld>().is_none());
    release.send(()).unwrap();
    wait_until_staged(&mut h, "First");
    h.click(&L::role_lang(Role::Button, "worlds.play"));
    h.wait_for_game_state(GameState::Game, SERVER);
    save_and_quit(&mut h);
    assert!(saved_time(&h) >= NEWER, "an older world was saved over it");
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn play_during_the_sync_waits_for_the_world_of_the_cloud() {
    let (hub, folder, release) = behind_the_cloud();
    let mut h = solo_of(folder, &hub.url, false);
    wait_until_downloading(&mut h, &hub);
    h.play_world("First");
    h.wait_for(&L::lang(SYNCING_CLOUD), SCREEN);
    h.frames(20);
    assert!(
        h.world()
            .get_resource::<LocalServerHandle>()
            .is_none_or(|server| server.0.is_none()),
        "no server loads a world being replaced"
    );
    release.send(()).unwrap();
    h.wait_for_game_state(GameState::Game, SERVER);
    save_and_quit(&mut h);
    assert!(saved_time(&h) >= NEWER, "an older world was played");
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn a_hub_out_of_reach_keeps_no_one_from_playing() {
    let (_, folder, _) = behind_the_cloud();
    let first = folder.path().join(SAVE_PATH).join("First");
    let file = CloudFile::load(&first);
    // it takes the connection and never answers
    let silent = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let hub = format!("http://{}", silent.local_addr().unwrap());
    let account = super::account::logged_in_folder(&hub);
    fs::copy(
        account.path().join(ACCOUNT_PATH),
        folder.path().join(ACCOUNT_PATH),
    )
    .unwrap();
    let mut h = solo_of(folder, &hub, false);
    h.play_world("First");
    h.wait_for_game_state(GameState::Game, SERVER);
    save_and_quit(&mut h);
    assert_eq!(CloudFile::load(&first), file, "still to be synced");
}
