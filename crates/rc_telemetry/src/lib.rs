//! Telemetry without the game: what the game, its watcher (`watcher`), a server of the hub and the
//! launcher share. See `docs/reference/architecture/telemetry.md`.

#[cfg(not(target_arch = "wasm32"))]
pub mod claude;
pub mod consent;
pub mod hub;
#[cfg(not(target_arch = "wasm32"))]
pub mod native;
#[cfg(not(target_arch = "wasm32"))]
mod notice;
#[cfg(not(target_arch = "wasm32"))]
pub mod run;
pub mod scrub;
pub mod spool;
#[cfg(not(target_arch = "wasm32"))]
pub mod watcher;

use std::io::{self, Write};
use std::path::Path;

/// The folder of telemetry, in the game folder: the spool, the runs, the installation.
pub const FOLDER: &str = "telemetry";

/// Writes `data` to `path` through `<path>.tmp`, readable by its owner only on Unix.
pub fn write_atomically(path: &Path, data: &[u8]) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let _ = std::fs::remove_file(&tmp);
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&tmp)?;
    file.write_all(data)?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&tmp, path)
}

/// Now, in milliseconds since the Unix epoch.
pub fn now_ms() -> i64 {
    web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

/// The cargo profile of the binary run: `target/<profile>/<binary>` (release, dist, play, debug,
/// bench), or `unknown` (a release in its archive or its Docker image).
pub fn cargo_profile() -> String {
    let exe = std::env::current_exe().ok();
    // a test binary is in `target/<profile>/deps`
    let dir = exe
        .as_ref()
        .and_then(|exe| exe.parent())
        .map(|dir| match dir.file_name() {
            Some(name) if name == "deps" => dir.parent().unwrap_or(dir),
            _ => dir,
        });
    dir.and_then(|dir| dir.file_name())
        .map(|dir| dir.to_string_lossy().into_owned())
        .filter(|dir| ["debug", "release", "dist", "play", "bench"].contains(&dir.as_str()))
        .unwrap_or_else(|| "unknown".into())
}
