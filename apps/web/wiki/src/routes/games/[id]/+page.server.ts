// A mini-game of the official server: its manifest (games/<id>/pack.toml), its players, and its
// page, docs/play/games/<id>.md. A game whose page is a guide of the Codex leads there.
import { error, redirect } from '@sveltejs/kit';
import { DEFAULT_LANG, inLang } from '@rustcraft/ui/i18n/index.ts';
import { BASE, inWiki } from '#lib/paths.ts';
import { GAMES, GUIDE, playersText, textIn } from '#lib/server/games.ts';
import { mobs, withRefs } from '#lib/server/game.ts';
import { langOf } from '#lib/server/lang.ts';
import type { EntryGenerator } from './$types';

export const entries: EntryGenerator = () => GAMES.map((g) => ({ id: g.id }));

export function load({ params, url }) {
	const lang = langOf(url);
	const index = GAMES.findIndex((g) => g.id === params.id);
	const game = GAMES[index];
	if (!game) error(404, 'No mini-game has this name');
	if (GUIDE[game.id] || !game.page) redirect(308, inLang('wiki', inWiki(game.href), lang, BASE));
	const next = GAMES[(index + 1) % GAMES.length];
	const previous = GAMES[(index - 1 + GAMES.length) % GAMES.length];
	// The creatures of the game, which its pack defines (bedwars_dragon is BedwarsDragon)
	const prefix = game.id.charAt(0).toUpperCase() + game.id.slice(1);
	const creatures = [...mobs.values()].filter((m) => m.id.startsWith(prefix)).map((m) => m.id);
	return withRefs(
		{
			id: game.id,
			name: textIn(game.name, lang),
			// Its name in the other language: French on an English page, English elsewhere
			other: lang === DEFAULT_LANG ? game.name.fr : game.name.en,
			summary: textIn(game.summaries, lang),
			players: playersText(game.players, lang),
			lobby: game.lobby,
			page: game.page,
			creatures,
			next: { name: textIn(next.name, lang), href: next.href },
			previous: { name: textIn(previous.name, lang), href: previous.href }
		},
		creatures.map((id) => `mob:${id}`),
		lang
	);
}
