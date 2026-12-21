// The texts of the sites of rustcraft.dev (README.md): one dictionary per language, `<code>.json`,
// a flat map of key to text shared by the four sites, each under its prefix (`ui.` for the
// header, the footer and the error page, `site.`, `wiki.`, `account.`, `status.`). English
// (`en.json`) has every text; another language has those it has (`{}` when none), the rest is
// English. A site
// has a language, and its pages under `/<code>/`, as soon as that language has one text under
// its prefix: no page in a language that has none.

import en from './en.json';
import fr from './fr.json';
import pt from './pt.json';
import es from './es.json';
import de from './de.json';
import it from './it.json';
import nl from './nl.json';
import pl from './pl.json';
import tr from './tr.json';
import cs from './cs.json';
import sv from './sv.json';
import id from './id.json';
import hu from './hu.json';
import ru from './ru.json';
import uk from './uk.json';
import vi from './vi.json';
import ja from './ja.json';
import zhHans from './zh-Hans.json';
import zhHant from './zh-Hant.json';
import ko from './ko.json';
import { DEFAULT_LANG, LANGS, isLang, tagOf, type Lang } from './langs.ts';

export { DEFAULT_LANG, LANGS, isLang, tagOf, type Lang } from './langs.ts';

/** The key of a text: one of `en.json`. */
export type Key = keyof typeof en;
/** The values a text takes in its `{name}`. */
export type Params = Record<string, string | number>;
/** The four sites, by the prefix of their texts. */
export type App = 'site' | 'wiki' | 'account' | 'status';

// Imported one by one rather than globbed: the scripts of the build read them too, under bun
const dictionaries: Record<Lang, Record<string, string>> = {
	'en': en,
	'fr': fr,
	'pt': pt,
	'es': es,
	'de': de,
	'it': it,
	'nl': nl,
	'pl': pl,
	'tr': tr,
	'cs': cs,
	'sv': sv,
	'id': id,
	'hu': hu,
	'ru': ru,
	'uk': uk,
	'vi': vi,
	'ja': ja,
	'zh-Hans': zhHans,
	'zh-Hant': zhHant,
	'ko': ko,
};

/** `text` with each `{name}` replaced by its value in `params`; an unknown one stays as it is. */
export const fill = (text: string, params?: Params) =>
	params ? text.replace(/\{(\w+)\}/g, (all, name: string) => (name in params ? String(params[name]) : all)) : text;

/** The text of `key` in `lang`, the English one when `lang` lacks it. */
export function translate(lang: Lang, key: Key, params?: Params): string {
	const text = dictionaries[lang]?.[key] ?? (en as Record<string, string>)[key] ?? key;
	return fill(text, params);
}

/** Whether `lang` has a text of its own for `key`. */
/** Whether `key` is a key of the dictionaries (one built at run time, such as a kind's). */
export const isKey = (key: string): key is Key => key in en;

export const hasText = (lang: Lang, key: string) => lang === DEFAULT_LANG || key in (dictionaries[lang] ?? {});

const langsByApp = new Map<App, Lang[]>();
/**
 * The languages of a site: English, and every one with a text under its prefix. Kept once
 * counted: every link of every page asks, and the dictionaries do not change.
 */
export function langsOf(app: App): Lang[] {
	let found = langsByApp.get(app);
	if (!found) {
		found = LANGS.map((l) => l.code).filter(
			(code) => code === DEFAULT_LANG || Object.keys(dictionaries[code] ?? {}).some((key) => key.startsWith(`${app}.`))
		);
		langsByApp.set(app, found);
	}
	return found;
}

/**
 * The language of an address of a site served under `base` ('' for the site, '/wiki' for the
 * wiki): the code that follows the base when the site has that language, English otherwise.
 */
export function langOfPath(app: App, pathname: string, base = ''): Lang {
	const rest = pathname.startsWith(base) ? pathname.slice(base.length) : pathname;
	const first = rest.split('/')[1] ?? '';
	return isLang(first) && first !== DEFAULT_LANG && langsOf(app).includes(first) ? first : DEFAULT_LANG;
}

/** The address of a site under `base` without its language: what the routes of the site know. */
export function withoutLang(app: App, pathname: string, base = ''): string {
	const lang = langOfPath(app, pathname, base);
	if (lang === DEFAULT_LANG) return pathname;
	const rest = pathname.slice(base.length + 1 + lang.length);
	return `${base}${rest || '/'}`;
}

/**
 * The pages that stay in English, as their site knows them (without the base): what they show is
 * written in English where it comes from (the commits, the issues and the people of the repository).
 */
const ENGLISH_ONLY: Record<App, string[]> = {
	site: ['/codebase/', '/repo/', '/code/'],
	wiki: ['/mods/', '/server/', '/reference/', '/contribute/'],
	account: [],
	status: []
};

/** Whether the page `pathname` of `app` (under `base`, in any language) stays in English. */
export function onlyInEnglish(app: App, pathname: string, base = ''): boolean {
	const rest = withoutLang(app, pathname, base).slice(base.length) || '/';
	return ENGLISH_ONLY[app].some((page) => rest === page || rest.startsWith(page) || `${rest}/` === page);
}

/**
 * `pathname`, an address of the site `app` under `base` in any language, in `lang`: under
 * `/<code>/` after the base, or without a prefix in English, or when the site lacks `lang`.
 */
export function inLang(app: App, pathname: string, lang: Lang, base = ''): string {
	const bare = withoutLang(app, pathname, base);
	if (lang === DEFAULT_LANG || !langsOf(app).includes(lang) || !bare.startsWith(base)) return bare;
	if (onlyInEnglish(app, bare, base)) return bare;
	return `${base}/${lang}${bare.slice(base.length) || '/'}`;
}

/**
 * `text` cut around its `{name}`, for a text with a link or a tag in it: what comes before it and
 * what comes after (all of it before when it has none).
 */
export function around(text: string, name: string): [string, string] {
	const at = text.indexOf(`{${name}}`);
	return at < 0 ? [text, ''] : [text.slice(0, at), text.slice(at + name.length + 2)];
}

/**
 * The text of `n` things in `lang`: the key `<base>.<form>` of the plural form of `n` in that
 * language (`one`, `few`, `many`, `other`... as Intl.PluralRules names them), `<base>.other`
 * when the language has none for it. `{n}` in it is `n`, written by `format`.
 */
export function plural(
	lang: Lang,
	base: string,
	n: number,
	params: Params = {},
	format: (n: number) => string = String
): string {
	const form = new Intl.PluralRules(tagOf(lang)).select(n);
	const key = (hasText(lang, `${base}.${form}`) || `${base}.${form}` in en ? `${base}.${form}` : `${base}.other`) as Key;
	return translate(lang, key, { n: format(n), ...params });
}

/** The pieces of `text`: its words, and the `{name}` of what a page puts in it (a link). */
export function pieces(text: string): ({ text: string } | { name: string })[] {
	return text
		.split(/(\{\w+\})/)
		.filter(Boolean)
		.map((piece) => (/^\{\w+\}$/.test(piece) ? { name: piece.slice(1, -1) } : { text: piece }));
}

/** A piece of a text written with the little markup of the dictionaries: `code` and [a link](address). */
export type Piece = { text: string; code?: boolean; href?: string };

/** The pieces of a text with `code` and [links](address) in it. */
export function markup(text: string): Piece[] {
	const out: Piece[] = [];
	const pattern = /`([^`]+)`|\[([^\]]+)\]\(([^)\s]+)\)/g;
	let at = 0;
	for (const m of text.matchAll(pattern)) {
		if (m.index > at) out.push({ text: text.slice(at, m.index) });
		out.push(m[1] !== undefined ? { text: m[1], code: true } : { text: m[2], href: m[3] });
		at = m.index + m[0].length;
	}
	if (at < text.length) out.push({ text: text.slice(at) });
	return out;
}
