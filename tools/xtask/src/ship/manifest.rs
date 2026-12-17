//! The manifests of the Forge (docs/reference/forge.md): a release, which lists the files of each
//! platform, and a channel, which lists the releases a launcher is offered. Both are written by
//! hand as JSON, keys in a fixed order, so that the same release always gives the same bytes and
//! the same signature.

use std::collections::BTreeMap;

use crate::json::Json;

/// The version of the schema of both manifests. A reader refuses a manifest of a newer one.
pub const SCHEMA: u64 = 1;
/// The folder of the Forge the paths of the manifests and the blobs are under.
pub const ROOT: &str = "v1";
/// How long a nightly stays in its channel after a newer day, as `nightly-builds` kept them.
pub const NIGHTLY_KEEP_DAYS: i64 = 14;

/// What the signature of a manifest is made over. It starts with a line no signature of a
/// launcher's binary starts with (`rustcraft-launcher`, apps/launcher/src/selfupdate.rs
/// `signed_message`), so that neither can be offered as the other, and it names the path of the
/// manifest under `v1/`, so that a release cannot be offered as a channel, nor the nightly
/// channel as the stable one.
pub fn signed_message(path: &str, sha256_hex: &str) -> Vec<u8> {
    format!(
        "rustcraft-forge-manifest\n{path}\n{}\n",
        sha256_hex.to_lowercase()
    )
    .into_bytes()
}

/// What the signature of a launcher's binary is made over, as `signed_message` of
/// apps/launcher/src/selfupdate.rs writes it.
pub fn launcher_message(version: &str, platform: &str, sha256_hex: &str) -> Vec<u8> {
    format!(
        "rustcraft-launcher\n{version}\n{platform}\n{}\n",
        sha256_hex.to_lowercase()
    )
    .into_bytes()
}

/// How a blob's bytes are stored on the Forge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    /// The file as it is.
    Identity,
    /// The file compressed by zstd: one or more standard frames.
    Zstd,
}

impl Encoding {
    pub fn as_str(self) -> &'static str {
        match self {
            Encoding::Identity => "identity",
            Encoding::Zstd => "zstd",
        }
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        match text {
            "identity" => Ok(Encoding::Identity),
            "zstd" => Ok(Encoding::Zstd),
            other => Err(format!("unknown encoding `{other}`")),
        }
    }
}

/// What a blob is on the Forge: its encoding and the size of what is downloaded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stored {
    pub encoding: Encoding,
    pub size: u64,
}

impl Stored {
    /// A file stored as it is.
    pub fn identity(size: u64) -> Self {
        Self {
            encoding: Encoding::Identity,
            size,
        }
    }
}

/// A file kept as a blob, at the address of the SHA-256 of its content.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blob {
    /// The name it was published under (`rustcraft-nightly-linux-x86_64.tar.gz`), for the file a
    /// launcher saves: the blob's own name is its hash.
    pub name: String,
    /// The SHA-256 and size of the content, as checked once decoded.
    pub sha256: String,
    pub size: u64,
    pub stored: Stored,
    /// Whether the Forge holds a copy of it as it is, `v1/whole/<sha256>`, beside a blob
    /// stored compressed: what a browser downloads, which cannot decode zstd. Never set for a
    /// blob stored as it is.
    pub whole: bool,
}

/// A file of an installation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstalledFile {
    /// From the root of the installation, with `/` (`bin/rustcraft`).
    pub path: String,
    /// The SHA-256 and size of the content, as checked once decoded.
    pub sha256: String,
    pub size: u64,
    pub executable: bool,
    pub stored: Stored,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Platform {
    /// The archive whole, for the launchers that know only archives, and as a fallback.
    pub archive: Blob,
    /// The files of the installation, sorted by path; none for a platform that is not installed
    /// file by file (the iPhone's `.ipa`).
    pub files: Option<Vec<InstalledFile>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LauncherFile {
    pub blob: Blob,
    /// The ed25519 signature (hex) of [`launcher_message`] for this file: written by `sign`.
    pub signature: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Launcher {
    pub version: String,
    /// What the installed launchers update from, by the key their signature names.
    pub files: BTreeMap<String, LauncherFile>,
    /// For a first install only, never run by a launcher: not signed.
    pub installers: BTreeMap<String, Blob>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Protocol {
    pub id: u64,
    pub hash: u64,
}

/// `v1/releases/<version>.json`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    pub channel: String,
    pub commit: String,
    /// `YYYY-MM-DDTHH:MM:SSZ`: the time of the commit, so that a release staged twice is the same.
    pub built_at: String,
    pub protocol: Option<Protocol>,
    pub world_format: Option<u64>,
    pub notes: String,
    pub platforms: BTreeMap<String, Platform>,
    pub launcher: Option<Launcher>,
    /// How an older version starts: only in the channel `older`.
    pub launch: Option<Launch>,
}

/// How an older version of the game starts (the `launch` block of its release and of its entry
/// in `older`, docs/reference/forge.md): the launcher reads it to run a binary of then.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Launch {
    /// The binary, from the root of the installation, with `/` and without `.exe`.
    pub binary: String,
    /// [`CWD`]: the game takes no folder and is run in its game folder; else the flag that names
    /// it ([`GAME_FOLDER_FLAG`]).
    pub game_folder: String,
    /// The flag that names the data folder, when the version takes one.
    pub assets_folder: Option<String>,
    pub solo_only: bool,
    pub state: LaunchState,
    /// Why it does not run, in English, when it does not.
    pub reason: Option<String>,
    /// The patches it was built with (tools/older-versions/patches/<version>/).
    pub patches: Vec<String>,
}

pub const CWD: &str = "cwd";
pub const GAME_FOLDER_FLAG: &str = "--game-folder-path";
pub const ASSETS_FOLDER_FLAG: &str = "--assets-folder-path";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchState {
    Ok,
    Unavailable,
}

impl LaunchState {
    pub fn as_str(self) -> &'static str {
        match self {
            LaunchState::Ok => "ok",
            LaunchState::Unavailable => "unavailable",
        }
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        match text {
            "ok" => Ok(LaunchState::Ok),
            "unavailable" => Ok(LaunchState::Unavailable),
            other => Err(format!("unknown state `{other}`: ok or unavailable")),
        }
    }
}

impl Launch {
    /// Refuses what a launcher could not run, or would run outside the installation.
    pub fn check(&self) -> Result<(), String> {
        let parts: Vec<&str> = self.binary.split('/').collect();
        if self.binary.is_empty()
            || self.binary.contains(['\\', ':'])
            || parts
                .iter()
                .any(|part| part.is_empty() || *part == "." || *part == "..")
            || self.binary.ends_with(".exe")
        {
            return Err(format!(
                "launch: `{}` is not a path in the installation, without .exe",
                self.binary
            ));
        }
        if self.game_folder != CWD && self.game_folder != GAME_FOLDER_FLAG {
            return Err(format!(
                "launch: the game folder is `{CWD}` or `{GAME_FOLDER_FLAG}`, not `{}`",
                self.game_folder
            ));
        }
        if let Some(flag) = &self.assets_folder {
            if flag != ASSETS_FOLDER_FLAG {
                return Err(format!(
                    "launch: the data folder is `{ASSETS_FOLDER_FLAG}` or nothing, not `{flag}`"
                ));
            }
        }
        match (self.state, &self.reason) {
            (LaunchState::Unavailable, None) => {
                return Err("launch: an unavailable version says why (--launch-reason)".into())
            }
            (LaunchState::Ok, Some(_)) => {
                return Err("launch: a reason is for an unavailable version only".into())
            }
            _ => {}
        }
        for patch in &self.patches {
            let fine = patch.ends_with(".patch")
                && patch
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'));
            if !fine {
                return Err(format!("launch: `{patch}` is not the name of a patch"));
            }
        }
        Ok(())
    }

    pub fn to_json(&self) -> String {
        let patches: Vec<String> = self.patches.iter().map(|p| quote(p)).collect();
        format!(
            "{{\"binary\": {}, \"game_folder\": {}, \"assets_folder\": {}, \"solo_only\": {}, \
             \"state\": {}, \"reason\": {}, \"patches\": [{}]}}",
            quote(&self.binary),
            quote(&self.game_folder),
            self.assets_folder.as_deref().map_or("null".into(), quote),
            self.solo_only,
            quote(self.state.as_str()),
            self.reason.as_deref().map_or("null".into(), quote),
            patches.join(", ")
        )
    }

    pub fn parse(json: &Json) -> Result<Self, String> {
        let optional = |key: &str| -> Result<Option<String>, String> {
            match json.get(key) {
                None | Some(Json::Null) => Ok(None),
                Some(value) => value
                    .text()
                    .map(|t| Some(t.to_string()))
                    .ok_or_else(|| format!("launch: `{key}` is not text")),
            }
        };
        let launch = Self {
            binary: text(json, "binary")?,
            game_folder: text(json, "game_folder")?,
            assets_folder: optional("assets_folder")?,
            solo_only: !matches!(json.get("solo_only"), Some(Json::Bool(false))),
            state: LaunchState::parse(&text(json, "state")?)?,
            reason: optional("reason")?,
            patches: json
                .get("patches")
                .map(Json::list)
                .unwrap_or_default()
                .iter()
                .map(|p| {
                    p.text()
                        .map(String::from)
                        .ok_or("launch: a patch is text".to_string())
                })
                .collect::<Result<_, _>>()?,
        };
        launch.check()?;
        Ok(launch)
    }
}

fn launch_of(json: &Json) -> Result<Option<Launch>, String> {
    match json.get("launch") {
        None | Some(Json::Null) => Ok(None),
        Some(launch) => Launch::parse(launch).map(Some),
    }
}

/// An entry of a channel: enough for a launcher to list the versions without reading each release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub version: String,
    pub built_at: String,
    pub commit: String,
    pub protocol: Option<Protocol>,
    pub world_format: Option<u64>,
    /// The archive whole of each platform, as the release has it: what a launcher lists the
    /// versions it can install by, and installs from when it cannot install file by file.
    pub archives: BTreeMap<String, Blob>,
    /// How an older version starts, as its release says: a launcher lists them without reading
    /// each release.
    pub launch: Option<Launch>,
}

/// `v1/channels/<channel>.json`.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Channel {
    pub channel: String,
    /// Newest first.
    pub releases: Vec<Entry>,
    /// The releases taken out of the channel, which a run of `channel` never puts back.
    pub withdrawn: Vec<String>,
}

/// The channels a release can be in.
pub const CHANNELS: [&str; 3] = ["stable", "nightly", OLDER];
/// The older versions of the game, each built from its tag of then: played alone in the launcher.
pub const OLDER: &str = "older";

/// A version, as a path of the Forge takes it: letters, digits, dots and dashes.
pub fn check_version(version: &str) -> Result<(), String> {
    let fine = !version.is_empty()
        && !version.starts_with(['.', '-'])
        && version
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    if fine {
        Ok(())
    } else {
        Err(format!("`{version}` is not a version of the Forge"))
    }
}

pub fn check_channel(channel: &str) -> Result<(), String> {
    if CHANNELS.contains(&channel) {
        Ok(())
    } else {
        Err(format!(
            "unknown channel `{channel}`: {}",
            CHANNELS.join(", ")
        ))
    }
}

impl Release {
    /// The path of its manifest under the Forge.
    pub fn path(version: &str) -> String {
        format!("releases/{version}.json")
    }

    /// Every blob it cites.
    pub fn blobs(&self) -> Vec<&Blob> {
        let mut blobs = Vec::new();
        for platform in self.platforms.values() {
            blobs.push(&platform.archive);
        }
        if let Some(launcher) = &self.launcher {
            blobs.extend(launcher.files.values().map(|file| &file.blob));
            blobs.extend(launcher.installers.values());
        }
        blobs
    }

    /// The SHA-256 of the files kept whole beside their compressed blob (`v1/whole/`).
    pub fn whole(&self) -> Vec<&str> {
        let mut whole: Vec<&str> = self
            .blobs()
            .iter()
            .filter(|blob| blob.whole)
            .map(|blob| blob.sha256.as_str())
            .collect();
        whole.sort_unstable();
        whole.dedup();
        whole
    }

    /// The SHA-256 of every file it cites, the installed ones with the archives.
    pub fn cited(&self) -> Vec<&str> {
        let mut cited: Vec<&str> = self
            .blobs()
            .iter()
            .map(|blob| blob.sha256.as_str())
            .collect();
        for platform in self.platforms.values() {
            for file in platform.files.iter().flatten() {
                cited.push(&file.sha256);
            }
        }
        cited.sort_unstable();
        cited.dedup();
        cited
    }

    /// How each blob it cites is stored, by the SHA-256 of its content.
    pub fn stored(&self) -> BTreeMap<String, Stored> {
        let mut stored = BTreeMap::new();
        for blob in self.blobs() {
            stored.insert(blob.sha256.clone(), blob.stored);
        }
        for platform in self.platforms.values() {
            for file in platform.files.iter().flatten() {
                stored.insert(file.sha256.clone(), file.stored);
            }
        }
        stored
    }

    pub fn entry(&self) -> Entry {
        Entry {
            version: self.version.clone(),
            built_at: self.built_at.clone(),
            commit: self.commit.clone(),
            protocol: self.protocol.clone(),
            world_format: self.world_format,
            archives: self
                .platforms
                .iter()
                .map(|(key, platform)| (key.clone(), platform.archive.clone()))
                .collect(),
            launch: self.launch.clone(),
        }
    }

    pub fn to_json(&self) -> String {
        let mut out = Writer::default();
        out.open('{');
        out.field("schema", &SCHEMA.to_string());
        out.field("kind", &quote("release"));
        out.field("version", &quote(&self.version));
        out.field("channel", &quote(&self.channel));
        out.field("commit", &quote(&self.commit));
        out.field("built_at", &quote(&self.built_at));
        out.field("protocol", &protocol_json(&self.protocol));
        out.field("world_format", &number_or_null(self.world_format));
        out.field("notes", &quote(&self.notes));
        out.key("platforms");
        out.open('{');
        for (key, platform) in &self.platforms {
            out.key(key);
            out.open('{');
            out.field("archive", &blob_json(&platform.archive));
            if let Some(files) = &platform.files {
                out.key("files");
                out.open('[');
                for file in files {
                    out.item(&format!(
                        "{{\"path\": {}, \"sha256\": {}, \"size\": {}, \"executable\": {}, {}}}",
                        quote(&file.path),
                        quote(&file.sha256),
                        file.size,
                        file.executable,
                        stored_json(&file.stored)
                    ));
                }
                out.close(']');
            }
            out.close('}');
        }
        out.close('}');
        match &self.launcher {
            None => out.field("launcher", "null"),
            Some(launcher) => {
                out.key("launcher");
                out.open('{');
                out.field("version", &quote(&launcher.version));
                out.key("files");
                out.open('{');
                for (key, file) in &launcher.files {
                    let mut text = blob_json(&file.blob);
                    text.pop();
                    let signature = file.signature.as_deref().map_or("null".into(), quote);
                    out.field(key, &format!("{text}, \"signature\": {signature}}}"));
                }
                out.close('}');
                out.key("installers");
                out.open('{');
                for (key, blob) in &launcher.installers {
                    out.field(key, &blob_json(blob));
                }
                out.close('}');
                out.close('}');
            }
        }
        // only an older version has one: the manifests of the others keep their bytes
        if let Some(launch) = &self.launch {
            out.field("launch", &launch.to_json());
        }
        out.close('}');
        out.finish()
    }

    pub fn parse(source: &str) -> Result<Self, String> {
        let json = Json::parse(source)?;
        check_head(&json, "release")?;
        let mut platforms = BTreeMap::new();
        for (key, value) in fields(json.get("platforms"))? {
            let files = match value.get("files") {
                None | Some(Json::Null) => None,
                Some(list) => Some(
                    list.list()
                        .iter()
                        .map(|file| {
                            Ok(InstalledFile {
                                path: text(file, "path")?,
                                sha256: text(file, "sha256")?,
                                size: number(file, "size")?,
                                executable: matches!(
                                    file.get("executable"),
                                    Some(Json::Bool(true))
                                ),
                                stored: stored(file)?,
                            })
                        })
                        .collect::<Result<_, String>>()?,
                ),
            };
            let archive = blob(
                value
                    .get("archive")
                    .ok_or("a platform without its archive")?,
            )?;
            platforms.insert(key.clone(), Platform { archive, files });
        }
        let launcher = match json.get("launcher") {
            None | Some(Json::Null) => None,
            Some(launcher) => {
                let mut files = BTreeMap::new();
                for (key, file) in fields(launcher.get("files"))? {
                    let signature = file.get("signature").and_then(Json::text).map(String::from);
                    files.insert(
                        key.clone(),
                        LauncherFile {
                            blob: blob(file)?,
                            signature,
                        },
                    );
                }
                let mut installers = BTreeMap::new();
                for (key, file) in fields(launcher.get("installers"))? {
                    installers.insert(key.clone(), blob(file)?);
                }
                Some(Launcher {
                    version: text(launcher, "version")?,
                    files,
                    installers,
                })
            }
        };
        Ok(Self {
            version: text(&json, "version")?,
            channel: text(&json, "channel")?,
            commit: text(&json, "commit")?,
            built_at: text(&json, "built_at")?,
            protocol: protocol(json.get("protocol"))?,
            world_format: optional_number(json.get("world_format"))?,
            notes: text(&json, "notes")?,
            platforms,
            launcher,
            launch: launch_of(&json)?,
        })
    }
}

impl Channel {
    pub fn path(channel: &str) -> String {
        format!("channels/{channel}.json")
    }

    pub fn to_json(&self) -> String {
        let mut out = Writer::default();
        out.open('{');
        out.field("schema", &SCHEMA.to_string());
        out.field("kind", &quote("channel"));
        out.field("channel", &quote(&self.channel));
        out.key("releases");
        out.open('[');
        for entry in &self.releases {
            out.open('{');
            out.field("version", &quote(&entry.version));
            out.field("built_at", &quote(&entry.built_at));
            out.field("commit", &quote(&entry.commit));
            out.field("protocol", &protocol_json(&entry.protocol));
            out.field("world_format", &number_or_null(entry.world_format));
            out.key("archives");
            out.open('{');
            for (key, blob) in &entry.archives {
                out.field(key, &blob_json(blob));
            }
            out.close('}');
            if let Some(launch) = &entry.launch {
                out.field("launch", &launch.to_json());
            }
            out.close('}');
        }
        out.close(']');
        out.key("withdrawn");
        out.open('[');
        for version in &self.withdrawn {
            out.item(&quote(version));
        }
        out.close(']');
        out.close('}');
        out.finish()
    }

    pub fn parse(source: &str) -> Result<Self, String> {
        let json = Json::parse(source)?;
        check_head(&json, "channel")?;
        let releases = json
            .get("releases")
            .map(Json::list)
            .unwrap_or_default()
            .iter()
            .map(|entry| {
                Ok(Entry {
                    version: text(entry, "version")?,
                    built_at: text(entry, "built_at")?,
                    commit: text(entry, "commit")?,
                    protocol: protocol(entry.get("protocol"))?,
                    world_format: optional_number(entry.get("world_format"))?,
                    archives: fields(entry.get("archives"))?
                        .iter()
                        .map(|(key, file)| Ok((key.clone(), blob(file)?)))
                        .collect::<Result<_, String>>()?,
                    launch: launch_of(entry)?,
                })
            })
            .collect::<Result<_, String>>()?;
        let withdrawn = json
            .get("withdrawn")
            .map(Json::list)
            .unwrap_or_default()
            .iter()
            .map(|v| {
                v.text()
                    .map(String::from)
                    .ok_or("a withdrawn version is text")
            })
            .collect::<Result<_, _>>()?;
        Ok(Self {
            channel: text(&json, "channel")?,
            releases,
            withdrawn,
        })
    }

    /// This channel with `added` in it (in place of an entry of the same version), without the
    /// versions of `withdraw` (kept out for good) and without the nightlies past
    /// [`NIGHTLY_KEEP_DAYS`] after the newest day. A stable release is kept for good.
    pub fn next(&self, added: &[Entry], withdraw: &[String]) -> Result<Self, String> {
        let mut withdrawn = self.withdrawn.clone();
        for version in withdraw {
            if !withdrawn.contains(version) {
                withdrawn.push(version.clone());
            }
        }
        let mut releases: Vec<Entry> = self
            .releases
            .iter()
            .filter(|entry| !added.iter().any(|new| new.version == entry.version))
            .cloned()
            .collect();
        releases.extend(added.iter().cloned());
        releases.retain(|entry| !withdrawn.contains(&entry.version));
        releases.sort_by(|a, b| (&b.built_at, &b.version).cmp(&(&a.built_at, &a.version)));
        if self.channel == "nightly" {
            let days: Vec<i64> = releases
                .iter()
                .map(|entry| day_of(&entry.built_at))
                .collect::<Result<_, _>>()?;
            if let Some(newest) = days.iter().max().copied() {
                let oldest = newest - NIGHTLY_KEEP_DAYS;
                let mut days = days.into_iter();
                releases.retain(|_| days.next().is_some_and(|day| day >= oldest));
                // a nightly withdrawn before the window would be dropped anyway: forgotten
                withdrawn.retain(|version| nightly_day(version).is_none_or(|day| day >= oldest));
            }
        }
        Ok(Self {
            channel: self.channel.clone(),
            releases,
            withdrawn,
        })
    }
}

/// The day (days since 1970-01-01) of a nightly's version, `0.29.0-nightly.20261214`.
fn nightly_day(version: &str) -> Option<i64> {
    let (_, date) = version.rsplit_once("-nightly.")?;
    if date.len() != 8 || !date.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let number = |range: std::ops::Range<usize>| date[range].parse::<i64>().ok();
    Some(days_from_civil(number(0..4)?, number(4..6)?, number(6..8)?))
}

/// The day (days since 1970-01-01) of a time `YYYY-MM-DDTHH:MM:SSZ`.
pub fn day_of(time: &str) -> Result<i64, String> {
    let wrong = || format!("`{time}` is not a time YYYY-MM-DDTHH:MM:SSZ");
    let date = time.get(..10).ok_or_else(wrong)?;
    let mut parts = date
        .split('-')
        .map(|part| part.parse::<i64>().map_err(|_| wrong()));
    let (Some(y), Some(m), Some(d)) = (parts.next(), parts.next(), parts.next()) else {
        return Err(wrong());
    };
    Ok(days_from_civil(y?, m?, d?))
}

/// Days since 1970-01-01 of a date of the Gregorian calendar (Howard Hinnant's algorithm).
pub fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let month_index = (month + 9) % 12;
    let day_of_year = (153 * month_index + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// `YYYY-MM-DDTHH:MM:SSZ` of a Unix time.
pub fn utc_time(seconds: i64) -> String {
    let days = seconds.div_euclid(86_400);
    let rest = seconds.rem_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let mp = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        rest / 60 % 60,
        rest % 60
    )
}

fn check_head(json: &Json, kind: &str) -> Result<(), String> {
    let schema = optional_number(json.get("schema"))?.ok_or("a manifest without its schema")?;
    if schema > SCHEMA {
        return Err(format!(
            "a manifest of schema {schema}: this one reads {SCHEMA}"
        ));
    }
    match json.get("kind").and_then(Json::text) {
        Some(found) if found == kind => Ok(()),
        found => Err(format!(
            "a manifest of kind {found:?} where a {kind} was expected"
        )),
    }
}

fn fields(json: Option<&Json>) -> Result<&[(String, Json)], String> {
    match json {
        Some(Json::Object(fields)) => Ok(fields),
        None | Some(Json::Null) => Ok(&[]),
        Some(_) => Err("an object expected".into()),
    }
}

fn text(json: &Json, key: &str) -> Result<String, String> {
    json.get(key)
        .and_then(Json::text)
        .map(String::from)
        .ok_or_else(|| format!("`{key}` missing or not text"))
}

fn number(json: &Json, key: &str) -> Result<u64, String> {
    optional_number(json.get(key))?.ok_or_else(|| format!("`{key}` missing"))
}

fn optional_number(json: Option<&Json>) -> Result<Option<u64>, String> {
    match json {
        None | Some(Json::Null) => Ok(None),
        Some(Json::Number(text)) => text
            .parse()
            .map(Some)
            .map_err(|_| format!("`{text}` is not a whole number")),
        Some(_) => Err("a number expected".into()),
    }
}

fn blob(json: &Json) -> Result<Blob, String> {
    Ok(Blob {
        name: text(json, "name")?,
        sha256: text(json, "sha256")?,
        size: number(json, "size")?,
        stored: stored(json)?,
        whole: matches!(json.get("whole"), Some(Json::Bool(true))),
    })
}

fn stored(json: &Json) -> Result<Stored, String> {
    Ok(Stored {
        encoding: Encoding::parse(&text(json, "encoding")?)?,
        size: number(json, "stored_size")?,
    })
}

fn stored_json(stored: &Stored) -> String {
    format!(
        "\"encoding\": {}, \"stored_size\": {}",
        quote(stored.encoding.as_str()),
        stored.size
    )
}

fn protocol(json: Option<&Json>) -> Result<Option<Protocol>, String> {
    match json {
        None | Some(Json::Null) => Ok(None),
        Some(json) => {
            let hash = text(json, "hash")?;
            let hash = u64::from_str_radix(hash.trim_start_matches("0x"), 16)
                .map_err(|_| format!("`{hash}` is not a protocol hash"))?;
            Ok(Some(Protocol {
                id: number(json, "id")?,
                hash,
            }))
        }
    }
}

fn protocol_json(protocol: &Option<Protocol>) -> String {
    match protocol {
        None => "null".into(),
        Some(p) => format!("{{\"id\": {}, \"hash\": \"{:#018x}\"}}", p.id, p.hash),
    }
}

fn number_or_null(number: Option<u64>) -> String {
    number.map_or("null".into(), |n| n.to_string())
}

fn blob_json(blob: &Blob) -> String {
    format!(
        "{{\"name\": {}, \"sha256\": {}, \"size\": {}, {}{}}}",
        quote(&blob.name),
        quote(&blob.sha256),
        blob.size,
        stored_json(&blob.stored),
        if blob.whole { ", \"whole\": true" } else { "" }
    )
}

/// `text` as a JSON string.
pub fn quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Indented JSON, one field or item a line, written in order.
#[derive(Default)]
struct Writer {
    text: String,
    /// Per open level: whether it holds an item already.
    levels: Vec<bool>,
    /// A key was just written: the next value goes on its line.
    after_key: bool,
}

impl Writer {
    fn start(&mut self) {
        if self.after_key {
            self.after_key = false;
            return;
        }
        if let Some(filled) = self.levels.last_mut() {
            if *filled {
                self.text.push(',');
            }
            *filled = true;
            self.text.push('\n');
            self.text.push_str(&"  ".repeat(self.levels.len()));
        }
    }

    fn key(&mut self, key: &str) {
        self.start();
        self.text.push_str(&quote(key));
        self.text.push_str(": ");
        self.after_key = true;
    }

    fn field(&mut self, key: &str, value: &str) {
        self.key(key);
        self.item(value);
    }

    fn item(&mut self, value: &str) {
        self.start();
        self.text.push_str(value);
    }

    fn open(&mut self, bracket: char) {
        self.start();
        self.text.push(bracket);
        self.levels.push(false);
    }

    fn close(&mut self, bracket: char) {
        let filled = self.levels.pop().unwrap_or(false);
        if filled {
            self.text.push('\n');
            self.text.push_str(&"  ".repeat(self.levels.len()));
        }
        self.text.push(bracket);
    }

    fn finish(mut self) -> String {
        self.text.push('\n');
        self.text
    }
}
