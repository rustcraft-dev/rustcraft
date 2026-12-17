import { platformsOf, readDownloads } from '#lib/server/forge.ts';
import { longDate } from '#lib/server/release.ts';
import { langOfPath } from '@rustcraft/ui/i18n/index.ts';

export async function load({ fetch, url }) {
	const downloads = await readDownloads(fetch);
	const lang = langOfPath('site', url.pathname);
	const release = downloads.release && { ...downloads.release, when: longDate(downloads.release.date, lang) };
	return { ...downloads, release, platforms: platformsOf(downloads) };
}
