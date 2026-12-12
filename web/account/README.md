# account.rustcraft.dev

A player's Rustcraft account in the browser: log in or create an account, the profile, the worlds
in the cloud and the friends. A SvelteKit app with Bun, prerendered to static files, with the look
of the other sites (`web/ui`). Nothing of it is indexed (`noindex`, `robots.txt`).

The page calls the hub (`https://hub.rustcraft.dev/v1/account/*`, `src/lib/account.ts`) with the
hub's cookie (`credentials: 'include'`): the hub allows this origin in its CORS settings. The skins
in `static/skins` are those of the game (`assets/graphics/skins`).

```sh
bun install
bun run dev        # http://localhost:5173, reloads on save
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

Caddy serves `build/` as the root of `account.rustcraft.dev`.
