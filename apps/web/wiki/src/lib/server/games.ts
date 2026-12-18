// The mini-games of the official network, read when the wiki is built: their names and their one
// line from `games/<id>/pack.toml`, the players a round takes from `apps/hub/network.example.toml` (the
// hub's built-in catalogue), and their page, `docs/play/games/<id>.md`, written by hand. The three
// games the Codex has a guide for keep that guide as their page (`GUIDE`).
import { DEFAULT_LANG, translate, type Lang } from '@rustcraft/ui/i18n/index.ts';
import { renderDoc, type Rendered } from '#lib/server/docs.ts';

const ROOT = '../../../../../../';
const read = (pattern: Record<string, string>) =>
	Object.fromEntries(Object.entries(pattern).map(([path, text]) => [path.slice(ROOT.length), text]));

const packs = read(
	import.meta.glob('../../../../../../games/*/pack.toml', { query: '?raw', import: 'default', eager: true }) as Record<string, string>
);
const pages = read(
	import.meta.glob('../../../../../../docs/play/games/*.md', { query: '?raw', import: 'default', eager: true }) as Record<string, string>
);
const network = Object.values(
	import.meta.glob('../../../../../hub/network.example.toml', { query: '?raw', import: 'default', eager: true }) as Record<string, string>
)[0] ?? '';

/** The games whose page is a guide of the Codex: `/games/<id>` leads there. */
export const GUIDE: Record<string, string> = {
	skyway: 'skyway',
	orb: 'orb',
	weightless: 'room-without-up'
};

export type Game = {
	id: string;
	/** Its name in every language its manifest gives, by code (English at least). */
	name: Texts;
	summary: string;
	/** Its line in every language its manifest gives. */
	summaries: Texts;
	players: { min: number; max: number } | null;
	/** The lobby: where the games are played from, not one of them. */
	lobby: boolean;
	/** Where its page is: `/games/<id>`, or its guide. */
	href: string;
	page: (Rendered & { path: string }) | null;
};

/** A text of a manifest by language code: `en` always, '' when it lacks one. */
export type Texts = Record<string, string> & { en: string; fr: string };

/** `key = { en = "...", fr = "...", ... }` of a manifest, every language it gives. */
export function text(toml: string, key: string): Texts {
	const line = new RegExp(`^${key}\\s*=\\s*\\{(.*)\\}\\s*$`, 'm').exec(toml)?.[1] ?? '';
	const texts: Record<string, string> = {};
	for (const [, code, value] of line.matchAll(/([\w-]+)\s*=\s*"((?:[^"\\]|\\.)*)"/g))
		texts[code] = value.replace(/\\"/g, '"');
	return { ...texts, en: texts.en ?? '', fr: texts.fr ?? '' };
}

/** `texts` in `lang`, or in English when it has none in that language. */
export const textIn = (texts: Record<string, string | null | undefined>, lang: string): string =>
	texts[lang] || texts.en || '';

/** The players of each game of the catalogue: its `[[games]]` tables. */
const players = new Map(
	network
		.split(/^\[\[games\]\]\s*$/m)
		.slice(1)
		.flatMap((table) => {
			const id = /^id\s*=\s*"([^"]+)"/m.exec(table)?.[1];
			const min = /^min_players\s*=\s*(\d+)/m.exec(table)?.[1];
			const max = /^max_players\s*=\s*(\d+)/m.exec(table)?.[1];
			return id && min && max ? [[id, { min: +min, max: +max }] as const] : [];
		})
);

/** Every game, the lobby first, then in the order of the hub's catalogue, then the others. */
export const GAMES: Game[] = Object.entries(packs)
	.flatMap(([path, toml]) => {
		const id = /^games\/([^/]+)\/pack\.toml$/.exec(path)?.[1];
		if (!id || !/^features\s*=.*"minigame"/m.test(toml)) return [];
		const file = `docs/play/games/${id}.md`;
		const page = file in pages ? { path: file, ...renderDoc(file, pages[file]) } : null;
		return [
			{
				id,
				name: text(toml, 'name'),
				summary: text(toml, 'summary').en,
				summaries: text(toml, 'summary'),
				players: players.get(id) ?? null,
				lobby: id === 'lobby',
				href: GUIDE[id] ? `/guides/${GUIDE[id]}` : `/games/${id}`,
				page
			}
		];
	})
	.sort((a, b) => {
		const rank = (g: Game) => (g.lobby ? -1 : [...players.keys()].indexOf(g.id) + 1 || 999);
		return rank(a) - rank(b) || a.id.localeCompare(b.id);
	});

const contentPacks = import.meta.glob('../../../../../../assets/content/*/pack.toml', {
	query: '?raw',
	import: 'default',
	eager: true
}) as Record<string, string>;

/** Where a creature of a pack comes from: its game, or the content pack (the Abyss). */
export function packOrigin(pack: string, lang = 'en'): { name: string; href: string | null; folder: string } | null {
	const game = GAMES.find((g) => g.id === pack);
	if (game) return { name: textIn(game.name, lang), href: game.href, folder: `games/${pack}` };
	const toml = Object.entries(contentPacks).find(([path]) => path.endsWith(`/assets/content/${pack}/pack.toml`))?.[1];
	return toml ? { name: textIn(text(toml, 'name'), lang), href: null, folder: `assets/content/${pack}` } : null;
}

/** The games themselves, without the lobby. */
export const MINIGAMES = GAMES.filter((g) => !g.lobby);

// A game is a page of the wiki: one with no page of its own and no guide would be a dead link.
const missing = GAMES.filter((g) => !g.page && !GUIDE[g.id]);
if (missing.length)
	throw new Error(
		`games without a page: ${missing.map((g) => g.id).join(', ')}. Write docs/play/games/<id>.md (web/wiki/README.md).`
	);

/** "1 to 8 players", "2 players". */
export function playersText(p: Game['players'], lang: Lang = DEFAULT_LANG): string | null {
	if (!p) return null;
	return p.min === p.max
		? translate(lang, 'wiki.games.players', { n: p.max })
		: translate(lang, 'wiki.games.players_range', { min: p.min, max: p.max });
}
