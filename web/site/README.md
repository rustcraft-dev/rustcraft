# rustcraft.dev

The project's website, built with SvelteKit and Bun. Every page is prerendered: the build is a
folder of static files that any web server can serve.

```sh
bun install
bun run dev        # http://localhost:5173, reloads on save
bun run check      # type-check
bun run build      # writes the site to build/
bun run preview    # serves build/ locally
```

To publish it, copy `build/` to the server and serve it as the root of `rustcraft.dev`.

`dev` and `build` first run `scripts/pictures.ts`, which copies the game's pictures the pages show
(the menu's panoramas, the creatures' portraits, the launcher's screenshots) into `static/game/`,
ignored by git. The pages read the rest of the repository when they are built: the release notes
(`docs/releases/`), the games of the network (`games/*/pack.toml`, `hub/network.example.toml`) and
the wiki's export of the game (`web/wiki/src/lib/data/game.json`).

## Its neighbours

The other sites have their own folders, in the same look (`web/ui`): the wiki (`web/wiki`,
wiki.rustcraft.dev), the account (`web/account`, account.rustcraft.dev), the server status
(`web/status`, status.rustcraft.dev), the developers' site with the code page (`web/dev`,
dev.rustcraft.dev) and the browser game (`web/play`, play.rustcraft.dev). The old addresses of
this site (`/play/`, `/account/`, `/status/`, `/code/`) are redirected to them by Caddy.

The home page shows the totals of the codebase, read by the browser from
`https://dev.rustcraft.dev/codebase.json` (`src/lib/codebase.ts`), which Caddy serves to
rustcraft.dev with the CORS header it needs.

`/news/` lists the released versions (`/changelog/`) and the posts of the devlog (`/devlog/`) in
one list by date.
