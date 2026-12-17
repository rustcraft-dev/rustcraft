import { FORGE } from '@rustcraft/ui/links.ts';
import { latest, longDate } from '#lib/server/release.ts';

/**
 * The Forge (dl.rustcraft.dev, docs/reference/forge.md) read when the site is built: the newest
 * release of each channel, their apps and the launcher, for the download page and for what the
 * home page tells search engines. GitHub's releases are an archive the site links to no more.
 */

/** A file a manifest of the Forge cites. */
type File = { name: string; sha256: string; encoding?: string; whole?: boolean };
type Release = {
	version: string;
	platforms?: Record<string, { archive?: File }>;
	launcher?: { version: string; files?: Record<string, File>; installers?: Record<string, File> } | null;
};
type Channel = { releases?: { version: string }[] };

/** A link for a browser to `file`: its blob stored whole, or its whole copy (`whole`, the Forge
 * writes one for a compressed file a browser downloads); else null. */
function fileLink(file: File | undefined): string | null {
	if (!file || (file.encoding && file.encoding !== 'identity' && file.whole !== true)) return null;
	if (!/^[0-9a-f]{64}$/.test(file.sha256) || !/^[A-Za-z0-9][A-Za-z0-9._-]*$/.test(file.name))
		return null;
	return `${FORGE}/v1/files/${file.sha256}/${file.name}`;
}

async function json<T>(fetch: typeof globalThis.fetch, path: string): Promise<T | null> {
	try {
		const res = await fetch(`${FORGE}/${path}`, { signal: AbortSignal.timeout(10_000) });
		return res.ok ? ((await res.json()) as T) : null;
	} catch {
		return null;
	}
}

/** The newest release of `channel`, whole. */
async function newest(fetch: typeof globalThis.fetch, channel: string): Promise<Release | null> {
	const listed = await json<Channel>(fetch, `v1/channels/${channel}.json`);
	const version = listed?.releases?.[0]?.version;
	if (!version || !/^[0-9A-Za-z][0-9A-Za-z.-]{0,63}$/.test(version)) return null;
	return json<Release>(fetch, `v1/releases/${version}.json`);
}

/** Orders `0.N` launchers by their number. */
function newer(a: string, b: string): boolean {
	const [x, y] = [a, b].map((v) => v.split('.').map((n) => Number(n) || 0));
	for (let i = 0; i < Math.max(x.length, y.length); i++) {
		if ((x[i] ?? 0) !== (y[i] ?? 0)) return (x[i] ?? 0) > (y[i] ?? 0);
	}
	return false;
}

/** The archive of `key` in the stable release, else in the nightly; whether it is the nightly's. */
function app(stable: Release | null, nightly: Release | null, key: string) {
	const fromStable = fileLink(stable?.platforms?.[key]?.archive);
	if (fromStable) return { href: fromStable, nightly: false };
	const fromNightly = fileLink(nightly?.platforms?.[key]?.archive);
	return fromNightly ? { href: fromNightly, nightly: true } : null;
}

export type Downloads = Awaited<ReturnType<typeof readDownloads>>;

let read: ReturnType<typeof readForge> | null = null;

/**
 * Every file the download page links to, null for those the Forge does not have: read once per
 * build, for every page that asks.
 */
export function readDownloads(fetch: typeof globalThis.fetch) {
	return (read ??= readForge(fetch));
}

async function readForge(fetch: typeof globalThis.fetch) {
	const [stable, nightly] = await Promise.all([newest(fetch, 'stable'), newest(fetch, 'nightly')]);
	// the newest launcher of the two: every launcher updates itself, whichever channel it plays
	const launchers = [stable?.launcher, nightly?.launcher].filter((l) => !!l);
	const launcher = launchers.reduce<(typeof launchers)[number] | undefined>(
		(best, l) => (!best || newer(l.version, best.version) ? l : best),
		undefined
	);
	const nightlyArchive = (key: string) => fileLink(nightly?.platforms?.[key]?.archive);
	return {
		release: latest ? { version: latest.version, date: latest.date, when: longDate(latest.date) } : null,
		launcher: {
			windowsSetup: fileLink(launcher?.installers?.['windows-x86_64']),
			windows: fileLink(launcher?.files?.['windows-x86_64']),
			appImage: fileLink(launcher?.files?.['linux-x86_64-appimage']),
			linux: fileLink(launcher?.files?.['linux-x86_64']),
			mac: fileLink(launcher?.installers?.['macos-aarch64'])
		},
		ipa: app(stable, nightly, 'ios-aarch64'),
		apk: app(stable, nightly, 'android-aarch64'),
		nightly: {
			windows: nightlyArchive('windows-x86_64'),
			linux: nightlyArchive('linux-x86_64'),
			mac: nightlyArchive('macos-aarch64'),
			ios: nightlyArchive('ios-aarch64'),
			android: nightlyArchive('android-aarch64')
		}
	};
}

/**
 * The systems the game is offered on, as the build read the Forge: the launcher's, then the apps.
 * When the Forge could not be read, the launcher's three, which every release has.
 */
export function platformsOf(d: Downloads): string[] {
	const { launcher } = d;
	const found = [
		launcher.windows || launcher.windowsSetup ? 'Windows' : null,
		launcher.linux || launcher.appImage ? 'Linux' : null,
		launcher.mac ? 'macOS' : null,
		d.apk ? 'Android' : null,
		d.ipa ? 'iOS' : null
	].filter((p): p is string => p !== null);
	return found.length ? found : ['Windows', 'Linux', 'macOS'];
}

/** `Windows, Linux and macOS`. */
export const listed = (words: string[]) =>
	words.length > 1 ? `${words.slice(0, -1).join(', ')} and ${words[words.length - 1]}` : (words[0] ?? '');
