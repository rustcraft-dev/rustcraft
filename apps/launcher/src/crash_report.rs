//! The report of a game that failed, sent to the hub when the player agreed to telemetry. The game
//! sends its own (`rc_telemetry::watcher`); the launcher's adds the exit code, and is all there is
//! when the game could not start or is older than these reports. The hub joins the two by the run.

use std::path::Path;

use rc_telemetry::{
    consent::{self, AccountKey},
    hub::{self, HubLink, Verdict},
    now_ms, run, scrub,
    spool::{Item, Spool},
    FOLDER,
};
use rustcraft_protocol::{
    telemetry::{Build, Outcome, RunReport, TELEMETRY_SCHEMA},
    OFFICIAL_HUB,
};

use crate::launch::{self, Exit, QUICK_EXIT_SECONDS};

/// What the launcher saw of the end `exit` of a game of `game_folder`.
fn report(exit: &Exit, build: Build, game_folder: &Path) -> RunReport {
    let ended_at_ms = now_ms();
    let (outcome, reason) = match exit.code {
        _ if exit.seconds < QUICK_EXIT_SECONDS => (Outcome::NoStart, "the game did not start"),
        Some(_) => (Outcome::Error, "the game ended on an error"),
        None => (Outcome::Lost, "a signal ended the game"),
    };
    let log = launch::read_end(&exit.log).join("\n");
    RunReport {
        schema: TELEMETRY_SCHEMA,
        run: exit.run,
        reporter: "launcher".into(),
        started_at_ms: ended_at_ms - exit.seconds as i64 * 1000,
        ended_at_ms,
        outcome,
        reason: reason.into(),
        build: Some(build),
        platform: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
        exit_code: exit.code,
        log: scrub::scrub(&log, &scrub::private(game_folder)),
        ..Default::default()
    }
}

/// Sends what the launcher saw of a game that failed, if the player agreed. It blocks for as long
/// as the call: never from the window's thread. What the hub cannot take waits in the game folder
/// for the game's next start.
pub fn send(exit: &Exit, build: Build, game_folder: &Path) {
    if !consent::granted(game_folder) {
        return;
    }
    let Some(bytes) = run::packed(&report(exit, build, game_folder)) else {
        return;
    };
    let hub = AccountKey::load(game_folder).map_or_else(|| OFFICIAL_HUB.into(), |a| a.hub);
    let folder = game_folder.join(FOLDER);
    let link = HubLink::of(&hub, game_folder);
    match hub::send_now(&folder, &link, &Item::Run, &bytes) {
        Verdict::Accepted | Verdict::Drop => {}
        _ => {
            let _ = Spool::new(folder.join("spool")).push(&Item::Run, &bytes);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rc_telemetry::consent::{Choice, Consent};
    use rustcraft_protocol::telemetry::gunzip_limited;

    /// A game folder of a hub nobody answers at, with a game that failed.
    fn failed(choice: Choice) -> (tempfile::TempDir, Exit) {
        let folder = tempfile::tempdir().unwrap();
        Consent {
            choice,
            account: None,
            ..Default::default()
        }
        .save(folder.path())
        .unwrap();
        std::fs::write(
            folder.path().join("account.ron"),
            r#"(hub: "http://127.0.0.1:1", username: "Ann", account: "a", session: "s3cret", device_key: "k", certificate: None)"#,
        )
        .unwrap();
        let log = folder.path().join("a.log");
        std::fs::write(&log, "reading s3cret\nlibfoo.so: cannot open").unwrap();
        let exit = Exit {
            success: false,
            code: Some(127),
            log,
            seconds: 0,
            run: uuid::Uuid::new_v4(),
        };
        (folder, exit)
    }

    #[test]
    fn a_game_that_cannot_start_is_told_at_the_next_start_when_the_hub_is_down() {
        let (folder, exit) = failed(Choice::On);
        send(&exit, Build::default(), folder.path());
        let spool = Spool::new(folder.path().join(FOLDER).join("spool"));
        let bytes = std::fs::read(spool.next().unwrap()).unwrap();
        let report: RunReport =
            serde_json::from_slice(&gunzip_limited(&bytes, 1 << 20).unwrap()).unwrap();
        assert_eq!(report.run, exit.run);
        assert_eq!(report.outcome, Outcome::NoStart);
        assert_eq!(report.exit_code, Some(127));
        assert_eq!(report.log, "reading <session>\nlibfoo.so: cannot open");
    }

    #[test]
    fn a_refusal_keeps_the_launcher_silent_too() {
        let (folder, exit) = failed(Choice::Off);
        send(&exit, Build::default(), folder.path());
        assert!(!folder.path().join(FOLDER).exists());
    }
}
