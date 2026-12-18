// The index the search box reads: every page of the side bar, every item, block, creature and
// biome, every mini-game, every chat command, and the sections of the guides and documents, each
// with where it is and what it is. `sub` marks a section of a page, ranked after whole pages.
// One index per language of the wiki: `/search.json` in English, `/<code>/search.json` in
// another (its names in that language, `f` the English one, so that both are found), listed in
// the pages to prerender by vite.config.ts.
import { json } from '@sveltejs/kit';
import { OWN_DOCS, PLAY } from '#lib/server/docs.ts';
import { GAMES, textIn } from '#lib/server/games.ts';
import { guideIn, navIn } from '#lib/server/nav.ts';
import { SECTIONS } from '#lib/sections.ts';
import { biomeName, biomeSlug, creatures, game, inLanguage, refs, slugOf } from '#lib/server/game.ts';
import { langOf } from '#lib/server/lang.ts';
import { plain, type Block } from '#lib/markup.ts';
import { anchorOf } from '#lib/anchor.ts';
import { DEFAULT_LANG, translate, type Lang } from '@rustcraft/ui/i18n/index.ts';

export const prerender = true;

const section = (key: string, lang: Lang) => translate(lang, SECTIONS.find((s) => s.key === key)!.title);
const iconOf = (id: string | undefined) => {
	const ref = id ? refs[id] : undefined;
	return ref?.picture ?? (ref?.icon ? `/textures/${ref.icon}` : undefined);
};

// The chat commands, from the page generated from the game's code (`just docs`)
const COMMANDS = Object.values(
	import.meta.glob('../../../../../../docs/reference/commands.md', { query: '?raw', import: 'default', eager: true }) as Record<string, string>
)[0]
	.split('\n')
	.flatMap((line) => {
		const m = /^\| `(\/[a-z]+)` \| `([^`]+)` \| ([^|]+) \|/.exec(line);
		return m ? [{ name: m[1], usage: m[2].replace(/\\\|/g, '|'), who: m[3].trim() }] : [];
	});

/** The headings of level 2 of a guide of the Codex, with the anchors its page gives them. */
function guideHeadings(blocks: Block[]) {
	return blocks
		.slice(1)
		.filter((b) => b.type === 'heading' && b.level === 2)
		.map((b) => plain((b as Extract<Block, { type: 'heading' }>).text));
}

/** An entry: its title, its name in the other language, its address, what it is, its icon. */
type Entry = { t: string; f?: string; h: string; k: string; i?: string; sub?: boolean; p?: boolean };

/**
 * A name in `lang`, and the other one the search finds it by: the French in English (as the
 * index always gave), the English in another language.
 */
function names(text: { en: string | null; fr: string | null; [lang: string]: string | null | undefined }, id: string, lang: Lang) {
	const t = inLanguage(text, lang) ?? id;
	const other = lang === DEFAULT_LANG ? text.fr : text.en;
	return { t, f: other && other !== t ? other : lang === DEFAULT_LANG ? (text.fr ?? undefined) : undefined };
}

/** The index in `lang`. */
function index(lang: Lang) {
	const tr = (key: Parameters<typeof translate>[1], params?: Record<string, string>) => translate(lang, key, params);
	const pages: Entry[] = navIn(lang).flatMap((s) =>
		s.links.map((l) => ({ t: l.title, h: l.href, k: s.title, i: iconOf(l.icon), p: true }))
	);
	const entries: Entry[] = [
		...pages,
		...GAMES.map((g) => ({
			t: textIn(g.name, lang),
			f: lang === DEFAULT_LANG ? g.name.fr : g.name.en,
			h: g.href,
			k: g.lobby ? tr('wiki.search.kind_games') : tr('wiki.search.kind_game')
		})),
		...COMMANDS.map((c) => ({
			t: c.name,
			h: `/guides/commands`,
			k: c.who === 'every player' ? tr('wiki.search.kind_command_everyone') : tr('wiki.search.kind_command')
		})),
		...game.items.map((i) => {
			const category = translate(lang, `wiki.category.${i.category}` as Parameters<typeof translate>[1]);
			return {
				...names(i.name, i.id, lang),
				h: `/items/${slugOf(i.id)}`,
				k: i.block ? tr('wiki.search.kind_block', { category }) : category,
				i: iconOf(i.id)
			};
		}),
		...creatures.map((m) => ({
			...names(m.name, m.id, lang),
			h: `/creatures/${slugOf(m.id)}`,
			k: m.boss
				? tr('wiki.kind.boss')
				: m.hostile
					? tr('wiki.kind.hostile')
					: m.villager
						? tr('wiki.kind.villager')
						: tr('wiki.search.kind_creature'),
			i: iconOf(`mob:${m.id}`)
		})),
		...game.biomes.map((b) => ({
			t: biomeName(b, lang),
			...(lang === DEFAULT_LANG || biomeName(b, lang) === biomeName(b) ? {} : { f: biomeName(b) }),
			h: `/biomes/${biomeSlug(b.key)}`,
			k: tr('wiki.search.kind_biome')
		})),
		// The documents of the sections
		...OWN_DOCS.map((d) => ({ t: d.title, h: d.href, k: section(d.section, lang) })),
		// The sections of every guide and document (`sub`: after the pages)
		...game.guides.flatMap((g) => {
			const title = pages.find((e) => e.h === `/guides/${g.slug}`)?.t ?? g.slug;
			return guideHeadings(guideIn(g, lang)).map((text) => ({
				t: text,
				h: `/guides/${g.slug}#${anchorOf(text)}`,
				k: title,
				sub: true
			}));
		}),
		...PLAY.flatMap((p) => p.headings.map((h) => ({ t: h.text, h: `/guides/${p.slug}#${h.id}`, k: p.title, sub: true }))),
		...GAMES.flatMap((g) =>
			(g.page?.headings ?? []).map((h) => ({ t: h.text, h: `${g.href}#${h.id}`, k: textIn(g.name, lang), sub: true }))
		),
		...OWN_DOCS.flatMap((d) =>
			d.headings.map((h) => ({ t: h.text, h: `${d.href}#${h.id}`, k: d.title, sub: true }))
		)
	];
	// One entry per name and address: a mini-game is a page of the side bar too, which gains its
	// French name
	const seen = new Map<string, Entry>();
	for (const e of entries) {
		const key = `${e.t}\n${e.h}`;
		const first = seen.get(key);
		if (!first) seen.set(key, { ...e });
		else if (e.f && !first.f) first.f = e.f;
	}
	return [...seen.values()];
}

export function GET({ url }) {
	return json(index(langOf(url)));
}
