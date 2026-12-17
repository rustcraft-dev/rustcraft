// Ship › Pipeline (GET /v1/admin/ship, admins only): the chain from a commit on main to what
// the players run, in six steps (main, Check, the nightly, the Forge, the VPS, the players), the
// last commits through it and what needs the admin. The shapes are those of the contract of the
// rework (rapports/2026-12-14-overhaul/admin-contrat.md, section 1).
//
// A block the hub could not read (GitHub silent, the Forge unreachable) is `null`, or keeps its
// last state with `stale: true`: the page shows either way.

import { request } from './client.ts';

/** The state of a run of GitHub Actions, or of one of its verdicts. */
export type RunState = 'running' | 'success' | 'failure' | 'cancelled' | null;
/** A part or a job of Check may also not be in the plan of the run. */
export type JobState = RunState | 'skipped';

/** What a block may carry when it is its last known state. */
export interface Stale {
	stale?: boolean;
}

export interface ShipMain extends Stale {
	sha: string;
	message: string;
	author: string | null;
	pushed_at: number | null;
	/** How many commits of main the VPS does not run; null when its commit is not one of main's
	 * or GitHub did not say. */
	ahead_of_vps: number | null;
	compare_url: string | null;
}

export interface CheckJob {
	name: string;
	state: JobState;
	url: string | null;
}

export interface CheckPart {
	id: string;
	label: string;
	state: JobState;
	jobs: CheckJob[];
}

export interface ShipCheck extends Stale {
	run_id: number;
	sha: string;
	url: string;
	state: RunState;
	started_at: number | null;
	updated_at: number | null;
	verdicts: { ok: RunState; deploy_ok: RunState };
	parts: CheckPart[];
}

export interface ShipNightly extends Stale {
	version: string;
	sha: string | null;
	built_at: number | null;
	url: string | null;
	/** The nightly workflow running now, if one is. */
	run: { state: RunState; url: string } | null;
}

export type ChannelName = 'stable' | 'nightly' | (string & {});

export interface ShipForge extends Stale {
	url: string;
	reachable: boolean;
	/** `version` is null in an empty channel. */
	channels: { name: ChannelName; version: string | null; published_at: number | null }[];
	releases: number;
	/** From the machine's snapshot of its services; null without it. */
	blobs: number | null;
	bytes: number | null;
}

export type AutoupdateVerdict = 'deployed' | 'ci-red' | 'waiting' | (string & {});

/** What the machine's auto-update follows (`tracking.json`): the stable channel on the official
 * server, `main` on a test server. */
export interface Tracking {
	track: 'stable' | 'main' | (string & {});
	/** The newest stable when it last looked (`0.30.0`); null for main. */
	version: string | null;
	commit: string | null;
	checked_at: number | null;
}

export interface ShipVps extends Stale {
	commit: string;
	protocol: number;
	up_since: number;
	/** Null when the hub has no update folder. */
	autoupdate: {
		paused: boolean;
		last: { at: number; verdict: AutoupdateVerdict; sha: string | null; reason: string } | null;
		/** Null before the auto-update told. */
		tracking: Tracking | null;
	} | null;
	/** A deployment or a rollback is under way. */
	busy: boolean;
}

export interface ShipPlayers extends Stale {
	online: number;
	sessions_today: number;
	players_today: number;
	protocols: { id: number; games: number }[];
	launchers: { version: string; count: number }[];
	crashes_since_deploy: number;
}

export interface ShipCommit {
	sha: string;
	message: string;
	pushed_at: number | null;
	check: JobState;
	nightly: boolean;
	forge: boolean;
	vps: 'deployed' | 'rolled_back' | null;
}

export type NeedKind = 'blocked' | 'first_time' | 'dependabot' | 'paused' | 'disk' | (string & {});

export interface Need {
	kind: NeedKind;
	text: string;
	/** A page of this admin (`/ship/releases`) or a page elsewhere (`https://…`). */
	href: string;
}

export interface ShipPage extends Stale {
	main: ShipMain | null;
	check: ShipCheck | null;
	nightly: ShipNightly | null;
	forge: ShipForge | null;
	vps: ShipVps | null;
	players: ShipPlayers | null;
	/** The last 10 commits of main, the latest first. */
	commits: ShipCommit[];
	needs_you: Need[];
}

export const shipApi = {
	ship: () => request<ShipPage>('GET', '/ship')
};
