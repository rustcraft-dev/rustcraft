import { readDownloads } from '#lib/server/forge.ts';
import { readNext, readReleases } from '#lib/server/releases.ts';
import type { PageServerLoad } from './$types';

// Built as changelog/index.html: the home page links to /changelog/#<version>.
export const trailingSlash = 'always';

export const load: PageServerLoad = async ({ fetch }) => ({
	releases: readReleases(),
	next: readNext(),
	/** The version marked Stable: the notes of the next one may be here before its files are out. */
	stable: (await readDownloads(fetch)).release?.version ?? null
});
