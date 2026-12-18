// The texts of the wiki's pages in the language of the page (@rustcraft/ui/i18n), and what its
// pages put between them: the words that join the names of a list.
import { isKey, type Params } from '@rustcraft/ui/i18n/index.ts';
import { lang, t } from '@rustcraft/ui/i18n/page.ts';
import * as format from '#lib/format.ts';

/** The text of a key built at run time (`wiki.category.<name>`), or `fallback` when it has none. */
export const tx = (key: string, params?: Params, fallback = key) => (isKey(key) ? t(key, params) : fallback);

/**
 * What comes before the name `i` of a list of `n` drawn one by one: nothing before the first,
 * ` and ` (or ` or `) before the last, `, ` between the others.
 */
export const sep = (i: number, n: number, last: 'and' | 'or' = 'and') =>
	i === 0 ? '' : i === n - 1 ? t(last === 'and' ? 'wiki.list.and' : 'wiki.list.or') : t('wiki.list.comma');

/** What a pickaxe of a mining level is made of (`Wood or gold`), or `level <n>` past them. */
export const tierLevel = (level: number) => tx(`wiki.tier_level.${level}`, undefined, t('wiki.tier_level.other', { level }));

/** A share as a percentage, in the numbers of the page's language (#lib/format.ts). */
export const percent = (share: number) => format.percent(share, lang());

/** Seconds as a player reads them, in the numbers of the page's language (#lib/format.ts). */
export const duration = (seconds: number) => format.duration(seconds, lang());

/** A number with its decimal mark in the page's language. */
export const decimal = (x: number | string) => format.decimals(String(x), lang());
