import { effectName, game, items, withRefs } from '#lib/server/game.ts';
import { langOf } from '#lib/server/lang.ts';

export function load({ url }) {
	const lang = langOf(url);
	const potions = game.alchemy
		.filter((a) => a.vial === 'NeutralBase')
		.map((a) => ({
			...a,
			potion: items.get(a.result)!.potion!,
			color: items.get(a.result)!.potionColor,
			effectName: effectName(items.get(a.result)!.potion!.effect, lang)
		}));
	return withRefs(
		{
			base: game.alchemy.find((a) => a.vial === 'WaterVial')!,
			potions,
			longer: game.alchemyLonger,
			stronger: game.alchemyStronger,
			seconds: game.distillSeconds,
			alembic: game.recipes.find((r) => r.output === 'Alembic')!,
			vial: game.recipes.find((r) => r.output === 'GlassVial')!
		},
		['Alembic', 'GlassVial', 'WaterVial', 'MilkBucket'],
		lang
	);
}
