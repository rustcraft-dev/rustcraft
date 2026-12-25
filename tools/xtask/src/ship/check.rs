//! `ship check-release`: whether a stable version may be released, as `release.yml` asks before it
//! commits, tags or builds anything. Refused: a version the Forge holds already, a nightly the
//! Forge does not hold or withdrew, and a patch (`x.y.z`, `z` > 0) whose protocol is not the one
//! of the stable `x.y` it corrects, which players of `x.y` could no longer join.

use std::path::Path;

use super::{
    channel::fetch_signed,
    manifest::{Channel, Protocol, Release, CHANNELS},
    stage::protocol_at,
};
use crate::{game_version::Version, release::short};

/// What the Forge holds of a release to come.
#[derive(Debug, Default)]
pub struct Facts {
    /// The release of the version asked, when the Forge holds one already.
    pub existing: Option<Release>,
    /// Every channel of the Forge.
    pub channels: Vec<Channel>,
    /// The nightly the release is made from, when one is named: its version, and its release
    /// when the Forge holds it.
    pub nightly: Option<(String, Option<Release>)>,
    /// For a patch, the release of the stable it corrects (`x.y.0`), when the Forge holds it.
    pub corrected: Option<Release>,
    /// The protocol of the build when no nightly is named: the checkout's.
    pub protocol_here: Option<Protocol>,
}

/// What the release is made from, once allowed.
#[derive(Debug, PartialEq, Eq)]
pub struct Allowed {
    /// The commit of the nightly, when one was named.
    pub commit: Option<String>,
    pub protocol: Option<Protocol>,
}

fn protocol_text(protocol: &Option<Protocol>) -> String {
    match protocol {
        Some(p) => format!("{} (0x{:016x})", p.id, p.hash),
        None => "unknown".into(),
    }
}

/// The verdict on releasing `version` from what the Forge holds.
pub fn check(version: Version, facts: &Facts) -> Result<Allowed, String> {
    let full = version.to_string();
    if facts.existing.is_some()
        || facts.channels.iter().any(|channel| {
            channel.releases.iter().any(|entry| entry.version == full)
                || channel.withdrawn.contains(&full)
        })
    {
        return Err(format!(
            "v{} is on the Forge already: take the next number",
            short(version)
        ));
    }
    let (commit, protocol) = match &facts.nightly {
        None => (None, facts.protocol_here.clone()),
        Some((name, None)) => {
            return Err(format!(
                "the nightly {name} is not on the Forge (never published, or removed by the \
                 collector)"
            ))
        }
        Some((name, Some(release))) => {
            if &release.version != name {
                return Err(format!(
                    "releases/{name}.json says it is {}",
                    release.version
                ));
            }
            if release.channel != "nightly" {
                return Err(format!(
                    "{name} is a release of the channel {}, not a nightly",
                    release.channel
                ));
            }
            if let Some(channel) = facts
                .channels
                .iter()
                .find(|channel| channel.withdrawn.contains(name))
            {
                return Err(format!(
                    "the nightly {name} was withdrawn from the channel {}: restore it first, or \
                     take another",
                    channel.channel
                ));
            }
            (Some(release.commit.clone()), release.protocol.clone())
        }
    };
    if version.patch > 0 {
        let base = short(corrected_by(version));
        let Some(corrected) = &facts.corrected else {
            return Err(format!(
                "v{} corrects v{}, which is not on the Forge: its protocol cannot be compared",
                short(version),
                base
            ));
        };
        if protocol.is_none() || protocol != corrected.protocol {
            return Err(format!(
                "v{} speaks the protocol {}, v{} the protocol {}: a patch keeps the protocol of \
                 the version it corrects; release v{}.{} instead",
                short(version),
                protocol_text(&protocol),
                base,
                protocol_text(&corrected.protocol),
                version.major,
                version.minor + 1
            ));
        }
    }
    Ok(Allowed { commit, protocol })
}

/// The stable `x.y` the patch `x.y.z` corrects.
fn corrected_by(patch: Version) -> Version {
    Version { patch: 0, ..patch }
}

fn release_at(url: &str, public: &str, version: &str) -> Result<Option<Release>, String> {
    let path = Release::path(version);
    fetch_signed(url, &path, public)?
        .map(|text| Release::parse(&text).map_err(|err| format!("{path}: {err}")))
        .transpose()
}

/// Reads from the Forge at `url` what `check` needs, every manifest's signature checked.
pub fn facts(
    root: &Path,
    url: &str,
    public: &str,
    version: Version,
    nightly: Option<&str>,
) -> Result<Facts, String> {
    let mut channels = Vec::new();
    for name in CHANNELS {
        if let Some(text) = fetch_signed(url, &Channel::path(name), public)? {
            channels.push(Channel::parse(&text)?);
        }
    }
    if channels.is_empty() {
        return Err(format!("{url}: no channel at all: is it the Forge?"));
    }
    let nightly = match nightly {
        Some(name) => Some((name.to_string(), release_at(url, public, name)?)),
        None => None,
    };
    let corrected = if version.patch > 0 {
        release_at(url, public, &corrected_by(version).to_string())?
    } else {
        None
    };
    let protocol_here = if nightly.is_none() {
        Some(protocol_at(root, "HEAD")?)
    } else {
        None
    };
    Ok(Facts {
        existing: release_at(url, public, &version.to_string())?,
        channels,
        nightly,
        corrected,
        protocol_here,
    })
}
