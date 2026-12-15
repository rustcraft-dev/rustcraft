//! What the machine's root side tells of its services: `services.json` in the update folder,
//! written each minute by `ops/systemd/rustcraft-actions.sh --snapshot`
//! (`rustcraft-services.timer`), and after each action it runs. The timers of the project
//! (`systemctl show`, the last line of their journal), when each site was built, and what the
//! Forge takes on the disk and what its collector did last. The hub reads it, never writes it:
//! the probe stays read only and sandboxed, and nothing of systemd is open to the hub.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// The file, in the update folder.
pub const SNAPSHOT_FILE: &str = "services.json";
/// A snapshot older than this is shown as stale: the timer that writes it stopped.
pub const STALE_AFTER: u64 = 5 * 60;

/// A timer of the project, as the snapshot tells it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Timer {
    pub id: String,
    #[serde(default)]
    pub unit: String,
    /// `active`, `paused`, `failed`, `inactive` or `missing`.
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub last_at: Option<u64>,
    /// `success` or `failure`.
    #[serde(default)]
    pub last_result: Option<String>,
    #[serde(default)]
    pub last_line: Option<String>,
    #[serde(default)]
    pub next_at: Option<u64>,
}

/// When a site was built, as the snapshot tells it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct SiteBuild {
    pub id: String,
    #[serde(default)]
    pub built_at: Option<u64>,
    #[serde(default)]
    pub commit: Option<String>,
}

/// The collector of the Forge.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct ForgeGc {
    #[serde(default)]
    pub last_run_at: Option<u64>,
    #[serde(default)]
    pub last_freed: Option<u64>,
    #[serde(default)]
    pub next_at: Option<u64>,
}

/// The Forge on the disk.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct ForgeDisk {
    #[serde(default)]
    pub bytes: Option<u64>,
    #[serde(default)]
    pub blobs: Option<u64>,
    #[serde(default)]
    pub disk_free: Option<u64>,
    #[serde(default)]
    pub gc: ForgeGc,
}

/// `services.json`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Snapshot {
    /// Unix seconds, when it was written.
    #[serde(default)]
    pub at: u64,
    #[serde(default)]
    pub timers: Vec<Timer>,
    #[serde(default)]
    pub sites: Vec<SiteBuild>,
    #[serde(default)]
    pub forge: ForgeDisk,
}

/// The snapshot of the update folder `dir`; none before the first one, or when it does not read.
pub fn read(dir: &Path) -> Option<Snapshot> {
    let bytes = std::fs::read(dir.join(SNAPSHOT_FILE)).ok()?;
    serde_json::from_slice(&bytes)
        .inspect_err(|error| tracing::warn!(%error, "services.json does not read"))
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_snapshot_reads_with_or_without_what_an_older_script_did_not_write() {
        let full: Snapshot = serde_json::from_value(serde_json::json!({
            "at": 10,
            "timers": [{"id": "backup", "unit": "rustcraft-backup.timer", "state": "active",
                        "last_at": 5, "last_result": "success", "last_line": "done", "next_at": 20}],
            "sites": [{"id": "site", "built_at": 3, "commit": "abcdef12"}],
            "forge": {"bytes": 100, "blobs": 2, "disk_free": 9,
                      "gc": {"last_run_at": 4, "last_freed": 0, "next_at": 30}},
            "later": "a field of a newer script"
        }))
        .unwrap();
        assert_eq!(full.timers[0].state, "active");
        assert_eq!(full.forge.gc.next_at, Some(30));
        let bare: Snapshot = serde_json::from_value(serde_json::json!({"at": 1})).unwrap();
        assert!(bare.timers.is_empty());
        assert_eq!(bare.forge, ForgeDisk::default());
    }
}
