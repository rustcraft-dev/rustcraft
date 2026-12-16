// The rows of Ship › Releases, a version's page and its notes (src/lib/forge.ts).
import { expect, test } from 'bun:test';
import type { ForgeRelease } from '../src/lib/api/forge.ts';
import { noteBlocks, pickRelease, releaseBefore, releaseKey } from '../src/lib/forge.ts';

test('a nightly promoted to stable keeps a row of its own in each channel', () => {
	const version = '0.29.0-nightly.20261215';
	const keys = ['stable', 'nightly'].map((channel) => releaseKey({ channel, version }));
	expect(new Set(keys).size).toBe(keys.length);
});

const release = (version: string, channel: string, at: number, state = 'kept'): ForgeRelease => ({
	version,
	channel,
	sha: `${version}-sha`,
	published_at: at,
	bytes: 0,
	new_bytes: null,
	state: state as ForgeRelease['state'],
	expires_at: null,
	platforms: [],
	protocol: null,
	world_format: null,
	launcher: null,
	notes: null,
	downloads: []
});

test('a version in both channels opens the one asked, else the stable one', () => {
	const both = [release('0.29.0-nightly.1', 'nightly', 1), release('0.29.0-nightly.1', 'stable', 1)];
	expect(pickRelease(both, '0.29.0-nightly.1', 'nightly')?.channel).toBe('nightly');
	expect(pickRelease(both, '0.29.0-nightly.1', null)?.channel).toBe('stable');
	expect(pickRelease(both, '0.30.0', null)).toBeNull();
});

test('a version is compared with the one before in its channel, never a withdrawn one', () => {
	const list = [
		release('0.29.1', 'stable', 30, 'withdrawn'),
		release('0.29.0', 'stable', 20),
		release('0.30.0-nightly.2', 'nightly', 25),
		release('0.28.0', 'stable', 10)
	];
	const newest = release('0.29.2', 'stable', 40);
	expect(releaseBefore([newest, ...list], newest)?.version).toBe('0.29.0');
	expect(releaseBefore(list, list[3])).toBeNull();
});

test('the notes are read as blocks of text, never as markup', () => {
	const blocks = noteBlocks('# rustcraft v0.30\n\nA summary\non two lines.\n\n## New\n\n- One **thing**\n  goes on\n- `/cmd` <b>x</b>\n');
	expect(blocks.map((block) => block.kind)).toEqual(['heading', 'text', 'heading', 'list']);
	const list = blocks.at(-1);
	expect(list?.kind === 'list' && list.items.length).toBe(2);
	expect(JSON.stringify(blocks)).not.toContain('**');
	// a tag stays text: the page writes it, it is never parsed
	expect(JSON.stringify(blocks)).toContain('<b>');
	expect(noteBlocks('')).toEqual([]);
});
