// Run at the end of the build of the site and of the wiki (their `build`, README.md): reads every
// page the build wrote, fails when one lacks a <title>, a description, a canonical address that is
// its own, the picture of its preview, or has structured data that is not JSON; when its language
// (`<html lang>`) is not that of its own alternate, or an alternate in another language is not in
// the build; then writes the sitemap of the pages, with their pictures and their languages.
//
//   bun ../ui/og/check.ts build          the site: build/sitemap-site.xml, and build/sitemap.xml
//                                        the index of it
//   bun ../ui/og/check.ts build /wiki    the wiki, served under /wiki: build/sitemap-<language>.xml
//                                        for each language, and build/sitemap.xml the index of them
//
// Two indexes, both named by robots.txt: an index cannot list another one, and the site and the
// wiki are published apart.
//
// A page that asks not to be indexed (`noindex`) or only redirects, and the fallback 404.html, are
// left out of both.
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { SITE } from '../links.ts';
import { DEFAULT_LANG, langsOf, tagOf } from '../i18n/index.ts';

const [dir = 'build', base = ''] = process.argv.slice(2);

const decode = (s: string) =>
	s
		.replace(/&quot;/g, '"')
		.replace(/&#39;/g, "'")
		.replace(/&lt;/g, '<')
		.replace(/&gt;/g, '>')
		.replace(/&amp;/g, '&');
const escape = (s: string) =>
	s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

function* pages(folder: string): Generator<string> {
	for (const entry of readdirSync(folder, { withFileTypes: true })) {
		const path = join(folder, entry.name);
		if (entry.isDirectory()) yield* pages(path);
		else if (entry.name.endsWith('.html')) yield path;
	}
}

/** The address a file of the build is served at: `game/index.html` at /game/, `items/apple.html` at /items/apple. */
function addressOf(file: string): string {
	const path = relative(dir, file).split('\\').join('/');
	const served = path === 'index.html' ? '/' : path.endsWith('/index.html') ? `/${path.slice(0, -'index.html'.length)}` : `/${path.slice(0, -'.html'.length)}`;
	return `${SITE}${base}${served}`;
}

const attr = (tag: string, name: string) => {
	const m = tag.match(new RegExp(`\\s${name}="([^"]*)"`));
	return m ? decode(m[1]) : null;
};
/** The content of the first <meta> or <link> whose `key` attribute is `value`. */
function head(html: string, element: 'meta' | 'link', key: string, value: string, read: string): string | null {
	for (const tag of html.match(new RegExp(`<${element}\\s[^>]*>`, 'g')) ?? [])
		if (attr(tag, key) === value) return attr(tag, read);
	return null;
}

type Alternate = { lang: string; href: string };
type Entry = { loc: string; lang: string; images: string[]; alternates: Alternate[] };
const entries: Entry[] = [];
const problems: string[] = [];
// Every address the build serves, and the alternates that must be among them
const served = new Set<string>();
const wanted: { name: string; href: string }[] = [];

for (const file of pages(dir)) {
	const html = readFileSync(file, 'utf8');
	const name = relative(dir, file);
	// The static adapter's fallback (@rustcraft/web-config/vite.js): an empty shell for the browser
	if (name === '404.html') continue;
	if (/<meta http-equiv="refresh"/.test(html)) continue;
	if (/noindex/.test(head(html, 'meta', 'name', 'robots', 'content') ?? '')) continue;
	const problem = (what: string) => problems.push(`${name}: ${what}`);
	served.add(addressOf(file));

	const title = decode(html.match(/<title>([^<]*)<\/title>/)?.[1] ?? '').trim();
	if (!title) problem('no <title>');
	if (!head(html, 'meta', 'name', 'description', 'content')?.trim()) problem('no meta description');
	const canonical = head(html, 'link', 'rel', 'canonical', 'href');
	const address = addressOf(file);
	if (!canonical) problem('no canonical address');
	else if (canonical !== address) problem(`its canonical address is ${canonical}, it is served at ${address}`);
	const image = head(html, 'meta', 'property', 'og:image', 'content');
	if (!image) problem('no og:image');
	else if (image.startsWith(`${SITE}${base}/`)) {
		const local = join(dir, image.slice(`${SITE}${base}`.length).split('?')[0]);
		if (!existsSync(local)) problem(`its og:image ${image} is not in the build`);
	}
	const scripts = html.match(/<script type="application\/ld\+json">[\s\S]*?<\/script>/g) ?? [];
	for (const script of scripts) {
		const json = script.replace(/^<script[^>]*>/, '').replace(/<\/script>$/, '');
		try {
			const data = JSON.parse(json);
			if (!data['@type']) problem('structured data without @type');
		} catch (e) {
			problem(`structured data that is not JSON: ${(e as Error).message}`);
		}
	}

	// The pictures of the page: that of its preview, then those it shows with words
	const images = new Set<string>();
	if (image) images.add(image);
	for (const tag of html.match(/<img\s[^>]*>/g) ?? []) {
		const src = attr(tag, 'src');
		// not the title of the header and the footer, bundled with the app
		if (!src || !attr(tag, 'alt') || /\.svg$|^data:|\/_app\//.test(src)) continue;
		images.add(/^https?:/.test(src) ? src : `${SITE}${src.startsWith('/') ? '' : '/'}${src}`);
		if (images.size >= 6) break;
	}
	// Its languages: the alternates its head lists, among which its own address in its language
	const alternates: Alternate[] = [];
	for (const tag of html.match(/<link\s[^>]*>/g) ?? [])
		if (attr(tag, 'rel') === 'alternate' && attr(tag, 'hreflang'))
			alternates.push({ lang: attr(tag, 'hreflang')!, href: attr(tag, 'href') ?? '' });
	const language = html.match(/<html[^>]*\slang="([^"]*)"/)?.[1];
	if (!language) problem('no <html lang>');
	if (alternates.length) {
		const own = alternates.find((a) => a.lang === language);
		if (!own) problem(`its language ${language} is not among its alternates`);
		else if (own.href !== address) problem(`its alternate in ${language} is ${own.href}, it is served at ${address}`);
		if (!alternates.some((a) => a.lang === 'x-default')) problem('alternates without x-default');
		for (const a of alternates) if (a.href.startsWith(`${SITE}${base}/`)) wanted.push({ name, href: a.href });
	}
	entries.push({ loc: canonical ?? address, lang: language ?? '', images: [...images], alternates: alternates.filter((a) => a.lang !== 'x-default') });
}

// An alternate of the site's own that the build did not write is a dead link for search engines
for (const { name, href } of wanted) if (!served.has(href)) problems.push(`${name}: its alternate ${href} is not in the build`);

if (problems.length) {
	console.error(`${problems.length} problems in the pages of ${dir}:\n  ${problems.join('\n  ')}`);
	process.exit(1);
}

entries.sort((a, b) => a.loc.localeCompare(b.loc));
const urlset = (list: Entry[]) =>
	`<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:image="http://www.google.com/schemas/sitemap-image/1.1" xmlns:xhtml="http://www.w3.org/1999/xhtml">
${list
	.map(
		(e) =>
			`<url><loc>${escape(e.loc)}</loc>${e.alternates.map((a) => `<xhtml:link rel="alternate" hreflang="${escape(a.lang)}" href="${escape(a.href)}"/>`).join('')}${e.images.map((i) => `<image:image><image:loc>${escape(i)}</image:loc></image:image>`).join('')}</url>`
	)
	.join('\n')}
</urlset>
`;

// What a search engine takes in one sitemap is 50 MB and 50,000 addresses: stop well before
const MOST_BYTES = 45_000_000;
const MOST_ADDRESSES = 45_000;
function writeSitemap(name: string, list: Entry[]) {
	const xml = urlset(list);
	const bytes = Buffer.byteLength(xml);
	if (bytes > MOST_BYTES || list.length > MOST_ADDRESSES) {
		console.error(`${name}: ${list.length} addresses in ${bytes} bytes, too near what search engines take: split it`);
		process.exit(1);
	}
	writeFileSync(join(dir, name), xml);
}
const writeIndex = (names: string[]) =>
	writeFileSync(
		join(dir, 'sitemap.xml'),
		`<?xml version="1.0" encoding="UTF-8"?>
<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${names.map((name) => `<sitemap><loc>${SITE}${base}/${name}</loc></sitemap>`).join('\n')}
</sitemapindex>
`
	);

if (base) {
	const byLang = Map.groupBy(entries, (e) => e.lang);
	const names = [...byLang].map(([lang, list]) => {
		const name = `sitemap-${lang}.xml`;
		writeSitemap(name, list);
		return name;
	});
	writeIndex(names);
	console.log(`${entries.length} pages checked; ${dir}/sitemap.xml written, the index of ${names.length} sitemaps`);
} else {
	// The state of the network is an app of its own, built apart, with one page in each of its languages
	const status = langsOf('status').map((lang) => ({
		lang: tagOf(lang),
		href: `${SITE}/status/${lang === DEFAULT_LANG ? '' : `${lang}/`}`
	}));
	for (const { href } of status) entries.push({ loc: href, lang: '', images: [], alternates: status.length > 1 ? status : [] });
	writeSitemap('sitemap-site.xml', entries);
	writeIndex(['sitemap-site.xml']);
	console.log(`${entries.length - status.length} pages checked; ${dir}/sitemap.xml and sitemap-site.xml written`);
}
