//! Downloads a build of the CI, checks it and puts it under `versions/<version>`: from the
//! Forge file by file, each file a blob of the store `blobs/` shared by every version, so that an
//! update downloads only the files that changed; else, or when that fails, its archive whole.

use std::{
    collections::HashSet,
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Mutex,
    },
    time::Duration,
};

use sha2::{Digest, Sha256};

use crate::{
    forge::{Forge, InstalledFile},
    i18n::{self, Texts},
    index::{Build, File},
    net,
    paths::Layout,
};

/// Locked in `versions/`, shared by every install under way, of this launcher and of another one
/// open beside it: the system frees it when a launcher stops, however it stops.
const INSTALLING: &str = ".installing";
/// The end of the name of the folder a version is put together in.
const PARTIAL: &str = ".partial";
/// Written in a version's folder once it is whole: a folder without it is removed and redone.
const COMPLETE: &str = ".complete";
/// The index's entry of the version, kept beside it: what the launcher knows of it offline.
const BUILD: &str = "build.json";
/// Whether the game takes `--official`, asked once to its `--help`.
const OFFICIAL_FLAG: &str = ".official-flag";
/// Whether the game takes `--join-friend`, asked once to its `--help`.
const JOIN_FRIEND_FLAG: &str = ".join-friend-flag";
/// The SHA-256 of every file of a version installed from the Forge, one a line: what the store
/// keeps for it.
const FILES: &str = ".files";

/// How many times a file of a version is asked for before its archive is taken instead, and how
/// long to wait before asking again, longer each time.
const TRIES: u32 = 3;
const TRY_AGAIN: Duration = Duration::from_millis(500);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stage {
    Waiting,
    Downloading,
    Verifying,
    Unpacking,
    Done,
    Cancelled,
    Failed(String),
}

/// What an install does, read by the interface while a thread works.
#[derive(Debug)]
pub struct Progress {
    pub done: AtomicU64,
    pub total: AtomicU64,
    pub cancel: AtomicBool,
    stage: Mutex<Stage>,
}

impl Default for Progress {
    fn default() -> Self {
        Self {
            done: AtomicU64::new(0),
            total: AtomicU64::new(0),
            cancel: AtomicBool::new(false),
            stage: Mutex::new(Stage::Waiting),
        }
    }
}

impl Progress {
    pub fn stage(&self) -> Stage {
        self.stage.lock().unwrap().clone()
    }
    pub fn set(&self, stage: Stage) {
        *self.stage.lock().unwrap() = stage;
    }
    pub fn fraction(&self) -> f32 {
        let total = self.total.load(Ordering::Relaxed);
        if total == 0 {
            0.0
        } else {
            self.done.load(Ordering::Relaxed) as f32 / total as f32
        }
    }
    fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }
}

#[derive(Debug)]
pub enum Error {
    NoBuildForThisSystem,
    Checksum,
    /// A launcher without the CI's valid signature.
    Signature,
    Cancelled,
    NoGameInArchive,
    Network(String),
    Io(io::Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::NoBuildForThisSystem => write!(f, "no build of this version for this system"),
            Error::Checksum => write!(f, "the download is damaged (SHA-256 differs)"),
            Error::Signature => write!(f, "the signature of the new launcher is missing or wrong"),
            Error::Cancelled => write!(f, "cancelled"),
            Error::NoGameInArchive => write!(f, "the archive holds no game"),
            Error::Network(e) => write!(f, "network: {e}"),
            Error::Io(e) => write!(f, "{e}"),
        }
    }
}

impl Error {
    /// What the player reads, in their language. The words of the system or of the network layer
    /// stay as they are.
    pub fn text(&self, t: &Texts) -> String {
        match self {
            Error::NoBuildForThisSystem => t.no_build_for_system.into(),
            Error::Checksum => t.error_damaged.into(),
            Error::Signature => t.error_signature.into(),
            Error::NoGameInArchive => t.error_no_game.into(),
            Error::Network(e) => i18n::fill(t.error_network, &[e]),
            Error::Io(e) if e.kind() == io::ErrorKind::StorageFull => t.error_disk_full.into(),
            // never shown: the player asked for it
            Error::Cancelled | Error::Io(_) => self.to_string(),
        }
    }
}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Error::Io(e)
    }
}

impl From<ureq::Error> for Error {
    fn from(e: ureq::Error) -> Self {
        match e {
            ureq::Error::Io(e) => Error::Network(e.to_string()),
            e => Error::Network(e.to_string()),
        }
    }
}

pub fn is_installed(layout: &Layout, version: &str) -> bool {
    layout.version(version).join(COMPLETE).is_file()
}

/// The versions installed whole, newest first.
pub fn installed(layout: &Layout) -> Vec<String> {
    let mut versions: Vec<String> = fs::read_dir(layout.versions())
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().join(COMPLETE).is_file())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    versions.sort_by(|a, b| crate::index::compare_versions(b, a));
    versions
}

/// The size of a folder, in bytes.
pub fn size_of(path: &Path) -> u64 {
    fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| match entry.file_type() {
            Ok(kind) if kind.is_dir() => size_of(&entry.path()),
            _ => entry.metadata().map(|m| m.len()).unwrap_or(0),
        })
        .sum()
}

/// The index's entry of an installed version.
pub fn build_of(layout: &Layout, version: &str) -> Option<Build> {
    build_in(&layout.version(version))
}

/// The index's entry kept in the folder of an installed version.
pub fn build_in(folder: &Path) -> Option<Build> {
    let text = fs::read_to_string(folder.join(BUILD)).ok()?;
    serde_json::from_str(&text).ok()
}

/// Whether the game in `folder` takes `--official` (builds older than the launcher do not, and
/// refuse an argument they do not know). Asked to its `--help` once, then remembered.
pub fn takes_official_flag(folder: &Path) -> bool {
    takes_flag(folder, "--official", OFFICIAL_FLAG)
}

/// Whether the game in `folder` takes `--join-friend` (builds older than 12 December 2026 do
/// not). Asked to its `--help` once, then remembered.
pub fn takes_join_friend_flag(folder: &Path) -> bool {
    takes_flag(folder, "--join-friend", JOIN_FRIEND_FLAG)
}

/// Whether the `--help` of the game in `folder` names `flag`, remembered in the file
/// `remembered` of the folder.
fn takes_flag(folder: &Path, flag: &str, remembered: &str) -> bool {
    let remembered = folder.join(remembered);
    if let Ok(text) = fs::read_to_string(&remembered) {
        return text.trim() == "yes";
    }
    // An older version may know no `--help` and open its window instead: it takes none of the
    // flags of today's game
    if build_in(folder).is_some_and(|b| b.launch.is_some()) {
        return false;
    }
    let Ok(mut child) = std::process::Command::new(crate::paths::game_binary(folder))
        .arg("--help")
        .current_dir(folder)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
    else {
        return false;
    };
    let mut help = String::new();
    if let Some(mut out) = child.stdout.take() {
        let _ = out.read_to_string(&mut help);
    }
    let _ = child.wait();
    let takes = help
        .split(|c: char| c.is_whitespace() || c == ',' || c == '=')
        .any(|word| word == flag);
    let _ = fs::write(remembered, if takes { "yes" } else { "no" });
    takes
}

pub fn remove(layout: &Layout, version: &str) -> io::Result<()> {
    let folder = layout.version(version);
    if folder.exists() {
        fs::remove_dir_all(folder)?;
    }
    prune_store(layout);
    Ok(())
}

/// The file `INSTALLING`, opened to be locked.
fn installing_file(layout: &Layout) -> io::Result<fs::File> {
    fs::create_dir_all(layout.versions())?;
    fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(layout.versions().join(INSTALLING))
}

/// Says that a version is being installed, from its first download to its end, until the file is
/// dropped. A folder that cannot be locked does not stop the install.
fn installing(layout: &Layout) -> Option<fs::File> {
    let file = installing_file(layout).ok()?;
    file.lock_shared().ok()?;
    Some(file)
}

/// Runs `clean` unless a version is being installed; none starts before it ends.
fn unless_installing(layout: &Layout, clean: impl FnOnce()) {
    let file = installing_file(layout);
    if let Ok(file) = &file {
        if matches!(file.try_lock(), Err(fs::TryLockError::WouldBlock)) {
            return;
        }
    }
    clean();
}

/// Removes what the installs that never ended left in `versions/` (a full disk, a launcher
/// stopped halfway): at start. The blobs they received stay in the store, for the next try.
pub fn remove_unfinished(layout: &Layout) {
    unless_installing(layout, || remove_partials(layout));
}

fn remove_partials(layout: &Layout) {
    for entry in fs::read_dir(layout.versions())
        .into_iter()
        .flatten()
        .flatten()
    {
        if entry.file_name().to_string_lossy().ends_with(PARTIAL) {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

/// Removes from the store the blobs no installed version lists. Not while a version is being
/// installed: its blobs are not listed yet.
pub fn prune_store(layout: &Layout) {
    unless_installing(layout, || {
        remove_partials(layout);
        remove_unlisted_blobs(layout);
    });
}

fn remove_unlisted_blobs(layout: &Layout) {
    let kept: HashSet<String> = fs::read_dir(layout.versions())
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| fs::read_to_string(entry.path().join(FILES)).ok())
        .flat_map(|text| text.lines().map(str::to_string).collect::<Vec<_>>())
        .collect();
    for blob in fs::read_dir(layout.blobs()).into_iter().flatten().flatten() {
        let name = blob.file_name().to_string_lossy().into_owned();
        if !kept.contains(&name) {
            let _ = fs::remove_file(blob.path());
        }
    }
}

/// What installing `build` downloads: from the Forge, the blobs the store lacks (when its release
/// was read already), else its archive.
pub fn download_size(layout: &Layout, build: &Build) -> Option<u64> {
    if let Some(release) =
        Forge::of(build, &layout.cache()).and_then(|forge| forge.cached_release(&build.version))
    {
        if let Some(files) = release
            .platforms
            .get(crate::paths::platform_key())
            .and_then(|platform| platform.files.as_ref())
        {
            let mut seen = HashSet::new();
            return Some(
                files
                    .iter()
                    .filter(|file| seen.insert(file.sha256.as_str()))
                    .filter(|file| !in_store(layout, &file.sha256, file.size))
                    .map(|file| file.stored_size)
                    .sum(),
            );
        }
    }
    build.file().map(File::download_size)
}

/// Whether the store holds the blob `sha256` of `size` bytes (its hash is checked when used).
fn in_store(layout: &Layout, sha256: &str, size: u64) -> bool {
    fs::metadata(layout.blobs().join(sha256)).is_ok_and(|m| m.is_file() && m.len() == size)
}

/// Installs `build` unless it is already: from the Forge file by file when it lists the build,
/// else, or when that fails, from its archive (download resumed if a part is there, SHA-256
/// check, unpacking). Returns the version's folder.
pub fn install(layout: &Layout, build: &Build, progress: &Progress) -> Result<PathBuf, Error> {
    let target = layout.version(&build.version);
    if is_installed(layout, &build.version) {
        progress.set(Stage::Done);
        return Ok(target);
    }
    let lock = installing(layout);
    let partial = layout
        .versions()
        .join(format!("{}{PARTIAL}", build.version));
    let result = install_somehow(layout, build, &target, &partial, progress);
    if result.is_err() {
        // What it put together takes room, and the blobs it received are in the store
        let _ = fs::remove_dir_all(&partial);
    }
    drop(lock);
    if result.is_ok() {
        prune_store(layout);
    }
    progress.set(match &result {
        Ok(_) => Stage::Done,
        Err(Error::Cancelled) => Stage::Cancelled,
        Err(e) => Stage::Failed(e.to_string()),
    });
    result
}

/// `install`, file by file then from the archive, the version put together in `partial`.
fn install_somehow(
    layout: &Layout,
    build: &Build,
    target: &Path,
    partial: &Path,
    progress: &Progress,
) -> Result<PathBuf, Error> {
    if let Some(forge) = Forge::of(build, &layout.cache()) {
        match install_files(layout, build, &forge, target, partial, progress) {
            Err(e) if !matches!(e, Error::Cancelled) => {
                eprintln!("{} file by file: {e}; its archive instead", build.version);
            }
            ended => return ended,
        }
        let _ = fs::remove_dir_all(partial);
        progress.done.store(0, Ordering::Relaxed);
    }
    let file = build.file().ok_or(Error::NoBuildForThisSystem)?;
    let name = file.url.rsplit('/').next().unwrap_or("archive");
    let archive = layout.downloads().join(format!("{}-{name}", build.version));
    download(file, &archive, progress)?;

    progress.set(Stage::Unpacking);
    if partial.exists() {
        fs::remove_dir_all(partial)?;
    }
    fs::create_dir_all(partial)?;
    unpack(&archive, partial)?;
    let root = game_root(partial).ok_or(Error::NoGameInArchive)?;
    if target.exists() {
        fs::remove_dir_all(target)?;
    }
    fs::rename(&root, target)?;
    clear_quarantine(target);
    if partial.exists() {
        fs::remove_dir_all(partial)?;
    }
    fs::write(
        target.join(BUILD),
        serde_json::to_string_pretty(build).unwrap_or_default(),
    )?;
    fs::write(target.join(COMPLETE), &file.sha256)?;
    let _ = fs::remove_file(&archive);
    Ok(target.to_path_buf())
}

/// The version's files from the Forge: the blobs the store lacks are downloaded, decoded and
/// checked, then every file is linked from the store into the version's folder (copied where
/// the file system has no links), its mode set.
fn install_files(
    layout: &Layout,
    build: &Build,
    forge: &Forge,
    target: &Path,
    partial: &Path,
    progress: &Progress,
) -> Result<PathBuf, Error> {
    let release = forge
        .release(&build.version, true)
        .map_err(|e| Error::Network(e.to_string()))?;
    let files = release
        .platforms
        .get(crate::paths::platform_key())
        .ok_or(Error::NoBuildForThisSystem)?
        .files
        .clone()
        .ok_or(Error::NoGameInArchive)?;
    if !files.iter().any(|file| file.path.starts_with("bin/")) {
        return Err(Error::NoGameInArchive);
    }
    let mut seen = HashSet::new();
    let unique: Vec<&InstalledFile> = files
        .iter()
        .filter(|file| seen.insert(file.sha256.to_lowercase()))
        .collect();
    let missing: Vec<&InstalledFile> = unique
        .iter()
        .copied()
        .filter(|file| !in_store(layout, &file.sha256, file.size))
        .collect();
    progress.done.store(0, Ordering::Relaxed);
    progress.total.store(
        missing.iter().map(|f| f.stored_size).sum(),
        Ordering::Relaxed,
    );
    progress.set(Stage::Downloading);
    let store = layout.blobs();
    fs::create_dir_all(&store)?;
    for file in &missing {
        let blob = File {
            url: forge.blob_url(&file.sha256),
            size: file.size,
            sha256: file.sha256.to_lowercase(),
            signature: None,
            encoding: file.encoding,
            stored_size: Some(file.stored_size),
        };
        let part = layout.downloads().join("blobs").join(&blob.sha256);
        fetch_blob_again(&blob, &part, &store.join(&blob.sha256), progress)?;
    }

    // the blobs kept before are checked too: a link of an installed version may have been
    // written to
    progress.set(Stage::Verifying);
    for file in &unique {
        if progress.cancelled() {
            return Err(Error::Cancelled);
        }
        let path = store.join(file.sha256.to_lowercase());
        if !sha256_of(&path)?.eq_ignore_ascii_case(&file.sha256) {
            let _ = fs::remove_file(&path);
            return Err(Error::Checksum);
        }
    }

    progress.set(Stage::Unpacking);
    if partial.exists() {
        fs::remove_dir_all(partial)?;
    }
    fs::create_dir_all(partial)?;
    let mut listed = HashSet::new();
    for file in &files {
        let relative = safe_path(&file.path).ok_or(Error::NoGameInArchive)?;
        let destination = partial.join(&relative);
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        place(
            &store.join(file.sha256.to_lowercase()),
            &destination,
            file.executable,
        )?;
        listed.insert(relative);
    }
    remove_unlisted(partial, partial, &listed)?;
    if target.exists() {
        fs::remove_dir_all(target)?;
    }
    fs::rename(partial, target)?;
    clear_quarantine(target);
    fs::write(
        target.join(BUILD),
        serde_json::to_string_pretty(build).unwrap_or_default(),
    )?;
    let shas: String = unique
        .iter()
        .map(|file| format!("{}\n", file.sha256.to_lowercase()))
        .collect();
    fs::write(target.join(FILES), shas)?;
    fs::write(target.join(COMPLETE), &release.version)?;
    Ok(target.to_path_buf())
}

/// `path` of a manifest as a path under a folder, or None when it would leave it.
fn safe_path(path: &str) -> Option<PathBuf> {
    let mut safe = PathBuf::new();
    for part in path.split('/') {
        if part.is_empty() || part == "." || part == ".." || part.contains(['\\', ':']) {
            return None;
        }
        safe.push(part);
    }
    (!safe.as_os_str().is_empty()).then_some(safe)
}

/// `fetch_blob`, tried again when the network failed: one cut among thousands of files does not
/// cost the whole archive. What was received of the file is kept from one try to the next.
fn fetch_blob_again(
    file: &File,
    part: &Path,
    destination: &Path,
    progress: &Progress,
) -> Result<(), Error> {
    let before = progress.done.load(Ordering::Relaxed);
    let mut tries = 1;
    loop {
        match fetch_blob(file, part, destination, progress) {
            Err(Error::Network(_)) if tries < TRIES => {}
            ended => return ended,
        }
        for _ in 0..5 {
            if progress.cancelled() {
                return Err(Error::Cancelled);
            }
            std::thread::sleep(TRY_AGAIN * tries / 5);
        }
        progress.done.store(before, Ordering::Relaxed);
        tries += 1;
    }
}

/// The blob `file` into the store at `destination`, through its download `part`: decoded,
/// checked against the SHA-256 of its content, then renamed into place.
fn fetch_blob(
    file: &File,
    part: &Path,
    destination: &Path,
    progress: &Progress,
) -> Result<(), Error> {
    if let Some(parent) = part.parent() {
        fs::create_dir_all(parent)?;
    }
    let before = progress.done.load(Ordering::Relaxed);
    let stored = file.download_size();
    fetch_counted(&file.url, part, stored, progress, before)?;
    let decoded = destination.with_extension("tmp");
    let whole = decode_checked(file, part, &decoded);
    let _ = fs::remove_file(part);
    if let Err(e) = whole {
        let _ = fs::remove_file(&decoded);
        return Err(e);
    }
    fs::rename(&decoded, destination)?;
    progress.done.store(before + stored, Ordering::Relaxed);
    Ok(())
}

/// Decodes the download `part` of `file` into `into`: `Checksum` unless its content is the one
/// named, `Io` when it could not be written (a full disk), which says nothing of the download.
fn decode_checked(file: &File, part: &Path, into: &Path) -> Result<(), Error> {
    let mut output = HashingWriter {
        inner: io::BufWriter::new(fs::File::create(into)?),
        hasher: Sha256::new(),
        written: 0,
        failed: None,
    };
    let decoded = crate::forge::decode(
        file.encoding,
        io::BufReader::new(fs::File::open(part)?),
        &mut output,
    );
    if let Some(e) = output.failed {
        return Err(Error::Io(e));
    }
    decoded.map_err(|_| Error::Checksum)?;
    output.inner.flush()?;
    let sha256 = hex::encode(output.hasher.finalize());
    if output.written == file.size && sha256.eq_ignore_ascii_case(&file.sha256) {
        Ok(())
    } else {
        Err(Error::Checksum)
    }
}

struct HashingWriter<W: Write> {
    inner: W,
    hasher: Sha256,
    written: u64,
    /// Why `inner` could not be written, which a decoder tells as an error of its own.
    failed: Option<io::Error>,
}

impl<W: Write> Write for HashingWriter<W> {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        let written = match self.inner.write(data) {
            Err(e) if e.kind() != io::ErrorKind::Interrupted => {
                let told = io::Error::new(e.kind(), e.to_string());
                self.failed = Some(e);
                return Err(told);
            }
            written => written?,
        };
        self.hasher.update(&data[..written]);
        self.written += written as u64;
        Ok(written)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

/// The blob `blob` of the store at `destination`: a link where the file system has them, else a
/// copy. An executable file gets its mode.
fn place(blob: &Path, destination: &Path, executable: bool) -> io::Result<()> {
    if fs::hard_link(blob, destination).is_err() {
        fs::copy(blob, destination)?;
    }
    // on the blob itself when linked: a data file made executable is harmless
    #[cfg(unix)]
    if executable {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(destination, fs::Permissions::from_mode(0o755))?;
    }
    #[cfg(not(unix))]
    let _ = executable;
    Ok(())
}

/// Removes under `folder` the files whose path from `root` is not `listed`.
fn remove_unlisted(root: &Path, folder: &Path, listed: &HashSet<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            remove_unlisted(root, &path, listed)?;
        } else if !path.strip_prefix(root).is_ok_and(|p| listed.contains(p)) {
            fs::remove_file(&path)?;
        }
    }
    Ok(())
}

/// Downloads `file` to `destination` and checks it. A `.part` beside it is resumed with a
/// `Range` request; a damaged download is removed so that the next try starts over. A file
/// stored compressed is decoded once downloaded.
pub fn download(file: &File, destination: &Path, progress: &Progress) -> Result<(), Error> {
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }
    progress
        .total
        .store(file.download_size(), Ordering::Relaxed);
    let part = destination.with_extension(
        destination
            .extension()
            .map(|e| format!("{}.part", e.to_string_lossy()))
            .unwrap_or_else(|| "part".into()),
    );
    if !destination.is_file() {
        progress.set(Stage::Downloading);
        fetch(&file.url, &part, file.download_size(), progress)?;
        if file.encoding == crate::forge::Encoding::Identity {
            fs::rename(&part, destination)?;
        } else {
            progress.set(Stage::Verifying);
            let whole = decode_checked(file, &part, destination);
            let _ = fs::remove_file(&part);
            if let Err(e) = whole {
                let _ = fs::remove_file(destination);
                return Err(e);
            }
        }
    }
    progress.set(Stage::Verifying);
    if !sha256_of(destination)?.eq_ignore_ascii_case(&file.sha256) {
        let _ = fs::remove_file(destination);
        return Err(Error::Checksum);
    }
    Ok(())
}

fn fetch(url: &str, part: &Path, size: u64, progress: &Progress) -> Result<(), Error> {
    fetch_counted(url, part, size, progress, 0)
}

/// `fetch`, its bytes counted in `progress` after `before` (the blobs fetched before it).
fn fetch_counted(
    url: &str,
    part: &Path,
    size: u64,
    progress: &Progress,
    before: u64,
) -> Result<(), Error> {
    let mut have = fs::metadata(part).map(|m| m.len()).unwrap_or(0);
    if have > size {
        fs::remove_file(part)?;
        have = 0;
    }
    if have < size || size == 0 {
        let remote = url.starts_with("http://") || url.starts_with("https://");
        let mut output = if remote {
            let mut request = net::agent().get(url);
            if have > 0 {
                request = request.header("Range", format!("bytes={have}-"));
            }
            let response = request.call()?;
            // A server that ignores the range sends the whole file again
            if have > 0 && response.status() != 206 {
                have = 0;
            }
            let output = open_part(part, have)?;
            (
                Box::new(response.into_body().into_reader()) as Box<dyn Read>,
                output,
            )
        } else {
            let mut input = fs::File::open(url.trim_start_matches("file://"))?;
            io::copy(&mut (&mut input).take(have), &mut io::sink())?;
            (Box::new(input) as Box<dyn Read>, open_part(part, have)?)
        };
        progress.done.store(before + have, Ordering::Relaxed);
        let mut buffer = vec![0; 64 * 1024];
        loop {
            if progress.cancelled() {
                return Err(Error::Cancelled);
            }
            let read = match output.0.read(&mut buffer) {
                Err(e) if remote => return Err(Error::Network(e.to_string())),
                read => read?,
            };
            if read == 0 {
                break;
            }
            output.1.write_all(&buffer[..read])?;
            progress.done.fetch_add(read as u64, Ordering::Relaxed);
        }
        output.1.flush()?;
    }
    Ok(())
}

fn open_part(part: &Path, keep: u64) -> io::Result<fs::File> {
    let file = fs::OpenOptions::new()
        .create(true)
        .append(keep > 0)
        .write(true)
        .truncate(keep == 0)
        .open(part)?;
    Ok(file)
}

pub fn sha256_of(path: &Path) -> io::Result<String> {
    let mut file = fs::File::open(path)?;
    let mut hashing = HashingWriter {
        inner: io::sink(),
        hasher: Sha256::new(),
        written: 0,
        failed: None,
    };
    io::copy(&mut file, &mut hashing)?;
    Ok(hex::encode(hashing.hasher.finalize()))
}

/// On macOS, removes `com.apple.quarantine` from `folder` and all it holds. The launcher's
/// downloads should not carry it, but a launcher that runs under quarantine can pass it on to the
/// files it writes, and Gatekeeper would then refuse the game, which is not notarized. A failure
/// is not fatal: the game may start all the same.
pub fn clear_quarantine(folder: &Path) {
    if crate::paths::Os::CURRENT != crate::paths::Os::Mac {
        return;
    }
    let _ = std::process::Command::new("xattr")
        .args(["-dr", "com.apple.quarantine"])
        .arg(folder)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

/// Unpacks a `.tar.gz` or a `.zip`. Both refuse entries that would land outside `into`.
pub fn unpack(archive: &Path, into: &Path) -> Result<(), Error> {
    let name = archive.to_string_lossy();
    if name.ends_with(".zip") {
        let mut zip = zip::ZipArchive::new(fs::File::open(archive)?)
            .map_err(|e| Error::Io(io::Error::other(e)))?;
        zip.extract(into)
            .map_err(|e| Error::Io(io::Error::other(e)))?;
    } else {
        let decoder = flate2::read::GzDecoder::new(fs::File::open(archive)?);
        let mut tar = tar::Archive::new(decoder);
        tar.set_preserve_permissions(true);
        tar.unpack(into)?;
    }
    Ok(())
}

/// The folder of the unpacked archive that holds `bin/`: the archive's root, or the single
/// folder it has at the top.
fn game_root(unpacked: &Path) -> Option<PathBuf> {
    if unpacked.join("bin").is_dir() {
        return Some(unpacked.to_path_buf());
    }
    let mut entries = fs::read_dir(unpacked).ok()?.flatten();
    let only = entries.next()?;
    if entries.next().is_none() && only.path().join("bin").is_dir() {
        Some(only.path())
    } else {
        None
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::{
        collections::BTreeMap,
        io::{BufRead, BufReader},
        net::TcpListener,
        sync::Arc,
        thread,
    };

    use super::*;
    use crate::index::Channel;

    /// A `.tar.gz` of a game: `bin/rustcraft` (a script on Unix) and `data/`.
    pub fn game_archive(dir: &Path, script: &str) -> PathBuf {
        let path = dir.join("rustcraft-nightly-linux-x86_64.tar.gz");
        let encoder =
            flate2::write::GzEncoder::new(fs::File::create(&path).unwrap(), Default::default());
        let mut tar = tar::Builder::new(encoder);
        let mut add = |name: &str, body: &[u8], mode| {
            let mut header = tar::Header::new_gnu();
            header.set_size(body.len() as u64);
            header.set_mode(mode);
            header.set_cksum();
            tar.append_data(&mut header, name, body).unwrap();
        };
        add("./bin/rustcraft", script.as_bytes(), 0o755);
        add("./bin/rustcraft.exe", script.as_bytes(), 0o755);
        add("./data/fonts/readme.txt", b"data", 0o644);
        add("./version.txt", b"0.27.0-nightly.20261211", 0o644);
        tar.into_inner().unwrap().finish().unwrap();
        path
    }

    pub fn build_for(archive: &Path, url: String) -> Build {
        let mut files = BTreeMap::new();
        files.insert(
            crate::paths::platform_key().to_string(),
            File {
                url,
                size: fs::metadata(archive).unwrap().len(),
                sha256: sha256_of(archive).unwrap(),
                signature: None,
                encoding: Default::default(),
                stored_size: None,
            },
        );
        Build {
            version: "0.27.0-nightly.20261211".into(),
            channel: Channel::Nightly,
            commit: "b".into(),
            built_at: String::new(),
            protocol: None,
            world_format: Some(9),
            notes_url: None,
            page_url: None,
            files,
            forge: None,
            launch: None,
        }
    }

    /// Serves `body` over HTTP, honouring `Range`; the `Range` headers it saw are returned.
    fn serve(body: Vec<u8>, requests: usize) -> (String, Arc<Mutex<Vec<String>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/rustcraft.tar.gz", listener.local_addr().unwrap());
        let ranges = Arc::new(Mutex::new(Vec::new()));
        let seen = ranges.clone();
        thread::spawn(move || {
            for stream in listener.incoming().take(requests) {
                let mut stream = stream.unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut from = 0;
                loop {
                    let mut line = String::new();
                    reader.read_line(&mut line).unwrap();
                    if line.trim().is_empty() {
                        break;
                    }
                    if let Some(range) = line.to_lowercase().strip_prefix("range: bytes=") {
                        from = range.trim().trim_end_matches('-').parse().unwrap();
                        seen.lock().unwrap().push(line.trim().to_string());
                    }
                }
                let part = &body[from..];
                let status = if from > 0 {
                    "206 Partial Content"
                } else {
                    "200 OK"
                };
                write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    part.len()
                )
                .unwrap();
                stream.write_all(part).unwrap();
            }
        });
        (address, ranges)
    }

    #[test]
    fn a_build_is_downloaded_checked_and_unpacked() {
        let dir = tempfile::tempdir().unwrap();
        let archive = game_archive(dir.path(), "#!/bin/sh\n");
        let (url, _) = serve(fs::read(&archive).unwrap(), 1);
        let layout = Layout::new(dir.path().join("launcher"));
        let build = build_for(&archive, url);
        let progress = Progress::default();

        let folder = install(&layout, &build, &progress).unwrap();
        assert!(crate::paths::game_binary(&folder).is_file());
        assert!(folder.join("data/fonts").is_dir());
        assert_eq!(progress.stage(), Stage::Done);
        assert_eq!(installed(&layout), std::slice::from_ref(&build.version));
        assert!(fs::read_dir(layout.downloads()).unwrap().next().is_none());
        assert_eq!(
            build_of(&layout, &build.version).unwrap().world_format,
            build.world_format
        );
        // The game of a .tar.gz (Linux, macOS) can still be run once unpacked
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(crate::paths::game_binary(&folder))
                .unwrap()
                .permissions()
                .mode();
            assert_ne!(mode & 0o111, 0, "the game lost its execute bits");
        }
    }

    #[cfg(unix)]
    #[test]
    fn the_official_flag_is_asked_to_the_game_once() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let binary = crate::paths::game_binary(dir.path());
        fs::create_dir_all(binary.parent().unwrap()).unwrap();
        fs::write(
            &binary,
            "#!/bin/sh\necho '      --official  Joins the official server'\n",
        )
        .unwrap();
        fs::set_permissions(&binary, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(takes_official_flag(dir.path()));
        // Remembered: the game is not asked again
        fs::write(&binary, "#!/bin/sh\necho old\n").unwrap();
        assert!(takes_official_flag(dir.path()));
    }

    #[test]
    fn a_game_that_only_knows_the_official_server_is_not_asked_to_join_a_friend() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let binary = crate::paths::game_binary(dir.path());
        fs::create_dir_all(binary.parent().unwrap()).unwrap();
        fs::write(
            &binary,
            "#!/bin/sh\necho '      --official  Joins the official server'\n",
        )
        .unwrap();
        fs::set_permissions(&binary, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(!takes_join_friend_flag(dir.path()));
        let newer = tempfile::tempdir().unwrap();
        let binary = crate::paths::game_binary(newer.path());
        fs::create_dir_all(binary.parent().unwrap()).unwrap();
        fs::write(
            &binary,
            "#!/bin/sh\necho '      --join-friend <ACCOUNT>  Joins a friend'\n",
        )
        .unwrap();
        fs::set_permissions(&binary, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(takes_join_friend_flag(newer.path()));
    }

    #[test]
    fn an_interrupted_download_resumes_where_it_stopped() {
        let dir = tempfile::tempdir().unwrap();
        let archive = game_archive(dir.path(), "#!/bin/sh\n");
        let body = fs::read(&archive).unwrap();
        let (url, ranges) = serve(body.clone(), 1);
        let layout = Layout::new(dir.path().join("launcher"));
        let build = build_for(&archive, url);
        let half = body.len() / 2;
        let part = layout
            .downloads()
            .join(format!("{}-rustcraft.tar.gz.part", build.version));
        fs::create_dir_all(layout.downloads()).unwrap();
        fs::write(&part, &body[..half]).unwrap();

        install(&layout, &build, &Progress::default()).unwrap();
        assert_eq!(ranges.lock().unwrap().len(), 1);
        assert!(is_installed(&layout, &build.version));
    }

    #[test]
    fn a_zip_of_windows_is_unpacked_too_but_never_outside_its_folder() {
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("rustcraft-nightly-windows-x86_64.zip");
        let options = zip::write::SimpleFileOptions::default();
        let mut zip = zip::ZipWriter::new(fs::File::create(&archive).unwrap());
        for name in [
            "bin/rustcraft",
            "bin/rustcraft.exe",
            "data/fonts/readme.txt",
        ] {
            zip.start_file(name, options).unwrap();
            zip.write_all(b"game").unwrap();
        }
        zip.finish().unwrap();
        let layout = Layout::new(dir.path().join("launcher"));
        let build = build_for(&archive, archive.to_string_lossy().into_owned());
        let folder = install(&layout, &build, &Progress::default()).unwrap();
        assert!(crate::paths::game_binary(&folder).is_file());
        assert!(folder.join("data/fonts/readme.txt").is_file());

        let evil = dir.path().join("evil.zip");
        let mut zip = zip::ZipWriter::new(fs::File::create(&evil).unwrap());
        zip.start_file("../../escaped.txt", options).unwrap();
        zip.write_all(b"out").unwrap();
        zip.finish().unwrap();
        let into = dir.path().join("a/b/into");
        fs::create_dir_all(&into).unwrap();
        let _ = unpack(&evil, &into);
        assert!(!dir.path().join("a/escaped.txt").exists());
    }

    #[test]
    fn a_damaged_download_is_refused_and_thrown_away() {
        let dir = tempfile::tempdir().unwrap();
        let archive = game_archive(dir.path(), "#!/bin/sh\n");
        let layout = Layout::new(dir.path().join("launcher"));
        let mut build = build_for(&archive, archive.to_string_lossy().into_owned());
        build.files.values_mut().next().unwrap().sha256 = "00".repeat(32);
        let progress = Progress::default();

        assert!(matches!(
            install(&layout, &build, &progress),
            Err(Error::Checksum)
        ));
        assert!(matches!(progress.stage(), Stage::Failed(_)));
        assert!(!is_installed(&layout, &build.version));
        assert!(fs::read_dir(layout.downloads()).unwrap().next().is_none());
    }

    #[test]
    fn a_cancelled_download_keeps_its_part_for_later() {
        let dir = tempfile::tempdir().unwrap();
        let archive = game_archive(dir.path(), "#!/bin/sh\n");
        let layout = Layout::new(dir.path().join("launcher"));
        let build = build_for(&archive, archive.to_string_lossy().into_owned());
        let progress = Progress::default();
        progress.cancel.store(true, Ordering::Relaxed);

        assert!(matches!(
            install(&layout, &build, &progress),
            Err(Error::Cancelled)
        ));
        assert_eq!(progress.stage(), Stage::Cancelled);
        assert!(!is_installed(&layout, &build.version));
    }

    /// The build of `version` as the Forge `test` lists it.
    fn forge_build(test: &crate::forge::tests::TestForge, version: &str) -> Build {
        let cache = tempfile::tempdir().unwrap();
        let index = test.forge(cache.path()).index(true).unwrap();
        index
            .versions
            .into_iter()
            .find(|b| b.version == version)
            .unwrap()
    }

    #[cfg(unix)]
    fn inode(path: &Path) -> u64 {
        use std::os::unix::fs::MetadataExt;
        fs::metadata(path).unwrap().ino()
    }

    #[test]
    fn a_forge_build_is_installed_file_by_file_and_shares_its_blobs_with_the_next() {
        let dir = tempfile::tempdir().unwrap();
        let test = crate::forge::tests::TestForge::new(&dir.path().join("forge"));
        let data = b"blocks blocks blocks blocks blocks blocks".repeat(50);
        test.release(
            "nightly",
            "0.29.0-nightly.20261213",
            &[
                ("bin/rustcraft", b"#!/bin/sh\necho one\n", false, true),
                ("data/blocks.ron", &data, true, false),
                ("data/copy/blocks.ron", &data, true, false),
            ],
        );
        let layout = Layout::new(dir.path().join("launcher"));
        let first = forge_build(&test, "0.29.0-nightly.20261213");
        let progress = Progress::default();

        let folder = install(&layout, &first, &progress).unwrap();
        assert_eq!(progress.stage(), Stage::Done);
        assert_eq!(fs::read(folder.join("data/blocks.ron")).unwrap(), data);
        assert_eq!(fs::read(folder.join("data/copy/blocks.ron")).unwrap(), data);
        assert!(crate::paths::game_binary(&folder).is_file());
        assert!(is_installed(&layout, &first.version));
        // installed from its blobs, not its archive: nothing of the archive was fetched
        assert_eq!(fs::read_dir(layout.blobs()).unwrap().count(), 2);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode();
            assert_ne!(mode(&folder.join("bin/rustcraft")) & 0o111, 0);
            // linked from the store, the same content once on the disk
            assert_eq!(
                inode(&folder.join("data/blocks.ron")),
                inode(&folder.join("data/copy/blocks.ron"))
            );
        }

        // the next nightly changes the game only: its data is not downloaded again
        test.release(
            "nightly",
            "0.29.0-nightly.20261214",
            &[
                ("bin/rustcraft", b"#!/bin/sh\necho two\n", false, true),
                ("data/blocks.ron", &data, true, false),
            ],
        );
        let second = forge_build(&test, "0.29.0-nightly.20261214");
        let new_game = b"#!/bin/sh\necho two\n".len() as u64;
        // what it downloads is known once its release is read (the index reads the newest)
        let forge = crate::forge::Forge::of(&second, &layout.cache()).unwrap();
        forge.release(&second.version, true).unwrap();
        assert_eq!(download_size(&layout, &second), Some(new_game));
        let data_sha = hex::encode(<Sha256 as sha2::Digest>::digest(&data));
        fs::remove_file(test.root.join("v1/blobs").join(&data_sha)).unwrap();
        let folder2 = install(&layout, &second, &Progress::default()).unwrap();
        assert_eq!(fs::read(folder2.join("data/blocks.ron")).unwrap(), data);
        assert!(
            !folder2.join("data/copy").exists(),
            "a file it does not list"
        );

        // the first removed, the blobs only it listed go, the shared one stays
        remove(&layout, &first.version).unwrap();
        assert_eq!(fs::read_dir(layout.blobs()).unwrap().count(), 2);
        assert!(layout.blobs().join(&data_sha).is_file());
    }

    /// What `test`'s Forge serves over HTTP at the address returned, on a thread: `answer` is
    /// told the path of each request and gives the bytes to send, `None` to hang up.
    fn serve_forge(
        test: &crate::forge::tests::TestForge,
        answer: impl Fn(&str, Vec<u8>) -> Option<Vec<u8>> + Send + 'static,
    ) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let root = test.root.clone();
        thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut request = String::new();
                reader.read_line(&mut request).unwrap();
                let mut line = String::new();
                while reader.read_line(&mut line).unwrap() > 2 {
                    line.clear();
                }
                let path = request.split(' ').nth(1).unwrap().to_string();
                let Ok(body) = fs::read(root.join(path.trim_start_matches('/'))) else {
                    let _ = write!(
                        stream,
                        "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                    );
                    continue;
                };
                if let Some(body) = answer(&path, body) {
                    let _ = write!(
                        stream,
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    );
                    let _ = stream.write_all(&body);
                }
            }
        });
        address
    }

    #[test]
    fn making_room_during_a_download_keeps_the_files_received() {
        let dir = tempfile::tempdir().unwrap();
        let test = crate::forge::tests::TestForge::new(&dir.path().join("forge"));
        let version = "0.29.0-nightly.20261213";
        test.release(
            "nightly",
            version,
            &[
                ("bin/rustcraft", b"#!/bin/sh\n", false, true),
                ("data/blocks.ron", b"blocks", false, false),
                ("data/items.ron", b"items", false, false),
            ],
        );
        let layout = Layout::new(dir.path().join("launcher"));
        let mut build = forge_build(&test, version);
        // each file asked for, a version is removed: what a game launched meanwhile does
        let store = layout.clone();
        build.forge = Some(serve_forge(&test, move |path, body| {
            if path.contains("/blobs/") {
                remove(&store, "0.1.0").unwrap();
            }
            Some(body)
        }));
        // no archive to fall back on: file by file, or not at all
        build.files.clear();
        let folder = install(&layout, &build, &Progress::default()).unwrap();
        assert!(folder.join("data/items.ron").is_file());
    }

    #[test]
    fn a_cut_of_the_network_does_not_cost_the_whole_archive() {
        let dir = tempfile::tempdir().unwrap();
        let test = crate::forge::tests::TestForge::new(&dir.path().join("forge"));
        let version = "0.29.0-nightly.20261213";
        let data = b"blocks".repeat(1000);
        test.release(
            "nightly",
            version,
            &[
                ("bin/rustcraft", b"#!/bin/sh\n", false, true),
                ("data/blocks.ron", &data, false, false),
            ],
        );
        let layout = Layout::new(dir.path().join("launcher"));
        let mut build = forge_build(&test, version);
        // no archive to fall back on: file by file, or not at all
        build.files.clear();
        // the server hangs up the first time each file is asked for
        let asked = Mutex::new(HashSet::new());
        build.forge = Some(serve_forge(&test, move |path, body| {
            let cut = path.contains("/blobs/") && asked.lock().unwrap().insert(path.to_string());
            (!cut).then_some(body)
        }));
        let progress = Progress::default();
        let folder = install(&layout, &build, &progress).unwrap();
        assert_eq!(fs::read(folder.join("data/blocks.ron")).unwrap(), data);
        assert_eq!(progress.fraction(), 1.0, "what was asked twice counts once");

        // a server that never answers is given up on
        remove(&layout, version).unwrap();
        build.forge = Some(serve_forge(&test, |path, body| {
            (!path.contains("/blobs/")).then_some(body)
        }));
        assert!(install(&layout, &build, &Progress::default()).is_err());
    }

    #[test]
    fn an_install_that_failed_or_never_ended_keeps_no_room() {
        let dir = tempfile::tempdir().unwrap();
        let layout = Layout::new(dir.path().join("launcher"));
        let left = |layout: &Layout| {
            fs::read_dir(layout.versions())
                .unwrap()
                .flatten()
                .any(|e| e.file_name().to_string_lossy().ends_with(PARTIAL))
        };
        // an archive without a game: it fails once unpacked
        let archive = dir.path().join("rustcraft.tar.gz");
        let encoder =
            flate2::write::GzEncoder::new(fs::File::create(&archive).unwrap(), Default::default());
        let mut tar = tar::Builder::new(encoder);
        let mut header = tar::Header::new_gnu();
        header.set_size(4);
        header.set_cksum();
        tar.append_data(&mut header, "readme.txt", &b"none"[..])
            .unwrap();
        tar.into_inner().unwrap().finish().unwrap();
        let build = build_for(&archive, archive.to_string_lossy().into_owned());
        assert!(matches!(
            install(&layout, &build, &Progress::default()),
            Err(Error::NoGameInArchive)
        ));
        assert!(!left(&layout));

        // a launcher stopped halfway: what it left goes at the next start, or with a version
        // removed, and the blobs nothing lists with it, but never those of an install under way
        let stopped = layout.versions().join(format!("0.1.0{PARTIAL}"));
        fs::create_dir_all(stopped.join("bin")).unwrap();
        fs::create_dir_all(layout.blobs()).unwrap();
        fs::write(layout.blobs().join("aa"), "blob").unwrap();
        let other = installing(&layout);
        remove_unfinished(&layout);
        prune_store(&layout);
        assert!(stopped.exists() && layout.blobs().join("aa").exists());
        drop(other);
        remove_unfinished(&layout);
        assert!(!left(&layout));
        assert!(layout.blobs().join("aa").exists(), "kept for the next try");
        fs::create_dir_all(&stopped).unwrap();
        prune_store(&layout);
        assert!(!left(&layout) && !layout.blobs().join("aa").exists());
    }

    #[test]
    fn a_damaged_blob_is_refused_and_the_archive_installed_instead() {
        let dir = tempfile::tempdir().unwrap();
        let test = crate::forge::tests::TestForge::new(&dir.path().join("forge"));
        test.release(
            "nightly",
            "0.27.0-nightly.20261211",
            &[("bin/rustcraft", b"#!/bin/sh\n", false, true)],
        );
        for blob in fs::read_dir(test.root.join("v1/blobs")).unwrap() {
            fs::write(blob.unwrap().path(), b"damaged").unwrap();
        }
        // the archive of the build is a real one, beside the Forge
        let archive = game_archive(dir.path(), "#!/bin/sh\n");
        let mut build = build_for(&archive, archive.to_string_lossy().into_owned());
        build.forge = Some(test.base());
        let layout = Layout::new(dir.path().join("launcher"));

        let folder = install(&layout, &build, &Progress::default()).unwrap();
        assert!(
            folder.join("data/fonts/readme.txt").is_file(),
            "the archive's"
        );
        assert!(fs::read_dir(layout.blobs())
            .map(|d| d.count() == 0)
            .unwrap_or(true));
    }

    #[test]
    fn a_file_stored_compressed_is_decoded_and_checked_once_downloaded() {
        let dir = tempfile::tempdir().unwrap();
        let content = b"a launcher, a launcher, a launcher".repeat(20);
        let stored = dir.path().join("stored");
        fs::write(&stored, crate::forge::tests::zstd(&content)).unwrap();
        let mut file = File {
            url: stored.to_string_lossy().into_owned(),
            size: content.len() as u64,
            sha256: hex::encode(<Sha256 as sha2::Digest>::digest(&content)),
            signature: None,
            encoding: crate::forge::Encoding::Zstd,
            stored_size: Some(fs::metadata(&stored).unwrap().len()),
        };
        let destination = dir.path().join("out/launcher");
        download(&file, &destination, &Progress::default()).unwrap();
        assert_eq!(fs::read(&destination).unwrap(), content);

        file.sha256 = "00".repeat(32);
        let other = dir.path().join("out/other");
        assert!(matches!(
            download(&file, &other, &Progress::default()),
            Err(Error::Checksum)
        ));
        assert!(!other.exists());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_full_disk_is_not_told_as_a_damaged_download() {
        let dir = tempfile::tempdir().unwrap();
        // large enough to be written before the end, and small enough for the last flush
        for content in [b"a launcher".repeat(20_000), b"a launcher".to_vec()] {
            for encoding in [
                crate::forge::Encoding::Identity,
                crate::forge::Encoding::Zstd,
            ] {
                let stored = match encoding {
                    crate::forge::Encoding::Identity => content.clone(),
                    crate::forge::Encoding::Zstd => crate::forge::tests::zstd(&content),
                };
                let part = dir.path().join("part");
                fs::write(&part, &stored).unwrap();
                let file = File {
                    url: String::new(),
                    size: content.len() as u64,
                    sha256: hex::encode(<Sha256 as sha2::Digest>::digest(&content)),
                    signature: None,
                    encoding,
                    stored_size: Some(stored.len() as u64),
                };
                // the device of Linux that is always full
                let full = decode_checked(&file, &part, Path::new("/dev/full"));
                assert!(
                    matches!(&full, Err(Error::Io(e)) if e.kind() == io::ErrorKind::StorageFull),
                    "{full:?}"
                );
                assert!(decode_checked(&file, &part, &dir.path().join("whole")).is_ok());
            }
        }
    }

    #[test]
    fn why_an_install_failed_is_told_in_the_language_of_the_player() {
        let errors = [
            Error::NoBuildForThisSystem,
            Error::Checksum,
            Error::Signature,
            Error::NoGameInArchive,
            Error::Network("timeout".into()),
            Error::Io(io::ErrorKind::StorageFull.into()),
        ];
        let english = i18n::of(crate::config::Language::English);
        for language in crate::config::Language::ALL {
            let t = i18n::of(language);
            let told: HashSet<String> = errors.iter().map(|e| e.text(t)).collect();
            assert_eq!(told.len(), errors.len(), "two causes read the same");
            // what the network layer says stays, to be reported
            assert!(told.iter().any(|text| text.contains("timeout")));
            if language != crate::config::Language::English {
                for error in &errors {
                    assert_ne!(error.text(t), error.text(english), "{}", language.code());
                }
            }
        }
    }

    /// A try against a real Forge, by hand: `RUSTCRAFT_FORGE_TRY` its address,
    /// `RUSTCRAFT_FORGE_TRY_KEY` the public key (hex) its manifests are signed with,
    /// `RUSTCRAFT_FORGE_TRY_HOME` the launcher's folder to install into. The newest nightly is
    /// installed, then installed again from the store alone.
    #[test]
    #[ignore = "a try against a real Forge, by hand"]
    fn a_real_forge_installs_its_newest_nightly() {
        let var = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name} is unset"));
        let key: [u8; 32] = hex::decode(var("RUSTCRAFT_FORGE_TRY_KEY"))
            .unwrap()
            .try_into()
            .unwrap();
        let key = ed25519_dalek::VerifyingKey::from_bytes(&key).unwrap();
        crate::forge::tests::KEY.with(|k| k.set(Some(key)));
        let layout = Layout::new(var("RUSTCRAFT_FORGE_TRY_HOME"));
        let forge = crate::forge::Forge::new(&var("RUSTCRAFT_FORGE_TRY"), &layout.cache(), key);

        let started = std::time::Instant::now();
        let index = forge.index(true).unwrap();
        let build = index
            .versions
            .iter()
            .find(|b| b.channel == Channel::Nightly)
            .expect("a nightly");
        println!(
            "index: {} builds in {:?}; {} would download {:?} bytes, its archive {:?}",
            index.versions.len(),
            started.elapsed(),
            build.version,
            download_size(&layout, build),
            build.file().map(|f| f.download_size()),
        );
        for pass in ["first", "again, from the store"] {
            let started = std::time::Instant::now();
            let progress = Progress::default();
            let folder = install(&layout, build, &progress).unwrap();
            println!(
                "{pass}: {:?}, downloaded {} of {} bytes, {} files",
                started.elapsed(),
                progress.done.load(Ordering::Relaxed),
                progress.total.load(Ordering::Relaxed),
                fs::read_to_string(folder.join(FILES))
                    .unwrap()
                    .lines()
                    .count(),
            );
            assert!(crate::paths::game_binary(&folder).is_file());
            assert!(fs::read_dir(layout.downloads().join("blobs"))
                .map(|d| d.count() == 0)
                .unwrap_or(true));
            if pass == "first" {
                // not `remove`: it would prune the store
                fs::remove_dir_all(&folder).unwrap();
            }
        }
    }
}
