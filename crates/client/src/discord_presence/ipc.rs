//! Discord's local socket (its "IPC"): a Unix socket in the runtime or temporary folder, or a
//! named pipe on Windows, `discord-ipc-0` to `discord-ipc-9`. Each message is a frame: its
//! opcode and its length, little-endian `u32`s, then its JSON. A handshake names the
//! application, then `SET_ACTIVITY` shows the status, or takes it away without an activity.
//! Nothing goes to the network.

use std::io::{self, Read, Write};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use super::worker::{Connector, Link};
use super::{Activity, APPLICATION_ID, DISCORD_BUTTON, SITE_BUTTON, SITE_URL, STATUS_INVITE};

const HANDSHAKE: u32 = 0;
const FRAME: u32 = 1;
const CLOSE: u32 = 2;
/// The longest answer read: Discord's are a few hundred bytes.
const MAX_ANSWER: usize = 64 * 1024;
/// How long Discord may take to answer before it is taken for gone.
const TIMEOUT: Duration = Duration::from_secs(5);

/// Reaches the Discord of this computer, through the first socket that answers.
pub(super) struct Ipc {
    /// When the game started, which the status counts its time from.
    since: u64,
}

impl Default for Ipc {
    fn default() -> Self {
        let since = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or_default();
        Self { since }
    }
}

pub(super) struct Pipe {
    stream: Box<dyn Stream>,
    since: u64,
    nonce: u64,
}

trait Stream: Read + Write + Send {}
impl<T: Read + Write + Send> Stream for T {}

impl Connector for Ipc {
    type Link = Pipe;

    fn connect(&mut self) -> Option<Pipe> {
        (0..10).find_map(|i| {
            let stream = open(i)?;
            let mut pipe = Pipe {
                stream,
                since: self.since,
                nonce: 0,
            };
            pipe.handshake().ok()?;
            bevy::log::info!("Discord reached: the status shows");
            Some(pipe)
        })
    }
}

impl Link for Pipe {
    fn set(&mut self, activity: Option<&Activity>) -> io::Result<()> {
        self.nonce += 1;
        let message = set_activity(activity, self.since, std::process::id(), self.nonce);
        self.send(FRAME, &message)?;
        let (op, answer) = self.receive()?;
        if op == CLOSE {
            return Err(io::ErrorKind::ConnectionAborted.into());
        }
        // refused (a field it does not take): said once, not sent again until it changes
        if answer.get("evt").and_then(Value::as_str) == Some("ERROR") {
            bevy::log::warn!("Discord refused the status: {}", answer["data"]);
        }
        Ok(())
    }
}

impl Pipe {
    fn handshake(&mut self) -> io::Result<()> {
        self.send(HANDSHAKE, &json!({ "v": 1, "client_id": APPLICATION_ID }))?;
        match self.receive()? {
            (FRAME, answer) if answer.get("evt").and_then(Value::as_str) == Some("READY") => Ok(()),
            _ => Err(io::ErrorKind::ConnectionRefused.into()),
        }
    }

    fn send(&mut self, op: u32, message: &Value) -> io::Result<()> {
        self.stream.write_all(&frame(op, message))?;
        self.stream.flush()
    }

    fn receive(&mut self) -> io::Result<(u32, Value)> {
        let mut header = [0; 8];
        self.stream.read_exact(&mut header)?;
        let op = u32::from_le_bytes(header[..4].try_into().unwrap());
        let length = u32::from_le_bytes(header[4..].try_into().unwrap()) as usize;
        if length > MAX_ANSWER {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let mut body = vec![0; length];
        self.stream.read_exact(&mut body)?;
        Ok((op, serde_json::from_slice(&body).unwrap_or(Value::Null)))
    }
}

/// A frame: the opcode, the length, then the JSON.
fn frame(op: u32, message: &Value) -> Vec<u8> {
    let body = message.to_string().into_bytes();
    let mut frame = Vec::with_capacity(8 + body.len());
    frame.extend_from_slice(&op.to_le_bytes());
    frame.extend_from_slice(&(body.len() as u32).to_le_bytes());
    frame.extend_from_slice(&body);
    frame
}

/// The command that shows `activity` for the game of process `pid`, started at `since` (in
/// seconds since 1970), or takes the status away. No image: the application has none.
fn set_activity(activity: Option<&Activity>, since: u64, pid: u32, nonce: u64) -> Value {
    let activity = activity.map(|activity| {
        let mut shown = json!({
            "details": activity.details,
            "timestamps": { "start": since },
            "buttons": [
                { "label": SITE_BUTTON, "url": SITE_URL },
                { "label": DISCORD_BUTTON, "url": STATUS_INVITE },
            ],
        });
        if let Some(state) = &activity.state {
            shown["state"] = json!(state);
        }
        shown
    });
    json!({
        "cmd": "SET_ACTIVITY",
        "args": { "pid": pid, "activity": activity },
        "nonce": nonce.to_string(),
    })
}

/// The socket `discord-ipc-<i>`, if Discord listens on it.
#[cfg(unix)]
fn open(i: u8) -> Option<Box<dyn Stream>> {
    use std::os::unix::net::UnixStream;
    use std::path::PathBuf;

    let name = format!("discord-ipc-{i}");
    let folders: Vec<PathBuf> = ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"]
        .iter()
        .filter_map(std::env::var_os)
        .map(PathBuf::from)
        .chain([PathBuf::from("/tmp")])
        .collect();
    // Discord as a Flatpak or a Snap puts its socket in a folder of its own
    let inside = ["", "app/com.discordapp.Discord", "snap.discord"];
    folders.iter().find_map(|folder| {
        inside.iter().find_map(|inside| {
            let stream = UnixStream::connect(folder.join(inside).join(&name)).ok()?;
            stream.set_read_timeout(Some(TIMEOUT)).ok()?;
            stream.set_write_timeout(Some(TIMEOUT)).ok()?;
            Some(Box::new(stream) as Box<dyn Stream>)
        })
    })
}

/// The named pipe `discord-ipc-<i>`, if Discord listens on it.
#[cfg(windows)]
fn open(i: u8) -> Option<Box<dyn Stream>> {
    let pipe = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(format!(r"\\.\pipe\discord-ipc-{i}"))
        .ok()?;
    Some(Box::new(pipe))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_says_its_opcode_and_the_length_of_its_json() {
        let message = json!({ "v": 1 });
        let frame = frame(HANDSHAKE, &message);
        assert_eq!(&frame[..4], &HANDSHAKE.to_le_bytes());
        let length = u32::from_le_bytes(frame[4..8].try_into().unwrap()) as usize;
        assert_eq!(length, frame.len() - 8);
        let back: Value = serde_json::from_slice(&frame[8..]).unwrap();
        assert_eq!(back, message);
    }

    #[test]
    fn the_status_has_its_two_buttons_and_asks_for_no_image() {
        let activity = Activity {
            details: "solo".into(),
            state: Some("Arena".into()),
        };
        let message = set_activity(Some(&activity), 1, 42, 1);
        let shown = &message["args"]["activity"];
        assert_eq!(shown["details"], "solo");
        assert_eq!(shown["state"], "Arena");
        let urls: Vec<&str> = shown["buttons"]
            .as_array()
            .unwrap()
            .iter()
            .map(|button| button["url"].as_str().unwrap())
            .collect();
        assert_eq!(urls, [SITE_URL, STATUS_INVITE]);
        // the application has no image to show: asking for one would fail
        assert!(shown.get("assets").is_none());
        assert_eq!(message["args"]["pid"], 42);
    }

    #[test]
    fn a_status_taken_away_sends_no_activity() {
        let message = set_activity(None, 1, 42, 2);
        assert!(message["args"]["activity"].is_null());
        assert_eq!(message["cmd"], "SET_ACTIVITY");
    }
}
