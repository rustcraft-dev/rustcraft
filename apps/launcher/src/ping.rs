//! Tells the hub, once, that this launcher was installed or updated: `POST /v1/reach/launch`
//! with the kind (`first` or `update`), the launcher's version and its platform, nothing else (no
//! id, no account). The hub counts them per day for the admin's Reach page. It is sent in the
//! background at start and never shows anything: a launcher without a network just sends it at
//! a later start. The version last told is kept in the launcher's folder so that it goes once.

use std::path::{Path, PathBuf};

use crate::{
    account::{self, Request, Transport},
    paths::{self, Layout},
    selfupdate,
};

/// The file, in the launcher's folder, that holds the version last told to the hub, or
/// [`FIRST_PENDING`] while the first launch has not reached it.
const ANNOUNCED_FILE: &str = "announced-version";

/// What the file holds after a first launch the hub did not get: a version never reads so.
const FIRST_PENDING: &str = "first";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    First,
    Update,
}

impl Kind {
    fn word(self) -> &'static str {
        match self {
            Kind::First => "first",
            Kind::Update => "update",
        }
    }
}

/// What to tell the hub, if anything, given the version last told (`announced`), whether the
/// launcher had run here before (`ran_before`: its settings exist) and this one's `version`.
/// A developer's build tells nothing. A launcher that ran before the ping existed has no
/// announced version: its first announce is an update, not an install. A first launch the hub
/// did not get stays a first launch.
pub fn decide(announced: Option<&str>, ran_before: bool, version: &str) -> Option<Kind> {
    if selfupdate::is_dev(version) {
        return None;
    }
    match announced.map(str::trim) {
        Some(FIRST_PENDING) => Some(Kind::First),
        Some(told) if told == version => None,
        Some(_) => Some(Kind::Update),
        None if ran_before => Some(Kind::Update),
        None => Some(Kind::First),
    }
}

/// The body of the request: the kind, the version, the platform.
fn body(kind: Kind, version: &str, platform: &str) -> String {
    serde_json::json!({ "kind": kind.word(), "version": version, "platform": platform }).to_string()
}

/// Whether the hub's answer settles it: told (2xx) or refused for good (4xx but 404 and 429). A
/// 404 (a hub older than the route, such as the official one until the stable that brings it),
/// a 429, a 5xx or no answer leave it to a later start.
fn settled(status: u16) -> bool {
    (200..300).contains(&status) || ((400..500).contains(&status) && !matches!(status, 404 | 429))
}

fn announced_file(layout: &Layout) -> PathBuf {
    layout.home.join(ANNOUNCED_FILE)
}

/// Sends what [`decide`] says through `transport`, and keeps the version as told when the hub
/// settled it. Whether anything was sent.
fn announce_with(
    transport: &impl Transport,
    hub: &str,
    home: &Path,
    ran_before: bool,
    version: &str,
    platform: &str,
) -> bool {
    let layout = Layout::new(home);
    let file = announced_file(&layout);
    let announced = std::fs::read_to_string(&file).ok();
    let Some(kind) = decide(announced.as_deref(), ran_before, version) else {
        return false;
    };
    let request = Request {
        method: "POST",
        path: "/v1/reach/launch".into(),
        session: None,
        body: Some(body(kind, version, platform)),
    };
    let told = transport
        .send(hub, &request)
        .is_ok_and(|response| settled(response.status));
    let keep = if told {
        Some(version)
    } else {
        (kind == Kind::First).then_some(FIRST_PENDING)
    };
    if let Some(keep) = keep {
        let _ = std::fs::create_dir_all(&layout.home);
        let _ = std::fs::write(&file, keep);
    }
    true
}

/// The platform the launcher tells: its AppImage's key when it runs from one, else the key of its
/// system (the keys of the Forge's index).
fn platform() -> &'static str {
    if paths::appimage().is_some() {
        paths::APPIMAGE_PLATFORM
    } else {
        paths::platform_key()
    }
}

/// At start, before the launcher writes its settings: tells the hub in a thread of its own, and
/// returns at once.
pub fn spawn(layout: &Layout) {
    let home = layout.home.clone();
    let ran_before = layout.config().exists();
    std::thread::spawn(move || {
        announce_with(
            &account::Http,
            &account::hub_url(),
            &home,
            ran_before,
            selfupdate::VERSION,
            platform(),
        );
    });
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;
    use crate::account::Response;

    #[test]
    fn a_new_install_is_told_as_first_and_a_launcher_that_ran_before_as_an_update() {
        assert_eq!(decide(None, false, "0.9"), Some(Kind::First));
        assert_eq!(decide(None, true, "0.9"), Some(Kind::Update));
    }

    #[test]
    fn the_same_version_is_told_once_and_a_new_one_again() {
        assert_eq!(decide(Some("0.9"), true, "0.9"), None);
        assert_eq!(decide(Some("0.9\n"), true, "0.9"), None);
        assert_eq!(decide(Some("0.8"), true, "0.9"), Some(Kind::Update));
    }

    #[test]
    fn a_build_of_a_developer_tells_nothing() {
        assert_eq!(decide(None, false, "0.2-dev"), None);
    }

    /// A hub that answers `status` to everything and keeps the bodies it got.
    struct Hub {
        status: Option<u16>,
        got: Mutex<Vec<String>>,
    }

    impl Transport for Hub {
        fn send(&self, _hub: &str, request: &Request) -> Result<Response, String> {
            assert_eq!(request.path, "/v1/reach/launch");
            assert!(request.session.is_none(), "the ping carries no account");
            self.got
                .lock()
                .unwrap()
                .push(request.body.clone().unwrap_or_default());
            match self.status {
                Some(status) => Ok(Response {
                    status,
                    body: String::new(),
                }),
                None => Err("no connection".into()),
            }
        }
    }

    fn hub(status: Option<u16>) -> Hub {
        Hub {
            status,
            got: Mutex::new(Vec::new()),
        }
    }

    #[test]
    fn a_launch_told_to_the_hub_is_not_told_again_and_carries_no_id() {
        let home = tempfile::tempdir().unwrap();
        let ok = hub(Some(204));
        assert!(announce_with(
            &ok,
            "http://hub",
            home.path(),
            false,
            "0.9",
            "linux-x86_64"
        ));
        assert!(!announce_with(
            &ok,
            "http://hub",
            home.path(),
            true,
            "0.9",
            "linux-x86_64"
        ));
        let got = ok.got.lock().unwrap();
        assert_eq!(got.len(), 1);
        let sent: serde_json::Value = serde_json::from_str(&got[0]).unwrap();
        assert_eq!(sent["kind"], "first");
        let mut keys: Vec<_> = sent.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        assert_eq!(keys, ["kind", "platform", "version"]);
    }

    #[test]
    fn a_first_launch_the_hub_did_not_get_is_told_as_first_at_the_next_start() {
        let home = tempfile::tempdir().unwrap();
        // the first start had no answer; the later ones find the settings written by then
        let mut ran_before = false;
        for failing in [hub(None), hub(Some(503)), hub(Some(429)), hub(Some(404))] {
            assert!(announce_with(
                &failing,
                "http://hub",
                home.path(),
                ran_before,
                "0.9",
                "linux-x86_64"
            ));
            ran_before = true;
        }
        let ok = hub(Some(204));
        assert!(announce_with(
            &ok,
            "http://hub",
            home.path(),
            true,
            "0.9",
            "linux-x86_64"
        ));
        let sent: serde_json::Value = serde_json::from_str(&ok.got.lock().unwrap()[0]).unwrap();
        assert_eq!(sent["kind"], "first");
        assert!(!announce_with(
            &ok,
            "http://hub",
            home.path(),
            true,
            "0.9",
            "linux-x86_64"
        ));
    }

    #[test]
    fn an_update_after_a_told_launch_is_told_as_an_update() {
        let home = tempfile::tempdir().unwrap();
        let ok = hub(Some(204));
        announce_with(&ok, "http://hub", home.path(), false, "0.8", "linux-x86_64");
        assert!(announce_with(
            &ok,
            "http://hub",
            home.path(),
            true,
            "0.9",
            "linux-x86_64"
        ));
        let got = ok.got.lock().unwrap();
        let sent: serde_json::Value = serde_json::from_str(&got[1]).unwrap();
        assert_eq!(sent["kind"], "update");
        assert_eq!(sent["version"], "0.9");
    }
}
