// The hooks every site gives its `src/hooks.ts` and `src/hooks.server.ts` (README.md): an
// address under `/<code>/` is served by the route of the address without it, and the page says
// its language in `<html lang>`.
import { langOfPath, tagOf, withoutLang, type App } from './index.ts';

/** The `reroute` of the site `app`, served under `base`. */
export const rerouteLang =
	(app: App, base = '') =>
	({ url }: { url: URL }) =>
		withoutLang(app, url.pathname, base);

/** The `handle` of the site `app`, served under `base`: the `lang` of its `<html>`. */
// Typed as SvelteKit's `Handle` asks, without importing it from here (the package of the sites'
// UI does not resolve `@sveltejs/kit` for each of them)
type Resolve<R> = (event: { url: URL }, opts: { transformPageChunk: (input: { html: string }) => string }) => R;

export const handleLang =
	(app: App, base = '') =>
	<E extends { url: URL }, R>({ event, resolve }: { event: E; resolve: Resolve<R> }): R => {
		const lang = tagOf(langOfPath(app, event.url.pathname, base));
		return resolve(event, {
			transformPageChunk: ({ html }: { html: string }) => html.replace('<html lang="en">', `<html lang="${lang}">`)
		});
	};
