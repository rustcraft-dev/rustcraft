import { biomeName, biomeNote, biomeSlug, game, withRefs } from '#lib/server/game.ts';
import { langOf } from '#lib/server/lang.ts';

export function load({ url }) {
	const lang = langOf(url);
	return withRefs({
		biomes: game.biomes.map((b) => ({
			name: biomeName(b, lang),
			href: `/biomes/${biomeSlug(b.key)}`,
			colour: `rgb(${b.look.map_colour.join(' ')})`,
			note: biomeNote(b.key, lang),
			surface: b.ground.surface,
			herds: [...new Set(b.herds.map((h) => h.kind))]
		}))
	}, [], lang);
}
