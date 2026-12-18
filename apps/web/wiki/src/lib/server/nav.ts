// The side bar and the paths of the home page, from the order of `#lib/nav.ts` and the pages
// themselves, and the check that keeps every page of the wiki reachable: the build stops when a
// page is in no group of the order, when the order names a page that does not exist, or when it
// names one twice. Every page of the wiki that is not one of the game's records (an item, a
// creature, a biome) nor a document of a section is listed below, from where it comes from.
import { NAV_ORDER, type NavSection } from '#lib/nav.ts';
import { SECTIONS } from '#lib/sections.ts';
import { game, refs } from '#lib/server/game.ts';
import { PLAY } from '#lib/server/docs.ts';
import { GAMES, textIn } from '#lib/server/games.ts';
import { plain, type Block } from '#lib/markup.ts';
import { DEFAULT_LANG, translate, type Lang } from '@rustcraft/ui/i18n/index.ts';

/** The title of each guide of the Codex: its first heading. */
const guideTitle = (blocks: Block[], slug: string) => {
	const head = blocks[0];
	return head?.type === 'heading' ? plain(head.text) : slug;
};

/** The pages of the routes of their own (`src/routes/<name>/+page.svelte`), as /<name>. */
const ROUTES = Object.keys(import.meta.glob('../../routes/*/+page.svelte'))
	.map((path) => /routes\/([^/]+)\/\+page\.svelte$/.exec(path)?.[1])
	.filter((name): name is string => !!name && !name.startsWith('[') && !name.startsWith('('))
	.map((name) => `/${name}`);

/** A guide of the Codex in `lang`, or in English when it has none in that language. */
export const guideIn = (guide: (typeof game.guides)[number], lang: Lang) =>
	((guide as unknown as Record<string, Block[] | null | undefined>)[lang] ?? guide.en) as Block[];

/** Every page that must be in the side bar, and its own title in `lang`. */
const pagesIn = (lang: Lang): Map<string, string> =>
	new Map([
		...game.guides.map((g) => [`/guides/${g.slug}`, guideTitle(guideIn(g, lang), g.slug)] as const),
		...PLAY.map((p) => [`/guides/${p.slug}`, p.title] as const),
		...GAMES.filter((g) => g.page).map((g) => [`/games/${g.id}`, textIn(g.name, lang)] as const),
		...ROUTES.map((href) => [href, href.slice(1)] as const),
		...SECTIONS.map((s) => [`/${s.key}/`, translate(lang, s.title)] as const)
	]);

/** Every page that must be in the side bar, and its own title. */
export const PAGES = pagesIn(DEFAULT_LANG);

// The check: run when the wiki is built, so that a page left out stops the build.
{
	const placed = NAV_ORDER.flatMap((g) => g.entries.map((e) => e.href));
	const problems: string[] = [];
	const twice = placed.filter((href, i) => placed.indexOf(href) !== i);
	if (twice.length) problems.push(`placed twice: ${[...new Set(twice)].join(', ')}`);
	const dead = placed.filter((href) => !PAGES.has(href));
	if (dead.length) problems.push(`no such page: ${dead.join(', ')}`);
	const orphans = [...PAGES.keys()].filter((href) => !placed.includes(href));
	if (orphans.length) problems.push(`in no group of the side bar: ${orphans.join(', ')}`);
	const icons = NAV_ORDER.flatMap((g) => [g.icon, ...g.entries.map((e) => e.icon)])
		.filter((icon): icon is string => !!icon)
		.filter((icon) => !refs[icon] && !refs[icon.startsWith('mob:') ? icon : `mob:${icon}`]);
	if (icons.length) problems.push(`no item or creature has the icon: ${icons.join(', ')}`);
	if (problems.length) throw new Error(`The order of the wiki (src/lib/nav.ts): ${problems.join('; ')}`);
}

/** The counts the blurbs of the groups may name, read from the game. */
export const COUNTS = {
	items: game.items.length,
	blocks: game.blocks.length,
	recipes: game.recipes.length,
	creatures: game.mobs.filter((m) => !m.vehicle).length,
	biomes: game.biomes.length,
	games: GAMES.filter((g) => !g.lobby).length,
	/** The guides of the Codex and the pages of the player guide. */
	guides: game.guides.length + PLAY.length
};

/** The groups with their titles in `lang`: the side bar, and the paths of the home page. */
function build(lang: Lang): NavSection[] {
	const pages = pagesIn(lang);
	return NAV_ORDER.map((g) => ({
		title: translate(lang, g.title),
		blurb: translate(lang, g.blurb, COUNTS),
		icon: g.icon,
		links: g.entries.map((e) => ({
			href: e.href,
			title: e.title ? translate(lang, e.title) : (pages.get(e.href) ?? e.href),
			...(e.icon ? { icon: e.icon } : {}),
			...(e.blurb ? { blurb: translate(lang, e.blurb) } : {}),
			...(e.home ? { home: true } : {})
		}))
	}));
}

const navs = new Map<Lang, NavSection[]>();
/** The side bar in `lang`. */
export function navIn(lang: Lang): NavSection[] {
	if (!navs.has(lang)) navs.set(lang, build(lang));
	return navs.get(lang)!;
}

/** The groups with their titles, in English. */
export const NAV: NavSection[] = navIn(DEFAULT_LANG);

/** The link of the side bar to a page, in `lang`, for its icon and its few words. */
export const linkOf = (href: string, lang: Lang = DEFAULT_LANG) =>
	navIn(lang)
		.flatMap((s) => s.links)
		.find((l) => l.href === href);
