//! `/bug`: the journal of a server kept apart as it is at the moment a player saw a bug, in
//! `<game folder>/bug-reports/<date>-<world>/`, with a page that says how to play it again. The
//! game of the player adds its side (`client::bug_report`). Nothing of it is sent anywhere.

use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime};

use bevy::log::{info, warn};
use shared::bug::{BugKept, BUG_REPORTS_DIR};

use super::{rerunning, tape};

/// The page of the server in the folder of a report.
const PAGE: &str = "server.md";
/// How long a server many play on keeps a report; a player keeps theirs.
const KEPT: Duration = Duration::from_secs(30 * 24 * 3600);

/// Keeps what the server of this thread knows of the bug a player just saw, in `words` of theirs,
/// in the world `world`: at most a report a minute, the last one. None when it cannot be written,
/// or in a rerun.
pub(crate) fn report(game_folder: &Path, world: &str, words: &str) -> Option<BugKept> {
    if rerunning() {
        return None;
    }
    let name = crate::agent::blackbox::session_name(shared::utils::unix_time_ms(), world);
    let folder = game_folder.join(BUG_REPORTS_DIR).join(&name);
    let written = fs::create_dir_all(&folder).and_then(|()| {
        let journal = tape::copy_to(&folder);
        fs::write(folder.join(PAGE), page(words, journal))
    });
    match written {
        Ok(()) => {
            info!("Keeping the bug report {}", folder.display());
            Some(BugKept { name })
        }
        Err(err) => {
            warn!("No bug report in {}: {err}", folder.display());
            None
        }
    }
}

fn page(words: &str, journal: bool) -> String {
    let (version, commit, dirty) = crate::perf::telemetry::build();
    let changed = if dirty { ", with changes" } else { "" };
    let words = match words {
        "" => "Nothing said.",
        words => words,
    };
    let rerun = match journal {
        true => {
            "The `.rcjournal` beside this page holds the server from its start to the moment of \
             the report, its last tick. In a checkout of the game, `just rerun <this folder>` \
             plays it again on the commit that recorded it; `--with .` on the sources as they \
             are, to try a fix. See `docs/how-to/rerun-a-game.md`."
        }
        false => {
            "This server keeps no journal: a dedicated server whose world is saved, a world an \
             agent acted in or whose content was read again since it opened, or \
             `RUSTCRAFT_JOURNAL=0`."
        }
    };
    format!("# A bug, seen by a player\n\n{words}\n\nServer {version} ({commit}{changed}).\n\n{rerun}\n")
}

/// Removes the reports of `game_folder` older than `KEPT`.
pub(super) fn sweep(game_folder: &Path) {
    let folders = fs::read_dir(game_folder.join(BUG_REPORTS_DIR));
    for folder in folders.into_iter().flatten().flatten() {
        let page = fs::metadata(folder.path().join(PAGE)).and_then(|page| page.modified());
        let old = page.is_ok_and(|at| {
            let since = SystemTime::now().duration_since(at);
            since.is_ok_and(|since| since > KEPT)
        });
        if old {
            if let Err(err) = fs::remove_dir_all(folder.path()) {
                warn!("Could not remove {}: {err}", folder.path().display());
            }
        }
    }
}
