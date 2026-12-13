# Caddy

`rustcraft.caddy` is the configuration of the sites of rustcraft.dev on the official machine,
one block per subdomain:

| Address | What | Served from |
|---|---|---|
| rustcraft.dev | the showcase (`web/site`) | `/srv/rustcraft/web/site/build` |
| play.rustcraft.dev | the browser game (`web/play`) | `/srv/rustcraft-play/current` |
| wiki.rustcraft.dev | the wiki (`web/wiki`) | `/srv/rustcraft-wiki` (copied by rsync) |
| account.rustcraft.dev | the player's account (`web/account`) | `/srv/rustcraft/web/account/build` |
| status.rustcraft.dev | the state of the network (`web/status`) | `/srv/rustcraft/web/status/build` |
| dev.rustcraft.dev | modding, hosting, contributing, the code (`web/dev`) | `/srv/rustcraft/web/dev/build` |
| admin.rustcraft.dev | the hub's web admin, relayed to the hub | the hub's image |
| hub.rustcraft.dev | the hub's API | the hub |

play.rustcraft.dev, hub.rustcraft.dev and admin.rustcraft.dev resolve straight to the machine (no
proxy): the game servers listen on UDP at play.rustcraft.dev, and the hub limits requests,
the admin's logins among them, by the address of the client, which a proxy would hide. The
others sit behind Cloudflare's proxy. The zone's records and settings are in
`deploy/cloudflare/README.md`.

The machine's `/etc/caddy/Caddyfile` imports it from the site's checkout, beside the blocks of
other services:

```caddy
import /srv/rustcraft/deploy/caddy/rustcraft.caddy
```

After a change, as root:

```sh
cd /srv/rustcraft && git pull --ff-only
caddy validate --config /etc/caddy/Caddyfile && systemctl reload caddy
```

The static sites are built in their checkout on the machine (`bun install && bun run build` in
`web/site`, `web/account`, `web/status` and `web/dev`); the wiki is built elsewhere and copied
(`web/wiki/README.md`). The browsers' origins the hub accepts are `HUB_WEB_ORIGINS` and
`HUB_STATUS_ORIGINS` in `hub/compose.yaml`.
