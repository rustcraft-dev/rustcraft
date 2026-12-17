// Run at the end of the build of the site and of the wiki (their `build`, README.md): reads every
// page the build wrote, fails when one lacks a <title>, a description, a canonical address that is
// its own, the picture of its preview, or has structured data that is not JSON; then writes the
// sitemap of the pages, with their pictures.
//
//   bun ../ui/og/check.ts build          the site: build/sitemap-site.xml, and build/sitemap.xml
//                                        the index of it and of the wiki's
//   bun ../ui/og/check.ts build /wiki    the wiki, served under /wiki: build/sitemap.xml
//
// A page that asks not to be indexed (`noindex`) or only redirects, and the fallback 404.html, are
// left out of both.
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { SITE } from '../links.ts';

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

type Entry = { loc: string; images: string[] };
const entries: Entry[] = [];
const problems: string[] = [];

for (const file of pages(dir)) {
	const html = readFileSync(file, 'utf8');
	const name = relative(dir, file);
	// The static adapter's fallback (@rustcraft/web-config/vite.js): an empty shell for the browser
	if (name === '404.html') continue;
	if (/<meta http-equiv="refresh"/.test(html)) continue;
	if (/noindex/.test(head(html, 'meta', 'name', 'robots', 'content') ?? '')) continue;
	const problem = (what: string) => problems.push(`${name}: ${what}`);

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
	entries.push({ loc: canonical ?? address, images: [...images] });
}

if (problems.length) {
	console.error(`${problems.length} problems in the pages of ${dir}:\n  ${problems.join('\n  ')}`);
	process.exit(1);
}

entries.sort((a, b) => a.loc.localeCompare(b.loc));
const urlset = (list: Entry[]) =>
	`<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:image="http://www.google.com/schemas/sitemap-image/1.1">
${list
	.map(
		(e) =>
			`<url><loc>${escape(e.loc)}</loc>${e.images.map((i) => `<image:image><image:loc>${escape(i)}</image:loc></image:image>`).join('')}</url>`
	)
	.join('\n')}
</urlset>
`;

if (base) {
	writeFileSync(join(dir, 'sitemap.xml'), urlset(entries));
	console.log(`${entries.length} pages checked; ${dir}/sitemap.xml written`);
} else {
	// The state of the network is an app of its own, built apart, with one page
	entries.push({ loc: `${SITE}/status/`, images: [] });
	writeFileSync(join(dir, 'sitemap-site.xml'), urlset(entries));
	writeFileSync(
		join(dir, 'sitemap.xml'),
		`<?xml version="1.0" encoding="UTF-8"?>
<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
<sitemap><loc>${SITE}/sitemap-site.xml</loc></sitemap>
<sitemap><loc>${SITE}/wiki/sitemap.xml</loc></sitemap>
</sitemapindex>
`
	);
	console.log(`${entries.length - 1} pages checked; ${dir}/sitemap.xml and sitemap-site.xml written`);
}
