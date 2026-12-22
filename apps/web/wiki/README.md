# rustcraft.dev/wiki

The players' wiki of rustcraft, and the documentation for those who write mods, run a server or
work on the code ([below](#modding-hosting-contributing)), built with SvelteKit and Bun like the
[website](../site). Every page is prerendered: the build is a folder of static files that any web server can serve.

```sh
bun install        # the whole workspace of the sites (../README.md), from any of its folders
bun run dev        # http://localhost:5173, reloads on save
bun run check      # type-check
bun run build      # writes the wiki to build/
bun run data       # reads the game's tables again into src/lib/data/game.json (needs cargo)
```

## Where the facts come from

- `src/lib/data/game.json` is written by `crates/codex/examples/wiki_export.rs` from the game's own code:
  items, blocks, recipes, smelting, alchemy, creatures, biomes, enchantments, effects, trades,
  achievements, and the names in every game language. Run `bun run data` after changing the game.
- The textures are copied from `assets/graphics/base_textures` into `static/textures` by
  `scripts/textures.ts`, before `dev` and `build`. They are not committed twice.
- The words of the item, creature and biome pages are the game's own, those its Codex shows:
  the `codex.*` keys of `assets/lang/en.ron`, written in the Codex's markup
  (`crates/codex/src/markup.rs`), exported as blocks and lines that `src/lib/components/markup/`
  draws. Edit them there, in the corresponding language files, and run `bun run data`.
- The guides are the Codex's too: `assets/codex/guides/<slug>.<code>.md`, in the same markup,
  listed in `crates/codex/src/guides.rs`. Their tables of numbers are worked out from the game
  (`{{table <guide>.<name> | headings...}}`, in `crates/codex/src/tables/`), and exported
  worked out; `src/routes/guides/[slug]` draws them. Numbers written in their prose are kept
  with the game by hand.

- The player guide is `docs/play/<page>.md` of the repository, in Markdown, the pages the README
  links to, shown at `/guides/<page>` beside the guides of the Codex: `src/lib/server/docs.ts`
  reads them at the build and renders them with `marked`. A page whose subject is already a
  guide of the Codex points there and is not shown twice (`MOVED_PAGES`: `controls` and
  `multiplayer`); their old addresses (`/guides/keys`, `/guides/play-together`) redirect. The
  build stops on a new clash. Edit them there.
- The mini-games are `games/*/pack.toml` (name, line, French name), the players of
  `apps/hub/network.example.toml` and a page each in `docs/play/games/<id>.md`, read by
  `src/lib/server/games.ts` and shown at `/games/<id>`. A game with neither a page nor a guide
  of the Codex (`GUIDE`) stops the build.
- The creatures of the packs (the Abyss, Bed Wars, the Red Line) are exported with the others;
  their page says which pack adds them.

## The side bar and the home page

- The order of the side bar is `src/lib/nav.ts`, the only place it is written: groups, then
  links. A title left out is read from the page (the first heading of a guide, the title of a
  page of `docs/play/`, the name of a game). The home page shows the groups and the links
  marked `home`.
- `src/lib/server/nav.ts` checks it at the build: a link to a page that does not exist, a link
  twice, an unknown icon, or a page (a guide, a page of `docs/play/`, a game, a page of
  `src/routes/`) that is in no group stops the build with the list. A new page needs its line
  in `src/lib/nav.ts`.
- The counts of the home page (items, blocks, recipes, creatures, biomes, mini-games, commands,
  guides) are counted from the data, the news is read from `CHANGELOG.md`: nothing to edit.
- The search (`src/routes/search.json`) holds the pages of the side bar, the items, blocks,
  creatures, biomes, mini-games, the commands of `docs/reference/commands.md`, and the headings
  of the guides and of the documentation.

## Modding, hosting, contributing

The last group of the side bar leads to four sections for those who build on the game, which
were dev.rustcraft.dev until 2026-12-13 (`web/dev`, removed; Caddy sends its addresses here, at
the same paths):

| Section | What it holds |
|---|---|
| `/mods/` | the tutorials of a first mod and a first mini-game, `docs/MODS.md`, `docs/MINIGAMES.md`, adding a block |
| `/server/` | running a server and realms: the pages of the player guide (`/guides/run-a-server`, `/guides/realms`), listed here too |
| `/reference/` | `docs/reference/` (content format, mod API, commands, command line, protocol, assets), `ARCHITECTURE.md` and `docs/reference/architecture/`, `docs/FEATURES.md` |
| `/contribute/` | `CONTRIBUTING.md`, the first build, `SECURITY.md`, `docs/how-to/`, the READMEs of `changelog.d/` and `crates/protocol/changes/`, the decisions of `docs/adr/` |

- Their words are the Markdown files of the repository, read at the build by the same
  `src/lib/server/docs.ts`: its `LAYOUT` says which file goes on which page and in which group of
  the side bar. A new file of `docs/how-to/`, `docs/reference/` or `docs/adr/` gets a page by
  itself; a file elsewhere has to be added to `LAYOUT`. Edit the files, not the wiki.
- The sections and their order are `src/lib/sections.ts`; `src/params.ts` lets
  `src/routes/[section=section]/` take only their names. Their pages keep the addresses of
  dev.rustcraft.dev, with the last slash (`/mods/first-mod/`): the layout of the folder sets
  `trailingSlash = 'always'`. A page of the player guide listed in a section keeps its place in
  `/guides/`, and its old address under the section (`/server/run-a-server/`) leads there.
- In every page of `docs/play/` and of the sections, a link to another of these files leads to
  its page of the wiki, a link to any other file of the repository to GitHub, and an image is
  read from GitHub. The search box finds their titles and the headings of their sections.

## Writing a page

- A page is `src/routes/<path>/+page.svelte`, wrapped in `<Page title description>` with an
  optional `icon` snippet. Its `+page.server.ts` returns its data through `withRefs(data, ids)`:
  every item id or creature id found in the data, or listed in `ids`, gets the ref its links and
  icons need. A page that names an item only in its markup lists it in `ids`.
- Name an item with `<ItemLink id="IronIngot" />` (its icon, its name, a link to its page), show
  one in a slot with `<Slot id="IronIngot" count={3} />`, a recipe with `<Recipe {recipe} />`.
  Creatures are linked by their id too: `<ItemLink id="Gnawer" />`.
- Numbers are numbers of the game: read them from the code, give them in seconds and blocks, and
  write for a player, not a programmer. Facts the code does not settle are left out.
- The wiki is served under `/wiki/` (`paths.base` in `vite.config.ts`): write a link, an image or
  a fetch of its own from the wiki's root, through `inWiki` (`src/lib/paths.ts`):
  `href={inWiki('/items')}`. The data keeps the addresses from the wiki's root (`/items/apple`);
  the components add the prefix when they draw them.
- Content is in English, in sentence case.
- `<Page>` gives the page's tags (`@rustcraft/ui/Seo.svelte`): `seo` a longer `<title>` than its
  title, `image` its picture, `crumbs` the pages above it, written as structured data. The pages of
  items, creatures and biomes take their title and description from `src/lib/server/seo.ts`, facts
  of the data (a recipe, the damage, the drops, where a creature lives), and their picture from
  `scripts/og.ts`, which `build` runs before Vite (`../ui/og/README.md`). The build ends with
  `../ui/og/check.ts`, which fails on a page without its title, description or canonical address
  and writes `build/sitemap.xml`.

## Creature portraits

`assets/graphics/creatures/*.png`, the portraits of the Codex and of the wiki, are rendered from the
game's models by Blender, as found in the wild (without saddle, armour or chest), and copied into
`static/creatures` with the textures. Render them again when a model changes:

```sh
blender -b -P apps/web/wiki/scripts/render_creatures.py -- assets/models/animated assets/graphics/creatures [Kind…]
```

## Publishing

`https://rustcraft.dev/wiki/` is served by Caddy on the VPS from `/srv/rustcraft-wiki`, behind
Cloudflare (its block in `ops/caddy/rustcraft.caddy`, under `rustcraft.dev`). To publish, build
here and copy the folder:

```sh
bun run build
rsync -az --delete build/ root@<vps>:/srv/rustcraft-wiki/
```

Caddy takes `/wiki` off before reading the folder: `try_files` serves `/wiki/items/iron-ingot`
from `items/iron-ingot.html`, and a page that does not exist gets `404.html`, which shows the
wiki's own "No page here". The old address, `wiki.rustcraft.dev`, redirects there, path kept.
