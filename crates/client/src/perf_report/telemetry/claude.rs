//! The reports of `/claude` sent to the hub (`rc_telemetry::claude`), with Data → "Claude
//! reports" on: a thread of its own packs each finished request of the black box into
//! `agent/outbox/` and sends the outbox, then waits a minute, longer when the hub does not take
//! them. It reads the player's choice and account from their files at each turn, so that a
//! change in the settings or a log out counts at the next one; without a yes nothing is packed,
//! and a yes sends only the requests begun after it.

use std::path::Path;
use std::time::Duration;

use bevy::prelude::*;
use rc_telemetry::claude::{self, Folders, Sent};
use rc_telemetry::consent::{AccountKey, Consent, Topic};
use rc_telemetry::hub::HubLink;
use shared::GameFolderPaths;

/// How long the thread waits before its first turn: the game has more to do as it starts.
const FIRST: Duration = Duration::from_secs(30);
/// How long it waits between two turns.
const EVERY: Duration = Duration::from_secs(60);
/// The longest it waits after the hub did not take the reports.
const LONGEST: Duration = Duration::from_secs(60 * 60);

pub fn plugin(app: &mut App) {
    // the tests' game folders send nothing: `rc_telemetry::claude` has its own tests
    if !cfg!(test) {
        app.add_systems(Startup, start);
    }
}

fn start(paths: Option<Res<GameFolderPaths>>) {
    let Some(paths) = paths else {
        return;
    };
    let folder = paths.game_folder_path.clone();
    let spawned = std::thread::Builder::new()
        .name("claude-reports".into())
        .spawn(move || run(&folder));
    if let Err(error) = spawned {
        warn!("Claude reports: no thread to send them: {error}");
    }
}

/// What to send with, when the player agreed: the consent sent and the hub of the account.
fn agreed(game_folder: &Path) -> Option<(&'static str, HubLink)> {
    let consent = Consent::load(game_folder)?;
    let account = AccountKey::load(game_folder)?;
    if !consent.claude_on(Some(&account.account)) {
        return None;
    }
    let set_here = consent.set_apart(Topic::Claude, Some(&account.account));
    let word = if set_here.is_some() { "on" } else { "account" };
    Some((
        word,
        HubLink {
            url: account.hub,
            bearer: Some(account.session),
        },
    ))
}

fn run(game_folder: &Path) {
    let folders = Folders::new(game_folder);
    let build = crate::perf_report::info::build_info();
    let mut wait = FIRST;
    let mut failures = 0u32;
    loop {
        std::thread::sleep(wait);
        wait = EVERY;
        let Some((consent, link)) = agreed(game_folder) else {
            // turned on again later, the reports start from then
            if let Err(error) = claude::turned_off(&folders) {
                warn!("Claude reports: {error}");
            }
            continue;
        };
        if let Err(error) = claude::pack(&folders, consent, &build, rc_telemetry::now_ms()) {
            warn!("Claude reports: not packed: {error}");
            continue;
        }
        match claude::send(&folders, &link, rc_telemetry::now_ms()) {
            Sent::Empty => failures = 0,
            Sent::DayFull => wait = LONGEST,
            Sent::Refused => {
                info!("Claude reports: the account does not send them, kept back");
                wait = LONGEST / 6;
            }
            Sent::Later(after) => {
                failures = (failures + 1).min(6);
                let backoff = EVERY * 2u32.pow(failures);
                wait = after.unwrap_or(backoff).clamp(EVERY, LONGEST);
            }
        }
    }
}
