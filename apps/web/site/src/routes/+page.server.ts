import { longDate } from '#lib/server/release.ts';
import { games, inLangOf, lobby, playersOf } from '#lib/server/games.ts';
import { langOfPath } from '@rustcraft/ui/i18n/index.ts';
import { platformsOf, readDownloads } from '#lib/server/forge.ts';

export async function load({ fetch, url }) {
	const lang = langOfPath('site', url.pathname);
	const downloads = await readDownloads(fetch);
	const { release } = downloads;
	return {
		release: release && { ...release, when: longDate(release.date, lang) },
		lobby: lobby && inLangOf(lobby, lang),
		games: games
			.map((g) => inLangOf(g, lang))
			.map((g) => ({ id: g.id, name: g.name, summary: g.summary, players: playersOf(g, lang) })),
		// For what the page tells search engines: the systems it is offered on
		platforms: platformsOf(downloads)
	};
}
