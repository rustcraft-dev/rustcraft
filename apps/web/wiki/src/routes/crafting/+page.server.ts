import { game, items, withRefs } from '#lib/server/game.ts';
import { langOf } from '#lib/server/lang.ts';

const ORDER = ['Stations', 'Tools', 'Materials', 'Wood', 'Blocks', 'Nature', 'Ores', 'Mobs'];

export function load({ url }) {
	const recipes = game.recipes.map((r) => ({ ...r, category: items.get(r.output)?.category ?? 'Blocks' }));
	return withRefs({ recipes, order: ORDER, tags: game.tags }, [], langOf(url));
}
