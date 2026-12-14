// A mini-game of the official server: its manifest (games/<id>/pack.toml), its players, and its
// page, docs/play/games/<id>.md. A game whose page is a guide of the Codex leads there.
import { error, redirect } from '@sveltejs/kit';
import { inWiki } from '#lib/paths.ts';
import { GAMES, GUIDE, playersText } from '#lib/server/games.ts';
import { mobs, withRefs } from '#lib/server/game.ts';
import type { EntryGenerator } from './$types';

export const entries: EntryGenerator = () => GAMES.map((g) => ({ id: g.id }));

export function load({ params }) {
	const index = GAMES.findIndex((g) => g.id === params.id);
	const game = GAMES[index];
	if (!game) error(404, 'No mini-game has this name');
	if (GUIDE[game.id] || !game.page) redirect(308, inWiki(game.href));
	const next = GAMES[(index + 1) % GAMES.length];
	const previous = GAMES[(index - 1 + GAMES.length) % GAMES.length];
	// The creatures of the game, which its pack defines (bedwars_dragon is BedwarsDragon)
	const prefix = game.id.charAt(0).toUpperCase() + game.id.slice(1);
	const creatures = [...mobs.values()].filter((m) => m.id.startsWith(prefix)).map((m) => m.id);
	return withRefs(
		{
			id: game.id,
			name: game.name,
			summary: game.summary,
			players: playersText(game.players),
			lobby: game.lobby,
			page: game.page,
			creatures,
			next: { name: next.name.en, href: next.href },
			previous: { name: previous.name.en, href: previous.href }
		},
		creatures.map((id) => `mob:${id}`)
	);
}
