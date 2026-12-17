import { games, lobby, playersOf } from '#lib/server/games.ts';
import { platformsOf, readDownloads } from '#lib/server/forge.ts';
import { biomes, creatures } from '#lib/server/world.ts';

export async function load({ fetch }) {
	return {
		biomes,
		creatures,
		lobby,
		games: games.map((g) => ({ ...g, players: playersOf(g) })),
		platforms: platformsOf(await readDownloads(fetch))
	};
}
