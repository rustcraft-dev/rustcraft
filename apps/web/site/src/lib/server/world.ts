// What the game's page shows of its data: the biomes and the number of creatures, from the export
// of the game's registries the wiki is built from (`apps/web/wiki/src/lib/data/game.json`), so that both
// sites name the same things. Read when the site is built.

const files = import.meta.glob('../../../../wiki/src/lib/data/game.json', {
	import: 'default',
	eager: true
}) as Record<string, GameData>;

interface Text {
	text: string;
}
interface Mob {
	vehicle: boolean;
}
interface Biome {
	key: string;
	name: string;
}
interface GameData {
	mobs: Mob[];
	biomes: Biome[];
	biomeNotes: Record<string, Text[]>;
}

const game: GameData = Object.values(files)[0] ?? { mobs: [], biomes: [], biomeNotes: {} };

const spaced = (name: string) => name.replace(/([a-z])([A-Z])/g, '$1 $2');
/** How many creatures the wiki has a page for: not the boat, which is an item. */
export const creatureCount = game.mobs.filter((m) => !m.vehicle).length;

export const biomes = game.biomes.map((b) => {
	const id = b.key.replace(/^rustcraft:/, '');
	return {
		name: spaced(b.name),
		slug: id.replace(/_/g, '-'),
		note: game.biomeNotes[id]?.map((t) => t.text).join(' ') ?? ''
	};
});
