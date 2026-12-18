// What the Reach page makes of the hub's answers: a source without data shows its reason, never a
// number of the page's own.
import { expect, test } from 'bun:test';

import { reachSummary } from '../src/lib/api/reach-fixtures.ts';
import { change, firstCollected, shownKpi, sourceOf, totalsBy, why } from '../src/lib/reach.ts';

test('a blocked figure shows its reason and no value, even when the hub sent an old one', () => {
	const shown = shownKpi({ id: 'site_visitors', value: 12, previous: 3, status: 'blocked', reason: 'no right' });
	expect(shown.kind).toBe('missing');
	if (shown.kind === 'missing') expect(shown.why).toContain('no right');
});

test('a figure the hub left out is not collected, not zero', () => {
	const shown = shownKpi(undefined);
	expect(shown.kind).toBe('missing');
});

test('a figure the hub has is shown as it is', () => {
	const shown = shownKpi({ id: 'stars', value: 0, previous: null, status: 'ok' });
	expect(shown.kind === 'value' && shown.value === 0).toBe(true);
});

test('no change is told without a week before, or from a week of nothing', () => {
	expect(change(5, null)).toBeNull();
	expect(change(5, 0)).toBeNull();
	expect(change(null, 5)).toBeNull();
	expect(change(6, 3)! > 0).toBe(true);
	expect(change(3, 6)! < 0).toBe(true);
});

test('a percent changes by points, so that a week from zero still compares', () => {
	expect(change(20, 0, true)! > 0).toBe(true);
	expect(change(10, 25, true)! < 0).toBe(true);
});

test('a source the hub does not list is not collected', () => {
	expect(sourceOf([], 'discord').status).toBe('not_collected');
	expect(why(sourceOf([], 'discord').status)).not.toBe('');
});

test('the totals of downloads add every row up, the largest first', () => {
	const rows = [
		{ platform: 'linux', count: 2 },
		{ platform: 'windows', count: 3 },
		{ platform: 'linux', count: 4 }
	];
	const totals = totalsBy(rows, (row) => row.platform, (row) => row.count);
	expect(totals.reduce((sum, row) => sum + row.count, 0)).toBe(rows.reduce((sum, row) => sum + row.count, 0));
	expect(new Set(totals.map((row) => row.key)).size).toBe(totals.length);
	for (let i = 1; i < totals.length; i++) expect(totals[i - 1].count >= totals[i].count).toBe(true);
});

test('the chart is shaded up to the first day a shown series has a value', () => {
	const summary = reachSummary('/reach/summary?days=30', '');
	const first = firstCollected(summary.daily, ['github_visitors']);
	expect(first).not.toBeNull();
	for (const row of summary.daily.filter((row) => row.day < first!)) expect(row.github_visitors).toBeNull();
	expect(firstCollected(reachSummary('/reach/summary?days=30', 'null').daily, ['github_visitors'])).toBeNull();
});
