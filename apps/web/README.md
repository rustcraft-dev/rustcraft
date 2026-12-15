# apps/web

The web fronts of Rustcraft, in one bun workspace:

| Folder | What | Served at |
| --- | --- | --- |
| `site/` | the showcase | rustcraft.dev |
| `wiki/` | the wiki and the docs for modders, hosts and contributors | rustcraft.dev/wiki/ |
| `account/` | the player's account | rustcraft.dev/account/ |
| `status/` | the state of the network | rustcraft.dev/status/ |
| `admin/` | the hub's web admin, built into the hub's image | hub.rustcraft.dev/admin/ |
| `ui/` | `@rustcraft/ui`, Braise: the components and tokens the apps share (`ui/README.md`) | |
| `config/` | `@rustcraft/web-config`: the Vite configuration and the `tsconfig` the apps share | |
| `play/` | the page of the game in a browser, plain HTML outside the workspace (`play/README.md`) | play.rustcraft.dev |

Each app stays an app of its own, a SvelteKit project built to static files in its `build/`.
They share one `node_modules/` and one `bun.lock`, here: install once, from this folder.

```sh
bun install                 # every app, and the packages they share
bun run build               # every app, one after the other, each into its build/
bun run build:wiki          # one app (site, wiki, account, admin, status)
bun run check               # svelte-check of every app; check:<app> for one
bun run dev:site            # one app's dev server, which reloads on save
```

From the root of the repository, `just sites [script]` installs and runs one of these scripts
(`just sites`, `just sites check`, `just sites dev:wiki`). The scripts of an app of its own (the
wiki's `data`, the site's `pictures`) run in its folder: `cd wiki && bun run data`.

- An app imports the shared look by its package's name: `import SiteHeader from
  '@rustcraft/ui/SiteHeader.svelte'`, `import '@rustcraft/ui/tokens.css'`.
- Its `vite.config.ts` is `app({ kit, fallback, ...vite })` of `@rustcraft/web-config/vite.js`:
  the SvelteKit plugin with the static adapter and the runes, `resolve.dedupe` of svelte and
  `server.fs.allow` of this folder, and what the app adds (its `paths`, its `csp`). Its
  `tsconfig.json` extends SvelteKit's and `@rustcraft/web-config/tsconfig.json`.
- A dependency that several apps use takes the same version in each of their `package.json`.
- The hub's image builds the admin in this workspace (`apps/hub/Dockerfile`, stage `admin-ui`),
  and Check's job `hub-admin` type-checks and builds it.

On the machine of rustcraft.dev, the site, the account and the state are built in place
(`ops/caddy/README.md`):

```sh
cd /srv/rustcraft/apps/web && bun install --frozen-lockfile && bun run build:site && bun run build:account && bun run build:status
```
