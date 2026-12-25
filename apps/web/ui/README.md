# apps/web/ui

Braise, the look shared by the sites of rustcraft.dev (the site, the wiki, the account, the status),
the same as the launcher's and the game's: warm brown grounds, square corners, 2 px borders,
bevelled buttons, one ember-orange action per screen, cyan for the focus and the links, rustcraft
Regular (the game's pixel font) for every text. The admin (apps/web/admin) takes the same tokens, with
classes of its own, and the page of the game in a browser (apps/web/play) a copy of them.

It is the package `@rustcraft/ui` of the workspace of the sites (`apps/web/README.md`), sources
with no build of their own: each app lists it in its `dependencies` (`"@rustcraft/ui":
"workspace:*"`) and imports its files by name (`import SiteHeader from
'@rustcraft/ui/SiteHeader.svelte'`), compiled by the app's Vite with the same svelte as the app.
The fonts are served from `assets/fonts/`, declared by `tokens.css`: no site brings its own.

- `braise.css`: the tokens, the block of custom properties between the `braise` markers, written
  by `just tokens` from `assets/ui/braise.toml`: edit that file, never the block.
- `tokens.css`: the tokens (`braise.css`), the fonts, and the classes `.band`, `.wrap`, `.lead`, `.btn`
  (`.primary`, `.danger`, `.sm`, `.big`), `.panel`, `.card` (`.im`, `.ct`), `.g3`, `.g4`, `.stat`,
  `.slot`, `.pill` (`.ok`, `.warn`, `.mode`, `.danger`, `.focus`), `.field`, `.tabs`, `.nr` (a row
  of a side bar), `.sl`, `.list`, `.pixel`. The names of before Braise (`--gold`, `--panel`, `--text`...) are
  aliases of the tokens.
- `links.ts`: every address (the sites: `SITE`, `PLAY`, and `WIKI`, `ACCOUNT`, `STATUS` under
  `SITE`; Discord, GitHub, the launcher...), the header's entries and the footer's columns. A link of
  them is a page of the site (`path`) or a full address (`href`); `linkHref` resolves it.
- `SiteHeader.svelte`, `SiteFooter.svelte`: on every page of every site: the launcher's header
  laid flat (the mark and the title, the tabs underlined in orange, the state of the network, the
  account, Download). `origin` is `''` on the
  site (rustcraft.dev) and `SITE` on every other one, so that their links lead to the site's
  pages; the links to the other sites are always full addresses. A site's layout passes
  `current` (a `NavKey`; the site's own reads it from the path with `navKeyOf`).
- `PageHead.svelte`: the head of a page (its `<title>`, description and title band, over a
  picture of the game if given), its tags through `Seo.svelte`.
- `Seo.svelte`: what a page tells search engines and link previews: its `<title>`, description,
  canonical address (the address it is built at), Open Graph and Twitter tags with its picture,
  and its structured data (JSON-LD). Every page of the site and of the wiki has one; the build
  checks them and writes the sitemaps (`og/README.md`).
- `og/`: the pictures of the link previews drawn at the build, and the check of the pages
  (`og/README.md`).
- `status.ts`: the state of the official server, read from the hub.
- `ErrorPage.svelte`: the page of an address a site does not have, the same on every site.
- `assets/`: the mark (the favicon), the game's title, `title.png` (draw it with `.pixel`), and
  the fonts.

The copy of the sites is in English, factual and short: what a player does in the game, no
slogans.
