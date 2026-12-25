// The account pages of the hub (`apps/hub/src/account_web.rs`), called from rustcraft.dev/account/ with the
// hub's cookie: `credentials: 'include'`, and the header the hub asks of every change.

import { tagOf } from '@rustcraft/ui/i18n/index.ts';
import { lang, t, tn } from '@rustcraft/ui/i18n/page.ts';
import { faceChanged } from '@rustcraft/ui/face.ts';

export const HUB = 'https://hub.rustcraft.dev';

const HEADER = { 'x-rustcraft-account': '1' };

/**
 * A build of review only (`vite build --mode demo`): the page answers itself with made-up data
 * (`demo.ts`) instead of calling the hub, to look at it filled without an account. Any other build
 * leaves the demo out.
 */
const DEMO = import.meta.env.MODE === 'demo';

export interface CloudWorld {
	id: string;
	name: string;
	size: number;
	revision: number;
	game_version?: string | null;
	device?: string | null;
	uploaded_at: number;
	backup?: { size: number; revision: number; uploaded_at: number } | null;
}

export interface CloudList {
	worlds: CloudWorld[];
	can_upload: boolean;
	limits: {
		max_world_bytes: number;
		max_worlds: number;
		max_total_bytes: number;
		used_bytes: number;
	};
}

export interface AccountPage {
	id: string;
	username: string;
	created_at: number;
	roles: string[];
	staff: boolean;
	admin_url: string | null;
	skin: string | null;
	coins: number;
	played: number;
	wins: number;
	cloud: CloudList;
	/** Whether the games logged in to this account send their telemetry, unless refused in one. */
	telemetry: boolean;
	/** Whether they send their Claude reports, unless refused in one. */
	claude_reports: boolean;
}

/** Another account, by its id and its name. */
export interface Player {
	account: string;
	name: string;
}

/** Where a friend is, as the hub tells it (`crates/protocol/src/friends.rs`, `Presence`). */
export type Presence =
	| { state: 'offline'; seen_secs?: number }
	| { state: 'menus' }
	| { state: 'solo' }
	| { state: 'lobby' }
	| { state: 'game'; game: string; phase?: string }
	| { state: 'realm'; name?: string }
	| { state: 'hosting'; guests: number; max: number }
	| { state: 'guest'; host: string }
	| { state: 'elsewhere' };

export interface Friend {
	account: string;
	name: string;
	presence: Presence;
	joinable: boolean;
	level?: number;
	friends_for_secs: number;
}

export interface FriendRequest {
	player: Player;
	sent_secs: number;
}

export interface FriendSettings {
	accept_requests: boolean;
	appear_offline: boolean;
}

/** `GET /v1/account/friends`: what the game's friends panel shows. */
export interface FriendsView {
	friends: Friend[];
	incoming: FriendRequest[];
	outgoing: FriendRequest[];
	blocked: Player[];
	settings: FriendSettings;
}

/** What the hub said, as an error: its message, or why it could not be asked. */
export class HubError extends Error {
	constructor(
		message: string,
		readonly status: number
	) {
		super(message);
	}
}

/** The text of a failed call to the hub. */
export function messageOf(error: unknown): string {
	return error instanceof HubError ? error.message : String(error);
}

/** The hub's answer, or the demo's in a build of review. */
async function send(method: string, path: string, body?: unknown): Promise<Response> {
	if (DEMO) return (await import('./demo.ts')).answer(method, path, body);
	try {
		return await fetch(`${HUB}${path}`, {
			method,
			credentials: 'include',
			headers: body === undefined ? HEADER : { ...HEADER, 'Content-Type': 'application/json' },
			body: body === undefined ? undefined : JSON.stringify(body)
		});
	} catch {
		throw new HubError(t('account.error.unreachable'), 0);
	}
}

async function call(method: string, path: string, body?: unknown): Promise<Response> {
	const response = await send(method, path, body);
	if (!response.ok) {
		let message = t('account.error.answered', { status: response.status });
		try {
			const error = await response.json();
			if (typeof error.message === 'string') message = error.message;
		} catch {
			// a proxy's page
		}
		throw new HubError(message, response.status);
	}
	return response;
}

/** The account of the cookie, or `null` when logged out. */
export async function fetchAccount(): Promise<AccountPage | null> {
	try {
		return await (await call('GET', '/v1/account/me')).json();
	} catch (error) {
		if (error instanceof HubError && error.status === 401) return null;
		throw error;
	}
}

export async function logIn(username: string, password: string): Promise<void> {
	await call('POST', '/v1/account/session', { username, password });
	faceChanged();
}

/**
 * Makes an account, by the rules and limits of the game's sign-up, and logs it in. Returns the
 * recovery code, shown once.
 */
export async function signUp(username: string, password: string): Promise<string> {
	const created = await (await call('POST', '/v1/account/signup', { username, password })).json();
	faceChanged();
	return created.recovery_code;
}

/** Ends the session on the hub and clears its cookie. */
export async function logOut(): Promise<void> {
	await call('DELETE', '/v1/account/session');
	faceChanged();
}

/**
 * Opens the web admin logged in, for the staff: the hub gives a ticket good once and for a minute
 * (`apps/hub/src/admin_web/ticket.rs`), which a form posts to the admin's host. The ticket travels in
 * the body of the POST, never in an address. When the hub gives none, the admin's login page.
 */
export async function openAdmin(fallback: string): Promise<void> {
	let ticket: { ticket: string; url: string };
	try {
		ticket = await (await call('POST', '/v1/account/admin-ticket')).json();
	} catch {
		window.location.assign(fallback);
		return;
	}
	const form = document.createElement('form');
	form.method = 'POST';
	form.action = ticket.url;
	form.hidden = true;
	const field = document.createElement('input');
	field.type = 'hidden';
	field.name = 'ticket';
	field.value = ticket.ticket;
	form.append(field);
	document.body.append(form);
	form.submit();
}

export async function deleteWorld(id: string): Promise<void> {
	await call('DELETE', `/v1/account/worlds/${encodeURIComponent(id)}`);
}

export async function fetchFriends(): Promise<FriendsView> {
	return (await call('GET', '/v1/account/friends')).json();
}

/** Asks the player of this name (any case) to be friends; their name as the hub writes it. */
export async function sendFriendRequest(
	name: string
): Promise<{ outcome: 'sent' | 'friends'; player: Player }> {
	return (await call('POST', '/v1/account/friends/requests', { name })).json();
}

export async function acceptFriend(account: string): Promise<void> {
	await call('POST', `/v1/account/friends/requests/${encodeURIComponent(account)}/accept`);
}

/** Declines the request of the account, or cancels the one sent to it. */
export async function dropFriendRequest(account: string): Promise<void> {
	await call('DELETE', `/v1/account/friends/requests/${encodeURIComponent(account)}`);
}

export async function removeFriend(account: string): Promise<void> {
	await call('DELETE', `/v1/account/friends/${encodeURIComponent(account)}`);
}

export async function blockPlayer(account: string): Promise<void> {
	await call('PUT', `/v1/account/friends/blocks/${encodeURIComponent(account)}`);
}

export async function unblockPlayer(account: string): Promise<void> {
	await call('DELETE', `/v1/account/friends/blocks/${encodeURIComponent(account)}`);
}

export async function saveFriendSettings(settings: FriendSettings): Promise<void> {
	await call('PUT', '/v1/account/friends/settings', settings);
}

/** Turns telemetry on or off for every game logged in to this account. */
export async function saveTelemetry(on: boolean): Promise<void> {
	await call('PUT', '/v1/account/telemetry', { on });
}

/** Turns the Claude reports on or off for every game logged in to this account. */
export async function saveClaudeReports(on: boolean): Promise<void> {
	await call('PUT', '/v1/account/claude-reports', { on });
}

/** Saves the archive of a world as a file of the browser's downloads. */
export async function downloadWorld(world: CloudWorld): Promise<void> {
	const response = await call('GET', `/v1/account/worlds/${encodeURIComponent(world.id)}/archive`);
	const url = URL.createObjectURL(await response.blob());
	const link = document.createElement('a');
	link.href = url;
	link.download = `${world.name}.rcw`;
	link.click();
	setTimeout(() => URL.revokeObjectURL(url), 10_000);
}

/** A size as a file manager says it. */
export function formatSize(bytes: number): string {
	if (bytes < 1024 * 1024) return `${Math.max(1, Math.ceil(bytes / 1024))} kb`;
	if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} mb`;
	return `${(bytes / (1024 * 1024 * 1024)).toFixed(1)} gb`;
}

/** A day of Unix seconds, as the reader's locale writes it. */
export function formatDay(seconds: number): string {
	return new Date(seconds * 1000).toLocaleDateString(tagOf(lang()), { dateStyle: 'medium' });
}

/** A date of Unix seconds, as the reader's locale writes it. */
export function formatDate(seconds: number): string {
	return new Date(seconds * 1000).toLocaleString(tagOf(lang()), {
		dateStyle: 'medium',
		timeStyle: 'short'
	});
}

/** How long ago, as the game says it (`friends.ago.*`). */
export function ago(secs: number): string {
	if (secs < 60) return t('account.ago.now');
	if (secs < 3600) return t('account.ago.min', { n: Math.floor(secs / 60) });
	if (secs < 86400) return t('account.ago.h', { n: Math.floor(secs / 3600) });
	return t('account.ago.d', { n: Math.floor(secs / 86400) });
}

// The names of the official network's games (`<game>.name` in assets/lang/en.ron).
const GAMES: Record<string, string> = {
	arena: 'The Cage',
	bedwars: 'Bed Wars',
	bombercraft: 'Bombercraft',
	chambers: 'The Chambers',
	course: 'The Maze',
	descent: 'The Descent',
	floor: 'Collapse',
	orb: 'The Orb',
	overload: 'Overload',
	pass: 'The Pass',
	pit: 'The Pit',
	redline: 'The Red Line',
	replica: 'Replica',
	skyblock: 'Skyblock',
	skyway: 'The Skyway',
	vertigo: 'Vertigo',
	wall: 'The Wall',
	weightless: 'The Room Without Up'
};

/** A game of the network by its name, else its id with a capital, as the game falls back. */
function gameName(game: string): string {
	return GAMES[game] ?? game.charAt(0).toUpperCase() + game.slice(1);
}

/** Where a friend is, in the words of the game's friends panel (`friends.presence.*`). */
export function presenceLine(presence: Presence): string {
	switch (presence.state) {
		case 'offline':
			return presence.seen_secs === undefined
				? t('account.presence.offline')
				: t('account.presence.seen', { ago: ago(presence.seen_secs) });
		case 'menus':
			return t('account.presence.menus');
		case 'solo':
			return t('account.presence.solo');
		case 'lobby':
			return t('account.presence.lobby');
		case 'game': {
			const playing = t('account.presence.game', { game: gameName(presence.game) });
			return presence.phase ? `${playing} · ${presence.phase.replace(/_/g, ' ')}` : playing;
		}
		case 'realm':
			return presence.name
				? t('account.presence.realm_named', { name: presence.name })
				: t('account.presence.realm');
		case 'hosting':
			return t('account.presence.hosting', { guests: presence.guests, max: presence.max });
		case 'guest':
			return presence.host
				? t('account.presence.guest_of', { host: presence.host })
				: t('account.presence.guest');
		case 'elsewhere':
			return t('account.presence.elsewhere');
	}
}

/** The dot of a friend, as the game's: online, busy in a game it cannot be joined in, offline. */
export function dotOf(friend: Friend): 'online' | 'busy' | 'offline' {
	if (friend.presence.state === 'offline') return 'offline';
	if (friend.presence.state === 'game' && !friend.joinable) return 'busy';
	return 'online';
}

/** How long two players have been friends. */
export function friendsFor(secs: number): string {
	const days = Math.floor(secs / 86400);
	if (days < 1) return t('account.friends_for.today');
	return tn('account.friends_for.days', days);
}
