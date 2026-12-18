// What the Reach page draws of the hub's answers (src/lib/api/reach.ts): the order and names of
// the figures, why a source gives nothing, and the sums of the lists. Never a number of its own.

import type { FunnelStep, Kpi, KpiId, ReachDay, SourceId, SourceState } from './api/reach.ts';

/** The eight figures of the week, in their order, and the source of each. */
export const KPI_ORDER: { id: KpiId; label: string; source: SourceId; percent?: boolean }[] = [
	{ id: 'site_visitors', label: 'Site visitors, 7 days', source: 'cloudflare' },
	{ id: 'github_visitors', label: 'GitHub visitors, 7 days', source: 'github_traffic' },
	{ id: 'downloads', label: 'Downloads, 7 days', source: 'forge' },
	{ id: 'new_accounts', label: 'New accounts, 7 days', source: 'hub' },
	{ id: 'played_30d', label: 'Played, 30 days', source: 'signins' },
	{ id: 'return_d7', label: 'Back after 7 days', source: 'signins', percent: true },
	{ id: 'stars', label: 'GitHub stars', source: 'github' },
	{ id: 'discord_members', label: 'Discord members', source: 'discord' }
];

export const FUNNEL_ORDER: { step: FunnelStep; label: string }[] = [
	{ step: 'site', label: 'Visit rustcraft.dev' },
	{ step: 'github', label: 'Visit the GitHub repository' },
	{ step: 'download', label: 'Download' },
	{ step: 'first_launch', label: 'Launch the launcher once' },
	{ step: 'account', label: 'Make an account' },
	{ step: 'd1', label: 'Back the next day' },
	{ step: 'd7', label: 'Back after 7 days' }
];

/** The sources, in the order of the table "Kept for good". */
export const SOURCE_LABEL: Record<SourceId, string> = {
	github: 'GitHub stars and releases',
	github_traffic: 'GitHub traffic',
	discord: 'Discord',
	cloudflare: 'Cloudflare (site visitors)',
	forge: 'Forge downloads (/get)',
	launcher: 'Launcher launches',
	hub: 'Accounts made',
	signins: 'Sign-ins, one per account and day'
};

/** A figure the hub sent, or what is shown in its place when it has none. */
export type Shown = { kind: 'value'; value: number; partial: boolean } | { kind: 'missing'; why: string };

/** Why a source gives nothing: its own reason, or the word of its state. */
export function why(status: string, reason?: string | null): string {
	const said = reason?.trim();
	if (status === 'blocked') return said ? `blocked: ${said}` : 'blocked';
	if (status === 'not_collected') return said ? `not collected yet: ${said}` : 'not collected yet';
	if (status === 'ok') return said || 'nothing yet';
	return said ? `${status}: ${said}` : status;
}

/** A KPI as the page shows it: its value when the hub has one, its reason when not. A KPI the hub
 * left out is not collected; one that is not `ok` shows no value even if the hub sent an old one. */
export function shownKpi(kpi: Kpi | undefined): Shown {
	if (!kpi) return { kind: 'missing', why: why('not_collected') };
	if (kpi.status !== 'ok' || kpi.value === null) return { kind: 'missing', why: why(kpi.status, kpi.reason) };
	return { kind: 'value', value: kpi.value, partial: kpi.partial === true };
}

/** The change from the week before: in percent rounded for a count, in points for a percent;
 * null when it cannot be told. */
export function change(value: number | null, previous: number | null, percent = false): number | null {
	if (value === null || previous === null) return null;
	if (percent) return Math.round((value - previous) * 10) / 10;
	if (previous === 0) return null;
	return Math.round((value / previous - 1) * 100);
}

/** The state of a source, `not_collected` when the hub does not list it. */
export function sourceOf(sources: SourceState[], id: SourceId): SourceState {
	return sources.find((source) => source.source === id) ?? { source: id, status: 'not_collected' };
}

/** Counts added up by one of their names, the largest first (equal ones by name). */
export function totalsBy<T>(rows: T[], key: (row: T) => string, value: (row: T) => number): { key: string; count: number }[] {
	const totals = new Map<string, number>();
	for (const row of rows) totals.set(key(row), (totals.get(key(row)) ?? 0) + value(row));
	return [...totals]
		.map(([name, count]) => ({ key: name, count }))
		.sort((a, b) => b.count - a.count || a.key.localeCompare(b.key));
}

/** The first day any of the series has a value: before it, the hub had not collected yet. */
export function firstCollected(days: ReachDay[], series: (keyof Omit<ReachDay, 'day'>)[]): string | null {
	for (const day of days) if (series.some((name) => day[name] !== null)) return day.day;
	return null;
}

/** A day YYYY-MM-DD as the unix seconds of its midnight UTC (the x of the charts). */
export function midnight(isoDay: string): number {
	return Date.parse(`${isoDay}T00:00:00Z`) / 1000;
}

/** A count as the admin writes it: `1,240`. */
export function count(value: number): string {
	return value.toLocaleString('en-US');
}

/** A percent of the hub (one decimal at most): `22.2 %`, `40 %`. */
export function percent(value: number): string {
	return `${Math.round(value * 10) / 10} %`;
}
