// The language of the page being shown, read from its address, and its texts: what the
// components of the sites use (README.md).
import { resolve } from '$app/paths';
import { page } from '$app/state';
import { SITE } from '../links.ts';
import {
	DEFAULT_LANG,
	inLang,
	langOfPath,
	langsOf,
	onlyInEnglish,
	plural,
	tagOf,
	translate,
	type App,
	type Key,
	type Lang,
	type Params
} from './index.ts';

/** The prefix of the site being built, without its last slash: '' for the site, '/wiki'... */
export const BASE = resolve('/').replace(/\/$/, '');

/** The site being built, from its prefix. */
export const APP: App = appOfPath(BASE);

/** The site an address of rustcraft.dev belongs to, from its first folder. */
export function appOfPath(pathname: string): App {
	const folder = pathname.split('/')[1];
	return folder === 'wiki' || folder === 'account' || folder === 'status' ? folder : 'site';
}

/** The language of the page. */
export const lang = (): Lang => langOfPath(APP, page.url.pathname, BASE);

/** The text of `key` in the language of the page. */
export const t = (key: Key, params?: Params) => translate(lang(), key, params);

/** The text of `n` things in the language of the page (`plural` of index.ts). */
export const tn = (base: string, n: number, params?: Params, format?: (n: number) => string) =>
	plural(lang(), base, n, params, format);

/** `words` as a list of the language of the page: `a, b and c`. */
export const listed = (words: string[]) =>
	new Intl.ListFormat(tagOf(lang()), { type: 'conjunction' }).format(words);

/** The languages of the page being built: those of its site, or English alone on a page that stays in it. */
export const siteLangs = () =>
	onlyInEnglish(APP, page.url.pathname, BASE) ? [DEFAULT_LANG] : langsOf(APP);

/**
 * An address in the language of the page (`lang` to choose another): a path of the site being
 * built, from its root with its prefix (`/game/`, `/wiki/items/`), or a full address of a site
 * of rustcraft.dev (`https://rustcraft.dev/wiki/mods/`), which takes the language when that
 * site has it. Any other address is left as it is.
 */
export function localize(href: string, to: Lang = lang()): string {
	const full = href.startsWith(`${SITE}/`) || href === SITE;
	const path = full ? href.slice(SITE.length) || '/' : href;
	if (!path.startsWith('/') || path.startsWith('//')) return href;
	const [pathname, rest = ''] = splitAt(path);
	const app = full ? appOfPath(pathname) : APP;
	const base = app === 'site' ? '' : `/${app}`;
	const localized = inLang(app, pathname, to, base) + rest;
	return full ? `${SITE}${localized}` : localized;
}

/** A path and what follows it (`?query`, `#anchor`). */
function splitAt(path: string): [string, string] {
	const at = path.search(/[?#]/);
	return at < 0 ? [path, ''] : [path.slice(0, at), path.slice(at)];
}
