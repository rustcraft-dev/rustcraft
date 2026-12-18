import { game, inLanguage, withRefs } from '#lib/server/game.ts';
import { langOf } from '#lib/server/lang.ts';
import { DEFAULT_LANG } from '@rustcraft/ui/i18n/index.ts';

const ORDER = ['Blocks', 'Wood', 'Nature', 'Ores', 'Materials', 'Stations', 'Tools', 'Mobs'];

export function load({ url }) {
	const lang = langOf(url);
	// The filter finds an item by its other name too: the French in English, the English in another
	const other = (name: (typeof game.items)[number]['name']) =>
		lang === DEFAULT_LANG ? name.fr : inLanguage(name, lang) === name.en ? null : name.en;
	return withRefs(
		{
			categories: ORDER,
			items: game.items.map((i) => ({ id: i.id, category: i.category, fr: other(i.name) })),
			tags: game.tags
		},
		[],
		lang
	);
}
