// The timeline of a session, from the seconds and the events the hub gives (src/lib/telemetry.ts).
import { expect, mock, test } from 'bun:test';
import type { TelemetryEvent } from '../src/lib/telemetry.ts';

mock.module('../src/lib/api/client.ts', () => ({ request: () => Promise.reject(new Error('no hub')) }));
const { hitchValues } = await import('../src/lib/telemetry.ts');

const hitch = (t: number, ms: number): TelemetryEvent => ({ t, ms, kind: 'hitch', culprit: null, detail: {} });

test('a hitch is drawn on the second that holds it, whatever froze before', () => {
	// a freeze of ten seconds is one row
	const ends = [1, 11, 12, 13.02, 14.03];
	expect(hitchValues(ends, [hitch(12.5, 80)])).toEqual([null, null, null, 80, null]);
	// the freeze itself, and a frame that starts as a second ends
	expect(hitchValues(ends, [hitch(1, 10_000)])).toEqual([null, 10_000, null, null, null]);
	expect(hitchValues(ends, [hitch(12, 60)])).toEqual([null, null, null, 60, null]);
});

test('a second shows its longest hitch, and only its hitches', () => {
	const mark: TelemetryEvent = { ...hitch(0.5, 900), kind: 'mark' };
	expect(hitchValues([1, 2], [hitch(0.2, 40), hitch(0.6, 70), hitch(0.8, 50), mark])).toEqual([70, null]);
});
