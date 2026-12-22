import { error } from '@sveltejs/kit';
import { games, inLangOf, notesOf, playersOf } from '#lib/server/games.ts';
import { langOfPath } from '@rustcraft/ui/i18n/index.ts';
import type { EntryGenerator, PageServerLoad } from './$types';

export const entries: EntryGenerator = () => games.map((g) => ({ game: g.id }));

export const load: PageServerLoad = ({ params, url }) => {
	const lang = langOfPath('site', url.pathname);
	const index = games.findIndex((g) => g.id === params.game);
	if (index < 0) error(404, 'No game of the network has this name');
	const game = inLangOf(games[index], lang);
	const others = games.filter((g) => g.id !== game.id).map((g) => inLangOf(g, lang));
	return {
		game: { ...game, players: playersOf(game, lang) },
		index,
		notes: notesOf(games[index]),
		// The games beside it in the catalogue, to go on to
		next: [...others.slice(index), ...others.slice(0, index)].slice(0, 3).map((g) => ({
			id: g.id,
			name: g.name,
			summary: g.summary
		}))
	};
};
