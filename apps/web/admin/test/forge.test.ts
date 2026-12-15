// The rows of the Forge's table of releases (src/lib/forge.ts).
import { expect, test } from 'bun:test';
import { releaseKey } from '../src/lib/forge.ts';

test('a nightly promoted to stable keeps a row of its own in each channel', () => {
	const version = '0.29.0-nightly.20261215';
	const keys = ['stable', 'nightly'].map((channel) => releaseKey({ channel, version }));
	expect(new Set(keys).size).toBe(keys.length);
});
