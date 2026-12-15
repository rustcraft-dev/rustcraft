# rustcraft.dev/status/

The state of the official server, as its hub tells it (`GET https://hub.rustcraft.dev/v1/status`,
read by the browser each minute). A SvelteKit app with Bun, prerendered to static files, with the
look of the other sites (`apps/web/ui`).

```sh
bun install        # the whole workspace of the sites (../README.md), from any of its folders
bun run dev        # http://localhost:5173/status/, reloads on save
bun run check      # type-check
bun run build      # writes the site to build/
```

The app lives under `/status` (`paths.base` in `vite.config.ts`): its links and files go through
`$app/paths` (`resolve`, `asset`), never a bare `/`. Caddy serves `build/` at
`https://rustcraft.dev/status/`, the prefix taken off, with its `404.html`
(`ops/caddy/rustcraft.caddy`); the old `status.rustcraft.dev` redirects there.
