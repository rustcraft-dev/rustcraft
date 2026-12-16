// The actions of Ship and Machine (POST /v1/admin/requests, admins only): pause the auto-update,
// run a timer, rebuild the sites, run forge-gc, purge the cache, restart the realm agent, rerun
// Check; and those of Ship › Releases: start, cancel or rerun a release, withdraw or restore a
// version, start, pause or resume the nightly. The shapes are those of the contract of
// the rework (section 4). The hub answers 202 with the id of the action, whose state then comes
// by the live topic `actions` and in `actions` of GET /v1/admin/machine/services.
//
// What each kind asks (its word to type, who runs it) is in ../actions.ts.

import { request } from './client.ts';

export type ActionKind =
	| 'autoupdate.pause'
	| 'autoupdate.resume'
	| 'timer.run'
	| 'timer.pause'
	| 'timer.resume'
	| 'sites.rebuild'
	| 'forge.gc'
	| 'cache.purge'
	| 'container.restart'
	| 'check.rerun'
	| 'check.start'
	| 'nightly.start'
	| 'nightly.pause'
	| 'nightly.resume'
	| 'release.start'
	| 'release.cancel'
	| 'release.rerun'
	| 'forge.withdraw'
	| 'forge.restore';

/** What `release.start` takes besides its target, the version (`0.30`). */
export interface ReleaseParams {
	/** The Forge's version of the nightly it is made from: `0.30.0-nightly.20261216`. */
	nightly: string;
	/** The first lines of its page. */
	summary: string;
}

export interface ActionRequest {
	kind: ActionKind;
	target?: string;
	/** Only `release.start`'s. */
	params?: ReleaseParams;
	/** The word typed, for a destructive action: the hub answers 400 without it. */
	confirm?: string;
}

export type ActionState = 'queued' | 'running' | 'done' | 'failed';

export interface Action {
	id: string;
	kind: ActionKind | (string & {});
	target: string | null;
	/** What it took besides its target (`release.start`'s nightly and summary). */
	params?: Record<string, unknown> | null;
	state: ActionState;
	by: string;
	at: number;
	finished_at: number | null;
	/** The last line of its output. */
	line: string | null;
}

export const requestsApi = {
	/** 202 `{ id }`; 409 when an action of the same kind runs, 400 without the right word, 503
	 * when the hub has no token for GitHub. */
	send: (action: ActionRequest) => request<{ id: string }>('POST', '/requests', action)
};
