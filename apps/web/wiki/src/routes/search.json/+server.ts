// The index the search box reads: every page of the side bar, every item, block, creature and
// biome, every mini-game, every chat command, and the sections of the guides and documents, each
// with where it is and what it is. `sub` marks a section of a page, ranked after whole pages.
import { json } from '@sveltejs/kit';
import { OWN_DOCS, PLAY } from '#lib/server/docs.ts';
import { GAMES } from '#lib/server/games.ts';
import { NAV } from '#lib/server/nav.ts';
import { SECTIONS } from '#lib/sections.ts';
import { biomeName, biomeSlug, creatures, game, refs, slugOf } from '#lib/server/game.ts';
import { plain, type Block } from '#lib/markup.ts';
import { anchorOf } from '#lib/anchor.ts';

export const prerender = true;

const section = (key: string) => SECTIONS.find((s) => s.key === key)!.title;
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

/** An entry: its title, its French name, its address, what it is, its icon. */
type Entry = { t: string; f?: string; h: string; k: string; i?: string; sub?: boolean; p?: boolean };

export function GET() {
	const pages: Entry[] = NAV.flatMap((s) =>
		s.links.map((l) => ({ t: l.title, h: l.href, k: s.title, i: iconOf(l.icon), p: true }))
	);
	const entries: Entry[] = [
		...pages,
		...GAMES.map((g) => ({ t: g.name.en, f: g.name.fr, h: g.href, k: g.lobby ? 'Mini-games' : 'Mini-game' })),
		...COMMANDS.map((c) => ({
			t: c.name,
			h: `/guides/commands`,
			k: c.who === 'every player' ? 'Command, everyone' : 'Command'
		})),
		...game.items.map((i) => ({
			t: i.name.en ?? i.id,
			f: i.name.fr ?? undefined,
			h: `/items/${slugOf(i.id)}`,
			k: i.block ? `Block · ${i.category}` : i.category,
			i: iconOf(i.id)
		})),
		...creatures.map((m) => ({
			t: m.name.en ?? m.id,
			f: m.name.fr ?? undefined,
			h: `/creatures/${slugOf(m.id)}`,
			k: m.boss ? 'Boss' : m.hostile ? 'Hostile' : m.villager ? 'Villager' : 'Creature',
			i: iconOf(`mob:${m.id}`)
		})),
		...game.biomes.map((b) => ({ t: biomeName(b), h: `/biomes/${biomeSlug(b.key)}`, k: 'Biome' })),
		// The documents of the sections
		...OWN_DOCS.map((d) => ({ t: d.title, h: d.href, k: section(d.section) })),
		// The sections of every guide and document (`sub`: after the pages)
		...game.guides.flatMap((g) => {
			const title = pages.find((e) => e.h === `/guides/${g.slug}`)?.t ?? g.slug;
			return guideHeadings(g.en as Block[]).map((text) => ({
				t: text,
				h: `/guides/${g.slug}#${anchorOf(text)}`,
				k: title,
				sub: true
			}));
		}),
		...PLAY.flatMap((p) => p.headings.map((h) => ({ t: h.text, h: `/guides/${p.slug}#${h.id}`, k: p.title, sub: true }))),
		...GAMES.flatMap((g) =>
			(g.page?.headings ?? []).map((h) => ({ t: h.text, h: `${g.href}#${h.id}`, k: g.name.en, sub: true }))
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
	return json([...seen.values()]);
}
