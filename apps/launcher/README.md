# The rustcraft launcher

A small egui app (eframe, OpenGL) that installs the builds the CI publishes and runs them:

- it reads the two channels of the Forge, `dl.rustcraft.dev` (`src/forge.rs`,
  `docs/reference/forge.md`): the stable releases and the nightlies of the last 14 days with their
  archives, sizes, SHA-256, protocol and world format, every manifest signed. Without the network it
  reads the copy of the channels it kept. GitHub's releases are an archive it reads no more;
  `RUSTCRAFT_LAUNCHER_INDEX` still reads an `index.json` of the old format, for a mirror or a test;
- an installation is a fixed version and a game folder (the game's default one, its own under
  `profiles/`, or another installation's). Stable and Nightly are shortcuts to the newest build
  of their channel: playing one plays the installation fixed on that build, made the first time
  (`v0.28`, `nightly 13/12`) on the shortcut's folder, so a new release leaves the last one's
  installation as it was. The launcher offers to remove the nightlies not played for two weeks.
  A `launcher.json` of an older launcher is brought to this once (`Config::adopt_shortcuts`);
- it downloads an archive (resumed with `Range`), checks its SHA-256, unpacks it into
  `versions/<version>/`, and runs `bin/rustcraft --game-folder-path <folder>`. An install under way
  locks `versions/.installing`: nothing is cleaned meanwhile, and what one left unfinished goes at
  the next start;
- before a newer version opens worlds of an older format, it copies them into `backups/`. A copy
  that fails stops the launch, and the player is asked again.

The window: a side bar (the rustcraft account with the face of the skin the game wears, the
friends, What's new, Settings), and over every page the game's header with three tabs, which
lead back to the game from any page: Play (a picture of the game, the installation to play
and the big button, or the download under way),
Installations (a list to search, sort and filter, and the form that makes or changes one) and
Release notes (the versions of the game and of the launcher, a mark on the tab while a stable
version is unread, then its notes); the side bar ends with the wiki, a link to
rustcraft.dev/wiki/, and the settings. Over the picture of Play, a pill tells how many players
and games the official network has. Its look is Braise, the design system of every product
(`assets/ui/braise.toml`): the palette in `src/ui/theme.rs`, the admin's bevelled buttons and pills in
`src/ui/widgets.rs`, and its font, rustcraft regular (the game's pixel font, with rustcraft accents, in
`assets/fonts/`), for every text.

Its texts are in `lang/<code>.ron` (`src/i18n.rs`), one map of key to text per language, the
codes of the game's `assets/lang/`, embedded at the build. English has every text; a language
takes the English text of a key it lacks, and the selector of the settings offers a language once
its file has a text. A new text is a key in the `texts!` list of `src/i18n.rs` and a line of
`lang/en.ron`. The system's language is followed until one is chosen (`zh-CN` gives simplified
Chinese, `zh-TW` and `zh-HK` traditional).

The account (`src/account.rs`, `src/ui/signin.rs`): the block at the top of the side bar opens a
sign-in page over the main area, and so does the first start without an account (never in the way:
"Play without an account" closes it). It logs in (`POST /v1/sessions`) or creates the account
(`POST /v1/accounts`, then shows the recovery code once) on the hub, on a thread, and writes the
session as the game's own `account.ron` (same fields and format as `crates/client/src/account/file.rs`,
a new device key, no certificate: the game asks for one at start) to the shared settings when
they are shared and to the game folder of every installation, so that every game it starts is
signed in. Logging out (on the account page) tells the hub (`DELETE /v1/sessions/current`) and
deletes every copy, or the shared settings would bring one back.

The account page (`src/profile.rs`, `src/ui/account.rs`): signed in, the block at the top of the
side bar opens the same page as rustcraft.dev/account/ (`apps/web/account`): the profile (the skin the
game wears, from `skin.ron`; the name, the day the account was made, its roles, its rounds played
and won and its coins; Admin and Log out), the friends as the game's friends panel shows them
(adding one by name, the tabs Friends, Requests and Blocked, the actions of each row, confirmed
when they cannot be undone), the friend settings and the worlds in the cloud (downloaded to the
player's Downloads, or deleted). The site's routes (`/v1/account/*`) take its cookie only, so the
page reads and changes everything with the game's session through the game's routes:
`GET /v1/me`, `GET /v1/network/profile`, `/v1/friends*` and `/v1/cloud/worlds*`. Two things differ
from the site for that reason: `/v1/me` tells the game the `admin` and `host` roles only, so a
moderator sees no Admin button; and the admin's sign-in ticket (`POST /v1/account/admin-ticket`)
takes the site's cookie, so Admin opens `hub.rustcraft.dev/admin/`, where the admin logs in.

Its files: `~/.local/share/rustcraft-launcher` (`%APPDATA%\rustcraft-launcher` on Windows,
`~/Library/Application Support/rustcraft-launcher` on macOS, `RUSTCRAFT_LAUNCHER_HOME` everywhere):
`launcher.json`,
`versions/`, `downloads/`, `profiles/`, `shared/` (the settings shared by the installations),
`logs/`, `backups/` (worlds copied before a newer format opens them), `cache/`, `update/` (its own
updates, below). The game's default folder is the game's own (`crates/rc_core/src/paths.rs`):
`~/.local/share/rustcraft`, `%APPDATA%\rustcraft`, `~/Library/Application Support/rustcraft`.
The system decides the build the launcher installs (`paths::platform_key`): `linux-x86_64`,
`windows-x86_64`, `macos-aarch64` (Apple silicon only).

## Its version and its updates

The launcher's version has two numbers, as the game's: `0.N`, shown `v0.N`. The CI resolves it
(`tools/dev/launcher_version.py`) from the newest `launcher-v0.N` tag reachable from the commit:
it stays `0.N` while `apps/launcher/` has not changed since that tag, and moves to `0.(N+1)` once
`apps/launcher/` differs from it — by one per published release, however many commits touched `apps/launcher/`
in between.
`archives.yml` builds it in `RUSTCRAFT_LAUNCHER_VERSION` (read by `option_env!` in
`src/selfupdate.rs`) and `nightly.yml` publishes it in `rustcraft-launcher.json`, which the index
copies (`docs/how-to/cut-a-release.md`, "The launcher's index"). A build without it, as on a
developer's computer, says `0.2-dev` and never updates itself. `Cargo.toml`'s version is not used.

Each version is tagged `launcher-v0.N` (a git tag, with no GitHub release since 16 December 2026),
the first night that version is built: `tools/dev/launcher_version.py` counts from it. Its tag never
starts with `v`, which is the game's (`v0.N`). The launcher of each build is in its release of the
Forge, with its version.

Signature: the job of `nightly.yml` that publishes the launcher signs each binary with ed25519
(`openssl pkeyutl -sign -rawin`, the private key in the secret `LAUNCHER_SIGNING_KEY`, written to a
file of the runner only for that step) over `rustcraft-launcher\n<version>\n<system>\n<sha256>\n`,
so that a signed binary cannot pass for another version or system. The signature (hex) is in the
launcher's entry of the index, beside the SHA-256 of each file. The AppImage is signed the same way
with `linux-x86_64-appimage` as its system, its key in the index. The launcher embeds the public key
(`PUBLIC_KEY_HEX`) and refuses a new launcher without a valid signature, before downloading it and
again before putting it in place. `cargo xtask ship sign --check-embedded` refuses a key that is not the one embedded.

The update, with "Update the launcher automatically" on (Settings, the default; `check_updates` in
`launcher.json`):

1. At start, an update screen waits for the index at most 3 s. A newer launcher for this system,
   not refused: it is downloaded (with its progress), its SHA-256 and signature are checked, the
   running binary is copied to `update/previous` and the new one put in its place (on Windows,
   `self-replace` moves the running one aside first), and it is started at once. Nothing newer, the
   index late, out of reach or read from the cache: the window opens straight away.
2. The new launcher is given `RUSTCRAFT_LAUNCHER_READY=<file>` and writes it after its first frame;
   the old one then quits. If it quits first, or writes nothing within 15 s (it is stopped), the
   old one puts `update/previous` back, opens its window as usual, says so, and writes the
   version to `update/refused.json`: it is never offered again, only a newer one.
3. While the launcher runs, each reading of the index (every 30 min) that finds a newer launcher
   downloads and checks it in the background into `update/rustcraft-launcher-<version>` with
   `update/prepared.json`. The side bar then shows "Restart to update" (greyed while a game it
   started runs: it never restarts by itself). The next start, or that button, puts it in place
   after checking its bytes and signature again, without downloading it again, then as in 2.

An AppImage (below) runs its binary from a read-only mount: it updates the AppImage file itself
(`$APPIMAGE`), not the binary inside. A launcher that runs from an AppImage (`$APPIMAGE` set and its
binary under `$APPDIR`, `src/paths.rs`) takes the index's `linux-x86_64-appimage` file, checks that
it can write the AppImage's folder, keeps the old AppImage in `update/previous`, puts the new one in
its place and starts it; a bare launcher keeps taking `linux-x86_64`. It keeps the descriptors the
AppImage's runtime gave it from what it starts: else the new AppImage, or a game, would keep the
old AppImage's mount alive while it runs. The launchers 0.1.0 and 0.2
read the index as before: the new key is one more entry of `launcher.files` they never look up.

On macOS the launcher is a bundle, `rustcraft launcher.app`, its binary in
`Contents/MacOS/rustcraft-launcher` (`paths::bundle_of`). The bundle's ad hoc signature seals it
whole, so the update replaces the `.app`, never the binary inside: the index's `macos-aarch64`
file is `rustcraft-launcher-macos-aarch64.app.tar.gz` (root `rustcraft launcher.app/`, signed as
the other files with `macos-aarch64` as its system), downloaded to
`update/rustcraft-launcher-<version>.app.tar.gz`. Putting it in place
(`selfupdate::swap_bundle`) unpacks it beside the running `.app` (`.rustcraft launcher.app.new`,
the same volume), removes `com.apple.quarantine` from it, renames the running `.app` aside
(`.rustcraft launcher.app.previous`) and the new one into its place; if that fails, the old one is
renamed back. The binary inside the new `.app` is started as in 2. Once it is ready, the old one
removes the `.app` it kept aside; if it fails, it puts that `.app` back. A bare binary on macOS
(a developer's) is offered no update: only the `.app` is published there.

macOS runs an `.app` opened from its disk image, or from Downloads under quarantine (App
Translocation), from a read-only place: `/Volumes/...`, or a random copy under
`.../AppTranslocation/...` (`paths::misplaced_bundle`). There the launcher never updates itself
and shows a strip at the top of the window asking to drag it into Applications. After unpacking a
game, the launcher on macOS removes `com.apple.quarantine` from its folder (`xattr -dr`, a failure
is not fatal): a launcher running under quarantine could pass it on to what it writes, and
Gatekeeper would refuse the game, which is not notarized.

Off, a new launcher is only offered by a button of the side bar ("Update the launcher to v0.N"),
which prepares it, then "Restart to update". A launcher in a folder it cannot write (Program Files,
`/usr/bin`) never replaces itself: the button opens the download of the new binary instead.

## Build and run

A workspace of its own, as `apps/hub/`; the root `.cargo/config.toml` and toolchain apply.

```sh
cd launcher
cargo run                      # the launcher
cargo test
cargo clippy --all-targets
cargo build --release          # what archives.yml builds for each nightly
```

Environment variables, for development and tests:

- `RUSTCRAFT_LAUNCHER_HOME`: its folder instead of the default one (keep your own installs apart);
- `RUSTCRAFT_LAUNCHER_INDEX`: an index at another URL, or a file;
- `RUSTCRAFT_LAUNCHER_HUB`: another hub, or a folder holding `v1/status`; accounts are made on
  it only when it is `https://`, or `http://` to this computer, else on the official hub;
- `RUSTCRAFT_LAUNCHER_VERSION` and `RUSTCRAFT_LAUNCHER_PUBLIC_KEY`, at build time only: the version
  (see above) and another public key (hex) for the signatures, to try an update from end to end
  with a key of one's own (`openssl genpkey -algorithm ed25519`): build an old launcher (`0.2`)
  and a new one (`0.3`) with the same key, sign the new one as `cargo xtask ship sign` does, point
  `RUSTCRAFT_LAUNCHER_INDEX` to an index whose `launcher` names it by its path, and run a copy of
  the old one in a `RUSTCRAFT_LAUNCHER_HOME` of its own. The key is read when the launcher is
  built, never at run time, so nothing on a player's computer can change it; the CI never sets it;
- `RUSTCRAFT_LAUNCHER_SNAPSHOTS=<folder>`: shows each screen and window in turn, saves a picture
  of each in the folder and quits, to look at the interface. Headless, from the repository:
  `RUSTCRAFT_LAUNCHER_SNAPSHOTS=/tmp/snaps tools/dev/headless.sh 90 apps/launcher/target/debug/rustcraft-launcher`.
  The "download" steps pretend to download the newest nightly of the index, at a steady pace;
  the side bar shows a sample account and sample friends; the sign-in steps show the forms with
  sample values, an error, a request under way and a recovery code, and ask no hub; the update
  steps show the restart button and the update screen in each state, and update nothing.

On macOS and Windows it writes no menu entry: the `.app` in Applications, or the installer's
shortcuts, are the entries. On Linux its first start adds a menu entry and an icon to `~/.local/share/applications` and
`icons/`, naming the AppImage when it runs from one (never the mount, gone once it quits). A later
start writes the entry again when the launcher moved (an AppImage downloaded again elsewhere),
never when the player removed it, and never from a developer's build.

## Packages

What `archives.yml` publishes beside the bare binaries, from `packaging/`:

- **The AppImage** (`rustcraft-launcher-linux-x86_64.AppImage`): `packaging/appimage.sh BINARY
  OUTPUT` lays out an AppDir (AppRun, a link to the binary; the `.desktop`; the 256 px icon) and
  packs it with appimagetool, which it downloads at a pinned version and refuses unless its SHA-256
  matches, with the type-2 runtime pinned the same way (a static runtime: FUSE 2 or 3, no libfuse
  needed). It holds the binary alone: libGL, X11 and Wayland come from the system, as for the bare
  binary. Without FUSE: `--appimage-extract-and-run`, or `APPIMAGE_EXTRACT_AND_RUN=1`.
- **The installer for Windows** (`rustcraft-launcher-windows-x86_64-setup.exe`):
  `packaging/windows/installer.nsi`, built with NSIS on Linux (Ubuntu's `nsis`, pinned; the job
  `windows-installer` of `archives.yml`, and the job `launcher-installer` of `check.yml` checks
  that the script compiles):
  `makensis -DVERSION=0.N -DEXE=<exe> -DOUTFILE=<setup.exe> packaging/windows/installer.nsi`.
  NSIS rather than Inno Setup or an `.msi`: it builds on Linux beside the rest, in seconds, from a
  script a few dozen lines long, and installs for one user without administrator rights. It
  installs to `%LOCALAPPDATA%\Programs\rustcraft launcher`, a folder the user can write, so the
  launcher updates itself there; adds a Start menu shortcut, a desktop one (ticked by default),
  an entry of Installed apps (`HKCU`, with its icon, publisher and version) and the uninstaller,
  which removes the exe and the shortcuts and keeps `%APPDATA%\rustcraft-launcher` and the
  worlds, as it says. Installing over a running launcher offers to close it. The updates never
  run it: Installed apps shows the version the installer put there until the next install. It is
  not signed (no Authenticode certificate): SmartScreen warns about it ("More info", "Run
  anyway"). In English or French, as Windows is. `packaging/windows/rustcraft-launcher.ico` is
  `assets/icon.png` at 256, 64, 48, 32 and 16 px.
- **The app and the disk image for macOS** (`rustcraft-launcher-macos-aarch64.app.tar.gz` and
  `rustcraft-launcher-macos-aarch64.dmg`, Apple silicon): `packaging/macos/package.sh BINARY
  VERSION OUTPUT_DIR`, run on the macOS job of `archives.yml` (and by the job `launcher-macos` of
  `check.yml` around a debug build), lays out `rustcraft launcher.app` (`Contents/MacOS/rustcraft-launcher`,
  `packaging/macos/Info.plist` with the version, identifier `dev.rustcraft.launcher`, macOS 11 and
  later; the icon `rustcraft-launcher.icns`, made with `sips` and `iconutil` from the game's 512 px
  icon), signs it ad hoc (`codesign --force --deep -s -`, then `--verify --deep --strict`), and
  writes the bundle in a tar.gz (the bundle at its root, which the launcher updates from: signed
  under `macos-aarch64` like the binaries) and a disk image (UDZO) holding it beside a link to
  `/Applications`, for a first install only, unsigned and never in the index, like the installer
  for Windows. Not notarized (no Apple developer account): Gatekeeper refuses it the first time,
  until Open Anyway in System Settings, Privacy & Security. The macOS job is required like the
  others: a night without it publishes nothing.
