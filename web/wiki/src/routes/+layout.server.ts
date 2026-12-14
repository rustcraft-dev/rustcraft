import { NAV } from '#lib/server/nav.ts';

export const prerender = true;
export const trailingSlash = 'never';

/** The side bar, built from the order of `#lib/nav.ts` and the pages (`#lib/server/nav.ts`). */
export function load() {
	return { wikiNav: NAV };
}
