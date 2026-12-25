// What Ship › Releases decides by itself: how a version reads on screen, which numbers a new
// release may take, and what the window New release warns of or refuses. Pure, without SvelteKit,
// so that a test reads it (admin/test/releases.test.ts). The hub checks the same refusals again
// (apps/hub/src/actions.rs): the page only says them first.

import { versionLabel } from '@rustcraft/ui/version.ts';

/** How every version reads on screen, on every site (apps/web/ui/version.ts). */
export { versionLabel };

/** The numbers of a version without its pre-release: `0.30.0-nightly.1` → [0, 30, 0]. */
export function numbers(version: string): [number, number, number] | null {
	const core = version.trim().replace(/^v/, '').split('-')[0];
	const parts = core.split('.');
	if (parts.length < 2 || parts.length > 3 || parts.some((part) => !/^\d+$/.test(part))) return null;
	const [major, minor, patch = '0'] = parts;
	return [Number(major), Number(minor), Number(patch)];
}

function compare(a: [number, number, number], b: [number, number, number]): number {
	return a[0] - b[0] || a[1] - b[1] || a[2] - b[2];
}

/** The number a release is asked for, as the workflow takes it: `0.30` or `0.29.1`. */
function written([major, minor, patch]: [number, number, number]): string {
	return patch === 0 ? `${major}.${minor}` : `${major}.${minor}.${patch}`;
}

export interface Proposed {
	/** The next minor version: `0.30`. */
	minor: string;
	/** The next major version, `1.0`; null when `minor` is one already. */
	major: string | null;
	/** The next patch of the newest released line, `0.29.1`; null before any release. */
	patch: string | null;
}

/** The numbers New release offers: after the newest version released (`released`, the tags
 * or the stable releases, in any writing), or the version of main's Cargo.toml when it is
 * newer and not released yet. */
export function proposedVersions(released: readonly string[], mainVersion: string | null): Proposed {
	const known = released.map(numbers).filter((n): n is [number, number, number] => n !== null);
	const newest = known.reduce<[number, number, number] | null>(
		(best, next) => (best === null || compare(next, best) > 0 ? next : best),
		null
	);
	const main = mainVersion ? numbers(mainVersion) : null;
	let minor: [number, number, number] = newest ? [newest[0], newest[1] + 1, 0] : (main ?? [0, 1, 0]);
	if (main && main[2] === 0 && compare(main, minor) > 0) minor = [main[0], main[1], 0];
	return {
		minor: written(minor),
		major: minor[1] === 0 ? null : written([minor[0] + 1, 0, 0]),
		patch: newest ? written([newest[0], newest[1], newest[2] + 1]) : null
	};
}

/** Whether `version` is a patch (`0.29.1`), not a minor (`0.30`). */
export function isPatch(version: string): boolean {
	const n = numbers(version);
	return n !== null && n[2] > 0;
}

export interface Protocol {
	id: number;
	hash: string | null;
}

/** What New release knows of a release of the Forge. */
export interface Built {
	version: string;
	channel: string;
	state: string;
	protocol: Protocol | null;
	world_format: number | null;
	platforms: readonly string[];
}

export type CheckLevel = 'ok' | 'warn' | 'refuse';

export interface ReleaseCheck {
	level: CheckLevel;
	text: string;
}

/** The platforms a release is built for. */
export const PLATFORMS = ['linux', 'windows', 'macos', 'android', 'ios'] as const;

/** Whether two protocols are the same: by their hash when both have one, else by their id. */
export function sameProtocol(a: Protocol, b: Protocol): boolean {
	return a.hash && b.hash ? a.hash === b.hash : a.id === b.id;
}

/** The stable release a new `version` follows: for a patch, the newest stable of its line
 * (`0.29.x`); for a minor, the newest stable. Withdrawn ones do not count. */
export function baseStable(version: string, releases: readonly Built[]): Built | null {
	const wanted = numbers(version);
	const stables = releases
		.filter((release) => release.channel === 'stable' && release.state !== 'withdrawn' && !release.version.includes('-'))
		.map((release) => ({ release, n: numbers(release.version) }))
		.filter((entry): entry is { release: Built; n: [number, number, number] } => entry.n !== null)
		.filter(({ n }) => !wanted || !isPatch(version) || (n[0] === wanted[0] && n[1] === wanted[1]))
		.sort((a, b) => compare(b.n, a.n));
	return stables[0]?.release ?? null;
}

/** What New release says of making `version` from `nightly`: what holds, what to know, and
 * what refuses it. `released` are the versions already out (tags and stables). */
export function releaseChecks(
	version: string,
	nightly: Built,
	releases: readonly Built[],
	released: readonly string[]
): ReleaseCheck[] {
	const checks: ReleaseCheck[] = [];
	const wanted = numbers(version);
	if (!wanted || version.includes('-') || version.trim().startsWith('v')) {
		return [{ level: 'refuse', text: `${version} is not a version: write 0.30 or 0.29.1.` }];
	}
	const label = versionLabel(version);
	const out = released.map(numbers).filter((n): n is [number, number, number] => n !== null);
	if (out.some((n) => compare(n, wanted) === 0)) checks.push({ level: 'refuse', text: `${label} is released already.` });
	else if (out.some((n) => compare(n, wanted) > 0))
		checks.push({ level: 'refuse', text: `${label} is older than a version released already.` });

	const base = baseStable(version, releases);
	const patch = isPatch(version);
	if (patch && !base) checks.push({ level: 'refuse', text: `No stable release of its line to patch: take a minor version.` });
	if (base) {
		const before = versionLabel(base.version);
		if (!nightly.protocol || !base.protocol) {
			checks.push(
				patch
					? { level: 'refuse', text: `The protocol of the nightly or of ${before} is unknown: a patch must keep it, take a minor version.` }
					: { level: 'warn', text: `The protocol of the nightly or of ${before} is unknown.` }
			);
		} else if (!sameProtocol(nightly.protocol, base.protocol)) {
			checks.push(
				patch
					? { level: 'refuse', text: `A patch cannot change the protocol (${base.protocol.id} → ${nightly.protocol.id}): take a minor version.` }
					: { level: 'warn', text: `Protocol ${base.protocol.id} → ${nightly.protocol.id}: games of ${before} cannot join ${label} servers.` }
			);
		} else {
			checks.push({ level: 'ok', text: `Protocol unchanged (${base.protocol.id}).` });
		}
		if (nightly.world_format !== null && base.world_format !== null && nightly.world_format !== base.world_format)
			checks.push({
				level: 'warn',
				text: `World format ${base.world_format} → ${nightly.world_format}: worlds open in ${label} are converted and do not open in ${before} again.`
			});
		else if (nightly.world_format !== null && base.world_format !== null)
			checks.push({ level: 'ok', text: `World format unchanged (${base.world_format}).` });
	}
	const missing = PLATFORMS.filter((platform) => !nightly.platforms.includes(platform));
	if (missing.length > 0)
		checks.push({
			level: 'warn',
			text: `The nightly was built without ${missing.join(', ')}: the release builds ${missing.length === 1 ? 'it' : 'them'}, untried.`
		});
	return checks;
}

/** Whether the checks let the release go. */
export function allowed(checks: readonly ReleaseCheck[]): boolean {
	return !checks.some((check) => check.level === 'refuse');
}

/** The protocols older than `current`: a game may also be ahead, on a nightly. None without it. */
export function olderThan<P extends { id: number }>(protocols: readonly P[], current: number | undefined): P[] {
	return protocols.filter((protocol) => current !== undefined && protocol.id < current);
}

/** A run's title as GitHub gives it (`Release v0.30 from 0.30.0-nightly.20261216`), with each
 * version in it read as everywhere else (`… from v0.30-nightly.20261216`). */
export function runTitle(title: string): string {
	return title.replace(/\bv?\d+\.\d+(?:\.\d+)?(?:-[0-9A-Za-z]+(?:\.[0-9A-Za-z]+)*)?/g, (found) =>
		versionLabel(found)
	);
}
