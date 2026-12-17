// The languages of the sites of rustcraft.dev, those of the game and of the launcher: the code
// of their dictionary (`<code>.json` here, and the game's `assets/lang/<code>.ron`), the tag of
// `<html lang>` and of `hreflang`, and their name in themselves, in small letters, for the
// selector of the footer.

export const LANGS = [
	{ code: 'en', tag: 'en', name: 'english' },
	{ code: 'fr', tag: 'fr', name: 'français' },
	{ code: 'pt', tag: 'pt-BR', name: 'português (brasil)' },
	{ code: 'es', tag: 'es', name: 'español' },
	{ code: 'de', tag: 'de', name: 'deutsch' },
	{ code: 'it', tag: 'it', name: 'italiano' },
	{ code: 'nl', tag: 'nl', name: 'nederlands' },
	{ code: 'pl', tag: 'pl', name: 'polski' },
	{ code: 'tr', tag: 'tr', name: 'türkçe' },
	{ code: 'cs', tag: 'cs', name: 'čeština' },
	{ code: 'sv', tag: 'sv', name: 'svenska' },
	{ code: 'id', tag: 'id', name: 'bahasa indonesia' },
	{ code: 'hu', tag: 'hu', name: 'magyar' },
	{ code: 'ru', tag: 'ru', name: 'русский' },
	{ code: 'uk', tag: 'uk', name: 'українська' },
	{ code: 'vi', tag: 'vi', name: 'tiếng việt' },
	{ code: 'ja', tag: 'ja', name: '日本語' },
	{ code: 'zh-Hans', tag: 'zh-Hans', name: '简体中文' },
	{ code: 'zh-Hant', tag: 'zh-Hant', name: '繁體中文' },
	{ code: 'ko', tag: 'ko', name: '한국어' }
] as const;

export type Lang = (typeof LANGS)[number]['code'];

/** English, the language of the addresses without a prefix and of every text a language lacks. */
export const DEFAULT_LANG: Lang = 'en';

export const isLang = (code: string): code is Lang => LANGS.some((l) => l.code === code);

/** The tag of `<html lang>` and `hreflang` of a language. */
export const tagOf = (lang: Lang) => LANGS.find((l) => l.code === lang)?.tag ?? lang;
