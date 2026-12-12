// The totals of the codebase the home page shows, read by the browser from
// dev.rustcraft.dev/codebase.json (written every 2 minutes on the official machine by
// `tools/dev/codebase_stats.py`; the whole of it is drawn by dev.rustcraft.dev/code/). The site is
// prerendered, so nothing is read at build time: a failed or malformed answer gives `null`.
import { DEV } from '$ui/links.ts';

export const CODEBASE_URL = `${DEV}/codebase.json`;
const TIMEOUT_MS = 8000;

/** The part of the file the home page reads. */
export interface Codebase {
	version: 1;
	totals: { lines: number; commits: number; contributors: number };
	windows: { '7d': { commits: number } };
}

export async function fetchCodebase(url = CODEBASE_URL): Promise<Codebase | null> {
	const abort = new AbortController();
	const timer = setTimeout(() => abort.abort(), TIMEOUT_MS);
	try {
		const response = await fetch(url, { signal: abort.signal, cache: 'no-cache', credentials: 'omit' });
		if (!response.ok) return null;
		const value = await response.json();
		return isCodebase(value) ? value : null;
	} catch {
		return null;
	} finally {
		clearTimeout(timer);
	}
}

function isCodebase(value: unknown): value is Codebase {
	if (typeof value !== 'object' || value === null) return false;
	const v = value as { version?: unknown; totals?: Record<string, unknown>; windows?: Record<string, unknown> };
	const week = v.windows?.['7d'] as Record<string, unknown> | undefined;
	return (
		v.version === 1 &&
		typeof v.totals?.lines === 'number' &&
		typeof v.totals?.commits === 'number' &&
		typeof v.totals?.contributors === 'number' &&
		typeof week?.commits === 'number'
	);
}

/** `883 004`: thin spaces between thousands. */
export function num(n: number): string {
	return Math.round(n)
		.toString()
		.replace(/\B(?=(\d{3})+(?!\d))/g, ' ');
}

/** As `num`, with a whole space between thousands: the digits of the display font have no
 * thin space, and the one of the fallback is too narrow to read between them. */
export function big(n: number): string {
	return num(n).replace(/ /g, ' ');
}
