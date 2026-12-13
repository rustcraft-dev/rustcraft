import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

export default defineConfig({
	plugins: [
		sveltekit({
			compilerOptions: {
				// Force runes mode for the project, except for libraries. Can be removed in svelte 6.
				runes: ({ filename }) =>
					filename.split(/[/\\]/).includes('node_modules') ? undefined : true
			},
			// The look shared with the site (web/ui/README.md)
			alias: { $ui: '../ui' },
			adapter: adapter({ fallback: '404.html' }),
			// Served at rustcraft.dev/wiki/ (deploy/caddy/rustcraft.caddy): every link, file and fetch
			// of its own goes through #lib/paths.ts. Absolute paths, so that the addresses written
			// into the data of a page hold on every page.
			paths: { base: '/wiki', relative: false }
		})
	],
	// web/ui lies outside this folder: its imports of svelte are this wiki's
	resolve: { dedupe: ['svelte'] },
	// web/ui, and the Markdown of the whole repository (#lib/server/docs.ts)
	server: { fs: { allow: ['../..'] } }
});
