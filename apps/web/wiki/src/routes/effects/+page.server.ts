import { creatures, factsOf, game, inLanguage, withRefs } from '#lib/server/game.ts';
import { langOf } from '#lib/server/lang.ts';

export function load({ url }) {
	const lang = langOf(url);
	const effects = game.effects.map((e) => ({
		...e,
		title: inLanguage(e.name, lang),
		text: inLanguage(e.does, lang),
		potions: game.items.filter((i) => i.potion?.effect === e.id).map((i) => i.id),
		foods: game.items.filter((i) => i.foodEffect?.effect === e.id).map((i) => ({ id: i.id, ...i.foodEffect! })),
		mobs: creatures.filter((m) => m.effect?.effect === e.id).map((m) => ({ id: m.id, text: factsOf(m, lang).effect! }))
	}));
	return withRefs({ effects }, ['MilkBucket'], lang);
}
