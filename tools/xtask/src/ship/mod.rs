//! `cargo xtask ship`: a release published to the Forge, rustcraft's own release server
//! (docs/reference/forge.md). `stage` makes it from the archives built, `channel` lists it in its
//! channel, `sign` signs the manifests, `upload` sends them, `verify` checks a staged Forge;
//! `withdraw` takes a release out of its channel, `restore` puts it back; `check-release` says
//! whether a stable version may be released.

pub mod channel;
pub mod check;
pub mod manifest;
pub mod sha256;
pub mod sign;
pub mod stage;
pub mod upload;

#[cfg(test)]
mod tests;

use std::{
    fs,
    path::{Path, PathBuf},
};

use manifest::{launcher_message, signed_message, Protocol, Release, ROOT};
use sign::Key;

/// The options of a task: `--name value` pairs and flags.
struct Args {
    pairs: Vec<(String, Option<String>)>,
}

impl Args {
    fn parse(args: &[String], flags: &[&str]) -> Result<Self, String> {
        let mut pairs = Vec::new();
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            let Some(name) = arg.strip_prefix("--") else {
                return Err(format!("unexpected `{arg}`"));
            };
            if let Some((name, value)) = name.split_once('=') {
                pairs.push((name.to_string(), Some(value.to_string())));
            } else if flags.contains(&name) {
                pairs.push((name.to_string(), None));
            } else {
                let value = rest
                    .next()
                    .ok_or_else(|| format!("--{name} needs a value"))?;
                pairs.push((name.to_string(), Some(value.clone())));
            }
        }
        Ok(Self { pairs })
    }

    fn take(&mut self, name: &str) -> Option<String> {
        let at = self.pairs.iter().position(|(n, _)| n == name)?;
        self.pairs.remove(at).1
    }

    fn all(&mut self, name: &str) -> Vec<String> {
        std::iter::from_fn(|| self.take(name)).collect()
    }

    fn flag(&mut self, name: &str) -> bool {
        let at = self
            .pairs
            .iter()
            .position(|(n, v)| n == name && v.is_none());
        at.map(|at| self.pairs.remove(at)).is_some()
    }

    fn required(&mut self, name: &str) -> Result<String, String> {
        self.take(name)
            .ok_or_else(|| format!("--{name} is required"))
    }

    fn number(&mut self, name: &str) -> Result<Option<u64>, String> {
        self.take(name)
            .map(|v| {
                v.parse()
                    .map_err(|_| format!("--{name}: `{v}` is not a number"))
            })
            .transpose()
    }

    fn done(self) -> Result<(), String> {
        match self.pairs.first() {
            None => Ok(()),
            Some((name, _)) => Err(format!("unknown option --{name}")),
        }
    }
}

pub fn run(root: &Path, args: &[String]) -> Result<(), String> {
    let (task, rest) = args
        .split_first()
        .ok_or_else(|| "ship what? `cargo xtask help` lists the tasks".to_string())?;
    let mut args = Args::parse(rest, &["dry-run", "new", "check-embedded"])?;
    let dry_run = args.flag("dry-run");
    let out = PathBuf::from(args.take("out").unwrap_or_else(|| "forge".into()));
    match task.as_str() {
        "stage" => {
            let protocol = match (args.number("protocol-id")?, args.take("protocol-hash")) {
                (Some(id), Some(hash)) => Some(Protocol {
                    id,
                    hash: u64::from_str_radix(hash.trim_start_matches("0x"), 16)
                        .map_err(|_| format!("--protocol-hash: `{hash}` is not hex"))?,
                }),
                (None, None) => None,
                _ => return Err("--protocol-id and --protocol-hash go together".into()),
            };
            // what the Forge holds already is neither compressed nor sent again
            let known = match args.take("forge-url").filter(|url| !url.is_empty()) {
                None => Default::default(),
                Some(url) => {
                    let public = match args.take("public-key") {
                        Some(key) => key,
                        None => sign::embedded_public_key(root)?,
                    };
                    let releases = args.number("known-releases")?.unwrap_or(3) as usize;
                    channel::known_blobs(&url, &public, releases)?
                }
            };
            let launch = match args.take("launch-binary") {
                None => None,
                Some(binary) => Some(manifest::Launch {
                    binary,
                    game_folder: args
                        .take("launch-game-folder")
                        .unwrap_or_else(|| manifest::GAME_FOLDER_FLAG.into()),
                    assets_folder: args.take("launch-assets-folder").filter(|f| !f.is_empty()),
                    solo_only: true,
                    state: manifest::LaunchState::parse(
                        &args.take("launch-state").unwrap_or_else(|| "ok".into()),
                    )?,
                    reason: args.take("launch-reason").filter(|r| !r.is_empty()),
                    patches: args
                        .all("launch-patch")
                        .into_iter()
                        .filter(|p| !p.is_empty())
                        .collect(),
                }),
            };
            let zstd_level = args
                .number("zstd-level")?
                .unwrap_or(stage::ZSTD_LEVEL.into());
            let options = stage::Options {
                zstd_level: u32::try_from(zstd_level).map_err(|_| "--zstd-level: too high")?,
                known,
                dist: PathBuf::from(args.required("dist")?),
                out,
                version: args.required("version")?,
                channel: args.required("channel")?,
                commit: args.take("commit"),
                built_at: args.take("built-at"),
                notes: args.take("notes").map(PathBuf::from),
                protocol,
                world_format: args.number("world-format")?,
                launcher_version: args.take("launcher-version").filter(|v| !v.is_empty()),
                launch,
                dry_run,
            };
            args.done()?;
            let (release, summary) = stage::stage(root, options)?;
            let mb = |bytes: u64| format!("{:.1} MB", bytes as f64 / 1e6);
            println!(
                "{}{} ({}): {} files, {}; {} blobs, {} ({} stored); \
                 on the Forge already {} blobs; new {} blobs, {} ({} stored); \
                 shared by platforms {}",
                if dry_run { "would stage " } else { "staged " },
                release.version,
                &release.commit[..release.commit.len().min(9)],
                summary.files,
                mb(summary.bytes),
                summary.blobs,
                mb(summary.blob_bytes),
                mb(summary.stored_bytes),
                summary.remote_blobs,
                summary.new_blobs,
                mb(summary.new_bytes),
                mb(summary.new_stored_bytes),
                mb(summary.shared_bytes),
            );
            Ok(())
        }
        "channel" => {
            let options = channel::Options {
                out,
                channel: args.required("channel")?,
                forge_url: args.take("forge-url").filter(|url| !url.is_empty()),
                from: args.take("from").map(PathBuf::from),
                new: args.flag("new"),
                public_key: match args.take("public-key") {
                    Some(key) => key,
                    None => sign::embedded_public_key(root)?,
                },
                withdraw: args.all("withdraw"),
                dry_run,
            };
            args.done()?;
            let next = channel::channel(&options)?;
            if dry_run {
                print!("{}", next.to_json());
            }
            let shown: Vec<&str> = next.releases.iter().map(|e| e.version.as_str()).collect();
            eprintln!("channel {}: {}", next.channel, shown.join(", "));
            Ok(())
        }
        "withdraw" | "restore" => {
            let version = args.required("version")?;
            let options = channel::Options {
                out,
                forge_url: Some(args.required("forge-url")?),
                public_key: match args.take("public-key") {
                    Some(key) => key,
                    None => sign::embedded_public_key(root)?,
                },
                dry_run,
                ..Default::default()
            };
            args.done()?;
            let written = if task == "withdraw" {
                vec![channel::withdraw(&options, &version)?]
            } else {
                channel::restore(&options, &version)?
            };
            for next in written {
                if dry_run {
                    print!("{}", next.to_json());
                }
                let shown: Vec<&str> = next.releases.iter().map(|e| e.version.as_str()).collect();
                eprintln!("channel {}: {}", next.channel, shown.join(", "));
            }
            Ok(())
        }
        "check-release" => {
            let asked = args.required("version")?;
            let version = crate::release::Version::parse(&asked)
                .ok_or_else(|| format!("--version: `{asked}` is not x.y or x.y.z"))?;
            let nightly = args.take("nightly").filter(|n| !n.is_empty());
            let url = args.required("forge-url")?;
            let public = match args.take("public-key") {
                Some(key) => key,
                None => sign::embedded_public_key(root)?,
            };
            args.done()?;
            if let Some(name) = &nightly {
                manifest::check_version(name)?;
            }
            let facts = check::facts(root, &url, &public, &version, nightly.as_deref())?;
            let allowed = check::check(&version, &facts)?;
            // for $GITHUB_OUTPUT
            if let Some(commit) = &allowed.commit {
                println!("commit={commit}");
            }
            if let Some(protocol) = &allowed.protocol {
                println!("protocol_id={}", protocol.id);
                println!("protocol_hash=0x{:016x}", protocol.hash);
            }
            eprintln!(
                "v{} may be released{}",
                version.short(),
                nightly.map(|n| format!(" from {n}")).unwrap_or_default()
            );
            Ok(())
        }
        "sign" => {
            let key = match (args.take("key"), args.take("key-env")) {
                (Some(file), None) => Key::from_file(Path::new(&file))?,
                (None, Some(variable)) => Key::from_variable(&variable)?,
                (None, None) => Key::from_variable("LAUNCHER_SIGNING_KEY")?,
                _ => return Err("--key or --key-env, not both".into()),
            };
            let check_embedded = args.flag("check-embedded");
            args.done()?;
            if check_embedded && key.public_hex()? != sign::embedded_public_key(root)? {
                return Err("the signing key is not the one the launcher embeds".into());
            }
            let signed = sign_all(&out, &key, dry_run)?;
            println!(
                "{}{} manifests with the key {}",
                if dry_run { "would sign " } else { "signed " },
                signed,
                key.public_hex()?
            );
            Ok(())
        }
        "verify" => {
            let public = match args.take("public-key") {
                Some(key) => key,
                None => sign::embedded_public_key(root)?,
            };
            args.done()?;
            let checked = verify_all(&out, &public)?;
            println!("{checked} signatures hold");
            Ok(())
        }
        "upload" => {
            let options = upload::Options {
                out,
                host: args.required("host")?,
                user: args.take("user").unwrap_or_else(|| "forge".into()),
                ssh_key: args.take("ssh-key").map(PathBuf::from),
                known_hosts: args.take("known-hosts").map(PathBuf::from),
                prefix: args.take("prefix").unwrap_or_default(),
                dry_run,
            };
            args.done()?;
            upload::upload(&options)
        }
        other => Err(format!(
            "unknown task `ship {other}`: `cargo xtask help` lists them"
        )),
    }
}

/// The manifests staged under `out`: their path under the Forge and on disk.
fn manifests(out: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    let mut found = Vec::new();
    for folder in ["releases", "channels"] {
        let Ok(entries) = fs::read_dir(out.join(ROOT).join(folder)) else {
            continue;
        };
        for entry in entries {
            let path = entry.map_err(|err| err.to_string())?.path();
            if path.extension().is_some_and(|e| e == "json") {
                let name = path
                    .file_name()
                    .expect("a file")
                    .to_string_lossy()
                    .into_owned();
                found.push((format!("{folder}/{name}"), path));
            }
        }
    }
    found.sort();
    Ok(found)
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|err| format!("{}: {err}", path.display()))
}

/// Signs the launchers of the staged releases, then every manifest; returns how many manifests.
pub fn sign_all(out: &Path, key: &Key, dry_run: bool) -> Result<usize, String> {
    let all = manifests(out)?;
    for (forge_path, path) in &all {
        if !forge_path.starts_with("releases/") {
            continue;
        }
        let mut release =
            Release::parse(&read(path)?).map_err(|err| format!("{forge_path}: {err}"))?;
        let Some(launcher) = &mut release.launcher else {
            continue;
        };
        let mut changed = false;
        for (platform, file) in &mut launcher.files {
            let message = launcher_message(&launcher.version, platform, &file.blob.sha256);
            let signature = key.sign(&message)?;
            if file.signature.as_deref() != Some(signature.as_str()) {
                file.signature = Some(signature);
                changed = true;
            }
        }
        if changed && !dry_run {
            fs::write(path, release.to_json()).map_err(|err| err.to_string())?;
        }
    }
    for (forge_path, path) in &all {
        let text = read(path)?;
        let message = signed_message(forge_path, &sha256::of_bytes(text.as_bytes()));
        let signature = key.sign(&message)?;
        if !dry_run {
            fs::write(path.with_extension("json.sig"), format!("{signature}\n"))
                .map_err(|err| err.to_string())?;
        }
    }
    Ok(all.len())
}

/// Checks the signature of every staged manifest and of the launchers they hold.
pub fn verify_all(out: &Path, public: &str) -> Result<usize, String> {
    let mut checked = 0;
    for (forge_path, path) in manifests(out)? {
        let text = read(&path)?;
        let signature = fs::read_to_string(path.with_extension("json.sig")).ok();
        channel::checked(&forge_path, &text, signature.as_deref(), public)?;
        checked += 1;
        if forge_path.starts_with("releases/") {
            let release = Release::parse(&text)?;
            if let Some(launcher) = &release.launcher {
                for (platform, file) in &launcher.files {
                    let message = launcher_message(&launcher.version, platform, &file.blob.sha256);
                    let signature = file.signature.as_deref().unwrap_or_default();
                    if !sign::verify(public, &message, signature)? {
                        return Err(format!(
                            "{forge_path}: the launcher for {platform} is not signed"
                        ));
                    }
                    checked += 1;
                }
            }
        }
    }
    Ok(checked)
}
