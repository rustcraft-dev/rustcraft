// What the game's page counts of its data: the biomes and the creatures, from the export of the
// game's registries the wiki is built from (`apps/web/wiki/src/lib/data/game.json`). Read when the
// site is built.

const files = import.meta.glob('../../../../wiki/src/lib/data/game.json', {
	import: 'default',
	eager: true
}) as Record<string, GameData>;

interface Mob {
	vehicle: boolean;
}
interface GameData {
	mobs: Mob[];
	biomes: unknown[];
}

const game: GameData = Object.values(files)[0] ?? { mobs: [], biomes: [] };

/** How many creatures the wiki has a page for: not the boat, which is an item. */
export const creatureCount = game.mobs.filter((m) => !m.vehicle).length;

export const biomeCount = game.biomes.length;
