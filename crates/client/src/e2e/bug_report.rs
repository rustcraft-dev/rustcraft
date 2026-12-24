//! The report of a bug in a solo world, by its key: the server and the game put their sides in
//! one folder.

use std::path::{Path, PathBuf};

use shared::bug::BUG_REPORTS_DIR;

use super::game::enter_world;
use super::harness::SERVER;
use super::seed::GameFolder;
use crate::input::data::GameAction;
use crate::replay::file::{read, EXTENSION};
use crate::state::KeyMap;

/// The file of the only report of `game_folder` whose extension is `extension`.
fn reported(game_folder: &Path, extension: &str) -> Option<PathBuf> {
    let report = std::fs::read_dir(game_folder.join(BUG_REPORTS_DIR)).ok()?;
    let files = report.flatten().flat_map(|folder| {
        let files = std::fs::read_dir(folder.path());
        files.into_iter().flatten().flatten()
    });
    files
        .map(|file| file.path())
        .find(|path| path.extension().is_some_and(|ext| ext == extension))
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn a_bug_reported_in_a_solo_world_keeps_the_journal_and_the_film() {
    let mut h = enter_world(GameFolder::new().with_world("Bug"), "Bug");
    let key = h.world().resource::<KeyMap>().map[&GameAction::ReportBug][0];
    h.press(key);
    let folder = h.folder().to_path_buf();
    h.wait_until("the journal and the film", SERVER, |_| {
        reported(&folder, server::journal::JOURNAL_EXTENSION).is_some()
            && reported(&folder, EXTENSION).is_some()
    });
    let film = reported(&folder, EXTENSION).unwrap();
    let film = read(std::fs::File::open(film).unwrap()).expect("a film the game reads");
    assert!(film.place().is_some(), "the player is in it");
}
