//! The servers of the network: which protocol each speaks, from its hub's public `GET /v1/status`
//! (no session needed). The launcher runs the build of that protocol.
//!
//! One hub per channel: a stable and the older versions play on the official server, a nightly on
//! the test server, which follows main. The account is the official hub's on both: the test hub
//! takes its sessions.

use serde::Deserialize;

use crate::{index::Protocol, net};

/// The official hub, whatever the build says (`RUSTCRAFT_DEFAULT_HUB` makes the nightly game's
/// default the test server, not the launcher's).
pub const HUB_URL: &str = rustcraft_protocol::OFFICIAL_HUB;
/// The hub of the test server, where the nightly plays.
pub const TEST_HUB_URL: &str = "https://test.rustcraft.dev";
/// Reads the status of another hub, for every channel: a test, or a hub of one's own.
pub const HUB_VARIABLE: &str = "RUSTCRAFT_LAUNCHER_HUB";

/// The server an installation plays on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Server {
    /// The official server: the stable and the older versions.
    Official,
    /// The test server, on main: the nightly. Its worlds may be wiped at any time.
    Test,
}

impl Server {
    pub const ALL: [Server; 2] = [Server::Official, Server::Test];

    /// The base URL of its hub, without its trailing `/`: [`HUB_VARIABLE`] when it is set.
    pub fn hub(self) -> String {
        self.hub_with(std::env::var(HUB_VARIABLE).ok().as_deref())
    }

    fn hub_with(self, variable: Option<&str>) -> String {
        let hub = match (variable.filter(|v| !v.trim().is_empty()), self) {
            (Some(hub), _) => hub,
            (None, Server::Official) => HUB_URL,
            (None, Server::Test) => TEST_HUB_URL,
        };
        hub.trim_end_matches('/').to_string()
    }
}

/// Whether `url` is the official hub or the test one: the two take the same sessions, so an
/// account signed in on one is asked on the other as it is.
pub fn is_network_hub(url: &str) -> bool {
    let url = url.trim_end_matches('/');
    url == HUB_URL || url == TEST_HUB_URL
}

/// What the launcher reads of the status: the version the server speaks, and how busy the
/// network is for the pill of the Play tab. The rest (the season) is the site's.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Official {
    /// Missing from a hub older than the launcher: the version is then unknown.
    #[serde(default)]
    pub version: Option<Version>,
    #[serde(default)]
    pub network: Option<Network>,
}

/// The players online and the games under way on the official network.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Network {
    #[serde(default)]
    pub players: u32,
    #[serde(default)]
    pub games: u32,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Version {
    pub protocol: Protocol,
}

impl Official {
    pub fn parse(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }
    pub fn protocol_hash(&self) -> Option<u64> {
        self.version.as_ref()?.protocol.hash_value()
    }
}

pub fn fetch(server: Server) -> Result<Official, net::Error> {
    Ok(Official::parse(&net::get_text(&format!(
        "{}/v1/status",
        server.hub()
    ))?)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nightly_plays_on_the_test_server_and_the_stable_on_the_official_one() {
        let config = crate::config::Config::default();
        let shortcut = |track: crate::config::Track| {
            config
                .installations
                .iter()
                .find(|i| i.track == track)
                .unwrap()
                .server()
        };
        assert_eq!(shortcut(crate::config::Track::Nightly), Server::Test);
        assert_eq!(shortcut(crate::config::Track::Stable), Server::Official);
        assert_ne!(Server::Test.hub_with(None), Server::Official.hub_with(None));
        assert!(Server::ALL
            .iter()
            .all(|s| is_network_hub(&s.hub_with(None))));
    }

    #[test]
    fn the_variable_of_the_hub_wins_for_every_channel() {
        for server in Server::ALL {
            assert_eq!(
                server.hub_with(Some("http://127.0.0.1:8080/")),
                "http://127.0.0.1:8080"
            );
        }
    }

    #[test]
    fn the_status_of_an_older_hub_has_no_version() {
        let old = Official::parse(
            r#"{"network":{"lobby":"asleep","players":0,"games":0},"season":{"number":1}}"#,
        )
        .unwrap();
        assert_eq!(old.protocol_hash(), None);
    }

    #[test]
    fn the_status_gives_the_protocol_the_server_speaks() {
        let new = Official::parse(
            r#"{"network":{"lobby":"open","players":4,"games":1},
                "version":{"commit":"ba8bab002","protocol":{"id":166,"hash":"0x1b9bec6e9ab5d655"}}}"#,
        )
        .unwrap();
        assert_eq!(new.protocol_hash(), Some(0x1b9bec6e9ab5d655));
        let network = new.network.expect("the network of the status");
        assert!(network.players > network.games);
    }
}
