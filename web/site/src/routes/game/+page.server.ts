import { games, lobby, playersOf } from '#lib/server/games.ts';
import { biomes, creatures } from '#lib/server/world.ts';

export function load() {
	return {
		biomes,
		creatures,
		lobby,
		games: games.map((g) => ({ ...g, players: playersOf(g) }))
	};
}
