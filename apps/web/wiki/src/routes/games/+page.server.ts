import { DEFAULT_LANG } from '@rustcraft/ui/i18n/index.ts';
import { GAMES, playersText, textIn } from '#lib/server/games.ts';
import { langOf } from '#lib/server/lang.ts';

export function load({ url }) {
	const lang = langOf(url);
	return {
		games: GAMES.map((g) => ({
			id: g.id,
			name: textIn(g.name, lang),
			// Its name in the other language: French on an English page, English elsewhere
			other: lang === DEFAULT_LANG ? g.name.fr : g.name.en,
			summary: textIn(g.summaries, lang),
			players: playersText(g.players, lang),
			lobby: g.lobby,
			href: g.href
		}))
	};
}
