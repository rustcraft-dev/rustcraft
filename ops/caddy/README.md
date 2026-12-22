# Caddy

`rustcraft.caddy` is the configuration of the sites of rustcraft.dev on the official machine,
one block per name.

| Address | What | Served from |
|---|---|---|
| rustcraft.dev | the showcase (`apps/web/site`) | `/srv/rustcraft/apps/web/site/build` |
| rustcraft.dev/wiki/ | the wiki, with the docs for modders, hosts and contributors (`apps/web/wiki`) | `/srv/rustcraft-wiki` (copied by rsync) |
| rustcraft.dev/account/ | the player's account (`apps/web/account`) | `/srv/rustcraft/apps/web/account/build` |
| rustcraft.dev/status/ | the state of the network (`apps/web/status`) | `/srv/rustcraft/apps/web/status/build` |
| play.rustcraft.dev | the browser game (`apps/web/play`) | `/srv/rustcraft-play/current` |
| hub.rustcraft.dev | the hub's API, and its web admin at `/admin/` | the hub |
| test.rustcraft.dev | the test server: its hub's API and admin, and its browser game at `/play/` | the test hub (`apps/hub/README.md`, "The test server"), `/srv/rustcraft-play-test/current` |
| dl.rustcraft.dev | the Forge: the builds of the game, the launcher and the sites, and their manifests | `/srv/rustcraft-forge` (sent by rsync) |

The wiki, the account and the status are SvelteKit apps of their own, built with their prefix
(`paths.base`): Caddy takes the prefix off before reading their folder (`handle_path`, one block
each: the machine's Caddy 2.6 has no snippets with arguments) and gives each its own `404.html`,
and the site's to every other address (the block's `handle_errors`). `/account/` is written in
the launchers already installed: it never moves.

The old names only redirect, for good (301), the path kept: account.rustcraft.dev to
`rustcraft.dev/account/`, status.rustcraft.dev to `rustcraft.dev/status/`, wiki.rustcraft.dev to
`rustcraft.dev/wiki/`, dev.rustcraft.dev to the same path under `rustcraft.dev/wiki/` (but `/code`
and `/codebase.json` to rustcraft.dev), and
admin.rustcraft.dev to hub.rustcraft.dev (`/` to `/admin/`).

The Forge's files are sent by the CI as the user `forge`, whose one key
(`/etc/rustcraft-forge/authorized_keys`, set by `/etc/ssh/sshd_config.d/rustcraft-forge.conf`)
runs `rrsync /srv/rustcraft-forge` and nothing else: no shell, no forwarding, no path outside
the folder. The CI holds that key as the secret `FORGE_SSH_KEY`, and the machine's host key as
`FORGE_KNOWN_HOSTS`, and connects to `FORGE_SSH_HOST` (`hub.rustcraft.dev`: `dl` is proxied, so
it carries no SSH); the public address is the variable `FORGE_URL`. Manifests are signed with the
launcher's key (`LAUNCHER_SIGNING_KEY`), which every installed launcher already trusts. Blobs (`/v1/blobs/<sha256>`) never change and are cached for a year; every
other file, the manifests among them, for a minute.

play.rustcraft.dev, hub.rustcraft.dev and test.rustcraft.dev resolve straight to the machine (no proxy): the game
servers listen on UDP at play.rustcraft.dev, and the hub limits requests, the admin's logins
among them, by the address of the client, which a proxy would hide. The others sit behind
Cloudflare's proxy. The zone's records and settings are in
`ops/cloudflare/README.md`.

The machine's `/etc/caddy/Caddyfile` imports it from the site's checkout, beside the blocks of
other services:

```caddy
import /srv/rustcraft/ops/caddy/rustcraft.caddy
```

After a change, as root:

```sh
cd /srv/rustcraft && git pull --ff-only
caddy validate --config /etc/caddy/Caddyfile && systemctl reload caddy
```

The official server, `hub.rustcraft.dev`, runs the newest stable release, never `main`: its
auto-update follows the Forge's stable channel (`AUTO_TRACK=stable`, `apps/hub/README.md`,
"Automatic updates"), and `play.rustcraft.dev` the browser game of its protocol. `main` goes to
the test server, `test.rustcraft.dev`.

The static sites are built in their checkout on the machine, in the workspace of the sites
(`apps/web/README.md`): `cd /srv/rustcraft/apps/web && bun install --frozen-lockfile && bun run
build:site && bun run build:account && bun run build:status` (or `bun run build`, which builds the
wiki and the admin too); the wiki is built elsewhere and copied (`apps/web/wiki/README.md`). The browsers' origins the hub accepts are `HUB_WEB_ORIGINS` and
`HUB_STATUS_ORIGINS` in `apps/hub/compose.yaml`.
