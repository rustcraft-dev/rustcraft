import { readdirSync, readFileSync } from 'node:fs';
import { app } from '@rustcraft/web-config/vite.js';

// The languages of the wiki other than English, as @rustcraft/ui/i18n counts them: each one whose
// dictionary has a text of the wiki. Read from the files: the configuration cannot import the
// dictionaries, which Node loads without their type.
const folder = new URL('../ui/i18n/', import.meta.url).pathname;
const langs = readdirSync(folder)
	.filter((file) => file.endsWith('.json') && file !== 'en.json')
	.filter((file) => Object.keys(JSON.parse(readFileSync(folder + file, 'utf8'))).some((key) => key.startsWith('wiki.')))
	.map((file) => file.slice(0, -'.json'.length));
const entries: (`/${string}` | '*')[] = ['*', ...langs.map((lang) => `/wiki/${lang}/search.json` as const)];

// The shared configuration of the apps of apps/web (apps/web/README.md)
export default app({
	kit: {
		// Served at rustcraft.dev/wiki/ (ops/caddy/rustcraft.caddy): every link, file and fetch
		// of its own goes through #lib/paths.ts. Absolute paths, so that the addresses written
		// into the data of a page hold on every page.
		paths: { base: '/wiki', relative: false },
		// The index of the search in each language of the wiki (src/routes/search.json), which no
		// page links to: the search box fetches it
		prerender: { entries }
	},
	// apps/web/ui, and the Markdown of the whole repository (#lib/server/docs.ts)
	server: { fs: { allow: ['../../..'] } }
});
