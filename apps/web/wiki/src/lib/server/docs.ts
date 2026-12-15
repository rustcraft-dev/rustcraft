// The pages of the wiki written in the Markdown of the repository, read when the wiki is built,
// so that they are written once and shown both on GitHub and here:
//
// - the player guide, `docs/play/*.md`, at /guides/<page>, beside the guides of the Codex;
// - the documentation for those who write mods, run a server or work on the code (`docs/`,
//   `ARCHITECTURE.md`, `CONTRIBUTING.md`...), in the sections of `#lib/sections.ts`: /mods/,
//   /server/, /reference/ and /contribute/. `LAYOUT` below says which file goes on which page.
//
// A link between two of them leads to the other page, a link to any other file of the
// repository to GitHub, an image is read from GitHub.
import { Marked, type Tokens } from 'marked';
import { REPO } from '@rustcraft/ui/links.ts';
import { SECTIONS, type NavGroup, type SectionKey } from '#lib/sections.ts';
import { inWiki } from '#lib/paths.ts';
import { anchorOf } from '#lib/anchor.ts';

/** Where a link to the rest of the repository goes. */
const BLOB = `${REPO}/blob/main/`;
const TREE = `${REPO}/tree/main/`;
/** Where an image of a page is read from. */
const RAW = 'https://raw.githubusercontent.com/rustcraft-dev/rustcraft/main/';

// The paths are relative to this file: five folders up is the root of the repository.
const ROOT = '../../../../../../';
const files = Object.fromEntries(
	Object.entries(
		import.meta.glob(
			[
				'../../../../../../{ARCHITECTURE,CONTRIBUTING,SECURITY}.md',
				'../../../../../../docs/{MODS,MINIGAMES,FEATURES}.md',
				'../../../../../../docs/tutorials/*.md',
				'../../../../../../docs/how-to/*.md',
				'../../../../../../docs/reference/*.md',
				'../../../../../../docs/reference/architecture/*.md',
				'../../../../../../docs/adr/*.md',
				'../../../../../../docs/play/*.md',
				'../../../../../../changelog.d/README.md',
				'../../../../../../crates/protocol/changes/README.md'
			],
			{ query: '?raw', import: 'default', eager: true }
		) as Record<string, string>
	).map(([path, source]) => [path.slice(ROOT.length), source])
);

/**
 * The pages of `docs/play/` whose name is already a guide of the Codex, and the name they take
 * in the wiki: /guides/<name>.
 */
const RENAMED: Record<string, string> = { controls: 'keys', multiplayer: 'play-together' };

/**
 * The pages of `docs/play/` the wiki shows as a guide of the Codex instead, where their words
 * went: their file stays for GitHub, as a pointer, and their old address leads to the guide.
 */
const MOVED: Record<string, string> = {
	controls: '/guides/controls',
	multiplayer: '/guides/multiplayer'
};

const nameOf = (path: string) => path.split('/').pop()!.replace(/\.md$/, '').toLowerCase();

/** The name in the wiki of the page `docs/play/<file>.md`. */
export const slugOf = (file: string) => RENAMED[file] ?? file;

const PLAY_FILE = /^docs\/play\/([\w-]+)\.md$/;
/** A page of a mini-game (`#lib/server/games.ts`), at /games/<id>. */
const GAME_FILE = /^docs\/play\/games\/([\w-]+)\.md$/;

/** Where the wiki shows `docs/play/<file>.md`. */
const playHref = (file: string) => MOVED[file] ?? `/guides/${slugOf(file)}`;

/** The old addresses of the moved pages, and where they lead. */
export const MOVED_PAGES = Object.keys(MOVED).map((file) => ({ slug: slugOf(file), to: MOVED[file] }));

/**
 * Where each file of the sections goes: the section, the group of its side bar, and the files in
 * order, as a path of the repository and the page's name under the section (by default the
 * file's name). `rest` takes the files of a folder that no group named, so that a new how-to is
 * not lost. A page of the player guide named here stays at /guides/<page> and is listed in the
 * section too; its name under the section leads there (the address dev.rustcraft.dev gave it).
 */
type Entry = string | [path: string, slug: string];
type Group = { title: string; files: Entry[]; rest?: RegExp; prefix?: string };

const LAYOUT: Record<SectionKey, Group[]> = {
	mods: [
		{
			title: 'Mods',
			files: [
				['docs/tutorials/first-mod.md', 'first-mod'],
				['docs/MODS.md', 'writing-a-mod']
			]
		},
		{
			title: 'Mini-games',
			files: [
				['docs/tutorials/first-minigame.md', 'first-minigame'],
				['docs/MINIGAMES.md', 'writing-a-minigame']
			]
		},
		{ title: 'Content', files: ['docs/how-to/add-a-block.md'] }
	],
	server: [
		{
			title: 'Hosting',
			files: ['docs/play/run-a-server.md', 'docs/play/realms.md']
		}
	],
	reference: [
		{
			title: 'Formats and interfaces',
			files: [
				'docs/reference/content-format.md',
				'docs/reference/modapi.md',
				'docs/reference/commands.md',
				'docs/reference/cli.md',
				'docs/reference/protocol.md',
				'docs/reference/assets.md'
			],
			rest: /^docs\/reference\/[^/]+\.md$/
		},
		{
			title: 'Architecture',
			files: [
				['ARCHITECTURE.md', 'architecture'],
				['docs/reference/architecture/README.md', 'architecture/parts'],
				['docs/FEATURES.md', 'features']
			],
			rest: /^docs\/reference\/architecture\/[^/]+\.md$/,
			prefix: 'architecture/'
		}
	],
	contribute: [
		{
			title: 'Start',
			files: [
				['CONTRIBUTING.md', 'contributing'],
				['docs/tutorials/first-build.md', 'first-build'],
				['SECURITY.md', 'security']
			]
		},
		{
			title: 'How-to',
			files: [
				'docs/how-to/run-the-tests.md',
				'docs/how-to/write-an-e2e-test.md',
				'docs/how-to/update-goldens.md',
				'docs/how-to/hot-reload.md',
				'docs/how-to/brp.md',
				'docs/how-to/cut-a-release.md'
			],
			rest: /^docs\/how-to\/[^/]+\.md$/
		},
		{
			title: 'Changes',
			files: [
				['changelog.d/README.md', 'changelog-fragments'],
				['crates/protocol/changes/README.md', 'protocol-changes']
			]
		},
		{
			title: 'Decisions',
			files: [['docs/adr/README.md', 'decisions']],
			rest: /^docs\/adr\/\d{4}-[^/]+\.md$/,
			prefix: 'decisions/'
		}
	]
};

/** A file placed in a section. */
type Placed = {
	section: SectionKey;
	group: string;
	path: string;
	/** Where it is shown: its page of the section, or its page of the player guide. */
	href: string;
	/** Its address under the section when it is shown elsewhere, which leads there. */
	alias?: string;
};

// Where each file goes, before any is rendered: the links between them need all of it.
const placed: Placed[] = [];
{
	const taken = new Set<string>();
	const place = (section: SectionKey, group: string, path: string, slug: string) => {
		if (taken.has(path) || !(path in files)) return;
		taken.add(path);
		const own = `/${section}/${slug}/`;
		const play = PLAY_FILE.exec(path);
		placed.push(
			play
				? { section, group, path, href: `/guides/${slugOf(play[1])}`, alias: own }
				: { section, group, path, href: own }
		);
	};
	for (const { key } of SECTIONS) {
		for (const g of LAYOUT[key]) {
			for (const e of g.files) {
				const [path, slug] = typeof e === 'string' ? [e, nameOf(e)] : e;
				place(key, g.title, path, slug);
			}
		}
	}
	// The files no group named, after every named one, so that `rest` never takes one of those
	for (const { key } of SECTIONS) {
		for (const g of LAYOUT[key]) {
			if (!g.rest) continue;
			for (const path of Object.keys(files).sort()) {
				if (g.rest.test(path)) place(key, g.title, path, (g.prefix ?? '') + nameOf(path));
			}
		}
	}
}

const pageOf = new Map(placed.map((p) => [p.path, p.href]));

export { anchorOf };

/**
 * A link of the file `from`: to a page of the wiki if its target is one, to GitHub for anything
 * else of the repository.
 */
export function rewrite(href: string, from: string, image: boolean): string {
	if (/^[a-z][a-z0-9+.-]*:/i.test(href) || href.startsWith('#') || href.startsWith('//')) return href;
	const [path, hash] = href.split('#');
	const anchor = hash ? `#${hash}` : '';
	if (!path) return anchor;
	let file = decodeURIComponent(new URL(path, `file:///${from}`).pathname.slice(1));
	if (image) return RAW + file;
	const folder = file === '' || file.endsWith('/');
	const readme = (folder ? file : `${file}/`) + 'README.md';
	const page = pageOf.get(file) ?? pageOf.get(readme);
	if (page) return inWiki(page) + anchor;
	const play = PLAY_FILE.exec(file);
	if (play) return inWiki(playHref(play[1])) + anchor;
	const game = GAME_FILE.exec(file);
	if (game) return inWiki(`/games/${game[1]}`) + anchor;
	if (folder) file = file.replace(/\/$/, '');
	return (folder ? TREE : BLOB) + file + anchor;
}

/** The words of rendered inline HTML, without its tags and entities. */
const textOf = (html: string) =>
	html
		.replace(/<[^>]*>/g, '')
		.replace(/&#39;/g, "'")
		.replace(/&quot;/g, '"')
		.replace(/&lt;/g, '<')
		.replace(/&gt;/g, '>')
		.replace(/&amp;/g, '&');

export type Rendered = {
	title: string;
	description: string;
	/** The headings of level 2, for the side bar and the search. */
	headings: { id: string; text: string }[];
	html: string;
};

/** A Markdown file of the repository, as a page of the wiki. */
export function renderDoc(path: string, source: string): Rendered {
	return render(path, source);
}

function render(path: string, source: string): Rendered {
	const [, title = nameOf(path), body = source] = /^# (.+)\n([\s\S]*)$/.exec(source.trimStart()) ?? [];
	const headings: Rendered['headings'] = [];
	// GitHub numbers the ids of headings of the same words: `x`, `x-1`, `x-2`.
	const seen = new Map<string, number>();
	const marked = new Marked({
		gfm: true,
		walkTokens(token) {
			if (token.type === 'link' || token.type === 'image') {
				const link = token as Tokens.Link | Tokens.Image;
				link.href = rewrite(link.href, path, token.type === 'image');
			} else if (token.type === 'html') {
				// <img src="..."> written in HTML: read from the repository too
				const html = token as Tokens.HTML;
				html.text = html.text.replace(
					/(<img\b[^>]*\bsrc=")([^"]+)"/g,
					(_, start: string, src: string) => `${start}${rewrite(src, path, true)}"`
				);
			}
		},
		renderer: {
			heading({ tokens, depth, text }) {
				const base = anchorOf(text);
				const n = seen.get(base) ?? 0;
				seen.set(base, n + 1);
				const id = n ? `${base}-${n}` : base;
				const inner = this.parser.parseInline(tokens);
				if (depth === 2) headings.push({ id, text: textOf(inner) });
				return `<h${depth} id="${id}">${inner}</h${depth}>\n`;
			}
		}
	});
	const first =
		body
			.split(/\n\s*\n/)
			.map((p) => p.trim())
			.find((p) => /^[A-Za-z`*[]/.test(p) && !p.startsWith('Part of the')) ?? title;
	const plain = first
		.replace(/\[([^\]]*)\]\([^)]*\)/g, '$1')
		.replace(/[*`]/g, '')
		.replace(/\s+/g, ' ')
		.trim();
	const description = plain.length > 160 ? `${plain.slice(0, 157).trimEnd()}...` : plain;
	// Tables are wider than the column on a phone: they scroll on their own
	const html = marked
		.parse(body, { async: false })
		.replace(/<table>/g, '<div class="wide"><table>')
		.replace(/<\/table>/g, '</table></div>');
	return { title: title.replace(/`/g, ''), description, headings, html };
}

export type PlayPage = Rendered & { slug: string; path: string };

/** Every page of the player guide, in the order of their names. */
export const PLAY: PlayPage[] = Object.keys(files)
	.filter((path) => PLAY_FILE.test(path) && !MOVED[nameOf(path)])
	.sort()
	.map((path) => ({ slug: slugOf(nameOf(path)), path, ...render(path, files[path]) }));

export type Doc = Placed & Rendered;

/** Every document of the sections, in the order of their side bars. */
export const DOCS: Doc[] = placed.map((p) => {
	const play = PLAY.find((g) => g.path === p.path);
	return { ...p, ...(play ?? render(p.path, files[p.path])) };
});

/** The documents shown under their section: not those of the player guide. */
export const OWN_DOCS = DOCS.filter((d) => !d.alias);

/** The side bar of a section. */
export function navOf(section: SectionKey): NavGroup[] {
	return LAYOUT[section]
		.map((g) => ({
			title: g.title,
			links: DOCS.filter((d) => d.section === section && d.group === g.title).map((d) => ({
				title: d.title,
				href: d.href
			}))
		}))
		.filter((g) => g.links.length > 0);
}
