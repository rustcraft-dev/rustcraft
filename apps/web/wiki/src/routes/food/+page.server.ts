import { DEFAULT_LANG } from '@rustcraft/ui/i18n/index.ts';
import { effectName, game, withRefs } from '#lib/server/game.ts';
import { langOf } from '#lib/server/lang.ts';

export function load({ url }) {
	const lang = langOf(url);
	const foods = game.items
		.filter((i) => i.food)
		.map((i) => ({
			id: i.id,
			hunger: i.food!.hunger,
			saturation: i.food!.saturation,
			effect: i.foodEffect,
			// The effect by name: its id in English, as the page always showed it
			effectShown: i.foodEffect && (lang === DEFAULT_LANG ? i.foodEffect.effect : effectName(i.foodEffect.effect, lang)),
			remains: i.eatenRemains,
			cooked: game.items.find((o) => o.smeltsInto === i.id)?.id ?? null,
			crafted: game.recipes.some((r) => r.output === i.id)
		}))
		.sort((a, b) => b.hunger + b.saturation - (a.hunger + a.saturation));
	return withRefs({ foods }, ['MilkBucket'], lang);
}
