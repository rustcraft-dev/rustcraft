# web/ui

The look shared by the sites of rustcraft.dev (the site, the wiki, the account, the status and the
developers' site), taken from the game's own UI: the tokens of `assets/ui/theme.ron` (charcoal panels, the
gold of the Brasier, the teal of experience), bevelled buttons and inventory slots, Pixelify Sans
for titles and Inter for text.

It is a folder of sources, not a package: each site reaches it through the alias `$ui`
(`alias: { $ui: '../ui' }` in its `vite.config.ts`, with `resolve.dedupe: ['svelte']` and
`server.fs.allow: ['..']`, since the folder lies outside the site), and brings the fonts itself
(`@fontsource/pixelify-sans`, `@fontsource-variable/inter`, `@fontsource/press-start-2p`).

- `tokens.css`: the colours, the type, the layout, and the classes `.band`, `.wrap`, `.lead`,
  `.kicker`, `.btn` (`.primary`, `.big`), `.panel`, `.slot`, `.tag` (`.gold`, `.teal`), `.pixel`.
  Imported once by each site's root layout. The old names (`--rust`, `--fg`, `--surface`...)
  are aliases of the new ones.
- `links.ts`: every address (the sites: `SITE`, `PLAY`, and `WIKI`, `ACCOUNT`, `STATUS` under
  `SITE`; Discord, GitHub, the launcher...), the header's entries and the footer's columns. A link of
  them is a page of the site (`path`) or a full address (`href`); `linkHref` resolves it.
- `SiteHeader.svelte`, `SiteFooter.svelte`: on every page of every site. `origin` is `''` on the
  site (rustcraft.dev) and `SITE` on every other one, so that their links lead to the site's
  pages; the links to the other sites are always full addresses. A site's layout passes
  `current` (a `NavKey`; the site's own reads it from the path with `navKeyOf`).
- `PageHead.svelte`: the head of a page (its `<title>`, description and title band, over a
  picture of the game if given).
- `StatusPill.svelte`, `status.ts`: the state of the official server, read from the hub.
- `fonts.ts`: the display font's digits.
- `assets/`: the mark (the favicon) and the game's title, `title.png` (draw it with `.pixel`).

The copy of the sites is in English, factual and short: what a player does in the game, no
slogans.
