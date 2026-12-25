import { DEFAULT_LANG, tagOf, type Lang } from '@rustcraft/ui/i18n/langs.ts';

// Dates written out, the same on the server and in the browser: `11 December 2026`.
const MONTHS = [
	'January',
	'February',
	'March',
	'April',
	'May',
	'June',
	'July',
	'August',
	'September',
	'October',
	'November',
	'December'
];

export const MONTHS_SHORT = MONTHS.map((month) => month.slice(0, 3));

/** `2026-12-11` as `11 December 2026`, or `11 Dec 2026` when short; in `lang` when it is given. */
export function longDate(date: string, short = false, lang: Lang = DEFAULT_LANG): string {
	const [y, m, d] = date.split('-').map(Number);
	if (!y || !m || !d) return date;
	if (lang !== DEFAULT_LANG)
		return new Date(Date.UTC(y, m - 1, d, 12)).toLocaleDateString(tagOf(lang), {
			day: 'numeric',
			month: short ? 'short' : 'long',
			year: 'numeric',
			timeZone: 'UTC'
		});
	return `${d} ${short ? MONTHS_SHORT[m - 1] : MONTHS[m - 1]} ${y}`;
}
