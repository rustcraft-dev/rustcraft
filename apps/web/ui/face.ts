// The player signed in on rustcraft.dev, for the head in the header of every site: their name and
// their skin, read from the hub with its cookie (`GET /v1/account/me`, `apps/hub/src/account_web.rs`).
// Kept a few minutes in the tab's session storage, so that the pages do not each ask the hub.

import { ACCOUNT } from './links.ts';

const HUB = 'https://hub.rustcraft.dev';
const KEY = 'rustcraft-face';
const KEEP_MS = 5 * 60_000;

// The skins of the game (`assets/graphics/skins`), copied to the account's `static/skins`; the first
// is the one of an account that chose none.
export const SKINS = [
	'Wanderer',
	'Miner',
	'Gardener',
	'Sailor',
	'Scholar',
	'Ranger',
	'Smith',
	'Baker',
	'Guard',
	'Courier',
	'Healer',
	'Fisher'
];

/** The skin of `chosen`, a name the hub gives: the first one when it is none of the game's. */
export function skinOf(chosen: string | null | undefined): string {
	return chosen && SKINS.includes(chosen) ? chosen : SKINS[0];
}

export interface Face {
	name: string;
	/** The address of the skin's picture, 64 by 64. */
	skin: string;
}

type Kept = { at: number; face: Face | null };

function kept(): Kept | null {
	try {
		const raw = sessionStorage.getItem(KEY);
		const value = raw ? (JSON.parse(raw) as Kept) : null;
		return value && Date.now() - value.at < KEEP_MS ? value : null;
	} catch {
		return null;
	}
}

function keep(face: Face | null) {
	try {
		sessionStorage.setItem(KEY, JSON.stringify({ at: Date.now(), face }));
	} catch {
		// a private window: the next page asks again
	}
}

/** The event the header listens to, to read the face again. */
export const FACE_CHANGED = 'rustcraft-face-changed';

/** Forgets the face kept and has the header read it again: after the account page logs in or out. */
export function faceChanged() {
	try {
		sessionStorage.removeItem(KEY);
	} catch {
		// nothing kept
	}
	window.dispatchEvent(new Event(FACE_CHANGED));
}

/** The player signed in, or `null` when no one is, or the hub cannot be reached. */
export async function fetchFace(): Promise<Face | null> {
	const known = kept();
	if (known) return known.face;
	try {
		const response = await fetch(`${HUB}/v1/account/me`, { credentials: 'include' });
		if (response.status === 401) {
			keep(null);
			return null;
		}
		if (!response.ok) return null;
		const me: { username: string; skin: string | null } = await response.json();
		const skin = skinOf(me.skin);
		const face = { name: me.username, skin: `${ACCOUNT}/skins/${skin}.png` };
		keep(face);
		return face;
	} catch {
		return null;
	}
}
