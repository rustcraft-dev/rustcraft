import { fuelGroups, game, withRefs } from '#lib/server/game.ts';
import { langOf } from '#lib/server/lang.ts';

export function load({ url }) {
	const smelts = game.items.filter((i) => i.smeltsInto).map((i) => ({ input: i.id, output: i.smeltsInto! }));
	return withRefs({ smelts, fuels: fuelGroups(), cookSeconds: game.cookSeconds }, ['Furnace', 'Cobblestone', 'LavaBucket', 'Bucket'], langOf(url));
}
