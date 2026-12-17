import { latest, longDate } from '#lib/server/release.ts';
import { games, lobby, playersOf } from '#lib/server/games.ts';
import { platformsOf, readDownloads } from '#lib/server/forge.ts';

export async function load({ fetch }) {
	return {
		release: latest ? { ...latest, when: longDate(latest.date) } : null,
		lobby,
		games: games.map((g) => ({ id: g.id, name: g.name, summary: g.summary, players: playersOf(g) })),
		// For what the page tells search engines: the systems it is offered on
		platforms: platformsOf(await readDownloads(fetch))
	};
}
