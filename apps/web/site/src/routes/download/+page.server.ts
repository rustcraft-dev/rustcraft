import { REPO, RELEASES } from '@rustcraft/ui/links.ts';
import { latest, longDate } from '#lib/server/release.ts';

/** What follows `rustcraft-<tag>-` in the name of the apps a release may lack. */
const IPA = 'ios-aarch64.ipa';
const APK = 'android-aarch64.apk';

/**
 * The names of the assets of the stable release `v<version>`, read when the site is built; empty
 * when it is not published or GitHub does not answer. The iOS and Android builds of release.yml
 * may fail without holding it back, so a release may lack the .ipa or the APK.
 */
async function stableAssets(fetch: typeof globalThis.fetch, version: string): Promise<string[]> {
	const api = REPO.replace('https://github.com/', 'https://api.github.com/repos/');
	try {
		const res = await fetch(`${api}/releases/tags/v${version}`, {
			headers: { accept: 'application/vnd.github+json' },
			signal: AbortSignal.timeout(10_000)
		});
		if (!res.ok) return [];
		const release = (await res.json()) as { assets?: { name: string }[] };
		return release.assets?.map((asset) => asset.name) ?? [];
	} catch {
		return [];
	}
}

/** The app of the latest stable release when it has one, else the nightly's. */
function app(assets: string[], version: string | undefined, ending: string) {
	const name = `rustcraft-v${version}-${ending}`;
	return version && assets.includes(name)
		? { href: `${RELEASES}/download/v${version}/${name}`, nightly: false }
		: { href: `${RELEASES}/download/nightly/rustcraft-nightly-${ending}`, nightly: true };
}

export async function load({ fetch }) {
	const assets = latest ? await stableAssets(fetch, latest.version) : [];
	return {
		release: latest ? { version: latest.version, when: longDate(latest.date) } : null,
		ipa: app(assets, latest?.version, IPA),
		apk: app(assets, latest?.version, APK)
	};
}
