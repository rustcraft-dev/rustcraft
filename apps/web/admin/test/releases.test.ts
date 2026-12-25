// What New release offers and refuses (src/lib/releases.ts).
import { expect, test } from 'bun:test';
import {
	allowed,
	baseStable,
	runTitle,
	isPatch,
	numbers,
	olderThan,
	proposedVersions,
	releaseChecks,
	versionLabel,
	type Built
} from '../src/lib/releases.ts';

test('a version reads with two numbers unless it is a patch, and the same whatever its writing', () => {
	for (const version of ['0.29.0', 'v0.29.0', '0.29', 'v0.29']) expect(versionLabel(version)).toBe(versionLabel('0.29.0'));
	expect(versionLabel('0.29.0')).not.toContain('.0');
	expect(versionLabel('0.29.1')).toContain('0.29.1');
	// a nightly keeps its day, without the .0 of its core
	const nightly = versionLabel('0.30.0-nightly.20261216');
	expect(nightly.endsWith('-nightly.20261216')).toBe(true);
	expect(nightly.startsWith(versionLabel('0.30.0'))).toBe(true);
	// the label reads back as the same numbers
	for (const version of ['0.29.0', '0.29.1', '1.0.0', '0.30.0-nightly.20261216'])
		expect(numbers(versionLabel(version))).toEqual(numbers(version));
});

test('the numbers proposed come after every version released', () => {
	const released = ['0.27.1', 'v0.28', '0.29', '0.29.0'];
	const { minor, major, patch } = proposedVersions(released, '0.29.0');
	for (const proposed of [minor, major!, patch!]) {
		const n = numbers(proposed)!;
		for (const out of released) {
			const o = numbers(out)!;
			expect(n[0] * 1e6 + n[1] * 1e3 + n[2]).toBeGreaterThan(o[0] * 1e6 + o[1] * 1e3 + o[2]);
		}
	}
	expect(isPatch(minor)).toBe(false);
	expect(isPatch(patch!)).toBe(true);
	// the patch is of the newest line released
	expect(numbers(patch!)!.slice(0, 2)).toEqual(numbers('0.29')!.slice(0, 2));
	// the tags are believed whatever their order
	expect(proposedVersions([...released].reverse(), '0.29.0')).toEqual({ minor, major, patch });
});

test('a version of main not released yet is the minor proposed', () => {
	const { minor } = proposedVersions(['0.28'], '0.30.0');
	expect(numbers(minor)).toEqual(numbers('0.30.0'));
	// a main behind the tags changes nothing
	expect(proposedVersions(['0.29'], '0.28.0').minor).toBe(proposedVersions(['0.29'], null).minor);
	// nothing released: no patch to offer
	expect(proposedVersions([], '0.1.0').patch).toBeNull();
});

test('from 0.x a major is offered, once', () => {
	expect(numbers(proposedVersions(['0.30'], '0.30.0').major!)).toEqual([1, 0, 0]);
	// a main that is 1.0 already offers it as the minor: two buttons of one number would clash
	const ahead = proposedVersions(['0.30'], '1.0.0');
	expect(numbers(ahead.minor)).toEqual([1, 0, 0]);
	expect(ahead.major).toBeNull();
});

const stable = (version: string, protocol: number, state = 'current'): Built => ({
	version,
	channel: 'stable',
	state,
	protocol: { id: protocol, hash: `h${protocol}` },
	world_format: 11,
	platforms: ['linux', 'windows', 'macos', 'android', 'ios']
});
const nightlyOf = (protocol: number | null, platforms = ['linux', 'windows', 'macos', 'android', 'ios']): Built => ({
	version: '0.30.0-nightly.20261216',
	channel: 'nightly',
	state: 'current',
	protocol: protocol === null ? null : { id: protocol, hash: `h${protocol}` },
	world_format: 11,
	platforms
});
const releases = [stable('0.29.0', 213), stable('0.28.0', 191, 'kept')];
const released = ['0.28', '0.29'];

test('a patch that changes the protocol is refused, a minor only warned of', () => {
	expect(allowed(releaseChecks('0.29.1', nightlyOf(218), releases, released))).toBe(false);
	const minor = releaseChecks('0.30', nightlyOf(218), releases, released);
	expect(allowed(minor)).toBe(true);
	expect(minor.some((check) => check.level === 'warn')).toBe(true);
	// the same protocol: the patch goes
	expect(allowed(releaseChecks('0.29.1', nightlyOf(213), releases, released))).toBe(true);
	// an unknown protocol cannot be told unchanged: a patch waits for it
	expect(allowed(releaseChecks('0.29.1', nightlyOf(null), releases, released))).toBe(false);
	expect(allowed(releaseChecks('0.30', nightlyOf(null), releases, released))).toBe(true);
});

test('a patch is compared with the stable of its own line, not a withdrawn one', () => {
	const withWithdrawn = [stable('0.29.1', 218, 'withdrawn'), ...releases];
	expect(baseStable('0.29.2', withWithdrawn)?.version).toBe('0.29.0');
	expect(baseStable('0.28.1', releases)?.version).toBe('0.28.0');
	expect(baseStable('0.30', releases)?.version).toBe('0.29.0');
});

test('a number released already, older, or not a version is refused', () => {
	for (const version of ['0.29', '0.28.0', '0.27', 'v0.30', '0.30-rc', 'latest', ''])
		expect(allowed(releaseChecks(version, nightlyOf(213), releases, released))).toBe(false);
	// a patch with no stable of its line to patch
	expect(allowed(releaseChecks('0.31.1', nightlyOf(213), releases, released))).toBe(false);
});

test('a nightly without every platform is warned of, not refused', () => {
	const checks = releaseChecks('0.30', nightlyOf(218, ['linux']), releases, released);
	expect(allowed(checks)).toBe(true);
	expect(checks.filter((check) => check.level === 'warn').length).toBeGreaterThan(1);
});

test('a game on a newer protocol is not on an older one', () => {
	const protocols = [{ id: 210 }, { id: 213 }, { id: 218 }];
	expect(olderThan(protocols, 213)).toEqual([{ id: 210 }]);
	expect(olderThan(protocols, undefined)).toEqual([]);
});

test('a run title reads its versions as the rest of the admin does', () => {
	const nightly = '0.30.0-nightly.20261216';
	const title = runTitle(`Release v0.30 from ${nightly} (try on test/)`);
	expect(title).toContain(versionLabel(nightly));
	expect(title).not.toContain(nightly);
	expect(title).toContain(versionLabel('0.30'));
	// a title with no version stays as it is
	expect(runTitle('Nightly')).toBe('Nightly');
});
