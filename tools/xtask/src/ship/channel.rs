//! `ship channel`: a channel written again from the releases it keeps: those of its manifest of
//! now, read from the Forge, and those staged, without the ones withdrawn or out of retention.

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use std::collections::BTreeMap;

use super::{
    manifest::{
        check_channel, check_version, signed_message, Channel, Release, Stored, CHANNELS,
        NIGHTLY_KEEP_DAYS, ROOT,
    },
    sha256,
    sign::{verify, Temporary},
};

#[derive(Debug, Default)]
pub struct Options {
    pub out: PathBuf,
    pub channel: String,
    /// The public address of the Forge, whose channel of now is read.
    pub forge_url: Option<String>,
    /// A channel of now read from a file instead (and its `.sig` beside it, when there is one).
    pub from: Option<PathBuf>,
    /// No channel yet: the first one is written.
    pub new: bool,
    /// The key the channel of now must be signed with, hex.
    pub public_key: String,
    pub withdraw: Vec<String>,
    pub dry_run: bool,
}

/// `url` into `path`: whether it was there (a 404 is not an error).
fn download(url: &str, path: &Path) -> Result<bool, String> {
    let out = Command::new("curl")
        .args(["-sS", "--retry", "3", "-o"])
        .arg(path)
        .args(["-w", "%{http_code}", url])
        .output()
        .map_err(|err| format!("curl: {err}"))?;
    let code = String::from_utf8_lossy(&out.stdout).trim().to_string();
    match (out.status.success(), code.as_str()) {
        (true, "200") => Ok(true),
        (true, "404") => Ok(false),
        _ => Err(format!(
            "{url}: HTTP {code} {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )),
    }
}

/// The text of a manifest, once its signature (`signature_text`, hex) is checked.
pub fn checked(
    path: &str,
    text: &str,
    signature_text: Option<&str>,
    public: &str,
) -> Result<(), String> {
    let signature = signature_text.ok_or_else(|| format!("{path} is not signed"))?;
    let message = signed_message(path, &sha256::of_bytes(text.as_bytes()));
    if verify(public, &message, signature.trim())? {
        Ok(())
    } else {
        Err(format!("{path}: its signature is not the Forge's"))
    }
}

/// The manifest `path` (under `v1/`) of the Forge at `url`, once its signature is checked; None
/// when the Forge does not hold it.
pub fn fetch_signed(url: &str, path: &str, public: &str) -> Result<Option<String>, String> {
    let folder = Temporary::new()?;
    let file = folder.0.join("manifest.json");
    let url = format!("{}/{ROOT}/{path}", url.trim_end_matches('/'));
    if !download(&url, &file)? {
        return Ok(None);
    }
    let signature_file = folder.0.join("manifest.json.sig");
    let signature = download(&format!("{url}.sig"), &signature_file)?
        .then(|| fs::read_to_string(&signature_file).unwrap_or_default());
    let text = fs::read_to_string(&file).map_err(|err| err.to_string())?;
    checked(path, &text, signature.as_deref(), public)?;
    Ok(Some(text))
}

/// How the blobs of the newest releases of every channel of the Forge are stored, by the SHA-256
/// of their content: what a stage need not compress nor send again.
pub fn known_blobs(
    url: &str,
    public: &str,
    per_channel: usize,
) -> Result<BTreeMap<String, Stored>, String> {
    let mut known = BTreeMap::new();
    for channel in CHANNELS {
        let Some(text) = fetch_signed(url, &Channel::path(channel), public)? else {
            continue;
        };
        for entry in Channel::parse(&text)?.releases.iter().take(per_channel) {
            let path = Release::path(&entry.version);
            let Some(text) = fetch_signed(url, &path, public)? else {
                return Err(format!(
                    "{path} is in the channel {channel} but not on the Forge"
                ));
            };
            known.extend(
                Release::parse(&text)
                    .map_err(|err| format!("{path}: {err}"))?
                    .stored(),
            );
        }
    }
    Ok(known)
}

/// The channel of now, its signature checked.
fn current(options: &Options) -> Result<Channel, String> {
    let path = Channel::path(&options.channel);
    let (text, signature) = if let Some(from) = &options.from {
        let text = fs::read_to_string(from).map_err(|err| format!("{}: {err}", from.display()))?;
        let signature = fs::read_to_string(from.with_extension("json.sig")).ok();
        (text, signature)
    } else if let Some(url) = &options.forge_url {
        match fetch_signed(url, &path, &options.public_key)? {
            Some(text) => (text, None),
            None if options.new => {
                return Ok(Channel {
                    channel: options.channel.clone(),
                    ..Channel::default()
                })
            }
            None => {
                return Err(format!(
                    "{url}: no {path}; --new to write the first channel"
                ))
            }
        }
    } else if options.new {
        return Ok(Channel {
            channel: options.channel.clone(),
            ..Channel::default()
        });
    } else {
        return Err("--forge-url, --from or --new: where is the channel of now?".into());
    };
    if options.forge_url.is_none() || options.from.is_some() {
        checked(&path, &text, signature.as_deref(), &options.public_key)?;
    }
    let channel = Channel::parse(&text)?;
    if channel.channel != options.channel {
        return Err(format!("{path} says it is the channel {}", channel.channel));
    }
    Ok(channel)
}

/// The releases staged under `out` for `channel`.
pub fn staged(out: &Path, channel: &str) -> Result<Vec<Release>, String> {
    let folder = out.join(ROOT).join("releases");
    let mut releases = Vec::new();
    let Ok(entries) = fs::read_dir(&folder) else {
        return Ok(releases);
    };
    for entry in entries {
        let path = entry.map_err(|err| err.to_string())?.path();
        if path.extension().is_some_and(|e| e == "json") {
            let text =
                fs::read_to_string(&path).map_err(|err| format!("{}: {err}", path.display()))?;
            let release =
                Release::parse(&text).map_err(|err| format!("{}: {err}", path.display()))?;
            if release.channel == channel {
                releases.push(release);
            }
        }
    }
    releases.sort_by(|a, b| a.version.cmp(&b.version));
    Ok(releases)
}

pub fn channel(options: &Options) -> Result<Channel, String> {
    check_channel(&options.channel)?;
    for version in &options.withdraw {
        check_version(version)?;
    }
    let now = current(options)?;
    let added: Vec<_> = staged(&options.out, &options.channel)?
        .iter()
        .map(Release::entry)
        .collect();
    let next = now.next(&added, &options.withdraw)?;
    write(&options.out, &next, options.dry_run)?;
    Ok(next)
}

/// Writes `channel` under `out`, its old signature removed when it changed.
fn write(out: &Path, channel: &Channel, dry_run: bool) -> Result<(), String> {
    if dry_run {
        return Ok(());
    }
    let path = out.join(ROOT).join(Channel::path(&channel.channel));
    fs::create_dir_all(path.parent().expect("a folder")).map_err(|err| err.to_string())?;
    let text = channel.to_json();
    if fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
        fs::write(&path, text).map_err(|err| format!("{}: {err}", path.display()))?;
        let _ = fs::remove_file(path.with_extension("json.sig"));
    }
    Ok(())
}

/// The channel of the Forge that lists `version` among its releases, if one does.
pub fn channel_of(url: &str, public: &str, version: &str) -> Result<Option<String>, String> {
    for channel in CHANNELS {
        let Some(text) = fetch_signed(url, &Channel::path(channel), public)? else {
            continue;
        };
        if Channel::parse(&text)?
            .releases
            .iter()
            .any(|entry| entry.version == version)
        {
            return Ok(Some(channel.to_string()));
        }
    }
    Ok(None)
}

/// `ship withdraw`: `version` taken out of the channel of the Forge that lists it, as `ship
/// channel --withdraw` does; the channel is written under `options.out`.
pub fn withdraw(options: &Options, version: &str) -> Result<Channel, String> {
    check_version(version)?;
    let url = options
        .forge_url
        .as_deref()
        .ok_or("--forge-url: the Forge whose release is withdrawn")?;
    let channel = channel_of(url, &options.public_key, version)?
        .ok_or_else(|| format!("no channel of {url} lists {version}"))?;
    let next = self::channel(&Options {
        channel,
        withdraw: vec![version.to_string()],
        ..clone_options(options)
    })?;
    Ok(next)
}

/// `channel` with the withdrawn `release` back in it, at its place by date: a restoration. Refused
/// for a release the channel never withdrew (never published there, or listed still), and for a
/// nightly the retention would drop at once.
pub fn restored(channel: &Channel, release: &Release) -> Result<Channel, String> {
    let version = &release.version;
    if !channel.withdrawn.contains(version) {
        return Err(format!(
            "the channel {} did not withdraw {version}: nothing to restore",
            channel.channel
        ));
    }
    let mut back = channel.clone();
    back.withdrawn.retain(|withdrawn| withdrawn != version);
    let next = back.next(&[release.entry()], &[])?;
    if !next.releases.iter().any(|entry| &entry.version == version) {
        return Err(format!(
            "{version} is older than the {NIGHTLY_KEEP_DAYS} days the channel {} keeps",
            channel.channel
        ));
    }
    Ok(next)
}

/// `ship restore`: the withdrawn `version` put back in every channel of the Forge that withdrew
/// it, from its release as the Forge holds it (its signature checked); the channels are written
/// under `options.out`. Refused for a version the Forge holds no release of, or that no channel
/// withdrew.
pub fn restore(options: &Options, version: &str) -> Result<Vec<Channel>, String> {
    check_version(version)?;
    let url = options
        .forge_url
        .as_deref()
        .ok_or("--forge-url: the Forge whose release is restored")?;
    let path = Release::path(version);
    let text = fetch_signed(url, &path, &options.public_key)?
        .ok_or_else(|| format!("{url}: no {path}: never published, or removed by the collector"))?;
    let release = Release::parse(&text).map_err(|err| format!("{path}: {err}"))?;
    if release.version != version {
        return Err(format!("{path} says it is {}", release.version));
    }
    let mut written = Vec::new();
    for name in CHANNELS {
        let path = Channel::path(name);
        let Some(text) = fetch_signed(url, &path, &options.public_key)? else {
            continue;
        };
        let channel = Channel::parse(&text)?;
        if channel.channel != name {
            return Err(format!("{path} says it is the channel {}", channel.channel));
        }
        if channel
            .withdrawn
            .iter()
            .any(|withdrawn| withdrawn == version)
        {
            let next = restored(&channel, &release)?;
            write(&options.out, &next, options.dry_run)?;
            written.push(next);
        }
    }
    if written.is_empty() {
        return Err(format!("no channel of {url} withdrew {version}"));
    }
    Ok(written)
}

fn clone_options(options: &Options) -> Options {
    Options {
        out: options.out.clone(),
        channel: options.channel.clone(),
        forge_url: options.forge_url.clone(),
        from: options.from.clone(),
        new: options.new,
        public_key: options.public_key.clone(),
        withdraw: options.withdraw.clone(),
        dry_run: options.dry_run,
    }
}
