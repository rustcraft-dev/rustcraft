import { REPO, RELEASES } from '@rustcraft/ui/links.ts';
import { latest, longDate } from '#lib/server/release.ts';

const NIGHTLY_IPA = `${RELEASES}/download/nightly/rustcraft-nightly-ios-aarch64.ipa`;

/**
 * The address of the .ipa of the stable release `v<version>` when the release has one (the iOS
 * build of release.yml may fail without holding it back), read from its assets when the site is
 * built; null when it has none, is not published, or GitHub does not answer.
 */
async function stableIpa(fetch: typeof globalThis.fetch, version: string): Promise<string | null> {
	const tag = `v${version}`;
	const name = `rustcraft-${tag}-ios-aarch64.ipa`;
	const api = REPO.replace('https://github.com/', 'https://api.github.com/repos/');
	try {
		const res = await fetch(`${api}/releases/tags/${tag}`, {
			headers: { accept: 'application/vnd.github+json' },
			signal: AbortSignal.timeout(10_000)
		});
		if (!res.ok) return null;
		const release = (await res.json()) as { assets?: { name: string }[] };
		return release.assets?.some((asset) => asset.name === name)
			? `${RELEASES}/download/${tag}/${name}`
			: null;
	} catch {
		return null;
	}
}

export async function load({ fetch }) {
	const stable = latest ? await stableIpa(fetch, latest.version) : null;
	return {
		release: latest ? { version: latest.version, when: longDate(latest.date) } : null,
		// The .ipa of the latest stable release, or the nightly's when that release has none
		ipa: stable ? { href: stable, nightly: false } : { href: NIGHTLY_IPA, nightly: true }
	};
}
