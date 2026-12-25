import { games, inLangOf, playersOf } from '#lib/server/games.ts';
import { langOfPath } from '@rustcraft/ui/i18n/index.ts';
import { platformsOf, readDownloads } from '#lib/server/forge.ts';
import { biomeCount, creatureCount } from '#lib/server/world.ts';

export async function load({ fetch, url }) {
	const lang = langOfPath('site', url.pathname);
	return {
		biomes: biomeCount,
		creatures: creatureCount,
		games: games.map((g) => ({ ...inLangOf(g, lang), players: playersOf(g, lang) })),
		platforms: platformsOf(await readDownloads(fetch))
	};
}
