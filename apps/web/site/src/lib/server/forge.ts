import { FORGE } from '@rustcraft/ui/links.ts';
import { stableRelease } from '#lib/server/release.ts';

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
type ChannelName = 'stable' | 'nightly';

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

/** The version `channel` offers first, null when it could not be read. */
async function newestVersion(fetch: typeof globalThis.fetch, channel: ChannelName): Promise<string | null> {
	const listed = await json<Channel>(fetch, `v1/channels/${channel}.json`);
	const version = listed?.releases?.[0]?.version;
	return version && /^[0-9A-Za-z][0-9A-Za-z.-]{0,63}$/.test(version) ? version : null;
}

/** The release `version`, whole. */
const wholeRelease = async (fetch: typeof globalThis.fetch, version: string | null) =>
	version ? json<Release>(fetch, `v1/releases/${version}.json`) : null;

/** Orders `0.N` launchers by their number. */
function newer(a: string, b: string): boolean {
	const [x, y] = [a, b].map((v) => v.split('.').map((n) => Number(n) || 0));
	for (let i = 0; i < Math.max(x.length, y.length); i++) {
		if ((x[i] ?? 0) !== (y[i] ?? 0)) return (x[i] ?? 0) > (y[i] ?? 0);
	}
	return false;
}

/** The archive of `key` in the stable release, else in the nightly; whether it is the nightly's. */
async function app(
	fetch: typeof globalThis.fetch,
	stable: Release | null,
	nightly: Release | null,
	key: string
) {
	const fromStable = fileLink(stable?.platforms?.[key]?.archive);
	if (fromStable) return { href: await countedLink(fetch, 'stable', key, fromStable), nightly: false };
	const fromNightly = fileLink(nightly?.platforms?.[key]?.archive);
	return fromNightly
		? { href: await countedLink(fetch, 'nightly', key, fromNightly), nightly: true }
		: null;
}

/** Use the counter only if the hub serves the same file. HEAD leaves Reach's counts untouched. */
async function countedLink(
	fetch: typeof globalThis.fetch,
	channel: ChannelName,
	key: string,
	direct: string | null
): Promise<string | null> {
	if (!direct) return null;
	const url = `https://hub.rustcraft.dev/get/${channel}/${key}`;
	try {
		const response = await fetch(url, {
			method: 'HEAD',
			redirect: 'manual',
			signal: AbortSignal.timeout(5_000)
		});
		if (response.status === 302 && response.headers.get('location') === direct) return url;
	} catch {
		// The static site still has a direct link when the hub cannot answer during the build.
	}
	return direct;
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
	const [stableVersion, nightlyVersion] = await Promise.all([
		newestVersion(fetch, 'stable'),
		newestVersion(fetch, 'nightly')
	]);
	const [stable, nightly] = await Promise.all([
		wholeRelease(fetch, stableVersion),
		wholeRelease(fetch, nightlyVersion)
	]);
	// the newest launcher of the two: every launcher updates itself, whichever channel it plays
	const useNightlyLauncher =
		nightly?.launcher && (!stable?.launcher || newer(nightly.launcher.version, stable.launcher.version));
	const launcherChannel = useNightlyLauncher ? 'nightly' : 'stable';
	const launcher = (launcherChannel === 'nightly' ? nightly : stable)?.launcher;
	const launcherFile = (key: string) =>
		countedLink(fetch, launcherChannel, `launcher-${key}`, fileLink(launcher?.files?.[key]));
	const installer = (key: string) =>
		countedLink(fetch, launcherChannel, `installer-${key}`, fileLink(launcher?.installers?.[key]));
	const nightlyArchive = (key: string) =>
		countedLink(fetch, 'nightly', key, fileLink(nightly?.platforms?.[key]?.archive));
	const [[windowsSetup, windows, appImage, linux, mac], ipa, apk, nightlyFiles] = await Promise.all([
		Promise.all([
			installer('windows-x86_64'),
			launcherFile('windows-x86_64'),
			launcherFile('linux-x86_64-appimage'),
			launcherFile('linux-x86_64'),
			installer('macos-aarch64')
		]),
		app(fetch, stable, nightly, 'ios-aarch64'),
		app(fetch, stable, nightly, 'android-aarch64'),
		Promise.all([
			nightlyArchive('windows-x86_64'),
			nightlyArchive('linux-x86_64'),
			nightlyArchive('macos-aarch64'),
			nightlyArchive('ios-aarch64'),
			nightlyArchive('android-aarch64')
		])
	]);
	const [nightlyWindows, nightlyLinux, nightlyMac, nightlyIos, nightlyAndroid] = nightlyFiles;
	return {
		/** The stable version out, as its notes tell it. */
		release: stableRelease(stableVersion),
		launcher: { windowsSetup, windows, appImage, linux, mac },
		ipa,
		apk,
		nightly: {
			windows: nightlyWindows,
			linux: nightlyLinux,
			mac: nightlyMac,
			ios: nightlyIos,
			android: nightlyAndroid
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
