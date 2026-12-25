import { error } from '@sveltejs/kit';
import { hasPortrait, biomeName, biomeSlug, creatures, factsOf, game, lootOf, slugOf, withRefs } from '#lib/server/game.ts';
import { packOrigin } from '#lib/server/games.ts';
import { kindOf, mobSeo } from '#lib/server/seo.ts';
import { langOf } from '#lib/server/lang.ts';
import type { EntryGenerator } from './$types';

const bySlug = new Map(creatures.map((m) => [slugOf(m.id), m]));

export const entries: EntryGenerator = () => creatures.map((m) => ({ slug: slugOf(m.id) }));

export function load({ params, url }) {
	const lang = langOf(url);
	const mob = bySlug.get(params.slug);
	if (!mob) error(404, 'No creature has this name');
	const habitats = game.biomes.flatMap((b) =>
		b.herds
			.filter((h) => h.kind === mob.id)
			.map((h) => ({ name: biomeName(b, lang), href: `/biomes/${biomeSlug(b.key)}`, chance: h.chance, fewest: h.fewest, most: h.most }))
	);
	const page = withRefs(
		{
			mob,
			portrait: hasPortrait(mob.id),
			kind: kindOf(mob),
			facts: factsOf(mob, lang),
			loot: lootOf(mob.id, lang),
			habitats,
			origin: mob.pack ? packOrigin(mob.pack, lang) : null
		},
		[`mob:${mob.id}`],
		lang
	);
	return { ...page, seo: { ...mobSeo(mob, lang), image: `/og/creatures/${params.slug}.png` } };
}
