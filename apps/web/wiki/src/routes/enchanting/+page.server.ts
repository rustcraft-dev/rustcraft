import { enchantmentLevels, enchantmentName, game, withRefs } from '#lib/server/game.ts';
import { langOf } from '#lib/server/lang.ts';

export function load({ url }) {
	const lang = langOf(url);
	const repairs = Object.entries(
		game.items
			.filter((i) => i.repair)
			.reduce<Record<string, string[]>>((acc, i) => {
				(acc[i.repair!] ??= []).push(i.id);
				return acc;
			}, {})
	);
	return withRefs(
		{
			enchantments: game.enchantments.map((e) => ({
				...e,
				name: enchantmentName(e, lang),
				levels: enchantmentLevels(e, lang)
			})),
			repairs,
			table: game.recipes.find((r) => r.output === 'EngravingTable') ?? null,
			anvil: game.recipes.find((r) => r.output === 'Anvil') ?? null
		},
		['EngravingTable', 'Anvil'],
		lang
	);
}
