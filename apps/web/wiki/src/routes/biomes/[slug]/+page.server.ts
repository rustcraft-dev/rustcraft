import { error } from '@sveltejs/kit';
import { biomeByKey, biomeName, biomeNote, biomeSlug, game, items, withRefs } from '#lib/server/game.ts';
import { biomeSeo, treeName } from '#lib/server/seo.ts';
import { langOf } from '#lib/server/lang.ts';
import { DEFAULT_LANG, type Lang } from '@rustcraft/ui/i18n/index.ts';
import type { EntryGenerator } from './$types';

const bySlug = new Map(game.biomes.map((b) => [biomeSlug(b.key), b]));
export const entries: EntryGenerator = () => game.biomes.map((b) => ({ slug: biomeSlug(b.key) }));

const TREE_SAPLING: Record<string, string> = {
	Oak: 'OakSapling',
	BigOak: 'OakSapling',
	Jungle: 'JungleSapling',
	Bush: 'JungleLeaves',
	Acacia: 'AcaciaSapling'
};
/// A tree of the biome: one of the named kinds, or a shape with its key and its log
/// (`rustcraft:young_spruce` of spruce logs reads `Young spruce`, from a spruce sapling).
function treeOf(raw: unknown, lang: Lang): { tree: string; name: string | null; sapling: string | null } {
	// A named kind's name is the page's (`wiki.tree.<Kind>`); a shape's, its key
	if (typeof raw === 'string') return { tree: raw, name: null, sapling: TREE_SAPLING[raw] ?? null };
	const shape = (raw as { Shape?: { key?: string; log?: string } }).Shape;
	const name = (shape?.key ?? 'tree').replace(/^\w+:/, '').replace(/_/g, ' ');
	const sapling = shape?.log ? `${shape.log.replace(/Log$/, '')}Sapling` : null;
	const shown = lang === DEFAULT_LANG ? name : treeName(raw, lang);
	return {
		tree: name.charAt(0).toUpperCase() + name.slice(1),
		name: shown.charAt(0).toUpperCase() + shown.slice(1),
		sapling: sapling && items.has(sapling) ? sapling : null
	};
}

const link = (key: string, lang: Lang) => {
	const b = biomeByKey.get(key);
	return b ? { name: biomeName(b, lang), href: `/biomes/${biomeSlug(b.key)}` } : { name: key, href: '/biomes' };
};

export function load({ params, url }) {
	const lang = langOf(url);
	const b = bySlug.get(params.slug);
	if (!b) error(404, 'No biome has this name');
	const parents = game.biomes.filter(
		(o) =>
			o.sub_biomes.some(([k]) => k === b.key) ||
			o.border?.biome === b.key ||
			o.altitude_variants.some(([, k]) => k === b.key)
	);
	const page = withRefs(
		{
			biome: b,
			name: biomeName(b, lang),
			note: biomeNote(b.key, lang),
			colour: `rgb(${b.look.map_colour.join(' ')})`,
			trees: b.flora.trees.map(([tree, chance]) => ({ ...treeOf(tree, lang), chance })),
			subBiomes: b.sub_biomes.map(([k, share]) => ({ ...link(k, lang), share })),
			altitude: b.altitude_variants.map(([h, k]) => ({ ...link(k, lang), height: h })),
			parents: parents.map((p) => link(p.key, lang)),
			border: b.border ? { ...link(b.border.biome, lang) } : null
		},
		['Dandelion', 'Poppy', 'TallGrass', 'Fern', 'Cactus', 'Ice'],
		lang
	);
	return { ...page, seo: { ...biomeSeo(b, lang), image: `/og/biomes/${params.slug}.png` } };
}
