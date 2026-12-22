import { games, inLangOf, lobby, playersOf } from '#lib/server/games.ts';
import { langOfPath } from '@rustcraft/ui/i18n/index.ts';
import { platformsOf, readDownloads } from '#lib/server/forge.ts';
import { biomes, creatureCount } from '#lib/server/world.ts';

export async function load({ fetch, url }) {
	const lang = langOfPath('site', url.pathname);
	return {
		biomes,
		creatures: creatureCount,
		lobby: lobby && inLangOf(lobby, lang),
		games: games.map((g) => ({ ...inLangOf(g, lang), players: playersOf(g, lang) })),
		platforms: platformsOf(await readDownloads(fetch))
	};
}
