// Machine › Services (GET /v1/admin/machine/services, admins only): the systemd timers of the
// VPS, the sites built on it, and the last actions asked from this admin. hub-samples.ts,
// written by a test of the hub, holds these types to what it answers. The gauges, the containers
// and the backups are those of GET /v1/admin/machine (machine.ts).

import { request } from './client.ts';
import type { Action } from './requests.ts';

export type TimerId =
	| 'autoupdate'
	| 'backup'
	| 'forge-gc'
	| 'web-update'
	| 'site-update'
	| 'codebase'
	| 'docker-firewall'
	| (string & {});

export type TimerState = 'active' | 'paused' | 'failed' | 'inactive' | 'missing';

export interface Timer {
	id: TimerId;
	unit: string;
	/** What it does, in a few words. */
	what: string;
	state: TimerState;
	last_at: number | null;
	last_result: 'success' | 'failure' | null;
	last_line: string | null;
	next_at: number | null;
}

export type SiteId = 'site' | 'account' | 'status' | 'wiki' | 'play' | (string & {});

export interface BuiltSite {
	id: SiteId;
	url: string;
	built_at: number | null;
	commit: string | null;
	/** The HTTP status it answered the probe's last check; null without the probe. */
	status: number | null;
}

export interface ServicesPage {
	timers: Timer[];
	sites: BuiltSite[];
	/** The last 20, the latest first. */
	actions: Action[];
	/** When the machine wrote what the timers and sites show; null before its first snapshot. */
	snapshot_at: number | null;
	/** The snapshot is old: the timer that writes it stopped. */
	stale?: boolean;
	/** Whether the hub has a token for the actions GitHub runs: without it they answer 503. */
	github_actions: boolean;
}

export const servicesApi = {
	services: () => request<ServicesPage>('GET', '/machine/services')
};
