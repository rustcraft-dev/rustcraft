# rustcraft.dev

The project's website, built with SvelteKit and Bun. Every page is prerendered: the build is a
folder of static files that any web server can serve.

```sh
bun install        # the whole workspace of the sites (../README.md), from any of its folders
bun run dev        # http://localhost:5173, reloads on save
bun run check      # type-check
bun run build      # writes the site to build/
bun run preview    # serves build/ locally
```

To publish it, copy `build/` to the server and serve it as the root of `rustcraft.dev`.

`dev` and `build` first run `scripts/pictures.ts`, which copies the game's pictures the pages show
(the menu's panoramas, the creatures' portraits, the launcher's screenshots and icon) into
`static/game/`, ignored by git. `build` then draws the pictures of the link previews
(`scripts/og.ts`, into `static/og/`), and ends with `../ui/og/check.ts`, which fails on a page
without its title, description or canonical address and writes `sitemap.xml`
(`../ui/og/README.md`). `static/robots.txt` names the sitemap, `static/llms.txt` sums the game up
for language models, and `static/<key>.txt` is the key of `tools/dev/indexnow.sh`. The pages read the rest of the repository when they are built: the release notes
(`docs/releases/`), the games of the network (`games/*/pack.toml`, `apps/hub/network.example.toml`) and
the wiki's export of the game (`apps/web/wiki/src/lib/data/game.json`).

## Its neighbours

The other sites have their own folders, in the same look (`apps/web/ui`): the wiki (`apps/web/wiki`,
`rustcraft.dev/wiki/`, with the documentation for modders, hosts and contributors), the browser game
(`apps/web/play`, play.rustcraft.dev), and two apps of their own served under this site's address by
Caddy: the account (`apps/web/account`, at `/account/`) and the server status (`apps/web/status`, at
`/status/`). Their links between them are full addresses (`apps/web/ui/links.ts`): a link of this site
to `/account/` leaves its router for a page load. The old addresses `/play/` and the old
subdomains (account., status., dev. and admin.rustcraft.dev) are redirected by Caddy
(`ops/caddy/README.md`).

The pages of the header: `/game/` (the whole game on one page: what it is, then the world read
from the wiki's export of the game, then playing together, the official server with its live
status and its games, each with a page at `/game/<game>/`), the wiki, `/changelog/` (the notes of
every version, and its Atom feed at `/changelog.xml`), `/codebase/` (with `/repo/`; `/code/` leads there) and
`/community/`. The old addresses `/world/`, `/solo/`, `/network/`, `/multiplayer/` (and their
pages of games), `/news/` and `/devlog/` are redirected by Caddy (`ops/caddy/rustcraft.caddy`).

## The code pages

`/codebase/` shows the state of the codebase: the growth of its lines since the first commit, commits
and lines added and removed over the last day, week and month, its rank among known open-source
projects, a map of its folders and their growth week by week, its languages, what the tree holds
(tests, functions, packages, games, textures...), the types of the commits, records, the latest
commits and the people. Missing fields of an older JSON hide their sections. It reads
`/codebase.json` each minute while it is shown (`src/lib/codebase.ts`), and the home page reads
its totals once. The file is not part of the build: Caddy serves it beside the build, on
rustcraft.dev (`ops/caddy/rustcraft.caddy`).
`tools/dev/codebase_stats.py` writes it from any commit of a repository (with no argument, it
prints a summary of `HEAD`), and on the official machine `rustcraft-codebase.timer` runs it every
2 minutes on a mirror of `main` (`ops/systemd/rustcraft-codebase.sh`).

To install the timer on the machine, as root:

```sh
cd /srv/rustcraft && git pull --ff-only   # the site's checkout, not the updaters' /srv/rustcraft-hub
install -m 755 ops/systemd/rustcraft-codebase.sh /usr/local/sbin/
install -m 644 ops/systemd/rustcraft-codebase.{service,timer} /etc/systemd/system/
install -d -m 755 /srv/rustcraft-codebase
systemctl daemon-reload && systemctl enable --now rustcraft-codebase.timer
```

The other projects of the ranking are in `src/lib/codebase-ranking.json`, with the day they were
measured: each one counted by `tree_stats` of the same script (the same `LANGUAGES`) on a shallow
clone of its default branch, by hand for now. rustcraft's own line is the live count.

To look at the page locally: `python3 tools/dev/codebase_stats.py --json apps/web/site/static/codebase.json`
from the root of the repository (the file is ignored by git), then `bun run dev`.

`/repo/` shows the state of the repository on GitHub: the last runs of each workflow on `main`,
the latest commits, the open issues and pull requests, and the releases of the Forge. The browser
reads them (`src/lib/github.ts`) from GitHub's public API without a token, 3 requests a load, and
from the Forge's two channels, kept 5 minutes in
the tab and asked again every 10 minutes while the page is shown, against GitHub's limit of 60 an
hour for an address. When the limit is reached the page says until when.
