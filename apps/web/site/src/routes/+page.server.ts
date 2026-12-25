import { platformsOf, readDownloads } from '#lib/server/forge.ts';

export async function load({ fetch }) {
	const downloads = await readDownloads(fetch);
	return {
		release: downloads.release,
		// For what the page tells search engines: the systems it is offered on
		platforms: platformsOf(downloads)
	};
}
