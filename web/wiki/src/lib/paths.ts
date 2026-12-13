// The wiki is served at rustcraft.dev/wiki/ (kit paths.base in vite.config.ts,
// deploy/caddy/rustcraft.caddy): every address of its own, page or file, goes through here.
// The paths are absolute (kit paths.relative off), so that an address computed once on the
// server, in the search's index or a page's data, stays right on every page.
import { resolve } from '$app/paths';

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
