// The old addresses of the admin's pages still open them (src/lib/moved.ts).
import { expect, test } from 'bun:test';
import { MOVED, movedTo } from '../src/lib/moved.ts';

test('an old address keeps its path and its query when it redirects', () => {
	for (const [from, to] of MOVED) {
		expect(movedTo(from)).toBe(to);
		expect(movedTo(`${from}/a/b?days=7`)).toBe(`${to}/a/b?days=7`);
	}
});

test('a page that did not move is not redirected', () => {
	for (const [, to] of MOVED) expect(movedTo(to)).toBeNull();
	expect(movedTo('/players/4')).toBeNull();
	// a name that only starts like an old one
	expect(movedTo('/logs')).toBeNull();
});

test('no old address redirects to another old address', () => {
	for (const [, to] of MOVED) expect(MOVED.some(([from]) => to === from || to.startsWith(`${from}/`))).toBe(false);
});

test('an old address of Insight keeps what follows it under its new page', () => {
	for (const [from, to] of MOVED.filter(([from]) => from.startsWith('/insight/'))) {
		expect(movedTo(`${from}/sessions/4?days=7`)).toBe(`${to}/sessions/4?days=7`);
	}
	// the longer old address wins over its prefix
	const crashes = MOVED.find(([from]) => from.endsWith('/crashes'))!;
	const performance = MOVED.find(([from]) => crashes[0].startsWith(`${from}/`))!;
	expect(movedTo(crashes[0])).not.toBe(movedTo(performance[0]) + '/crashes');
});
