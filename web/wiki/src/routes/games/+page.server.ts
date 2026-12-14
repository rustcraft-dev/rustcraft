import { GAMES, playersText } from '#lib/server/games.ts';

export function load() {
	return {
		games: GAMES.map((g) => ({
			id: g.id,
			name: g.name,
			summary: g.summary,
			players: playersText(g.players),
			lobby: g.lobby,
			href: g.href
		}))
	};
}
