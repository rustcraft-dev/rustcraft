import { navIn } from '#lib/server/nav.ts';
import { langOf } from '#lib/server/lang.ts';

export const prerender = true;
export const trailingSlash = 'never';

/**
 * The side bar in the language of the page, built from the order of `#lib/nav.ts` and the pages
 * (`#lib/server/nav.ts`).
 */
export function load({ url }) {
	return { wikiNav: navIn(langOf(url)) };
}
