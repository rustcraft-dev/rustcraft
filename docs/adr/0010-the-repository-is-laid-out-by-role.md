# 0010. The repository is laid out by role: crates/, apps/, sdk/, ops/, vendor/

- Status: accepted
- Date: 2026-12-14

Completes [0004](./0004-the-repository-is-laid-out-by-what-each-folder-holds.md), which laid out
the assets, the packs, the tools and the docs, and left the code where it was.

## Context

After 0004 the root still held three crates of the game (`client/`, `server/`, `shared/`) beside
`crates/`, where the other crates of the same workspace were; three products of their own
(`hub/`, `launcher/`, `android/`, the Gradle project) beside them; the mod API and the kit of the
mini-games, which mod authors build against, among the game's crates (`crates/modapi`,
`crates/minigame-kit`); a patched crate of someone else in `third_party/`; and the configurations
of three hygiene tools (`deny.toml`, `taplo.toml`, `typos.toml`). From the root, one could not
tell the game's code from the products around it, nor from what a mod author uses.

## Decision

Each folder of the root holds one role:

- `crates/` every crate of the game's workspace, flat: `client`, `server`, `shared`, `game`,
  `protocol`, `codex`, the `rc_*` crates ([0007](./0007-crates-are-prefixed-rc.md)), `web`,
  `android` and `ios` (the game's binaries for those platforms), and `habitants`;
- `apps/` the products built apart from the game, each a workspace or a project of its own:
  `hub/`, `launcher/`, `web/` (the sites and the page of the browser game) and `android/` (the
  Gradle project that packs the game's Android library);
- `sdk/` what a mod is built against: `modapi/` (the WIT and its bindings) and `minigame-kit/`;
- `ops/` what goes from the repository to a machine: `docker/`, `systemd/`, `caddy/`,
  `cloudflare/`, `linux/` (it was `deploy/`);
- `vendor/` the crates of others that we patch (`renetcode`), out of the workspace;
- `assets/`, `games/`, `tools/` and `docs/` stay as 0004 set them.

The configurations of the tools leave the root: `.cargo/deny.toml`, `.taplo.toml`, `.typos.toml`.

No package is renamed: `client`, `server`, `shared` and the others keep their names, so
`cargo test -p server`, the scripts and the rules of the agents still name them the same way.
Only the paths change. The installed game does not change either: a release keeps `bin/` and
`data/`.

## Consequences

- The root reads as a list of roles; the CI's path filters follow them (`crates/**`, `apps/hub/**`).
- The crates of the game are one level deeper: `include_str!`, `CARGO_MANIFEST_DIR` joins and
  the manifests' paths take one more `../`, and `shared::paths` (in `crates/rc_core`) still names
  the source tree once.
- The machines that run a checkout (`/srv/rustcraft-hub`, `/srv/rustcraft`) see their files move
  on the next pull: what git does not track (the hub's `.env`, `realm-agent.toml`, `secrets/`,
  the sites' `build/`) stays in the old folder and is moved by hand once, and Caddy imports
  `ops/caddy/rustcraft.caddy`. The updaters of `ops/systemd/` accept both layouts, so the update
  that brings the move installs them.
- A branch open across the move is rebased; git follows the renames, which were committed alone,
  before any edit. A file added under an old path by such a branch is moved by hand.
