// The Machine page's own calls (GET /v1/admin/machine/*): what the machine's probe tells
// (health, containers and their logs, volumes, backups, sites), the worlds the containers run,
// the slots, and what the machine sent today. The probe is optional: without it,
// `probe.installed` is false. Deploying and rolling back are on the Releases page
// (`releases.ts`).

import { request } from './client.ts';

export interface WorkflowRun {
	name: string;
	state: 'success' | 'failure' | 'running' | 'other';
	sha: string;
	url: string;
	created_at: string | null;
}

export interface HostInfo {
	hostname: string;
	uptime_seconds: number;
	load: [number, number, number];
	cpus: number;
	memory: { total: number; available: number; swap_total: number; swap_free: number } | null;
	disk: { path: string; total: number; available: number } | null;
}

export interface Container {
	name: string;
	kind: 'hub' | 'realm';
	state: string;
	/** Docker's words: `Up 2 days (healthy)`. */
	status: string;
	image: string;
	created: number;
	memory: number | null;
}

export interface Site {
	url: string;
	ok: boolean;
	status: number | null;
	ms: number | null;
	error: string | null;
	checked_at: number;
}

export interface Backup {
	name: string;
	kind: 'daily' | 'update' | 'other';
	size: number;
	modified: number;
}

export interface ProbeOverview {
	at: number;
	version: string;
	host: HostInfo;
	containers: Container[];
	docker_error: string | null;
	sites: Site[];
	backups: { dir: string; files: Backup[]; error: string | null };
}

export interface ProbeView<T> {
	installed: boolean;
	error: string | null;
	overview: T | null;
}

/** A world whose container may run: `rustcraft-realm-<id>`. */
export interface World {
	container: string;
	id: string;
	/** `hosted` (a realm), `lobby` or `game` (the official server). */
	kind: 'hosted' | 'lobby' | 'game';
	name: string;
	game: string | null;
}

export interface MachinePage {
	probe: ProbeView<ProbeOverview>;
	worlds: World[];
	/** How many worlds may run at once. */
	slots: { realms: number; official: number };
	/** Since midnight UTC, in bytes; null before the probe tells the network. */
	traffic: { since: number; sent: number | null; relayed: number | null; gateway: number | null };
}

export interface Volume {
	name: string;
	size: number | null;
}

export interface LogLine {
	at: string;
	stream: 'out' | 'err';
	text: string;
}

export interface Logs {
	container: string;
	scanned: number;
	lines: LogLine[];
}

export type LogLevel = '' | 'error' | 'warn' | 'info' | 'debug';

export const machineApi = {
	machine: () => request<MachinePage>('GET', '/machine'),
	volumes: () => request<ProbeView<{ at: number; volumes: Volume[] }>>('GET', '/machine/volumes'),
	logs: (container: string, query: { tail?: number; level?: LogLevel; q?: string }) =>
		request<Logs>('GET', `/machine/logs/${encodeURIComponent(container)}`, undefined, query)
};

/** The container of a world, or of an instance of the official server. */
export function realmContainer(id: string): string {
	return `rustcraft-realm-${id}`;
}

/** 1.4 GB, 512 MB… */
export function bytes(
	count: number | null | undefined,
	base = 1000,
	units = ['B', 'kB', 'MB', 'GB', 'TB']
): string {
	if (count === null || count === undefined) return '—';
	let value = count;
	let unit = 0;
	while (value >= base && unit < units.length - 1) {
		value /= base;
		unit++;
	}
	return `${value >= 10 || unit === 0 ? Math.round(value) : value.toFixed(1)} ${units[unit]}`;
}

/** 3 d 4 h, 5 h 12 min, 40 min. */
export function duration(seconds: number): string {
	const days = Math.floor(seconds / 86400);
	const hours = Math.floor((seconds % 86400) / 3600);
	const minutes = Math.floor((seconds % 3600) / 60);
	if (days > 0) return `${days} d ${hours} h`;
	if (hours > 0) return `${hours} h ${minutes} min`;
	return `${minutes} min`;
}
