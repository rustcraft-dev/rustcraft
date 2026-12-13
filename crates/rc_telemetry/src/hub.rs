//! The calls to the hub: registering the installation, sending a file of the spool, and erasing
//! what was sent.

use std::path::Path;

use rustcraft_protocol::telemetry::{Registered, TELEMETRY_HEADER};
use serde::{Deserialize, Serialize};
use web_time::Duration;

use crate::spool::{Item, Spool};

/// What the game keeps of its installation on the hub, in the telemetry folder.
pub const INSTALLATION_FILE: &str = "installation.ron";
/// The last batch the hub took, in clear, for the curious player.
pub const LAST_BATCH_FILE: &str = "last-batch.json";
/// How long the hub may take to be reached, then to answer.
const CONNECT: Duration = Duration::from_secs(10);
/// How long a file may take to go: a report of several MB on a slow line.
const SEND: Duration = Duration::from_secs(180);

/// What to do with a file after the hub's answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Taken: the file goes.
    Accepted,
    /// Refused for what it is: sending it again would not help, the file goes.
    Drop,
    /// Not taken this time (the hub is down, failing, or older than this kind of file): the file
    /// stays, and the next try waits longer.
    Retry,
    /// Too many lately: the file stays, and the next try waits as the hub says.
    RateLimited,
    /// The hub does not know the installation's key: register again.
    Unauthorized,
}

/// The verdict of the hub's `status`, none when it did not answer.
pub fn verdict(status: Option<u16>) -> Verdict {
    match status {
        Some(200..=299) => Verdict::Accepted,
        Some(400 | 413 | 415 | 422) => Verdict::Drop,
        Some(401 | 403) => Verdict::Unauthorized,
        Some(429) => Verdict::RateLimited,
        _ => Verdict::Retry,
    }
}

/// The installation on the hub, as `installation.ron` keeps it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Installation {
    /// The hub it is registered on: another hub registers anew.
    pub hub: String,
    pub id: uuid::Uuid,
    pub key: String,
}

impl Installation {
    fn header(&self) -> String {
        format!("{}:{}", self.id, self.key)
    }

    pub fn load(folder: &Path, hub: &str) -> Option<Self> {
        let text = std::fs::read_to_string(folder.join(INSTALLATION_FILE)).ok()?;
        ron::from_str::<Self>(&text)
            .ok()
            .filter(|i| rustcraft_protocol::hub_base(&i.hub) == rustcraft_protocol::hub_base(hub))
    }

    pub fn save(&self, folder: &Path) -> std::io::Result<()> {
        let text = ron::ser::to_string(self).map_err(std::io::Error::other)?;
        crate::write_atomically(&folder.join(INSTALLATION_FILE), text.as_bytes())
    }

    /// Forgets the installation kept in `folder`: the next file registers a new one.
    pub fn forget(folder: &Path) {
        let _ = std::fs::remove_file(folder.join(INSTALLATION_FILE));
    }
}

/// The hub and how the player is known there.
#[derive(Clone, Debug, PartialEq)]
pub struct HubLink {
    pub url: String,
    /// The game session of the account logged in to this hub, which links the data to it.
    pub bearer: Option<String>,
}

impl HubLink {
    /// The hub at `url`, with the account of `game_folder` when it is logged in there.
    pub fn of(url: &str, game_folder: &Path) -> Self {
        let bearer = crate::consent::AccountKey::load(game_folder)
            .filter(|account| {
                rustcraft_protocol::hub_base(&account.hub) == rustcraft_protocol::hub_base(url)
            })
            .map(|account| account.session);
        Self {
            url: url.into(),
            bearer,
        }
    }
}

pub fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_connect(Some(CONNECT))
        .timeout_global(Some(SEND))
        .http_status_as_error(false)
        .build()
        .into()
}

fn url(hub: &str, path: &str) -> String {
    format!("{}{path}", rustcraft_protocol::hub_base(hub))
}

/// Registers a new installation on `hub`, kept in `folder`.
pub fn register(agent: &ureq::Agent, folder: &Path, hub: &str) -> Result<Installation, String> {
    let mut response = agent
        .post(url(hub, "/v1/telemetry/installations"))
        .send_empty()
        .map_err(|e| e.to_string())?;
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        return Err(format!("the hub answered {status}"));
    }
    let registered: Registered = response.body_mut().read_json().map_err(|e| e.to_string())?;
    let installation = Installation {
        hub: hub.to_string(),
        id: registered.id,
        key: registered.key,
    };
    installation.save(folder).map_err(|e| e.to_string())?;
    Ok(installation)
}

/// What a request got: the status and the `Retry-After` the hub gave, or none for no answer.
pub struct Answer {
    pub status: Option<u16>,
    pub retry_after: Option<Duration>,
}

/// Sends `bytes`, the gzip JSON of `item`.
pub fn post(
    agent: &ureq::Agent,
    link: &HubLink,
    installation: &Installation,
    item: &Item,
    bytes: &[u8],
) -> Answer {
    let path = match item {
        Item::Run => "/v1/telemetry/runs".to_string(),
        Item::Batch => "/v1/telemetry/batches".to_string(),
        Item::Snapshot { session, t, reason } => {
            format!("/v1/telemetry/snapshots?session={session}&t={t}&reason={reason}")
        }
    };
    let mut request = agent
        .post(url(&link.url, &path))
        .header(TELEMETRY_HEADER, installation.header())
        .header("Content-Encoding", "gzip")
        .header("Content-Type", "application/json");
    if let Some(bearer) = &link.bearer {
        request = request.header("Authorization", format!("Bearer {bearer}"));
    }
    match request.send(bytes) {
        Ok(response) => Answer {
            status: Some(response.status().as_u16()),
            retry_after: response
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.trim().parse::<u64>().ok())
                .map(Duration::from_secs),
        },
        Err(_) => Answer {
            status: None,
            retry_after: None,
        },
    }
}

/// Sends `bytes` now, registering the installation of `folder` when it has none or the hub forgot
/// it: for a process that has no loop of its own (the watcher, the launcher).
pub fn send_now(folder: &Path, link: &HubLink, item: &Item, bytes: &[u8]) -> Verdict {
    let agent = agent();
    for _ in 0..2 {
        let installation = match Installation::load(folder, &link.url) {
            Some(installation) => installation,
            None => match register(&agent, folder, &link.url) {
                Ok(installation) => installation,
                Err(_) => return Verdict::Retry,
            },
        };
        match verdict(post(&agent, link, &installation, item, bytes).status) {
            Verdict::Unauthorized => Installation::forget(folder),
            verdict => return verdict,
        }
    }
    Verdict::Unauthorized
}

/// Erases on `hub` everything this installation sent, then the spool, the installation and the
/// last batch kept in `folder`. When the hub cannot be reached, nothing is removed: the key is
/// what erases.
pub fn erase(folder: &Path, hub: &str) -> Result<(), String> {
    if let Some(installation) = Installation::load(folder, hub) {
        let response = agent()
            .delete(url(
                hub,
                &format!("/v1/telemetry/installations/{}", installation.id),
            ))
            .header(TELEMETRY_HEADER, installation.header())
            .call()
            .map_err(|e| e.to_string())?;
        match response.status().as_u16() {
            // 401, 404: the hub no longer knows it
            200..=299 | 401 | 404 => {}
            status => return Err(format!("the hub answered {status}")),
        }
    }
    Spool::new(folder.join("spool")).clear();
    for file in [INSTALLATION_FILE, LAST_BATCH_FILE] {
        let _ = std::fs::remove_file(folder.join(file));
    }
    Ok(())
}
