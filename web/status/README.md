# status.rustcraft.dev

The state of the official server, as its hub tells it (`GET https://hub.rustcraft.dev/v1/status`,
read by the browser each minute). A SvelteKit app with Bun, prerendered to static files, with the
look of the other sites (`web/ui`).

```sh
bun install
bun run dev        # http://localhost:5173, reloads on save
bun run check      # type-check
bun run build      # writes the site to build/
```

Caddy serves `build/` as the root of `status.rustcraft.dev`.
