// The hub of a build of review (`vite build --mode demo`, `account.ts`): made-up data, kept in
// memory, so that the page can be looked at filled without an account. `?out` opens it logged
// out, `?empty` with an account that has nothing yet. No other build includes this file.

import { resolve } from '$app/paths';
import type { AccountPage, FriendsView } from './account.ts';

const params = new URLSearchParams(window.location.search);
let loggedIn = !params.has('out');
const empty = params.has('empty');

const DAY = 86400;
const now = Math.floor(Date.now() / 1000);

const id = (n: number) => `00000000-0000-4000-8000-${String(n).padStart(12, '0')}`;

const account: AccountPage = {
	id: id(1),
	username: 'Steve',
	created_at: now - 94 * DAY,
	roles: empty ? [] : ['admin'],
	staff: !empty,
	admin_url: empty ? null : `${resolve('/')}?out`,
	skin: empty ? null : 'Ranger',
	coins: empty ? 0 : 1240,
	played: empty ? 0 : 87,
	wins: empty ? 0 : 23,
	friends: [],
	telemetry: !empty,
	claude_reports: false,
	cloud: {
		worlds: empty
			? []
			: [
					{
						id: id(101),
						name: 'Riverside',
						size: 18_400_000,
						revision: 14,
						game_version: '0.28',
						device: 'desktop',
						uploaded_at: now - 3600 * 5,
						backup: { size: 18_100_000, revision: 13, uploaded_at: now - DAY }
					},
					{
						id: id(102),
						name: 'Creative tests',
						size: 2_300_000,
						revision: 3,
						device: 'laptop',
						uploaded_at: now - 12 * DAY
					}
				],
		can_upload: true,
		limits: {
			max_world_bytes: 512 * 1024 * 1024,
			max_worlds: 10,
			max_total_bytes: 2 * 1024 * 1024 * 1024,
			used_bytes: empty ? 0 : 38_800_000
		}
	}
};

const friends: FriendsView = empty
	? {
			friends: [],
			incoming: [],
			outgoing: [],
			blocked: [],
			settings: { accept_requests: true, appear_offline: false }
		}
	: {
			friends: [
				{
					account: id(2),
					name: 'Casey',
					presence: { state: 'lobby' },
					joinable: true,
					level: 12,
					friends_for_secs: 40 * DAY
				},
				{
					account: id(3),
					name: 'Robin',
					presence: { state: 'game', game: 'bedwars', phase: 'playing' },
					joinable: false,
					level: 31,
					friends_for_secs: 60 * DAY
				},
				{
					account: id(4),
					name: 'Morgan',
					presence: { state: 'hosting', guests: 1, max: 4 },
					joinable: true,
					friends_for_secs: 3 * DAY
				},
				{
					account: id(5),
					name: 'Alex_the_builder',
					presence: { state: 'offline', seen_secs: 3 * 3600 },
					joinable: false,
					level: 4,
					friends_for_secs: 20 * DAY
				},
				{
					account: id(6),
					name: 'Sam',
					presence: { state: 'offline' },
					joinable: false,
					friends_for_secs: 8 * DAY
				}
			],
			incoming: [{ player: { account: id(7), name: 'Jordan' }, sent_secs: 600 }],
			outgoing: [{ player: { account: id(8), name: 'Taylor' }, sent_secs: 2 * DAY }],
			blocked: [{ account: id(9), name: 'Griefer42' }],
			settings: { accept_requests: true, appear_offline: false }
		};
account.friends = friends.friends.map((friend) => friend.name);

function json(value: unknown, status = 200): Response {
	return new Response(JSON.stringify(value), {
		status,
		headers: { 'Content-Type': 'application/json' }
	});
}

function refuse(status: number, message: string): Response {
	return json({ error: 'refused', message }, status);
}

function drop(of: string) {
	friends.incoming = friends.incoming.filter((r) => r.player.account !== of);
	friends.outgoing = friends.outgoing.filter((r) => r.player.account !== of);
}

let next = 50;

export async function answer(method: string, path: string, body?: unknown): Promise<Response> {
	// as long as a call to the hub takes
	await new Promise((resolve) => setTimeout(resolve, 120));
	const route = `${method} ${path}`;
	const tail = path.split('/').map(decodeURIComponent);
	const who = tail[tail.length - 1] === 'accept' ? tail[tail.length - 2] : tail[tail.length - 1];

	if (route === 'POST /v1/account/session' || route === 'POST /v1/account/signup') {
		loggedIn = true;
		return json({ username: account.username, recovery_code: 'K7QP-4M2X-9TRB-WC3H' });
	}
	if (!loggedIn) return refuse(401, 'Log in first.');
	if (route === 'GET /v1/account/me') return json(account);
	if (route === 'DELETE /v1/account/session') {
		loggedIn = false;
		return new Response(null, { status: 204 });
	}
	if (route === 'POST /v1/account/admin-ticket')
		return json({ ticket: 'demo', url: '/', expires_in: 60 });
	if (route === 'GET /v1/account/friends') return json(friends);
	if (route === 'PUT /v1/account/friends/settings') {
		friends.settings = body as FriendsView['settings'];
		return json(friends.settings);
	}
	if (route === 'PUT /v1/account/telemetry') {
		account.telemetry = (body as { on: boolean }).on;
		return new Response(null, { status: 204 });
	}
	if (route === 'PUT /v1/account/claude-reports') {
		account.claude_reports = (body as { on: boolean }).on;
		return new Response(null, { status: 204 });
	}
	if (route === 'POST /v1/account/friends/requests') {
		const name = (body as { name: string }).name.trim();
		if (name.toLowerCase() === account.username.toLowerCase())
			return refuse(400, 'You cannot be your own friend.');
		if (name.toLowerCase() === 'nobody') return refuse(404, `No player is called ${name}.`);
		const player = { account: id(next++), name };
		friends.outgoing.unshift({ player, sent_secs: 0 });
		return json({ outcome: 'sent', player });
	}
	if (method === 'POST' && path.endsWith('/accept')) {
		const request = friends.incoming.find((r) => r.player.account === who);
		drop(who);
		if (request)
			friends.friends.push({
				...request.player,
				presence: { state: 'menus' },
				joinable: true,
				friends_for_secs: 0
			});
		return new Response(null, { status: 204 });
	}
	if (method === 'DELETE' && path.startsWith('/v1/account/friends/requests/')) {
		drop(who);
		return new Response(null, { status: 204 });
	}
	if (path.startsWith('/v1/account/friends/blocks/')) {
		if (method === 'PUT') {
			const friend = friends.friends.find((f) => f.account === who);
			const request = [...friends.incoming, ...friends.outgoing].find(
				(r) => r.player.account === who
			);
			const name = friend?.name ?? request?.player.name ?? 'Someone';
			friends.friends = friends.friends.filter((f) => f.account !== who);
			drop(who);
			friends.blocked.push({ account: who, name });
		} else {
			friends.blocked = friends.blocked.filter((p) => p.account !== who);
		}
		return new Response(null, { status: 204 });
	}
	if (method === 'DELETE' && path.startsWith('/v1/account/friends/')) {
		friends.friends = friends.friends.filter((f) => f.account !== who);
		return new Response(null, { status: 204 });
	}
	if (method === 'DELETE' && path.startsWith('/v1/account/worlds/')) {
		account.cloud.worlds = account.cloud.worlds.filter((w) => w.id !== who);
		return new Response(null, { status: 204 });
	}
	return refuse(404, 'There is no such endpoint.');
}
