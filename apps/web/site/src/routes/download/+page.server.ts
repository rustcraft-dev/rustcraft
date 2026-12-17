import { platformsOf, readDownloads } from '#lib/server/forge.ts';

export async function load({ fetch }) {
	const downloads = await readDownloads(fetch);
	return { ...downloads, platforms: platformsOf(downloads) };
}
