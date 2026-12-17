// The hub's admin API, under /v1/admin on the same origin. The session is an HttpOnly cookie
// the page never sees: every request goes with credentials 'same-origin' and the header the
// hub asks for, and nothing is ever stored by the page.
//
// One module per zone of the admin sits next to this one (`session.ts`, `pulse.ts`, `players.ts`,
// `realms.ts`, `moderation.ts`, `log.ts`, `official.ts`, `machine.ts`…), each with its types and
// an object of calls; `index.ts` gathers the common ones as `api`.

import { goto } from '$app/navigation';
import { resolve } from '$app/paths';
import { page } from '$app/state';
import { ask } from '../confirm.ts';
import { temporary } from '../temporary.svelte.ts';

/** What is wrong with a field: `games[2].max_players`, or `` for the whole. */
export interface Problem {
	field: string;
	message: string;
}

/** An error the hub answered with, or a failed request. */
export class ApiError extends Error {
	constructor(
		readonly status: number,
		readonly code: string,
		message: string,
		/** Seconds to wait, from Retry-After on a 429. */
		readonly retryAfter: number | null = null,
		/** What is wrong with each field of a refused configuration. */
		readonly problems: Problem[] = []
	) {
		super(message);
	}
}

const REQUEST_TIMEOUT_MS = 30_000;

/** A request that got no answer: timed out, or the hub could not be reached. */
function failed(error: unknown): ApiError {
	if (error instanceof DOMException && (error.name === 'TimeoutError' || error.name === 'AbortError'))
		return new ApiError(0, 'timeout', 'The hub did not answer within 30 seconds. Try again.');
	return new ApiError(0, 'network', 'The hub cannot be reached. Check your connection.');
}

export type Query = Record<string, string | number | null | undefined>;

export async function request<T>(
	method: string,
	path: string,
	body?: unknown,
	query?: Query
): Promise<T> {
	let url = `/v1/admin${path}`;
	if (query) {
		const params = new URLSearchParams();
		for (const [key, value] of Object.entries(query)) {
			if (value !== null && value !== undefined && value !== '') params.set(key, String(value));
		}
		const search = params.toString();
		if (search) url += `?${search}`;
	}
	const headers: Record<string, string> = { 'x-rustcraft-admin': '1', Accept: 'application/json' };
	if (body !== undefined) headers['Content-Type'] = 'application/json';

	// In `vite dev` there is no hub behind the page: a request it fails answers with the data of
	// fixtures.ts, written after the contract of the rework. Never in a build (the import goes
	// with the dead branch), nor with VITE_ADMIN_HUB, a hub the dev server sends the API to.
	if (import.meta.env.DEV && !import.meta.env.VITE_ADMIN_HUB) {
		const { devAnswer } = await import('./fixtures.ts');
		try {
			return await send<T>(url, method, headers, body);
		} catch (error) {
			// a hub that answered (a refusal, a bad request) is believed; a dev server is not
			const answered = error instanceof ApiError && error.status !== 0 && error.status !== 404 && error.status < 500;
			const fake = answered ? undefined : devAnswer(method, url.slice('/v1/admin'.length), body);
			if (fake === undefined) throw error;
			return (await fake) as T;
		}
	}
	return send<T>(url, method, headers, body);
}

async function send<T>(
	url: string,
	method: string,
	headers: Record<string, string>,
	body: unknown
): Promise<T> {
	// Every request ends, answered or not: a pending action (a reset holds navigation) must not
	// wait forever on a hub that hangs.
	const signal = AbortSignal.timeout(REQUEST_TIMEOUT_MS);
	let response: Response;
	try {
		response = await fetch(url, {
			method,
			credentials: 'same-origin',
			cache: 'no-store',
			headers,
			body: body === undefined ? undefined : JSON.stringify(body),
			signal
		});
	} catch (error) {
		throw failed(error);
	}

	if (response.ok) {
		if (response.status === 204) return undefined as T;
		let text: string;
		try {
			text = await response.text();
		} catch (error) {
			throw failed(error);
		}
		return (text ? JSON.parse(text) : undefined) as T;
	}

	let code = 'internal';
	let message = `The hub answered ${response.status}.`;
	let problems: Problem[] = [];
	try {
		const error = (await response.json()) as { error?: string; message?: string; problems?: Problem[] };
		if (error.error) code = error.error;
		if (error.message) message = error.message;
		if (Array.isArray(error.problems)) problems = error.problems;
	} catch {
		// Not the hub's JSON: keep the status.
	}
	const retry = Number(response.headers.get('Retry-After'));
	const failure = new ApiError(
		response.status,
		code,
		message,
		Number.isFinite(retry) && retry > 0 ? retry : null,
		problems
	);
	if (response.status === 401 && code === 'unauthorized') toLogin();
	throw failure;
}

/** Back to the login page, which comes back here after. The session is gone, so nothing of it
 * stays: no pending reset holds the way, no question stays open, no temporary password is left. */
export function toLogin() {
	temporary.resetting = false;
	temporary.value = null;
	ask.controller.close();
	const login = resolve('/login');
	if (page.url.pathname === login) return;
	const back = page.url.pathname + page.url.search;
	goto(`${login}?next=${encodeURIComponent(back)}`, { replace: true });
}

/** The message to show for a failed call. */
export function messageOf(error: unknown): string {
	if (error instanceof ApiError) return error.message;
	if (error instanceof Error) return error.message;
	return 'Something went wrong.';
}
