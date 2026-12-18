// The Reach page's calls (admins only): where players come from, and whether they stay.
// GET /v1/admin/reach/summary?days=30|90 gives the eight figures of the week, the days, the
// funnel and the state of each source; GET /v1/admin/reach/details the lists (referrers, pages,
// downloads, versions played, return by week of sign-up, stars, Discord by invite).
//
// The hub keeps counts per day only, for good: never an address, a cookie, a device or a browser.
// A figure the hub does not have is `null`, with its source's state: the page shows why
// (`blocked`, `not_collected`), never a number of its own.

import { request } from './client.ts';

export type ReachState = 'ok' | 'blocked' | 'not_collected';

export type KpiId =
	| 'site_visitors'
	| 'github_visitors'
	| 'downloads'
	| 'new_accounts'
	| 'played_30d'
	| 'return_d7'
	| 'stars'
	| 'discord_members';

export interface Kpi {
	id: KpiId;
	/** `return_d7` is a percent, one decimal; the others are counts. */
	value: number | null;
	/** The same figure over the week before. */
	previous: number | null;
	status: ReachState | string;
	reason?: string | null;
	/** The row of `sources` it comes from. */
	source?: string;
	/** The source began within the window: the figure covers part of it. */
	partial?: boolean;
}

export interface ReachDay {
	/** YYYY-MM-DD, UTC. */
	day: string;
	site_visitors: number | null;
	github_visitors: number | null;
	downloads: number | null;
	new_accounts: number | null;
	players: number | null;
}

export type FunnelStep = 'site' | 'github' | 'download' | 'first_launch' | 'account' | 'd1' | 'd7';

export interface FunnelRow {
	step: FunnelStep;
	value: number | null;
	status?: string;
}

export type SourceId =
	| 'github'
	| 'github_traffic'
	| 'discord'
	| 'cloudflare'
	| 'forge'
	| 'launcher'
	| 'hub'
	| 'signins';

export interface SourceState {
	source: SourceId | string;
	/** `ok`, `blocked`, `error`, or `not_collected` before its first run. */
	status: string;
	reason?: string | null;
	/** RFC 3339. */
	last_run?: string | null;
	last_ok?: string | null;
	/** YYYY-MM-DD: the oldest day the hub keeps of it. */
	kept_since?: string | null;
	/** `forever`, or `400 days`. */
	keeps?: string | null;
}

export interface ReachSummary {
	days?: number;
	week: { from: string; to: string; kpis: Kpi[] };
	daily: ReachDay[];
	funnel: FunnelRow[];
	sources: SourceState[];
}

export interface Referrer {
	referrer: string;
	views: number;
	uniques: number | null;
}

export interface PathRow {
	path: string;
	views: number;
	uniques: number | null;
}

export interface CountryRow {
	/** ISO code. */
	country: string;
	requests: number;
}

export interface KeyValue {
	key: string;
	value: number;
}

export interface GithubReleaseFile {
	/** `<tag>/<file>`. */
	key: string;
	total: number;
	day: string;
}

export interface LaunchRow {
	kind: 'first' | 'update' | string;
	platform: string;
	version: string;
	value: number;
}

export interface ProtocolRow {
	/** null: games too old to tell. */
	protocol: number | null;
	/** Accounts that played it over 30 days. */
	accounts: number;
	last_seen_at?: number | null;
}

/** A week of sign-up (its Monday): the accounts made then, and in percent those seen again 1, 7
 * and 30 days or more after their day; null while not every account of it reached the step. */
export interface RetentionRow {
	week: string;
	accounts: number;
	d1: number | null;
	d7: number | null;
	d30: number | null;
}

export interface StarsDay {
	day: string;
	/** Stars in all at the end of the day. */
	total: number;
}

export interface DiscordDay {
	day: string;
	members: number;
	online: number | null;
}

export interface DiscordInvite {
	code: string;
	uses: number;
	day?: string;
}

export interface ReachDetails {
	days?: number;
	/** The day GitHub's traffic was last read; null when never. */
	traffic_day?: string | null;
	referrers?: Referrer[];
	paths?: PathRow[];
	countries?: CountryRow[];
	downloads_by?: { platform?: KeyValue[]; version?: KeyValue[]; channel?: KeyValue[] };
	github_releases?: GithubReleaseFile[];
	launches?: LaunchRow[];
	protocols?: ProtocolRow[];
	retention?: RetentionRow[];
	stars?: StarsDay[];
	discord?: DiscordDay[];
	discord_invites?: DiscordInvite[];
	sources?: SourceState[];
}

export type ReachRange = 30 | 90;

export const reachApi = {
	// the days in the path itself, so that the fixtures of `vite dev` see them too
	summary: (days: ReachRange) => request<ReachSummary>('GET', `/reach/summary?days=${days}`),
	details: (days: ReachRange) => request<ReachDetails>('GET', `/reach/details?days=${days}`)
};
