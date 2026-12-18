//! The client's lines of the black box of `/claude` (`crates/server/src/agent/blackbox/`, read
//! by `just claude-run`): what the server cannot see of a body Claude pilots, written to
//! `client.jsonl` of the session the server opened, with the schema of its lines (`t_ms`,
//! `req` when a request runs, `src: "client"`, `ev`, then the fields):
//!
//! - `frames`, once a second while Claude holds the hand: what came of its frames
//!   (`pilot::FrameCounts`: received, played, replayed, stale, lost);
//! - `position_corrected`, once a second of a pilot when the server corrected the predicted position
//!   (`player::update`, "Player position mismatch"): how many times, the largest gap and the
//!   last, in blocks;
//! - `hand`, when Claude takes the local player's hand or stops holding it, and by whom.
//!
//! Only in a world of the player's own, whose server writes in the same game folder: the session
//! is the newest of `agent/sessions/` that is not closed, and the request the newest of it that
//! still runs. TODO: on a server of someone else nothing is written; the lines would go to the
//! server, as a message of the client.
//!
//! Nothing is written on a page, which keeps no folder.

use std::sync::Mutex;

use bevy::prelude::*;

/// The corrections of the predicted position since the last line.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Corrections {
    pub count: u32,
    /// The largest gap between the prediction and the server, in blocks.
    pub max: f32,
    /// The last gap.
    pub last: f32,
}

static CORRECTIONS: Mutex<Corrections> = Mutex::new(Corrections {
    count: 0,
    max: 0.0,
    last: 0.0,
});

/// Notes that the server corrected the predicted position by `gap` blocks.
pub fn note_correction(gap: f32) {
    if let Ok(mut corrections) = CORRECTIONS.lock() {
        corrections.count += 1;
        corrections.max = corrections.max.max(gap);
        corrections.last = gap;
    }
}

/// The corrections noted since the last call.
pub fn take_corrections() -> Corrections {
    CORRECTIONS
        .lock()
        .map(|mut corrections| std::mem::take(&mut *corrections))
        .unwrap_or_default()
}

pub(super) fn plugin(app: &mut App) {
    #[cfg(not(target_arch = "wasm32"))]
    files::plugin(app);
    #[cfg(target_arch = "wasm32")]
    let _ = app;
}

#[cfg(not(target_arch = "wasm32"))]
mod files {
    use std::fs::{File, OpenOptions};
    use std::io::Write;
    use std::path::{Path, PathBuf};

    use bevy::prelude::*;
    use serde_json::{json, Map, Value};
    use shared::GameFolderPaths;

    use super::super::pilot::ClaudePilot;
    use crate::network::session::SessionOrigin;
    use crate::state::GameState;

    /// The folder of the sessions in the game folder (`server::agent::blackbox`).
    const SESSIONS: &str = "agent/sessions";
    /// The file of the client's lines, in the folder of the session.
    pub const FILE: &str = "client.jsonl";

    /// The session written to.
    struct Open {
        dir: PathBuf,
        started_unix_ms: i64,
        file: File,
    }

    /// The client's black box: the session found, and when the lines of the second go.
    #[derive(Resource, Default)]
    struct ClientBlackBox {
        open: Option<Open>,
        /// Seconds since the last lines of the second.
        since: f32,
        /// Whether Claude held the hand at the last frame.
        held: bool,
    }

    pub(super) fn plugin(app: &mut App) {
        app.init_resource::<ClientBlackBox>()
            .add_systems(Update, record.run_if(in_state(GameState::Game)))
            .add_systems(
                OnExit(GameState::Game),
                |mut blackbox: ResMut<ClientBlackBox>| {
                    *blackbox = ClientBlackBox::default();
                },
            );
    }

    /// The newest session of `game_folder` that is not closed, and when it started.
    pub fn open_session(game_folder: &Path) -> Option<(PathBuf, i64)> {
        let mut dirs: Vec<PathBuf> = std::fs::read_dir(game_folder.join(SESSIONS))
            .ok()?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.is_dir())
            .collect();
        // by name, which starts with the date
        dirs.sort();
        dirs.into_iter().rev().find_map(|dir| {
            let head = read_json(&dir.join("session.json"))?;
            if head.get("ended_at").is_some_and(|at| !at.is_null()) {
                return None;
            }
            let started = head.get("started_unix_ms")?.as_i64()?;
            Some((dir, started))
        })
    }

    /// The newest request of the session `dir` that still runs.
    pub fn running_request(dir: &Path) -> Option<u64> {
        let mut requests: Vec<PathBuf> = std::fs::read_dir(dir.join("requests"))
            .ok()?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .collect();
        requests.sort();
        requests.into_iter().rev().take(8).find_map(|request| {
            let record = read_json(&request.join("request.json"))?;
            (record.get("outcome")?.as_str()? == "running")
                .then(|| record.get("req")?.as_u64())
                .flatten()
        })
    }

    fn read_json(path: &Path) -> Option<Value> {
        serde_json::from_slice(&std::fs::read(path).ok()?).ok()
    }

    /// The line `ev` with `fields`, at `now_ms` in the session started at `started_unix_ms`.
    pub fn line(
        started_unix_ms: i64,
        now_ms: i64,
        req: Option<u64>,
        ev: &str,
        fields: Value,
    ) -> Value {
        let mut line = Map::new();
        line.insert("t_ms".into(), json!((now_ms - started_unix_ms).max(0)));
        if let Some(req) = req {
            line.insert("req".into(), json!(req));
        }
        line.insert("src".into(), json!("client"));
        line.insert("ev".into(), json!(ev));
        if let Value::Object(fields) = fields {
            for (key, value) in fields {
                line.entry(key).or_insert(value);
            }
        }
        Value::Object(line)
    }

    impl ClientBlackBox {
        /// The session to write to, found again when it closed or there was none.
        fn session(&mut self, game_folder: &Path) -> Option<&mut Open> {
            let closed = self.open.as_ref().is_some_and(|open| {
                read_json(&open.dir.join("session.json"))
                    .is_none_or(|head| head.get("ended_at").is_some_and(|at| !at.is_null()))
            });
            if closed {
                self.open = None;
            }
            if self.open.is_none() {
                let (dir, started_unix_ms) = open_session(game_folder)?;
                let file = OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(dir.join(FILE))
                    .ok()?;
                self.open = Some(Open {
                    dir,
                    started_unix_ms,
                    file,
                });
            }
            self.open.as_mut()
        }

        fn write(&mut self, game_folder: &Path, ev: &str, fields: Value) {
            let Some(open) = self.session(game_folder) else {
                return;
            };
            let req = running_request(&open.dir);
            let line = self::line(
                open.started_unix_ms,
                rc_telemetry::now_ms(),
                req,
                ev,
                fields,
            );
            if writeln!(open.file, "{line}").is_err() {
                self.open = None;
            }
        }
    }

    fn record(
        mut blackbox: ResMut<ClientBlackBox>,
        mut pilot: ResMut<ClaudePilot>,
        paths: Option<Res<GameFolderPaths>>,
        origin: Option<Res<SessionOrigin>>,
        time: Res<Time>,
    ) {
        let Some(paths) = paths else {
            return;
        };
        // a server of someone else writes in its own folder (see the module's TODO)
        if !origin.as_deref().is_none_or(SessionOrigin::is_world) {
            pilot.take_counts();
            super::take_corrections();
            return;
        }
        let folder = &paths.game_folder_path;
        if pilot.holds() != blackbox.held {
            blackbox.held = pilot.holds();
            let by = match (pilot.holds(), pilot.taken_back()) {
                (false, true) => "player",
                _ => "claude",
            };
            blackbox.write(folder, "hand", json!({ "held": pilot.holds(), "by": by }));
        }
        blackbox.since += time.delta_secs();
        if blackbox.since < 1.0 {
            return;
        }
        blackbox.since = 0.0;
        let counts = pilot.take_counts();
        if !counts.is_empty() {
            let fields = json!({
                "received": counts.received,
                "played": counts.played,
                "replayed": counts.replayed,
                "stale": counts.stale,
                "lost": counts.lost,
            });
            blackbox.write(folder, "frames", fields);
        }
        // the corrections of a body the player moves are none of the black box's
        let corrections = super::take_corrections();
        let piloted = pilot.holds() || !counts.is_empty();
        if piloted && corrections.count > 0 {
            let round = |gap: f32| (gap * 1000.0).round() / 1000.0;
            let fields = json!({
                "count": corrections.count,
                "max": round(corrections.max),
                "last": round(corrections.last),
            });
            blackbox.write(folder, "position_corrected", fields);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn session(root: &Path, name: &str, ended: bool, started: i64) -> PathBuf {
            let dir = root.join(SESSIONS).join(name);
            std::fs::create_dir_all(&dir).unwrap();
            let mut head = json!({ "format": 1, "started_unix_ms": started });
            if ended {
                head["ended_at"] = json!("2026-12-18 01:00 UTC");
            }
            std::fs::write(dir.join("session.json"), head.to_string()).unwrap();
            dir
        }

        #[test]
        fn the_client_writes_to_the_newest_session_still_open_and_the_request_running() {
            let folder = tempfile::tempdir().unwrap();
            assert!(open_session(folder.path()).is_none(), "no session yet");
            session(folder.path(), "2026-12-18-00-10-a", false, 10);
            let newest_open = session(folder.path(), "2026-12-18-00-20-a", false, 20);
            session(folder.path(), "2026-12-18-00-30-a", true, 30);
            assert_eq!(open_session(folder.path()), Some((newest_open.clone(), 20)));

            assert_eq!(running_request(&newest_open), None);
            for (n, outcome) in [(1, "done"), (2, "running"), (3, "done")] {
                let dir = newest_open.join(format!("requests/{n:04}"));
                std::fs::create_dir_all(&dir).unwrap();
                let record = json!({ "req": n, "outcome": outcome });
                std::fs::write(dir.join("request.json"), record.to_string()).unwrap();
            }
            assert_eq!(running_request(&newest_open), Some(2));
        }

        #[test]
        fn a_line_has_the_common_schema_of_the_black_box() {
            let line = line(
                1000,
                3500,
                Some(4),
                "frames",
                json!({ "received": 20, "src": "x" }),
            );
            assert_eq!(line["t_ms"], 2500);
            assert_eq!(line["req"], 4);
            assert_eq!(
                line["src"], "client",
                "a field never replaces the common ones"
            );
            assert_eq!(line["ev"], "frames");
            assert_eq!(line["received"], 20);
            let outside = super::line(1000, 3500, None, "hand", json!({}));
            assert!(outside.get("req").is_none());
        }
    }
}
