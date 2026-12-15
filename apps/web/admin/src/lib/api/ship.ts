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
	author: string;
	pushed_at: number;
	/** How many commits of main the VPS does not run. */
	ahead_of_vps: number;
	compare_url: string;
}

export interface CheckJob {
	name: string;
	state: JobState;
	url: string;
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
	started_at: number;
	updated_at: number;
	verdicts: { ok: RunState; deploy_ok: RunState };
	parts: CheckPart[];
}

export interface ShipNightly extends Stale {
	version: string;
	sha: string;
	built_at: number;
	url: string;
	/** The nightly workflow running now, if one is. */
	run: { state: RunState; url: string } | null;
}

export type ChannelName = 'stable' | 'nightly' | (string & {});

export interface ShipForge extends Stale {
	url: string;
	reachable: boolean;
	channels: { name: ChannelName; version: string; published_at: number }[];
	releases: number;
	blobs: number;
	bytes: number;
}

export type AutoupdateVerdict = 'deployed' | 'ci-red' | 'waiting' | (string & {});

export interface ShipVps extends Stale {
	commit: string;
	protocol: number;
	up_since: number;
	autoupdate: {
		paused: boolean;
		last: { at: number; verdict: AutoupdateVerdict; sha: string; reason: string } | null;
	};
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
	pushed_at: number;
	check: JobState;
	nightly: boolean;
	forge: boolean;
	vps: 'deployed' | 'rolled_back' | null;
}

export type NeedKind = 'blocked' | 'first_time' | 'dependabot' | 'paused' | 'disk' | (string & {});

export interface Need {
	kind: NeedKind;
	text: string;
	/** A page of this admin (`/ship/forge`) or a page elsewhere (`https://…`). */
	href: string;
}

export interface ShipPage {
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
