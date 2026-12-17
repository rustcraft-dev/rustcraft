// The addresses every site of rustcraft.dev links to, in one place.
import { isLang, type Key } from './i18n/index.ts';

export const SITE = 'https://rustcraft.dev';
export const PLAY = 'https://play.rustcraft.dev';
// The wiki, the account and the state of the network are apps of their own under the site's
// address (apps/web/wiki, apps/web/account, apps/web/status); the documentation for developers is part of the
// wiki.
export const WIKI = `${SITE}/wiki`;
export const ACCOUNT = `${SITE}/account`;
export const STATUS = `${SITE}/status`;
export const REPO = 'https://github.com/rustcraft-dev/rustcraft';
export const ISSUES = `${REPO}/issues`;
export const DISCORD = 'https://discord.gg/Kxt2R7CqJ9';
// The Forge, where the CI puts every build: the channels the launcher reads, and the files the
// download page links to (docs/reference/forge.md). GitHub's releases are an archive.
export const FORGE = 'https://dl.rustcraft.dev';

/**
 * A link of the header or the footer: a page of the site (`path`, from its root), or a full
 * address (`href`) on another site. Its `title` is the key of its text (i18n/).
 */
export type Link = { title: Key; path: string } | { title: Key; href: string };

/**
 * A page of the site, as linked from where it is shown: `origin` is '' on the site itself
 * (rustcraft.dev) and `SITE` on every other site (the wiki, the account, the status...).
 */
export const sitePath = (origin: string, path: string) => `${origin}${path}`;

/** Where a link of the header or the footer leads, from a site of `origin`. */
export const linkHref = (origin: string, link: Link) =>
	'href' in link ? link.href : sitePath(origin, link.path);

/** The pages of the site's header, in order. `key` marks the current one. */
export const NAV = [
	{ key: 'game', title: 'ui.nav.game', path: '/game/' },
	{ key: 'wiki', title: 'ui.nav.wiki', href: WIKI },
	{ key: 'changelog', title: 'ui.nav.changelog', path: '/changelog/' },
	{ key: 'code', title: 'ui.nav.code', path: '/codebase/' }
] as const;

export type NavKey = (typeof NAV)[number]['key'] | 'download' | 'play' | 'account' | 'status' | 'dev' | '';

/** The entry of the header a page of the site is under, from its path: its first folder. */
export function navKeyOf(pathname: string): NavKey {
	const folders = pathname.split('/');
	// the folder after the language of a page under /<code>/
	const folder = (isLang(folders[1] ?? '') ? folders[2] : folders[1]) ?? '';
	// The state of the repository is under the entry of the code.
	if (folder === 'repo' || folder === 'codebase') return 'code';
	const keys: readonly string[] = [...NAV.map((link) => link.key), 'download'];
	return keys.includes(folder) ? (folder as NavKey) : '';
}

/** The columns of the footer. */
export const FOOTER: readonly { title: Key; links: readonly Link[] }[] = [
	{
		title: 'ui.footer.game',
		links: [
			{ title: 'ui.footer.download', path: '/download/' },
			{ title: 'ui.footer.play', href: `${PLAY}/` },
			{ title: 'ui.nav.game', path: '/game/' },
			{ title: 'ui.nav.changelog', path: '/changelog/' }
		]
	},
	{
		title: 'ui.footer.help',
		links: [
			{ title: 'ui.nav.wiki', href: WIKI },
			{ title: 'ui.footer.status', href: `${STATUS}/` },
			{ title: 'ui.footer.account', href: `${ACCOUNT}/` },
			{ title: 'ui.footer.bug', href: ISSUES }
		]
	},
	{
		title: 'ui.footer.build',
		links: [
			{ title: 'ui.footer.mod', href: `${WIKI}/mods/` },
			{ title: 'ui.footer.server', href: `${WIKI}/server/` },
			{ title: 'ui.nav.code', path: '/codebase/' },
			{ title: 'ui.footer.repo', path: '/repo/' },
			{ title: 'ui.footer.github', href: REPO }
		]
	},
	{
		title: 'ui.footer.project',
		links: [
			{ title: 'ui.footer.discord', href: DISCORD },
			{ title: 'ui.footer.media', path: '/media/' }
		]
	}
];
