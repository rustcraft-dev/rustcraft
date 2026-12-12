# web/dev

The site of `dev.rustcraft.dev`: the documentation for people who write mods, run a server or work
on the code. A static SvelteKit site, in the look of `web/ui`.

- `bun install && bun run build` writes the site to `build/`, which Caddy serves at the root of
  `dev.rustcraft.dev`. `bun run check` checks the types; `bun run dev` serves it while you edit.
- The pages are the Markdown files of the repository (`docs/`, `ARCHITECTURE.md`,
  `CONTRIBUTING.md`...), read at build time by `src/lib/server/docs.ts`: the `LAYOUT` there says
  which file goes on which page. A link between two of them leads to the other page, a link to
  the player guide (`docs/play/`) to the wiki, and a link to any other file to GitHub. A new file
  of `docs/how-to/`, `docs/reference/` or `docs/adr/` gets a page by itself; a file elsewhere has
  to be added to `LAYOUT`.
- The live numbers of the codebase moved to `rustcraft.dev/code/` (`web/site`): Caddy redirects
  `/code/` there. It still serves `/codebase.json` here, written every 2 minutes by
  `tools/dev/codebase_stats.py`, for the pages that read it from this address.
