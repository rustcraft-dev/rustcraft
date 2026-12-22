# apps/web/ui/og

What the site and the wiki tell search engines and link previews, beside `../Seo.svelte` (the
tags of each page: title, description, canonical address, Open Graph and Twitter, JSON-LD).

- The pictures of the previews, 1200 × 630, drawn at the build in TypeScript with `node:zlib`
  alone, no image library: `png.ts` reads the game's PNGs and writes the pictures (RGB PNG, a
  few kilobytes each: flat grounds and enlarged pixels pack better than in a JPEG, and stay sharp),
  `draw.ts` draws rectangles, textures enlarged pixel for pixel, a block as the inventory's cube,
  and text in the game's pixel font, `card.ts` lays a picture out (the Braise ground, a slot, the
  kind of page, the name, a line of facts, the address).
- `glyphs.json`: the glyphs of the pixel font (`assets/fonts/rustcraft-regular.otf`, then
  `rustcraft-accents.ttf`) as bitmaps, written by `just assetgen run web_glyphs`
  (`tools/assetgen/generate_web_glyphs.py`). Run it again when a font changes.
- Who draws what: `site/scripts/og.ts` (a picture per game of the official network, and the
  pages of the release notes and of the code) and `wiki/scripts/og.ts` (a picture per item,
  creature, biome and mini-game, with the facts of `wiki/src/lib/server/seo.ts`), into the
  `static/og/` of each app, ignored by git. Both run in the app's `build`; the wiki's draws about
  a thousand in 15 to 20 s.
- `check.ts`, the last step of both builds: fails when a page of `build/` has no `<title>`, no
  description, no canonical address or one that is not its own, no `og:image` or one missing from
  the build, or structured data that is not JSON; then writes the sitemap of the pages with their
  pictures. The site's `/sitemap.xml` is the index of its `/sitemap-site.xml`, the wiki's
  `/wiki/sitemap.xml` that of one sitemap per language: the site's `static/robots.txt` names both.

After a deploy, `tools/dev/indexnow.sh` tells the engines of IndexNow (Bing, Yandex...) to read
the pages again; its key is `site/static/<key>.txt`.
