// The index the search box reads: every page's title, where it is, and what it is.
import { json } from '@sveltejs/kit';
import { NAV } from '#lib/nav.ts';
import { OWN_DOCS } from '#lib/server/docs.ts';
import { SECTIONS } from '#lib/sections.ts';
import { biomeName, biomeSlug, creatures, game, refs, slugOf } from '#lib/server/game.ts';

export const prerender = true;

const section = (key: string) => SECTIONS.find((s) => s.key === key)!.title;

export function GET() {
	const entries = [
		...NAV.flatMap((s) => s.links.map((l) => ({ t: l.title, h: l.href, k: 'Guide', i: l.icon && refs[l.icon]?.icon ? `/textures/${refs[l.icon].icon}` : undefined }))),
		...game.items.map((i) => ({
			t: i.name.en ?? i.id,
			f: i.name.fr ?? undefined,
			h: `/items/${slugOf(i.id)}`,
			k: i.category,
			i: refs[i.id].icon ? `/textures/${refs[i.id].icon}` : undefined
		})),
		...creatures.map((m) => ({
			t: m.name.en ?? m.id,
			f: m.name.fr ?? undefined,
			h: `/creatures/${slugOf(m.id)}`,
			k: m.boss ? 'Boss' : m.hostile ? 'Hostile' : m.villager ? 'Villager' : 'Animal',
			i: refs[`mob:${m.id}`]?.picture
		})),
		...game.biomes.map((b) => ({ t: biomeName(b), h: `/biomes/${biomeSlug(b.key)}`, k: 'Biome' })),
		// The documents of the sections, and each of their sections (`sub`: after the pages)
		...OWN_DOCS.map((d) => ({ t: d.title, h: d.href, k: section(d.section) })),
		...OWN_DOCS.flatMap((d) =>
			d.headings.map((h) => ({ t: h.text, h: `${d.href}#${h.id}`, k: d.title, sub: true }))
		)
	];
	return json(entries);
}
