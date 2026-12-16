// The state of the official server, read by the browser from the hub's public
// `GET /v1/status`. The site is prerendered, so nothing is read at build
// time: a failed, slow or malformed answer gives `null`, and the page shows none of it.

export const STATUS_URL = 'https://hub.rustcraft.dev/v1/status';
const TIMEOUT_MS = 4000;

export type Lobby = 'asleep' | 'starting' | 'open';

export interface Status {
	network: { lobby: Lobby; players: number; games: number };
}

export async function fetchStatus(url = STATUS_URL): Promise<Status | null> {
	const abort = new AbortController();
	const timer = setTimeout(() => abort.abort(), TIMEOUT_MS);
	try {
		const response = await fetch(url, { signal: abort.signal, credentials: 'omit' });
		if (!response.ok) return null;
		return parseStatus(await response.json());
	} catch {
		return null;
	} finally {
		clearTimeout(timer);
	}
}

/** The answer if it follows the contract, `null` otherwise. */
export function parseStatus(value: unknown): Status | null {
	if (!isObject(value)) return null;
	const { network } = value;
	if (!isObject(network)) return null;
	const { lobby, players, games } = network;
	if (lobby !== 'asleep' && lobby !== 'starting' && lobby !== 'open') return null;
	if (!isCount(players) || !isCount(games)) return null;

	return { network: { lobby, players, games } };
}

function isObject(value: unknown): value is Record<string, unknown> {
	return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function isCount(value: unknown): value is number {
	return typeof value === 'number' && Number.isInteger(value) && value >= 0;
}

/** `1 player`, `3 players`. */
export function count(n: number, one: string, many: string): string {
	return `${n} ${n === 1 ? one : many}`;
}
