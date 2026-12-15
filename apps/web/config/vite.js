// What the Vite configuration of every app of apps/web shares (README.md): the SvelteKit plugin
// with the static adapter and the runes, and apps/web/ui reachable from the app's folder.
import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

/**
 * The configuration of an app: `kit` takes the options of SvelteKit that the app adds (its
 * `paths`, its `csp`...), `fallback` the page the static adapter writes for an address without
 * a file, and the rest is the app's own Vite options, which replace the shared ones of the same
 * name.
 *
 * @param {{ kit?: import('@sveltejs/kit/vite').Config, fallback?: string } & import('vite').UserConfig} [app]
 */
export function app({ kit = {}, fallback = '404.html', ...vite } = {}) {
	return defineConfig({
		plugins: [
			sveltekit({
				compilerOptions: {
					// Force runes mode for the project, except for libraries. Can be removed in svelte 6.
					runes: ({ filename }) =>
						filename.split(/[/\\]/).includes('node_modules') ? undefined : true
				},
				adapter: adapter({ fallback }),
				...kit
			})
		],
		// apps/web/ui (@rustcraft/ui) lies outside the app's folder: its imports of svelte are the app's
		resolve: { dedupe: ['svelte'] },
		server: { fs: { allow: ['..'] } },
		...vite
	});
}
