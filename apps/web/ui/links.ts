// The addresses every site of rustcraft.dev links to, in one place.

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
export const RELEASES = `${REPO}/releases`;
export const DISCORD = 'https://discord.gg/JNK8TDWS8j';
// The launcher's binaries, written by each nightly (tools/dev/nightly_release.py)
export const LAUNCHER = `${REPO}/releases/download/nightly-builds/rustcraft-launcher`;

/**
 * A link of the header or the footer: a page of the site (`path`, from its root), or a full
 * address (`href`) on another site.
 */
export type Link = { title: string; path: string } | { title: string; href: string };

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
	{ key: 'game', title: 'The game', path: '/game/' },
	{ key: 'wiki', title: 'Wiki', href: WIKI },
	{ key: 'changelog', title: 'Release notes', path: '/changelog/' },
	{ key: 'code', title: 'Code', path: '/code/' },
	{ key: 'community', title: 'Community', path: '/community/' }
] as const;

export type NavKey = (typeof NAV)[number]['key'] | 'download' | 'play' | 'account' | 'status' | 'dev' | '';

/** The entry of the header a page of the site is under, from its path: its first folder. */
export function navKeyOf(pathname: string): NavKey {
	const folder = pathname.split('/')[1] ?? '';
	// The state of the repository is under the entry of the code.
	if (folder === 'repo') return 'code';
	const keys: readonly string[] = [...NAV.map((link) => link.key), 'download'];
	return keys.includes(folder) ? (folder as NavKey) : '';
}

/** The columns of the footer. */
export const FOOTER: readonly { title: string; links: readonly Link[] }[] = [
	{
		title: 'Game',
		links: [
			{ title: 'Download', path: '/download/' },
			{ title: 'Play in browser', href: `${PLAY}/` },
			{ title: 'The game', path: '/game/' },
			{ title: 'Release notes', path: '/changelog/' }
		]
	},
	{
		title: 'Help',
		links: [
			{ title: 'Wiki', href: WIKI },
			{ title: 'Server status', href: `${STATUS}/` },
			{ title: 'Your account', href: `${ACCOUNT}/` },
			{ title: 'Report a bug', href: ISSUES }
		]
	},
	{
		title: 'Build',
		links: [
			{ title: 'Make a mod', href: `${WIKI}/mods/` },
			{ title: 'Host a server', href: `${WIKI}/server/` },
			{ title: 'The code', path: '/code/' },
			{ title: 'The repository', path: '/repo/' },
			{ title: 'GitHub', href: REPO }
		]
	},
	{
		title: 'Project',
		links: [
			{ title: 'Discord', href: DISCORD },
			{ title: 'Press kit', path: '/media/' },
			{ title: 'Community', path: '/community/' }
		]
	}
];
