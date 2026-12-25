use std::{fs, path::Path, process::Command, time::Duration};

use super::{
    channel, check,
    manifest::{
        days_from_civil, utc_time, Channel, Encoding, Entry, Release, Stored, NIGHTLY_KEEP_DAYS,
    },
    sign::Key,
    stage, upload,
};
use crate::testing::Scratch;

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

fn run(command: &mut Command) {
    let out = command.output().expect("the tool runs");
    assert!(
        out.status.success(),
        "{command:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A key of its own, thrown away with the folder.
fn throwaway_key(scratch: &Scratch) -> Key {
    let path = scratch.root().join("key.pem");
    run(Command::new("openssl")
        .args(["genpkey", "-algorithm", "ed25519", "-out"])
        .arg(&path));
    Key::from_file(&path).unwrap()
}

/// Archives of three systems that share their data and differ by their binary, and a launcher.
fn dist(scratch: &Scratch, binary: &str) -> std::path::PathBuf {
    let dist = scratch.root().join("dist");
    fs::create_dir_all(&dist).unwrap();
    for (key, ending) in stage::ARCHIVES {
        let tree = scratch.root().join("tree").join(key);
        fs::create_dir_all(tree.join("bin")).unwrap();
        fs::create_dir_all(tree.join("data/content")).unwrap();
        fs::write(
            tree.join("data/content/blocks.ron"),
            "the same on every system\n".repeat(500),
        )
        .unwrap();
        fs::write(tree.join("data/noise.bin"), noise(64 * 1024)).unwrap();
        fs::write(tree.join("bin/rustcraft"), format!("{binary} for {key}")).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(
                tree.join("bin/rustcraft"),
                fs::Permissions::from_mode(0o755),
            )
            .unwrap();
        }
        let archive = dist.join(format!("rustcraft-nightly-{ending}"));
        if ending.ends_with(".zip") {
            run(Command::new("zip")
                .arg("-qr")
                .arg(&archive)
                .arg(".")
                .current_dir(&tree));
        } else {
            run(Command::new("tar")
                .arg("-czf")
                .arg(&archive)
                .arg("-C")
                .arg(&tree)
                .arg("."));
        }
    }
    for (_, name) in stage::LAUNCHERS {
        fs::write(dist.join(name), format!("launcher {name}")).unwrap();
    }
    dist
}

/// Bytes no compressor shrinks (xorshift).
fn noise(length: usize) -> Vec<u8> {
    let mut state = 0x2545_f491_4f6c_dd1du64;
    (0..length)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 24) as u8
        })
        .collect()
}

fn options(dist: &Path, out: &Path, version: &str) -> stage::Options {
    stage::Options {
        dist: dist.to_path_buf(),
        out: out.to_path_buf(),
        version: version.into(),
        channel: "nightly".into(),
        commit: Some(COMMIT.into()),
        built_at: Some("2026-12-14T03:00:00Z".into()),
        notes: None,
        protocol: Some(super::manifest::Protocol {
            id: 191,
            hash: 0x1234,
        }),
        world_format: Some(3),
        launcher_version: Some("0.5".into()),
        launch: None,
        zstd_level: 3,
        known: Default::default(),
        dry_run: false,
    }
}

fn entry(version: &str, built_at: &str) -> Entry {
    Entry {
        version: version.into(),
        built_at: built_at.into(),
        commit: COMMIT.into(),
        protocol: None,
        world_format: None,
        archives: Default::default(),
        launch: None,
    }
}

#[test]
fn a_release_staged_twice_is_the_same_and_sends_no_blob_again() {
    let scratch = Scratch::new();
    let dist = dist(&scratch, "build 1");
    let out = scratch.root().join("forge");
    let root = crate::repository();
    let (first, summary) =
        stage::stage(&root, options(&dist, &out, "0.29.0-nightly.20261214")).unwrap();
    assert_eq!(
        summary.new_blobs, summary.blobs,
        "the first stage writes every blob"
    );
    assert!(
        summary.shared_bytes > 0,
        "the data the systems share is counted"
    );
    // the data of every system is one blob
    let shared: Vec<&str> = first
        .platforms
        .values()
        .flat_map(|p| p.files.iter().flatten())
        .filter(|f| f.path == "data/content/blocks.ron")
        .map(|f| f.sha256.as_str())
        .collect();
    assert_eq!(shared.len(), stage::ARCHIVES.len());
    assert!(shared.windows(2).all(|pair| pair[0] == pair[1]));
    let binaries = first
        .platforms
        .values()
        .flat_map(|p| p.files.iter().flatten());
    assert!(binaries
        .filter(|f| f.path == "bin/rustcraft")
        .all(|f| f.executable));
    for sha256 in first.cited() {
        assert!(
            out.join("v1/blobs").join(sha256).is_file(),
            "{sha256} is staged"
        );
    }

    let manifest = out.join("v1/releases/0.29.0-nightly.20261214.json");
    let written = fs::read_to_string(&manifest).unwrap();
    let (again, summary) =
        stage::stage(&root, options(&dist, &out, "0.29.0-nightly.20261214")).unwrap();
    assert_eq!(again, first);
    assert_eq!(
        summary.new_blobs, 0,
        "a release staged again writes no blob"
    );
    assert_eq!(fs::read_to_string(&manifest).unwrap(), written);

    // the next night changes the binaries only: the data is not written again
    let night_2 = Scratch::new();
    let dist = self::dist(&night_2, "build 2");
    let (_, summary) =
        stage::stage(&root, options(&dist, &out, "0.29.0-nightly.20261215")).unwrap();
    assert!(summary.new_blobs < summary.blobs);
    assert!(summary.new_blobs > 0);
}

#[test]
fn a_dry_stage_writes_nothing() {
    let scratch = Scratch::new();
    let dist = dist(&scratch, "build");
    let out = scratch.root().join("forge");
    let mut dry = options(&dist, &out, "0.29.0-nightly.20261214");
    dry.dry_run = true;
    let (_, summary) = stage::stage(&crate::repository(), dry).unwrap();
    assert!(summary.new_blobs > 0);
    assert!(!out.join("v1").exists());
}

#[test]
fn a_stage_without_an_archive_of_every_system_is_refused() {
    let scratch = Scratch::new();
    let dist = dist(&scratch, "build");
    let (_, ending) = stage::ARCHIVES[0];
    fs::remove_file(dist.join(format!("rustcraft-nightly-{ending}"))).unwrap();
    let out = scratch.root().join("forge");
    let staged = stage::stage(
        &crate::repository(),
        options(&dist, &out, "0.29.0-nightly.20261214"),
    );
    assert!(staged.is_err());
}

#[test]
fn a_manifest_reads_back_as_it_was_written() {
    let scratch = Scratch::new();
    let dist = dist(&scratch, "build");
    let out = scratch.root().join("forge");
    let mut options = options(&dist, &out, "0.29.0-nightly.20261214");
    let notes = scratch.root().join("notes.md");
    fs::write(&notes, "- \"quoted\" and \\ and é\n\ttab").unwrap();
    options.notes = Some(notes);
    let (release, _) = stage::stage(&crate::repository(), options).unwrap();
    let text = release.to_json();
    assert_eq!(Release::parse(&text).unwrap(), release);
    let channel = Channel {
        channel: "nightly".into(),
        releases: vec![release.entry()],
        withdrawn: vec!["0.29.0-nightly.20261213".into()],
    };
    assert_eq!(Channel::parse(&channel.to_json()).unwrap(), channel);
    // a release is not read as a channel
    assert!(Channel::parse(&text).is_err());
}

#[test]
fn a_manifest_of_a_newer_schema_is_refused() {
    let text = "{\"schema\": 2, \"kind\": \"channel\", \"channel\": \"nightly\", \"releases\": []}";
    assert!(Channel::parse(text).is_err());
}

#[test]
fn the_upload_sends_the_blobs_then_the_releases_then_the_channels() {
    let options = upload::Options {
        out: "/stage".into(),
        host: "forge.example".into(),
        user: "forge".into(),
        prefix: "test/".into(),
        ..Default::default()
    };
    let commands = upload::commands(&options);
    let folders: Vec<&str> = commands
        .iter()
        .map(|command| {
            let include = command
                .iter()
                .rev()
                .find(|arg| arg.starts_with("--include="))
                .unwrap();
            include
                .trim_start_matches("--include=/v1/")
                .trim_end_matches("/*")
        })
        .collect();
    assert_eq!(folders, ["blobs", "whole", "releases", "channels"]);
    for command in &commands[..3] {
        assert!(
            command.iter().any(|i: &String| i == "--ignore-existing"),
            "blobs, whole copies and releases never change"
        );
    }
    for command in &commands {
        assert_eq!(command.last().unwrap(), "forge@forge.example:test/");
        assert!(
            !command.iter().any(|arg| arg.starts_with("--delete")),
            "an upload deletes nothing"
        );
        // the parts of files are left out before anything is taken in
        let exclude = command
            .iter()
            .position(|arg| arg == "--exclude=.*")
            .unwrap();
        let include = command
            .iter()
            .position(|arg| arg.starts_with("--include"))
            .unwrap();
        assert!(exclude < include);
    }
    let dry = upload::commands(&upload::Options {
        dry_run: true,
        ..options
    });
    assert!(dry
        .iter()
        .all(|command| command.iter().any(|i: &String| i == "--dry-run")));
}

/// An upload that finds another sender in the Forge comes back for its turn; one that fails for
/// another reason, or always finds it busy, ends.
#[cfg(unix)]
#[test]
fn an_upload_waits_for_its_turn_while_the_forge_is_busy() {
    let scratch = Scratch::new();
    let calls = scratch.root().join("calls");
    let send = |script: &str| {
        let _ = fs::remove_file(&calls);
        let script = format!("echo >> {}; {script}", calls.display());
        let status =
            upload::send(&["sh".into(), "-c".into(), script], Duration::ZERO).expect("sh runs");
        (
            status.success(),
            fs::read_to_string(&calls).unwrap().lines().count(),
        )
    };
    let busy = "echo 'Another instance of rrsync is already accessing this directory.' >&2; exit 1";
    let turn = format!("[ $(wc -l < {}) = 3 ] || {{ {busy}; }}", calls.display());
    assert_eq!(send(&turn), (true, 3));
    assert_eq!(send("echo 'no route to host' >&2; exit 1"), (false, 1));
    let (sent, tries) = send(busy);
    assert!(!sent && tries > 1, "{tries} tries");
}

#[test]
fn nothing_unsigned_or_citing_a_missing_blob_is_uploaded() {
    let scratch = Scratch::new();
    let dist = dist(&scratch, "build");
    let out = scratch.root().join("forge");
    let (release, _) = stage::stage(
        &crate::repository(),
        options(&dist, &out, "0.29.0-nightly.20261214"),
    )
    .unwrap();
    assert!(
        upload::check(&out).is_err(),
        "an unsigned release is refused"
    );
    let key = throwaway_key(&scratch);
    super::sign_all(&out, &key, false).unwrap();
    upload::check(&out).unwrap();
    fs::remove_file(
        out.join("v1/blobs")
            .join(&release.platforms["linux-x86_64"].archive.sha256),
    )
    .unwrap();
    assert!(
        upload::check(&out).is_err(),
        "a release whose blob is missing is refused"
    );
}

#[test]
fn a_nightly_leaves_its_channel_after_the_retention_and_a_stable_never() {
    let newest_day = days_from_civil(2026, 12, 30);
    let time = |days_before: i64| utc_time((newest_day - days_before) * 86_400 + 3 * 3600);
    let nightly = Channel {
        channel: "nightly".into(),
        releases: vec![
            entry("0.29.0-nightly.old", &time(NIGHTLY_KEEP_DAYS + 1)),
            entry("0.29.0-nightly.kept", &time(NIGHTLY_KEEP_DAYS)),
        ],
        withdrawn: vec![],
    };
    let next = nightly
        .next(&[entry("0.29.0-nightly.new", &time(0))], &[])
        .unwrap();
    let versions: Vec<&str> = next.releases.iter().map(|e| e.version.as_str()).collect();
    assert_eq!(versions, ["0.29.0-nightly.new", "0.29.0-nightly.kept"]);

    let stable = Channel {
        channel: "stable".into(),
        releases: vec![entry("0.1.0", &time(3000))],
        withdrawn: vec![],
    };
    let next = stable.next(&[entry("0.29.0", &time(0))], &[]).unwrap();
    assert_eq!(next.releases.len(), 2, "a stable release stays for good");
    assert_eq!(next.releases[0].version, "0.29.0", "newest first");
}

#[test]
fn a_withdrawn_nightly_is_never_put_back() {
    let day = |d: u32| format!("2026-12-{d:02}T03:00:00Z");
    let channel = Channel {
        channel: "nightly".into(),
        releases: vec![
            entry("0.29.0-nightly.20261213", &day(13)),
            entry("0.29.0-nightly.20261214", &day(14)),
        ],
        withdrawn: vec![],
    };
    let broken = "0.29.0-nightly.20261214".to_string();
    let next = channel.next(&[], std::slice::from_ref(&broken)).unwrap();
    assert!(next.releases.iter().all(|e| e.version != broken));
    assert!(next.withdrawn.contains(&broken));
    // the same release staged again, the next run keeps it out
    let again = next.next(&[entry(&broken, &day(14))], &[]).unwrap();
    assert!(again.releases.iter().all(|e| e.version != broken));
    // and forgets it once its day is out of the window
    let late = again
        .next(&[entry("0.29.0-nightly.20261231", &day(31))], &[])
        .unwrap();
    assert!(late.withdrawn.is_empty());
}

#[test]
fn the_signatures_hold_and_a_changed_manifest_is_refused() {
    let scratch = Scratch::new();
    let dist = dist(&scratch, "build");
    let out = scratch.root().join("forge");
    stage::stage(
        &crate::repository(),
        options(&dist, &out, "0.29.0-nightly.20261214"),
    )
    .unwrap();
    let key = throwaway_key(&scratch);
    let public = key.public_hex().unwrap();
    channel::channel(&channel::Options {
        out: out.clone(),
        channel: "nightly".into(),
        new: true,
        public_key: public.clone(),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(super::sign_all(&out, &key, false).unwrap(), 2);
    assert!(
        super::verify_all(&out, &public).unwrap() > 2,
        "the launchers are signed too"
    );

    // another key
    let other = Scratch::new();
    let other_key = throwaway_key(&other);
    assert!(super::verify_all(&out, &other_key.public_hex().unwrap()).is_err());

    // a channel changed after it was signed
    let path = out.join("v1/channels/nightly.json");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(
        &path,
        text.replace("\"withdrawn\": []", "\"withdrawn\": [\"x\"]"),
    )
    .unwrap();
    assert!(super::verify_all(&out, &public).is_err());
    fs::write(&path, &text).unwrap();
    super::verify_all(&out, &public).unwrap();

    // a channel of now read back with its signature, refused under another key
    let from = channel::Options {
        out: out.clone(),
        channel: "nightly".into(),
        from: Some(path.clone()),
        public_key: public.clone(),
        dry_run: true,
        ..Default::default()
    };
    channel::channel(&from).unwrap();
    let refused = channel::Options {
        public_key: other_key.public_hex().unwrap(),
        ..from
    };
    assert!(channel::channel(&refused).is_err());
}

#[test]
fn a_manifest_signature_never_passes_for_a_launcher_signature() {
    let scratch = Scratch::new();
    let key = throwaway_key(&scratch);
    let public = key.public_hex().unwrap();
    let sha = "ab".repeat(32);
    let manifest = super::manifest::signed_message("releases/0.5.json", &sha);
    let signature = key.sign(&manifest).unwrap();
    assert!(super::sign::verify(&public, &manifest, &signature).unwrap());
    for platform in ["linux-x86_64", "releases/0.5.json"] {
        let launcher = super::manifest::launcher_message("0.5", platform, &sha);
        assert_ne!(launcher, manifest);
        assert!(!super::sign::verify(&public, &launcher, &signature).unwrap());
    }
    // the path is signed: a release cannot be offered as a channel
    let as_channel = super::manifest::signed_message("channels/nightly.json", &sha);
    assert!(!super::sign::verify(&public, &as_channel, &signature).unwrap());
}

#[test]
fn a_time_is_written_back_to_its_day() {
    for (y, m, d) in [(1970, 1, 1), (2000, 2, 29), (2026, 12, 14), (2100, 3, 1)] {
        let time = utc_time(days_from_civil(y, m, d) * 86_400 + 3723);
        assert_eq!(time, format!("{y:04}-{m:02}-{d:02}T01:02:03Z"));
        assert_eq!(
            super::manifest::day_of(&time).unwrap(),
            days_from_civil(y, m, d)
        );
    }
}

/// The content of the blob `sha256` of the staged Forge `out`, decoded.
fn decoded(out: &Path, sha256: &str, stored: Stored) -> Vec<u8> {
    let path = out.join("v1/blobs").join(sha256);
    assert_eq!(fs::metadata(&path).unwrap().len(), stored.size);
    match stored.encoding {
        Encoding::Identity => fs::read(path).unwrap(),
        Encoding::Zstd => {
            let out = Command::new("zstd")
                .arg("-dcq")
                .arg(&path)
                .output()
                .unwrap();
            assert!(out.status.success());
            out.stdout
        }
    }
}

#[test]
fn a_blob_is_compressed_only_when_that_saves_enough_and_decodes_to_its_content() {
    let scratch = Scratch::new();
    let dist = dist(&scratch, "build");
    let out = scratch.root().join("forge");
    let (release, summary) = stage::stage(
        &crate::repository(),
        options(&dist, &out, "0.29.0-nightly.20261214"),
    )
    .unwrap();
    assert!(summary.stored_bytes < summary.blob_bytes);
    let linux = &release.platforms["linux-x86_64"];
    let data = linux
        .files
        .iter()
        .flatten()
        .find(|f| f.path.ends_with("blocks.ron"))
        .unwrap();
    assert_eq!(data.stored.encoding, Encoding::Zstd, "text compresses");
    assert!(data.stored.size < data.size);
    // what compresses by less than the threshold is kept as it is
    let noise = linux
        .files
        .iter()
        .flatten()
        .find(|f| f.path.ends_with("noise.bin"))
        .unwrap();
    assert_eq!(noise.stored, Stored::identity(noise.size));
    for platform in release.platforms.values() {
        for file in platform.files.iter().flatten() {
            let content = decoded(&out, &file.sha256, file.stored);
            assert_eq!(
                super::sha256::of_bytes(&content),
                file.sha256,
                "{}",
                file.path
            );
            assert_eq!(content.len() as u64, file.size);
        }
    }
    // the manifest says it, and reads it back
    assert_eq!(Release::parse(&release.to_json()).unwrap(), release);
}

#[test]
fn a_blob_the_forge_holds_is_neither_staged_nor_sent_again() {
    let scratch = Scratch::new();
    let dist = dist(&scratch, "build");
    let first = scratch.root().join("first");
    let (before, _) = stage::stage(
        &crate::repository(),
        options(&dist, &first, "0.29.0-nightly.20261214"),
    )
    .unwrap();

    let out = scratch.root().join("forge");
    let mut next = options(&dist, &out, "0.29.0-nightly.20261215");
    next.known = before.stored();
    let (release, summary) = stage::stage(&crate::repository(), next).unwrap();
    assert_eq!(summary.new_blobs, 0);
    assert_eq!(summary.remote_blobs, summary.blobs);
    assert_eq!(
        release.stored(),
        before.stored(),
        "stored as the Forge stores them"
    );
    for sha256 in release.cited() {
        assert!(!out.join("v1/blobs").join(sha256).exists());
    }
    let key = throwaway_key(&scratch);
    super::sign_all(&out, &key, false).unwrap();
    upload::check(&out).unwrap();
    // without the list of what the Forge holds, the release would cite missing blobs
    fs::remove_file(out.join(stage::REMOTE)).unwrap();
    assert!(upload::check(&out).is_err());
}

fn release(version: &str, channel: &str, built_at: &str) -> Release {
    Release {
        version: version.into(),
        channel: channel.into(),
        commit: COMMIT.into(),
        built_at: built_at.into(),
        protocol: None,
        world_format: None,
        notes: String::new(),
        platforms: Default::default(),
        launcher: None,
        launch: None,
    }
}

#[test]
fn a_withdrawn_release_restored_comes_back_first_when_it_is_the_newest() {
    let stable = Channel {
        channel: "stable".into(),
        releases: vec![entry("0.29.0", "2026-12-16T10:00:00Z")],
        withdrawn: vec![],
    };
    let newest = release("0.30.0", "stable", "2026-12-20T10:00:00Z");
    let added = stable.next(&[newest.entry()], &[]).unwrap();
    let pulled = added.next(&[], &["0.30.0".to_string()]).unwrap();
    assert_eq!(
        pulled.releases[0].version, "0.29.0",
        "the one before is offered"
    );

    let back = channel::restored(&pulled, &newest).unwrap();
    assert_eq!(
        back.releases[0].version, "0.30.0",
        "the newest is offered first again"
    );
    assert!(back.withdrawn.is_empty(), "a run of `channel` keeps it");
    assert!(back.releases.iter().any(|e| e.version == "0.29.0"));
    // a later publication does not take it out again
    let later = back.next(&[], &[]).unwrap();
    assert_eq!(later.releases[0].version, "0.30.0");
}

#[test]
fn an_older_release_restored_goes_back_to_its_place_by_date() {
    let day = |d: u32| format!("2026-12-{d:02}T03:00:00Z");
    let nightly = Channel {
        channel: "nightly".into(),
        releases: vec![
            entry("0.30.0-nightly.20261216", &day(16)),
            entry("0.30.0-nightly.20261214", &day(14)),
        ],
        withdrawn: vec!["0.30.0-nightly.20261215".into()],
    };
    let back = channel::restored(
        &nightly,
        &release("0.30.0-nightly.20261215", "nightly", &day(15)),
    )
    .unwrap();
    let versions: Vec<&str> = back.releases.iter().map(|e| e.version.as_str()).collect();
    assert_eq!(
        versions,
        [
            "0.30.0-nightly.20261216",
            "0.30.0-nightly.20261215",
            "0.30.0-nightly.20261214"
        ]
    );
}

#[test]
fn a_release_never_withdrawn_or_out_of_the_retention_is_not_restored() {
    let day = |d: u32| format!("2026-12-{d:02}T03:00:00Z");
    let nightly = Channel {
        channel: "nightly".into(),
        releases: vec![entry("0.30.0-nightly.20261230", &day(30))],
        withdrawn: vec!["0.30.0-nightly.20261201".into()],
    };
    // never published in that channel, or listed still
    assert!(channel::restored(&nightly, &release("0.30.0", "stable", &day(29))).is_err());
    assert!(channel::restored(
        &nightly,
        &release("0.30.0-nightly.20261230", "nightly", &day(30))
    )
    .is_err());
    // its day is past the window: put back, it would leave at once
    assert!(channel::restored(
        &nightly,
        &release("0.30.0-nightly.20261201", "nightly", &day(1))
    )
    .is_err());
}

fn protocol(hash: u64) -> Option<super::manifest::Protocol> {
    Some(super::manifest::Protocol { id: 200, hash })
}

fn facts_from_nightly(nightly: Release) -> check::Facts {
    check::Facts {
        channels: vec![
            Channel {
                channel: "stable".into(),
                releases: vec![entry("0.29.0", "2026-12-16T10:00:00Z")],
                withdrawn: vec![],
            },
            Channel {
                channel: "nightly".into(),
                releases: vec![nightly.entry()],
                withdrawn: vec![],
            },
        ],
        nightly: Some((nightly.version.clone(), Some(nightly))),
        ..Default::default()
    }
}

fn version(text: &str) -> crate::release::Version {
    crate::release::Version::parse(text).unwrap()
}

#[test]
fn a_release_from_a_nightly_of_the_forge_is_made_from_its_commit() {
    let nightly = release("0.30.0-nightly.20261216", "nightly", "2026-12-16T03:00:00Z");
    let allowed = check::check(&version("0.30"), &facts_from_nightly(nightly)).unwrap();
    assert_eq!(allowed.commit.as_deref(), Some(COMMIT));
}

#[test]
fn a_version_on_the_forge_already_or_a_missing_or_withdrawn_nightly_is_refused() {
    let nightly = release("0.30.0-nightly.20261216", "nightly", "2026-12-16T03:00:00Z");
    // 0.29 is listed in the stable channel
    assert!(check::check(&version("0.29"), &facts_from_nightly(nightly.clone())).is_err());
    let mut facts = facts_from_nightly(nightly.clone());
    facts.channels[0].withdrawn.push("0.30.0".into());
    assert!(
        check::check(&version("0.30"), &facts).is_err(),
        "a withdrawn number is used"
    );

    let mut facts = facts_from_nightly(nightly.clone());
    facts.nightly = Some((nightly.version.clone(), None));
    assert!(
        check::check(&version("0.30"), &facts).is_err(),
        "not on the Forge"
    );

    let mut facts = facts_from_nightly(nightly.clone());
    facts.channels[1].releases.clear();
    facts.channels[1].withdrawn.push(nightly.version.clone());
    assert!(check::check(&version("0.30"), &facts).is_err(), "withdrawn");

    let stable = release("0.30.0-nightly.20261216", "stable", "2026-12-16T03:00:00Z");
    assert!(check::check(&version("0.30"), &facts_from_nightly(stable)).is_err());
}

#[test]
fn a_patch_keeps_the_protocol_of_the_stable_it_corrects() {
    let mut nightly = release("0.30.0-nightly.20261216", "nightly", "2026-12-16T03:00:00Z");
    nightly.protocol = protocol(1);
    let mut corrected = release("0.29.0", "stable", "2026-12-16T10:00:00Z");
    corrected.protocol = protocol(1);
    let mut facts = facts_from_nightly(nightly.clone());
    facts.corrected = Some(corrected.clone());
    assert!(check::check(&version("0.29.1"), &facts).is_ok());

    nightly.protocol = protocol(2);
    let mut facts = facts_from_nightly(nightly.clone());
    facts.corrected = Some(corrected);
    assert!(
        check::check(&version("0.29.1"), &facts).is_err(),
        "another protocol"
    );

    // a new minor version may change it
    assert!(check::check(&version("0.30"), &facts_from_nightly(nightly.clone())).is_ok());

    // without the stable it corrects, nothing can be compared
    assert!(check::check(&version("0.29.1"), &facts_from_nightly(nightly)).is_err());
}

#[test]
fn a_file_a_browser_downloads_stored_compressed_gets_a_copy_as_it_is() {
    let scratch = Scratch::new();
    let dist = dist(&scratch, "build");
    // a launcher that compresses well, and installers of which one does not
    for (_, name) in stage::LAUNCHERS {
        fs::write(dist.join(name), format!("launcher {name}\n").repeat(4000)).unwrap();
    }
    let [(_, compressible), (_, incompressible)] = stage::INSTALLERS;
    fs::write(dist.join(compressible), "installer\n".repeat(4000)).unwrap();
    fs::write(dist.join(incompressible), noise(64 * 1024)).unwrap();
    let out = scratch.root().join("forge");
    let (release, _) = stage::stage(
        &crate::repository(),
        options(&dist, &out, "0.29.0-nightly.20261214"),
    )
    .unwrap();
    let launcher = release.launcher.as_ref().expect("a launcher");
    let whole: Vec<&super::manifest::Blob> = launcher
        .files
        .values()
        .map(|file| &file.blob)
        .chain(launcher.installers.values())
        .chain(release.platforms.values().map(|p| &p.archive))
        .collect();
    assert!(whole.iter().any(|blob| blob.whole), "a file compressed");
    assert!(whole.iter().any(|blob| !blob.whole), "a file as it is");
    for blob in whole {
        let copy = out.join("v1/whole").join(&blob.sha256);
        assert_eq!(
            blob.whole,
            blob.stored.encoding == Encoding::Zstd,
            "{}: a copy only beside a compressed blob",
            blob.name
        );
        assert_eq!(copy.is_file(), blob.whole, "{}", blob.name);
        if blob.whole {
            assert_eq!(
                super::sha256::of_file(&copy).unwrap(),
                (blob.sha256.clone(), blob.size),
                "{}: the copy is the content as it is",
                blob.name
            );
        }
    }
    // the manifest says it, and reads it back
    assert_eq!(Release::parse(&release.to_json()).unwrap(), release);
    assert!(release.to_json().contains("\"whole\": true"));
}

#[test]
fn a_release_whose_whole_copy_is_missing_is_not_uploaded() {
    let scratch = Scratch::new();
    let dist = dist(&scratch, "build");
    for (_, name) in stage::LAUNCHERS {
        fs::write(dist.join(name), format!("launcher {name}\n").repeat(4000)).unwrap();
    }
    let out = scratch.root().join("forge");
    let (release, _) = stage::stage(
        &crate::repository(),
        options(&dist, &out, "0.29.0-nightly.20261214"),
    )
    .unwrap();
    let key = throwaway_key(&scratch);
    super::sign_all(&out, &key, false).unwrap();
    upload::check(&out).unwrap();
    let first = release.whole()[0];
    fs::remove_file(out.join("v1/whole").join(first)).unwrap();
    assert!(upload::check(&out).is_err());
}

/// The archives of Linux and Windows of an older version, as its time made them: `bin/<binary>`
/// (`.exe` on Windows) and `data/`.
fn older_dist(scratch: &Scratch, binary: &str) -> std::path::PathBuf {
    let dist = scratch.root().join("older-dist");
    fs::create_dir_all(&dist).unwrap();
    for (key, ending) in stage::OLDER_ARCHIVES {
        let tree = scratch.root().join("older-tree").join(key);
        fs::create_dir_all(tree.join("bin")).unwrap();
        fs::create_dir_all(tree.join("data/graphics")).unwrap();
        fs::write(tree.join("data/graphics/atlas.png"), "textures of then").unwrap();
        let name = if key.starts_with("windows") {
            format!("bin/{binary}.exe")
        } else {
            format!("bin/{binary}")
        };
        fs::write(tree.join(&name), format!("{binary} for {key}")).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(tree.join(&name), fs::Permissions::from_mode(0o755)).unwrap();
        }
        let archive = dist.join(format!("rustcraft-v0.7-{ending}"));
        if ending.ends_with(".zip") {
            run(Command::new("zip")
                .arg("-qr")
                .arg(&archive)
                .arg(".")
                .current_dir(&tree));
        } else {
            run(Command::new("tar")
                .arg("-czf")
                .arg(&archive)
                .arg("-C")
                .arg(&tree)
                .arg("."));
        }
    }
    dist
}

fn older_launch(binary: &str) -> super::manifest::Launch {
    super::manifest::Launch {
        binary: format!("bin/{binary}"),
        game_folder: super::manifest::CWD.into(),
        assets_folder: None,
        solo_only: true,
        state: super::manifest::LaunchState::Ok,
        reason: None,
        patches: vec!["0001-pin-a-crate.patch".into()],
    }
}

fn older_options(dist: &Path, out: &Path, launch: super::manifest::Launch) -> stage::Options {
    stage::Options {
        channel: "older".into(),
        protocol: None,
        world_format: None,
        launcher_version: None,
        launch: Some(launch),
        built_at: Some("2024-11-25T21:00:00Z".into()),
        ..options(dist, out, "0.7.0")
    }
}

#[test]
fn an_older_version_is_listed_with_how_it_starts() {
    let scratch = Scratch::new();
    let dist = older_dist(&scratch, "minecraft-rust");
    let out = scratch.root().join("forge");
    let launch = older_launch("minecraft-rust");
    let (release, _) = stage::stage(
        &crate::repository(),
        older_options(&dist, &out, launch.clone()),
    )
    .unwrap();
    // Linux and Windows only, and nothing of a version that joins a server
    let platforms: Vec<&str> = release.platforms.keys().map(String::as_str).collect();
    assert_eq!(
        platforms,
        stage::OLDER_ARCHIVES.map(|(key, _)| key).to_vec()
    );
    assert!(release.protocol.is_none() && release.launcher.is_none());
    let text = fs::read_to_string(out.join("v1/releases/0.7.0.json")).unwrap();
    assert_eq!(Release::parse(&text).unwrap().launch, Some(launch.clone()));

    // the first list of the older versions is written, and carries the block too
    let key = throwaway_key(&scratch);
    let next = channel::channel(&channel::Options {
        out: out.clone(),
        channel: "older".into(),
        new: true,
        public_key: key.public_hex().unwrap(),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(next.releases.len(), 1);
    let text = fs::read_to_string(out.join("v1/channels/older.json")).unwrap();
    let listed = Channel::parse(&text).unwrap();
    assert_eq!(listed.releases[0].launch, Some(launch));
    super::sign_all(&out, &key, false).unwrap();
    super::verify_all(&out, &key.public_hex().unwrap()).unwrap();
    upload::check(&out).unwrap();
}

#[test]
fn an_older_version_whose_archive_lacks_its_binary_is_refused() {
    let scratch = Scratch::new();
    let dist = older_dist(&scratch, "minecraft-rust");
    let out = scratch.root().join("forge");
    let staged = stage::stage(
        &crate::repository(),
        older_options(&dist, &out, older_launch("rustcraft")),
    );
    assert!(staged.is_err());
}

#[test]
fn an_unavailable_older_version_is_listed_without_archives_and_says_why() {
    let scratch = Scratch::new();
    let empty = scratch.root().join("empty");
    fs::create_dir_all(&empty).unwrap();
    let out = scratch.root().join("forge");
    let mut launch = older_launch("rust-32");
    launch.state = super::manifest::LaunchState::Unavailable;
    // without its reason, refused
    assert!(stage::stage(
        &crate::repository(),
        older_options(&empty, &out, launch.clone())
    )
    .is_err());
    launch.reason = Some("does not build with the crates of its time".into());
    let (release, _) =
        stage::stage(&crate::repository(), older_options(&empty, &out, launch)).unwrap();
    assert!(release.platforms.is_empty());
    // one that runs is never kept without an archive
    let runs = older_launch("rust-32");
    assert!(stage::stage(&crate::repository(), older_options(&empty, &out, runs)).is_err());
}

#[test]
fn a_launch_block_is_for_an_older_version_and_stays_in_the_installation() {
    let scratch = Scratch::new();
    let dist = dist(&scratch, "build");
    let out = scratch.root().join("forge");
    let mut nightly = options(&dist, &out, "0.29.0-nightly.20261214");
    nightly.launch = Some(older_launch("rustcraft"));
    assert!(stage::stage(&crate::repository(), nightly).is_err());

    for binary in ["../bin/x", "/bin/x", "bin/x.exe", "bin\\x", "C:/x", ""] {
        let mut launch = older_launch("x");
        launch.binary = binary.into();
        assert!(launch.check().is_err(), "{binary} is refused");
    }
    let mut launch = older_launch("x");
    launch.game_folder = "--elsewhere".into();
    assert!(launch.check().is_err());
    let mut launch = older_launch("x");
    launch.patches = vec!["../../etc/passwd".into()];
    assert!(launch.check().is_err());
}
