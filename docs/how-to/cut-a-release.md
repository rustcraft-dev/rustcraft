# Cut a release

rustcraft has two channels ([ADR 0008](../adr/0008-nightly-and-stable-channels-first.md)), both
published to the Forge, rustcraft's own release server (`https://dl.rustcraft.dev`,
[docs/reference/forge.md](../reference/forge.md)). From v0.30, a stable release also gets a
release of GitHub for its tag (job `github-release`): its notes under a link to the downloads, with
no file; the files are on the Forge only, and nothing reads the releases of GitHub.

| Channel | Version | Built | Who plays it |
|---|---|---|---|
| **Stable** | `0.30.0`, shown `v0.30` (tag `v0.30`) | from a nightly that was played | everyone: the launcher, the site's downloads, the server image `latest` |
| **Nightly** | `0.30.0-nightly.20261216`, shown `v0.30-nightly.20261216` | each night, from the newest green commit of `main` | testers: the launcher's nightly channel, the server image `nightly` |

A version is shown with two numbers when its patch is 0, everywhere a player or an operator reads
it (`v0.30`, `v0.30.1`, `v0.30-nightly.20261216`); the Forge's files and the inputs of the
workflows keep it whole (`0.30.0`).

A nightly is named after the release it leads to: the version of the workspace with its minor
number raised, and the day it was built. It sorts after the stable release before it and before
the stable release it leads to (`0.26.0 < 0.27.0-nightly.20261210 < 0.27.0`).

## Where the version lives

- The version of the game is the `version` of `[workspace.package]` in the root's `Cargo.toml`, and
  nowhere else: `client`, `server`, `shared` and `rustcraft-game` take it
  (`version.workspace = true`). The other crates are never released and stay at `0.0.0`.
- `cargo xtask version` prints it (`0.26.0`); `cargo xtask version --nightly` prints the
  nightly of today, in UTC (`0.27.0-nightly.20261210`); `--date YYYYMMDD` names another day;
  `--tag v0.27` fails unless the tag is the one of this version, and the version has its page.
- The game's build script (`crates/game/build.rs`, logic in `crates/game/src/version.rs`)
  names the build from three environment variables of the build:
  - `RUSTCRAFT_VERSION`: the version in full, as `cargo xtask version` prints it. It wins over
    the rest; a nightly version makes the channel `nightly`.
  - `RUSTCRAFT_CHANNEL`: `dev`, `nightly` or `stable`. Without it, a debug build is `dev` and
    any other (`play`, `release`) is `stable`, named after the workspace.
  - `RUSTCRAFT_NIGHTLY_DATE`: the day of a nightly built with `RUSTCRAFT_CHANNEL=nightly`
    alone; today in UTC without it. Prefer `RUSTCRAFT_VERSION` in the CI, so that every job of
    one nightly names it alike, even across midnight.
- The dedicated server (`crates/server/src/main.rs`) says `RUSTCRAFT_VERSION` too, else the version of the
  workspace: `rustcraft-server --version`, the first line of its log, its telemetry.
- The main menu shows it at the bottom right (`v0.26 · main@3dd695b`,
  `v0.27-nightly.20261210 · main@3dd695b`), and so does Settings > About.

## What's new, in the game

Settings > About (a click on the version of the main menu opens it) shows the notes of the
version, which the game's binary embeds at build time:

- a stable build: the page `docs/releases/<version>.md` (or `docs/releases/archive/`), without
  its title;
- a nightly: every fragment of `changelog.d/`, newest first, one item each;
- a dev build: none, and a line that says so (reading `changelog.d/` at each build would relink
  the game for nothing while iterating).

## Cut a stable release

A stable release is made from a nightly: the commit that testers have played, with the fragments
of `changelog.d/` it had. It goes straight to the stable channel; the safety net is to withdraw it
(below), not a channel of candidates.

1. **Choose the nightly** and **check the fragments**: `just xtask changelog` on that commit prints
   the page the version would get. Fix a fragment that reads badly first (on `main`, then wait for
   the next nightly): once released, the page is generated and kept.
2. **Start the release**, by one of these ways, which run the same workflow,
   `.github/workflows/release.yml`:
   - the web admin: Ship > Releases > **New release**: the nightly (the newest by default), the
     number, the summary; it says when the protocol or the world format changed, refuses a patch
     that changes the protocol, and asks the number to be typed again;
   - a terminal:

     ```sh
     gh workflow run release.yml --ref main -f nightly=0.30.0-nightly.20261216 \
         -f version=0.30 -f summary="One or two sentences on what the version is about."
     ```

   The number has two numbers for a new version (`0.30`, never `0.30.0`) and three for a patch
   (`0.30.1`). The run is named `Release v0.30 from 0.30.0-nightly.20261216`.
3. **What the job `prepare` does**, before anything is built:
   - refuses a number already tagged or on the Forge (listed or withdrawn), a nightly the Forge
     does not hold or withdrew, a nightly whose commit is not on `main`, and a patch whose
     protocol is not the one of the stable it corrects (`v0.30.1` must speak the protocol of
     `v0.30`: release `v0.31` instead) — `cargo xtask ship check-release`, which reads the signed
     manifests of the Forge;
   - on the nightly's commit, runs `cargo xtask release 0.30 --summary …`: it writes
     `docs/releases/0.30.md`, regenerates `CHANGELOG.md` (the last 5 versions),
     `docs/releases/README.md` and `docs/reference/protocol.md`, sets the version of the workspace
     in `Cargo.toml` and `Cargo.lock`, and removes the fragments it used;
   - commits that as `release: 0.30` (as `github-actions[bot]`), a child of the nightly's commit,
     and merges it into `main` (a fast forward when `main` has not moved since the nightly). The
     fragments added to `main` since the nightly stay for the next version. A conflict with `main`
     fails the run here, before anything is pushed, and names the files: release from a newer
     nightly, or make the release by hand (below);
   - pushes `main` and the tag `v0.30` in one atomic push: both, or neither.
4. **What the rest of `release.yml` does with the tagged commit**:
   - `check-version` refuses a commit that is not the version of the tag, or whose version has no
     page in `docs/releases/`;
   - `archives` runs `archives.yml`: `rustcraft-v0.30-linux-x86_64.tar.gz`,
     `rustcraft-v0.30-windows-x86_64.zip` and `rustcraft-v0.30-macos-aarch64.tar.gz`
     (`tools/dev/generate_release.py`, which refuses an archive that lacks a binary, a license or
     the built mod of a pack; the macOS one is signed ad hoc, not notarized; each system is
     required, and a failed job stops the release), and the launcher's binaries, AppImage, bundle,
     installer and disk image (`apps/launcher/README.md`, "Packages");
   - `ios` and `android` run `ios.yml` and `android.yml`: `rustcraft-v0.30-ios-aarch64.ipa`
     (unsigned, `docs/play/iphone.md`) and `rustcraft-v0.30-android-aarch64.apk`. The `.ipa` is
     required: a release of the Forge never changes, so one published without it would stay without
     it. When iOS does not pass (GitHub may find no macOS runner: "The job was not acquired by
     Runner"), the release does not reach the Forge (the server image is out already); use **Re-run failed jobs** on the run, within the
     7 days its archives are kept, and it goes on from there. `-f without_ios=true` (the box of Run
     workflow), chosen when the release is started, publishes without the `.ipa` if iOS fails; a
     pushed tag has no such choice. The APK is not required: when it fails, the release has none, and
     the run says so in a warning;
   - `server-image` runs `docker-image.yml`: `ghcr.io/<repo>/rustcraft-server:v0.30`, `:0.30`
     (which `v0.30.1` moves) and `:latest`, public at once;
   - `attest-image` and `attest-archives` sign where the image and every file were built
     (provenance attestations): `gh attestation verify rustcraft-v0.30-linux-x86_64.tar.gz --repo
     <repo>`;
   - `forge` stages the release (`cargo xtask ship stage --channel stable`), lists it first in the
     stable channel, signs, checks and uploads it. Its success is the release's: the launchers
     offer it at their next start;
   - `web-needed` and `web` build the browser game of the commit `release:` and publish it to the
     Forge's `v1/web/` (`web.yml`, called), when `v1/web/builds.json` lists no build of the
     release's protocol yet; a try builds it and publishes nothing. `web.yml` keeps the builds of
     the two newest stables listed, however far `main` goes.
5. **After the run**: what the workflow's token pushes starts no other workflow. The hub starts
   Check on `main`'s merge and the rebuild of the site (`apps/hub/README.md`); from a terminal:
   `gh workflow run check.yml --ref main`. The site follows the Forge by itself within minutes.
   Publish the wiki by hand ([below](#publish-the-wiki)): nothing builds it on the machine.

**The official server runs the stable.** From v0.30, `hub.rustcraft.dev` and its worlds follow
the stable channel, never `main`: within 5 minutes of the job `forge`, the machine's auto-update
(`AUTO_TRACK=stable`, `apps/hub/README.md`, "Automatic updates") reads the newest stable from the
Forge, on the machine, and deploys its commit `release:`, waiting for the worlds to stop as for any
update. `play.rustcraft.dev` then installs the browser game of the stable's protocol, and the
launchers' Stable joins it. A Deploy from the web admin or `POST /v1/update` goes to the stable too
(`?target=main` for `main`, by name only). The machine never goes back on its own: a withdrawn
stable stays deployed until an admin deploys another, and a stable that is not a descendant of
what runs (made from a nightly older than a `main` deployed by hand) waits for an admin, its log
naming the migrations it would lack. Release from a nightly that holds every migration of the
hub that the machine applied (`apps/hub/migrations/`): a hub refuses a database that knows a
migration it does not.

The nightly and `main` play on the test server, `test.rustcraft.dev`, which deploys each green
`main` (`AUTO_TRACK=main`; `apps/hub/README.md`, "The test server"): its worlds can be wiped at any
time.

**Try it first** on the Forge's folder `test/` (`https://dl.rustcraft.dev/test/v1/…`):
`gh workflow run release.yml --ref main -f nightly=… -f version=0.30 -f try=true`. The whole way
runs, but nothing is merged into `main`, no tag is pushed and no server image is built: the commit
`release:` goes to the branch `release-try/v0.30`, which the builds read, and the release to the
stable channel of `test/`, which the first try starts. The `.ipa` is required there too, unless
`-f without_ios=true`. Delete the branch afterwards
(`git push --delete origin release-try/v0.30`); `test/` is the operator's to empty on the machine.

**By hand, from a terminal** (when the release conflicts with `main`, or to release a commit that
is not a nightly): on an up-to-date `main`, `cargo xtask release 0.30 --summary "…"`, read the
diff (mainly the new page: it is what players read in the game and the launcher), commit it alone
as `release: 0.30`, push it, and once its CI is green tag it with two numbers when the patch is 0
(`v0.30.0` is refused): `git tag v0.30 && git push origin v0.30`. A pushed tag runs the same jobs
from `check-version` on, and checks the number and the protocol of a patch against the Forge too.

**A broken release**: withdraw it, from the web admin's Releases page or
`gh workflow run forge-channel.yml -f action=withdraw -f version=0.30.0`. The stable before it is
offered first again; `-f action=restore` puts it back at its place. A number is never used twice:
fix `main`, then release the next patch from a newer nightly. The tag and the commit `release:` stay.

## Publish the wiki

The wiki's home says the version and its news (`CHANGELOG.md`). Once the job `forge` is green, on
the commit `release:` (`git pull --ff-only` on `main`), with root's SSH access to the machine:

```sh
just sites build:wiki      # needs a few GB of memory; its check fails on a broken page
rsync -az --delete apps/web/wiki/build/ root@<vps>:/srv/rustcraft-wiki/
curl -s https://rustcraft.dev/wiki/ | grep -oE 'v[0-9]+\.[0-9.]*[0-9]' | head -n 1    # the version released
tools/dev/indexnow.sh --wiki
```

## The nightly

Nothing to do by hand. `nightly.yml` starts at the end of each run of the CI on `main`, and at
03:17 UTC for a day without a push (GitHub starts a schedule hours late, or never: it is only the
fallback). Once a day (UTC), the first start that finds no nightly of that day on the Forge:

1. takes the newest commit of `main` whose CI (`check.yml`) is green, and stops there when it is the
   newest of the Forge's nightly channel already. `main` itself may be ahead: a commit still being
   tested, or red, waits;
2. names the version and writes the notes once (`cargo xtask version --nightly`, `cargo xtask
   notes`: the newest fragments of `changelog.d/`), for every job after it, and stops when the Forge
   holds that version already: a release of the Forge never changes, so a day has one nightly,
   even started by hand;
3. builds the archives (`archives.yml`), the `.ipa` and the APK (`ios.yml`, `android.yml`, not
   required: a nightly without one says so in a warning) and the server image
   (`docker-image.yml`), without any right to write to the repository's contents;
4. publishes them to the Forge (job `forge`: `cargo xtask ship stage`, `channel`, `sign`,
   `verify`, `upload`), names the image `:nightly`, and tags `launcher-v0.N` on the nightly's
   commit when its launcher is a new version (a tag of git, never a release).

The nightly has no provenance attestation: GitHub signs the commit the workflow started from, the
head of `main`, which is often newer than the green commit that was built. Its notes and the game
say the commit.

By hand:

- **publish one now**: `gh workflow run nightly.yml` (it still takes the newest green commit), or
  the admin's Releases page;
- **the archives of a branch**, to have them tested: `gh workflow run nightly.yml --ref <branch>`;
  they are artifacts of the run, kept 7 days, and nothing is published;
- **go back to the nightly before**: withdraw the current one (`gh workflow run forge-channel.yml
  -f action=withdraw -f version=<its version>`, or the admin). The next night publishes the newest
  green commit: to stay back until a fix is on `main`, pause the nightly too;
- **pause the nightly**: `gh workflow disable nightly.yml` (the admin's Pause), and `gh workflow
  enable nightly.yml` to resume;
- **a nightly on this machine**: `RUSTCRAFT_VERSION=$(cargo xtask version --nightly) just play`.

## The launcher

The rustcraft launcher (`apps/launcher/`) reads the Forge's channels and releases
([docs/reference/forge.md](../reference/forge.md)): the versions it can install, and itself, the
launcher built with the newest release of its channel. The launchers up to v0.6 read
`https://github.com/<repo>/releases/download/nightly-builds/index.json`, which was written for the
last time with the launcher v0.8, which reads the Forge: they update to it once, and nothing writes
that release again.

The launcher's version is `0.N`, resolved by `tools/dev/launcher_version.py` from the newest
`launcher-v0.N` tag reachable from the commit (the `launcher-version` job of `archives.yml`, which
needs the commit history and tags: `fetch-depth: 0`, `fetch-tags: true`): it stays `0.N` while
`apps/launcher/` has not changed since that tag, and moves to `0.(N+1)` once `apps/launcher/`
differs from it — by one per published version. `nightly.yml` tags `launcher-v0.N` the first night
it publishes that version. The game's tags stay `v0.N`: never tag the launcher with one.

The launchers installed replace themselves with a newer one at start (`apps/launcher/README.md`,
"Its version and its updates"), and only with a binary signed by the secret `LAUNCHER_SIGNING_KEY`
(PEM, PKCS#8, made by `openssl genpkey -algorithm ed25519`): `cargo xtask ship sign
--check-embedded` signs the binaries, the AppImage and the macOS bundle with it, refuses a key whose
public key is not the one the launcher embeds (`PUBLIC_KEY_HEX` in
`apps/launcher/src/selfupdate.rs`), and the same key signs the Forge's manifests. To change the
key: a new pair, the new public key in the launcher, the new secret, and a launcher signed with
the old key to carry the new one to the launchers installed.

## The server image

`docker-image.yml` also publishes `:dev-<sha>` for each push of `main` that changes the server; its
server says the nightly of the day and its commit. The machine of the official server waits for that
run before it deploys a commit, and refuses one whose run was cancelled. So each push builds its image
to the end, beside the others: the workflow has no `concurrency` group, and keeps the name of its
file, which the script installed on the machine reads.

## Why not cargo-dist

Looked at on paper on 2026-12-10 (version 0.34), and not adopted. It would bring installers (a shell
and a PowerShell script, an `.msi`) beside the archives, checksums, attestations and notes we have.
Against that:

- an archive of the game is mostly not its binaries: `data/`, the packs of the network in
  `data/network/`, the mods built to WebAssembly. `dist` takes extra folders as they are
  (`include`), so a step of ours would still build the mods and lay the folders out: the part of
  `generate_release.py` that matters stays;
- it puts the binaries at the root of the archive, where the game has `bin/` beside `data/`, and its
  script installers are made for binaries on the `PATH`, not for a game and its data;
- it generates its own `release.yml`, driven by the tags of versions. The nightly (one release
  replaced each night, from the newest green commit) and the server image would stay ours beside it.

Worth another look when an installer for Windows is wanted, for its `.msi` alone.
