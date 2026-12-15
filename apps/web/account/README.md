# rustcraft.dev/account/

A player's Rustcraft account in the browser: log in or create an account, the profile, the worlds
in the cloud and the friends. A SvelteKit app with Bun, prerendered to static files, with the look
of the other sites (`apps/web/ui`). Nothing of it is indexed (`noindex`, and Caddy's
`X-Robots-Tag`).

The page calls the hub (`https://hub.rustcraft.dev/v1/account/*`, `src/lib/account.ts`) with the
hub's cookie (`credentials: 'include'`): the hub allows the origin of rustcraft.dev in its CORS settings
(`HUB_WEB_ORIGINS`). The skins
in `static/skins` are those of the game (`assets/graphics/skins`).

```sh
bun install        # the whole workspace of the sites (../README.md), from any of its folders
bun run dev        # http://localhost:5173/account/, reloads on save
bun run check      # type-check
bun run build      # writes the site to build/
bunx vite build --mode demo   # a build of review: made-up data, no hub (src/lib/demo.ts)
```

The page follows the game's own screens: the profile, the friends as the game's friends panel
shows them (tabs Friends, Requests and Blocked, the field that sends a request, the friend
settings), and the worlds in the cloud. A build of review (`--mode demo`) answers itself with the
made-up data of `src/lib/demo.ts` instead of calling the hub, to look at the page filled without
an account: `?out` opens it logged out, `?empty` with an account that has nothing yet. Any other
build leaves that file out.

The app lives under `/account` (`paths.base` in `vite.config.ts`): its links, files and the
address of its error page go through `$app/paths` (`resolve`, `asset`), never a bare `/`. Caddy
serves `build/` at `https://rustcraft.dev/account/`, the prefix taken off, with its `404.html`
(`ops/caddy/rustcraft.caddy`). That address is written in the launchers installed
(`apps/launcher/src/account.rs`); the old `account.rustcraft.dev` redirects there.
