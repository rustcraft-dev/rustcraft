// The answers of a hub to the Reach page, for `vite dev` only (fixtures.ts, itself imported under
// `import.meta.env.DEV`). Made-up numbers in the shape of the contract, to draw the page: a hub
// that keeps GitHub's traffic since a day in the period, Cloudflare blocked, the Forge's counter
// new. `?fixture=null` draws a hub that has collected nothing yet.

import type { ReachDay, ReachDetails, ReachSummary, SourceState } from './reach.ts';

const DAY_MS = 86_400_000;
const iso = (ms: number) => new Date(ms).toISOString().slice(0, 10);
const today = () => Date.parse(`${new Date().toISOString().slice(0, 10)}T00:00:00Z`);
const daysBack = (n: number) => iso(today() - n * DAY_MS);

/** A steady wave, so that the page draws the same thing at each reload. */
const wave = (i: number, base: number, swing: number) => Math.max(0, Math.round(base + swing * Math.sin(i / 2.3) + (i % 7 === 5 ? swing : 0)));

function sources(empty: boolean): SourceState[] {
	const ran = new Date(today() + 3 * 3600_000).toISOString();
	const blocked = (source: string, reason: string): SourceState => ({ source, status: 'blocked', reason, last_run: empty ? null : ran, last_ok: null, kept_since: null, keeps: 'forever' });
	if (empty)
		return [
			{ source: 'github', status: 'not_collected', last_run: null, last_ok: null, kept_since: null, keeps: 'forever' },
			blocked('github_traffic', 'the token lacks Administration read'),
			blocked('discord', 'no token (--discord-token-file)'),
			blocked('cloudflare', 'no token (--cloudflare-token-file)'),
			{ source: 'forge', status: 'not_collected', last_run: null, last_ok: null, kept_since: null, keeps: 'forever' },
			{ source: 'launcher', status: 'not_collected', last_run: null, last_ok: null, kept_since: null, keeps: 'forever' },
			{ source: 'hub', status: 'not_collected', last_run: null, last_ok: null, kept_since: null, keeps: 'forever' },
			{ source: 'signins', status: 'not_collected', last_run: null, last_ok: null, kept_since: null, keeps: '400 days' }
		];
	const ok = (source: string, since: string, keeps = 'forever'): SourceState => ({ source, status: 'ok', last_run: ran, last_ok: ran, kept_since: since, keeps });
	return [
		ok('github', '2024-09-18'),
		ok('github_traffic', daysBack(16)),
		ok('discord', daysBack(2)),
		blocked('cloudflare', 'the token lacks Zone Analytics Read'),
		ok('forge', daysBack(1)),
		ok('launcher', daysBack(1)),
		ok('hub', '2024-11-02'),
		ok('signins', daysBack(5), '400 days')
	];
}

export function reachSummary(path: string, variant: string): ReachSummary {
	const days = new URLSearchParams(path.split('?')[1] ?? '').get('days') === '90' ? 90 : 30;
	const empty = variant === 'null';
	const daily: ReachDay[] = Array.from({ length: days }, (_, k) => {
		const i = days - 1 - k;
		return {
			day: daysBack(i),
			site_visitors: null,
			github_visitors: empty || i > 15 ? null : wave(k, 34, 10),
			downloads: empty || i > 1 ? null : wave(k, 9, 4),
			new_accounts: empty ? 0 : wave(k, 2, 2),
			players: empty || i > 5 ? null : wave(k, 6, 3)
		};
	});
	const kpi = (id: ReachSummary['week']['kpis'][number]['id'], value: number, previous: number | null, partial = false) =>
		empty ? { id, value: null, previous: null, status: 'not_collected' } : { id, value, previous, status: 'ok', partial };
	return {
		week: {
			from: daysBack(7),
			to: daysBack(1),
			kpis: [
				{ id: 'site_visitors', value: null, previous: null, status: 'blocked', reason: 'the token lacks Zone Analytics Read', source: 'cloudflare' },
				kpi('github_visitors', 248, 214),
				kpi('downloads', 17, null, true),
				kpi('new_accounts', 12, 21),
				kpi('played_30d', 29, 24, true),
				{ id: 'return_d7', value: null, previous: null, status: 'not_collected' },
				kpi('stars', 219, 207),
				kpi('discord_members', 8, null)
			]
		},
		daily,
		funnel: [
			{ step: 'site', value: null, status: 'blocked' },
			{ step: 'github', value: empty ? null : 248 },
			{ step: 'download', value: empty ? null : 17 },
			{ step: 'first_launch', value: empty ? null : 9 },
			{ step: 'account', value: empty ? null : 12 },
			{ step: 'd1', value: empty ? null : 5 },
			{ step: 'd7', value: null }
		],
		sources: sources(empty)
	};
}

export function reachDetails(variant: string): ReachDetails {
	if (variant === 'null')
		return { days: 30, traffic_day: null, referrers: [], paths: [], countries: [], downloads_by: { platform: [], version: [], channel: [] }, github_releases: [], launches: [], protocols: [], retention: [], stars: [], discord: [], discord_invites: [], sources: sources(true) };
	// 219 stars today, one every few days before
	const stars = Array.from({ length: 460 }, (_, k) => ({ day: daysBack(459 - k), total: 219 - Math.floor((459 - k) / 5) }));
	return {
		days: 30,
		traffic_day: daysBack(0),
		referrers: [
			{ referrer: 'Google', views: 192, uniques: 150 },
			{ referrer: 'github.com', views: 53, uniques: 34 },
			{ referrer: 'search.brave.com', views: 52, uniques: 41 },
			{ referrer: 'Bing', views: 24, uniques: 22 },
			{ referrer: 'rustcraft.dev', views: 23, uniques: 18 }
		],
		paths: [
			{ path: '/rustcraft-dev/rustcraft', views: 310, uniques: 190 },
			{ path: '/rustcraft-dev/rustcraft/releases', views: 64, uniques: 40 },
			{ path: '/rustcraft-dev/rustcraft/blob/main/README.md', views: 22, uniques: 19 }
		],
		countries: [],
		downloads_by: {
			platform: [
				{ key: 'windows-x86_64', value: 8 },
				{ key: 'linux-x86_64', value: 6 },
				{ key: 'macos-aarch64', value: 2 },
				{ key: 'launcher-linux-x86_64-appimage', value: 1 }
			],
			version: [
				{ key: '0.29', value: 15 },
				{ key: '0.30-nightly.20261217', value: 2 }
			],
			channel: [
				{ key: 'stable', value: 15 },
				{ key: 'nightly', value: 2 }
			]
		},
		github_releases: [
			{ key: 'v0.8/rustcraft-windows.zip', total: 613, day: daysBack(0) },
			{ key: 'v0.8/rustcraft-linux.tar.gz', total: 468, day: daysBack(0) },
			{ key: 'v0.28/rustcraft-windows-x86_64.zip', total: 35, day: daysBack(0) }
		],
		launches: [
			{ kind: 'first', platform: 'windows-x86_64', version: '0.9', value: 5 },
			{ kind: 'first', platform: 'linux-x86_64', version: '0.9', value: 3 },
			{ kind: 'update', platform: 'linux-x86_64', version: '0.9', value: 4 }
		],
		protocols: [
			{ protocol: 245, accounts: 1, last_seen_at: null },
			{ protocol: 213, accounts: 5, last_seen_at: null },
			{ protocol: 198, accounts: 3, last_seen_at: null },
			{ protocol: 191, accounts: 13, last_seen_at: null },
			{ protocol: null, accounts: 3, last_seen_at: null }
		],
		retention: [
			{ week: daysBack(3), accounts: 12, d1: 41.7, d7: null, d30: null },
			{ week: daysBack(10), accounts: 7, d1: 57.1, d7: null, d30: null },
			{ week: daysBack(17), accounts: 21, d1: 57.1, d7: 23.8, d30: null },
			{ week: daysBack(24), accounts: 4, d1: 50, d7: 25, d30: null },
			{ week: daysBack(31), accounts: 5, d1: 60, d7: 40, d30: 20 }
		],
		stars,
		discord: [
			{ day: daysBack(1), members: 7, online: 3 },
			{ day: daysBack(0), members: 8, online: 4 }
		],
		discord_invites: [
			{ code: 'first', uses: 4, day: daysBack(0) },
			{ code: 'site', uses: 2, day: daysBack(0) },
			{ code: 'launcher', uses: 1, day: daysBack(0) },
			{ code: 'readme', uses: 0, day: daysBack(0) }
		],
		sources: sources(false)
	};
}
