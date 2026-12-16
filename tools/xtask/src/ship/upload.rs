//! `ship upload`: the staged Forge sent by rsync, to the user `forge` whose key runs
//! `rrsync /srv/rustcraft-forge`. In three passes, so that a client never reads a manifest that
//! cites a file not there yet: the blobs first (and the copies as they are of the whole files
//! stored compressed, `whole/`), then the manifests of the releases, the channels last. Blobs,
//! whole copies and releases never change once sent (`--ignore-existing`); a channel is replaced
//! when its content differs (`--checksum`). Nothing is ever deleted: that is the collector's
//! work on the machine (ops/forge/forge-gc.sh).

use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use super::{
    channel::staged,
    manifest::{CHANNELS, ROOT},
};

#[derive(Debug, Default)]
pub struct Options {
    pub out: PathBuf,
    pub host: String,
    pub user: String,
    pub ssh_key: Option<PathBuf>,
    pub known_hosts: Option<PathBuf>,
    /// A folder of the Forge to send under instead of its root, `test/` for a try.
    pub prefix: String,
    pub dry_run: bool,
}

/// The passes, in their order: what each sends and how.
pub const PASSES: [(&str, &str); 4] = [
    ("blobs", "--ignore-existing"),
    ("whole", "--ignore-existing"),
    ("releases", "--ignore-existing"),
    ("channels", "--checksum"),
];

/// The rsync commands of an upload, in the order they run.
pub fn commands(options: &Options) -> Vec<Vec<String>> {
    let mut ssh = vec!["ssh".to_string(), "-o".into(), "BatchMode=yes".into()];
    if let Some(key) = &options.ssh_key {
        ssh.extend([
            "-i".into(),
            key.display().to_string(),
            "-o".into(),
            "IdentitiesOnly=yes".into(),
        ]);
    }
    if let Some(known) = &options.known_hosts {
        ssh.extend([
            "-o".into(),
            format!("UserKnownHostsFile={}", known.display()),
            "-o".into(),
            "StrictHostKeyChecking=yes".into(),
        ]);
    }
    let prefix = options.prefix.trim_matches('/');
    let remote = if prefix.is_empty() {
        format!("{}@{}:./", options.user, options.host)
    } else {
        format!("{}@{}:{prefix}/", options.user, options.host)
    };
    let source = format!("{}/", options.out.display());
    PASSES
        .iter()
        .map(|(folder, mode)| {
            let mut command: Vec<String> = [
                "rsync",
                "--recursive",
                "--perms",
                "--chmod=D755,F644",
                "--itemize-changes",
                "--stats",
                mode,
            ]
            .map(String::from)
            .to_vec();
            if options.dry_run {
                command.push("--dry-run".into());
            }
            command.push(format!("--rsh={}", ssh.join(" ")));
            // first the parts of files being written, and the unpacking folder of `stage`
            command.push("--exclude=.*".into());
            for include in [
                format!("/{ROOT}/"),
                format!("/{ROOT}/{folder}/"),
                format!("/{ROOT}/{folder}/*"),
            ] {
                command.push(format!("--include={include}"));
            }
            command.push("--exclude=*".into());
            command.extend([source.clone(), remote.clone()]);
            command
        })
        .collect()
}

/// What must hold before anything is sent: every manifest signed, every blob a staged release
/// cites staged too, and every whole copy it says the Forge holds.
pub fn check(out: &Path) -> Result<(), String> {
    let forge = out.join(ROOT);
    for folder in ["releases", "channels"] {
        let Ok(entries) = fs::read_dir(forge.join(folder)) else {
            continue;
        };
        for entry in entries {
            let path = entry.map_err(|err| err.to_string())?.path();
            if path.extension().is_some_and(|e| e == "json")
                && !path.with_extension("json.sig").is_file()
            {
                return Err(format!(
                    "{} is not signed: run `ship sign` first",
                    path.display()
                ));
            }
        }
    }
    let remote: BTreeSet<String> = fs::read_to_string(out.join(super::stage::REMOTE))
        .unwrap_or_default()
        .lines()
        .map(String::from)
        .collect();
    let mut missing = BTreeSet::new();
    for channel in CHANNELS {
        for release in staged(out, channel)? {
            for sha256 in release.cited() {
                if !forge.join("blobs").join(sha256).is_file() && !remote.contains(sha256) {
                    missing.insert(format!("{} cites {sha256}", release.version));
                }
            }
            for sha256 in release.whole() {
                if !forge.join("whole").join(sha256).is_file() {
                    missing.insert(format!("{} cites whole/{sha256}", release.version));
                }
            }
        }
    }
    match missing.into_iter().next() {
        None => Ok(()),
        Some(first) => Err(format!("a blob is not staged: {first}")),
    }
}

pub fn upload(options: &Options) -> Result<(), String> {
    if options.host.is_empty() {
        return Err("--host: where is the Forge?".into());
    }
    let prefix = options.prefix.trim_matches('/');
    if prefix.split('/').any(|part| part == "..") {
        return Err("the prefix stays in the Forge".into());
    }
    check(&options.out)?;
    for (command, (folder, _)) in commands(options).iter().zip(PASSES) {
        eprintln!("ship upload: {folder}");
        let status = Command::new(&command[0])
            .args(&command[1..])
            .status()
            .map_err(|err| format!("rsync: {err}"))?;
        if !status.success() {
            return Err(format!(
                "rsync of the {folder} failed ({status}): nothing after it was sent"
            ));
        }
    }
    Ok(())
}
