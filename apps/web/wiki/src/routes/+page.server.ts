// The home page: the counts of the game, the paths of the side bar, what the last release brought,
// the mini-games and the platforms. Everything is read from the game, the repository and the
// order of the wiki (`#lib/nav.ts`): nothing here is written by hand that could go stale.
import { withRefs } from '#lib/server/game.ts';
import { COUNTS, NAV } from '#lib/server/nav.ts';
import { GAMES } from '#lib/server/games.ts';

const read = (glob: Record<string, string>) => Object.values(glob)[0] ?? '';
const CHANGELOG = read(
	import.meta.glob('../../../../../CHANGELOG.md', { query: '?raw', import: 'default', eager: true }) as Record<string, string>
);
const COMMANDS = read(
	import.meta.glob('../../../../../docs/reference/commands.md', { query: '?raw', import: 'default', eager: true }) as Record<string, string>
);

/** The last release of the changelog: its version and, for each part of its New, its first line. */
function lastRelease() {
	const [, version = '', body = ''] = /^## rustcraft (\S+)\n([\s\S]*?)(?=^## rustcraft |(?![\s\S]))/m.exec(CHANGELOG) ?? [];
	const fresh = /^### New\n([\s\S]*?)(?=^### |(?![\s\S]))/m.exec(body)?.[1] ?? '';
	const parts = fresh.split(/^#### /m).slice(1);
	const news = parts.flatMap((part) => {
		const [title, ...rest] = part.split('\n');
		const bullet = rest.find((l) => l.startsWith('- '));
		if (!bullet) return [];
		// Its first sentence, without the marks of Markdown
		const words = bullet
			.slice(2)
			.replace(/\[([^\]]*)\]\([^)]*\)/g, '$1')
			.replace(/[*`]/g, '');
		const sentence = /^(.+?[.:])(\s|$)/.exec(words)?.[1] ?? words;
		// Too long, it is cut at the last whole word
		const line = sentence.length > 110 ? `${sentence.slice(0, 108).replace(/[\s,;:]+\S*$/, '')}…` : sentence;
		return [{ part: title.trim(), line: line.replace(/[.:]$/, '') }];
	});
	return { version, news };
}

export function load() {
	const release = lastRelease();
	const commands = COMMANDS.split('\n').filter((l) => /^\| `\/[a-z]+` \|/.test(l)).length;
	const games = GAMES.map((g) => ({ name: g.name.en, fr: g.name.fr, href: g.href, lobby: g.lobby }));
	const icons = NAV.flatMap((s) => [s.icon, ...s.links.map((l) => l.icon ?? '')]).filter(Boolean);
	return withRefs(
		{
			version: release.version,
			news: release.news,
			counts: [
				{ n: COUNTS.items, what: 'items', href: '/items' },
				{ n: COUNTS.blocks, what: 'blocks', href: '/items' },
				{ n: COUNTS.recipes, what: 'recipes', href: '/crafting' },
				{ n: COUNTS.creatures, what: 'creatures', href: '/creatures' },
				{ n: COUNTS.biomes, what: 'biomes', href: '/biomes' },
				{ n: COUNTS.games, what: 'mini-games', href: '/games' },
				{ n: commands, what: 'commands', href: '/guides/commands' },
				{ n: COUNTS.guides, what: 'guides', href: '/guides/first-day' }
			],
			paths: NAV.map((s) => ({ ...s, links: s.links.filter((l) => l.home) })),
			games
		},
		icons
	);
}
