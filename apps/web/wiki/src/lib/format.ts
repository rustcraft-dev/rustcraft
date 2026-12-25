// How numbers read on the wiki, in a language: its decimal mark (`0.5 s` in English, `0,5 s` in
// French), English by default.

/** `text` with its decimal points written as `lang` writes them. */
export function decimals(text: string, lang = 'en'): string {
	if (lang === 'en') return text;
	const mark = new Intl.NumberFormat(lang).format(1.5).charAt(1);
	return mark === '.' ? text : text.replace(/(\d)\.(\d)/g, `$1${mark}$2`);
}

/// `0.25` reads `25 %`, `0.0333` reads `3.3 %`.
export function percent(share: number, lang = 'en'): string {
	const p = share * 100;
	if (p >= 10 || Number.isInteger(p)) return `${Math.round(p)} %`;
	return decimals(`${p.toFixed(p < 1 ? 2 : 1).replace(/\.?0+$/, '')} %`, lang);
}

/// Seconds as a player reads them: `0.5 s`, `15 s`, `3 min`, `1 min 30 s`.
export function duration(seconds: number, lang = 'en'): string {
	if (seconds < 60) return decimals(`${+seconds.toFixed(2)} s`, lang);
	const min = Math.floor(seconds / 60);
	const s = Math.round(seconds - min * 60);
	return s ? `${min} min ${s} s` : `${min} min`;
}

/// `1..1` reads `1`, `0..2` reads `0–2`.
export const range = (min: number, max: number) => (min === max ? `${min}` : `${min}–${max}`);

/// A float of the game, cut of its noise: `0.0599999` reads `0.06`.
export const num = (x: number, digits = 2) => +x.toFixed(digits);

/** A text as a search compares it: lower case, without its accents. */
export const fold = (s: string) =>
	s
		.normalize('NFD')
		.replace(/[̀-ͯ]/g, '')
		.toLowerCase();
