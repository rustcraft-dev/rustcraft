// The wiki is served at rustcraft.dev/wiki/ (kit paths.base in vite.config.ts,
// ops/caddy/rustcraft.caddy): every address of its own, page or file, goes through here.
// The paths are absolute (kit paths.relative off), so that an address computed once on the
// server, in the search's index or a page's data, stays right on every page.
import { resolve } from '$app/paths';
import { localize } from '@rustcraft/ui/i18n/page.ts';

/** The wiki's prefix, without its last slash: '/wiki'. */
export const BASE = resolve('/').replace(/\/$/, '');

/**
 * A page or a file of the wiki, from its root (`/items/apple`), under the wiki's prefix. Any
 * other address (`#anchor`, `https://...`) is left as it is.
 */
export const inWiki = (path: string) =>
	path.startsWith('/') && !path.startsWith('//') ? `${BASE}${path}` : path;

/** An address of the wiki, under its prefix, from the wiki's root again. */
export const fromWiki = (href: string) => (href.startsWith(`${BASE}/`) ? href.slice(BASE.length) : href);

/**
 * A page of the wiki, from its root, in the language of the page being shown (`/wiki/fr/items/apple`
 * on a French page): the links between pages. Files (textures, pictures, the search's index) go
 * through `inWiki`, which has no language.
 */
export const href = (path: string) => (path.startsWith('/') && !path.startsWith('//') ? localize(inWiki(path)) : path);
