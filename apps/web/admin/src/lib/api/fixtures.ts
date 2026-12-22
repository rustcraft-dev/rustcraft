// The answers of a hub, for `vite dev` only (client.ts imports this file under
// `import.meta.env.DEV`, so a build has none of it). They follow the contract of the rework
// (rapports/2026-12-14-overhaul/admin-contrat.md) for Ship and Machine, so that the pages can be
// drawn before the hub has them, and cover what those pages read of the rest.
//
// `?fixture=<variant>` in the address (kept for the tab) draws the hard cases:
// - `stale`: the blocks keep their last state, marked `stale`;
// - `null`: GitHub and the Forge are silent, every block of /ship is null;
// - `nogithub`: the hub has no GitHub token, the actions of GitHub answer 503;
// - `moderator`: a moderator is signed in;
// - `busy`: an action of each family is under way.
// For Ship › Releases (GET /forge), besides `null` and `nogithub`:
// - `` (none): nothing builds, the last nightly run built nothing;
// - `building`: a release builds, half of its jobs done;
// - `failed`: the last release failed in one job;
// - `withdrawn`: the newest stable is withdrawn, the one before is current again;
// - `paused`: nightly.yml is disabled;
// - `silent`: the Forge answers but GitHub does not: no runs, no number, no notes.
// For Reach (reach-fixtures.ts), `null`: no source collected anything yet.

import { ApiError } from './client.ts';
import { live } from '../live.svelte.ts';
import type { JobState, ShipPage } from './ship.ts';
import { confirmWord, GITHUB_KINDS } from '../actions.ts';
import type { BuildRun, ForgePage, ForgeRelease, Fragment } from './forge.ts';
import type { ServicesPage } from './services.ts';
import type { Action, ActionRequest } from './requests.ts';
import type { MachinePage } from './machine.ts';
import type { Me } from './session.ts';
import { claudeAnswer } from './claude-fixtures.ts';
import { reachDetails, reachSummary } from './reach-fixtures.ts';

type Variant =
	| 'stale'
	| 'null'
	| 'nogithub'
	| 'moderator'
	| 'busy'
	| 'building'
	| 'failed'
	| 'withdrawn'
	| 'paused'
	| 'silent'
	| '';

function variant(): Variant {
	try {
		const asked = new URLSearchParams(location.search).get('fixture');
		if (asked !== null) sessionStorage.setItem('admin-fixture', asked);
		return (sessionStorage.getItem('admin-fixture') ?? '') as Variant;
	} catch {
		return '';
	}
}

const now = () => Math.floor(Date.now() / 1000);
const MIN = 60;
const HOUR = 3600;
const DAY = 86400;
const SHA = {
	head: '73ef1c543a9b0c1d2e3f4a5b6c7d8e9f0a1b2c3d',
	red: 'ad5217b6f0e1d2c3b4a5968778695a4b3c2d1e0f',
	vps: 'adf98445aa11bb22cc33dd44ee55ff6677889900',
	old: '6e30f9b4112233445566778899aabbccddeeff00',
	move: '9bd9e870ffeeddccbbaa99887766554433221100'
};
const PLATFORMS = ['linux', 'windows', 'macos', 'android', 'ios'];
const GIB = 2 ** 30;

function ship(v: Variant): ShipPage {
	const t = now();
	if (v === 'null')
		return { main: null, check: null, nightly: null, forge: null, vps: null, players: null, commits: [], needs_you: [] };
	const stale = v === 'stale' ? { stale: true } : {};
	const page: ShipPage = {
		main: {
			sha: SHA.head,
			message: 'fix(hub): name the files of every crate of the game under crates/ in the digest',
			author: 'eztaah',
			pushed_at: t - 12 * MIN,
			ahead_of_vps: 4,
			compare_url: `https://github.com/rustcraft-dev/rustcraft/compare/${SHA.vps.slice(0, 8)}...${SHA.head.slice(0, 8)}`,
			...stale
		},
		check: {
			run_id: 49490720029,
			sha: SHA.head,
			url: 'https://github.com/rustcraft-dev/rustcraft/actions/runs/49490720029',
			state: 'running',
			started_at: t - 12 * MIN,
			updated_at: t - MIN,
			verdicts: { ok: 'running', deploy_ok: 'running' },
			parts: [
				part('game', 'Game', 'running', [['client-unit', 'success'], ['client-e2e (1)', 'running'], ['client-e2e (2)', 'running']]),
				part('server', 'Server', 'running', [['shared-server', 'running']]),
				part('mods', 'Mods', 'success', [['native-mods', 'success']]),
				part('hub', 'Hub', 'running', [['hub', 'running']]),
				part('admin', 'Admin', 'success', [['hub-admin', 'success']]),
				part('launcher', 'Launcher', 'success', [['launcher', 'success'], ['launcher-macos', 'success'], ['launcher-installer', 'success']]),
				part('web', 'Web', 'success', [['web-check', 'success']]),
				part('android', 'Android', 'success', [['android-check', 'success']]),
				part('sound', 'Sound', 'success', [['audio-lint', 'success']]),
				part('lint', 'Lint', 'success', [['fmt', 'success'], ['clippy', 'success'], ['hygiene', 'success']]),
				part('install', 'Install', 'skipped', [['install', 'skipped']]),
				part('e2e-all', 'e2e-all', 'skipped', [['e2e-all', 'skipped']])
			],
			...stale
		},
		nightly: {
			version: '0.29.0-nightly.20261215',
			sha: SHA.vps,
			built_at: t - 4 * HOUR,
			url: 'https://github.com/rustcraft-dev/rustcraft/releases/tag/nightly',
			run: null
		},
		forge: {
			url: 'https://dl.rustcraft.dev',
			reachable: true,
			channels: [],
			releases: 0,
			blobs: 0,
			bytes: 20_480,
			...stale
		},
		vps: {
			commit: SHA.vps,
			protocol: 210,
			up_since: t - 8 * HOUR,
			autoupdate: {
				paused: false,
				last: { at: t - 9 * MIN, verdict: 'ci-red', sha: SHA.red, reason: 'deploy-ok failed (hub)' },
				tracking: { track: 'stable', version: '0.30.0', commit: SHA.vps, checked_at: t - 2 * MIN }
			},
			busy: false
		},
		players: {
			online: 0,
			sessions_today: 5,
			players_today: 3,
			protocols: [{ id: 210, games: 5 }],
			launchers: [{ version: 'v0.6', count: 4 }, { version: 'v0.5', count: 1 }],
			crashes_since_deploy: 0
		},
		commits: [
			commit(SHA.head, 'fix(hub): crates/ in the digest', t - 12 * MIN, 'running', false, false, null),
			commit(SHA.red, 'ci: run the nightly once Check passed', t - 2 * HOUR, 'failure', false, false, null),
			commit(SHA.vps, 'test(client): far-place portal', t - 9 * HOUR, 'success', true, false, 'deployed'),
			commit(SHA.old, 'fix(hub): restore the migrations', t - DAY, 'success', false, false, 'deployed'),
			commit(SHA.move, 'refactor: lay out the repository by role', t - 2 * DAY, 'failure', false, false, 'rolled_back')
		],
		needs_you: [
			{ kind: 'blocked', text: 'ad5217b6 never reached the VPS: hub failed in Check (the digest named crates without crates/).', href: 'https://github.com/rustcraft-dev/rustcraft/commit/73ef1c54' },
			{ kind: 'first_time', text: 'The next nightly is the first one published to the Forge. Then drop --new from nightly and release.', href: '/ship/releases' },
			{ kind: 'dependabot', text: '4 pull requests wait: cargo, hub, actions, bun in apps/web.', href: 'https://github.com/rustcraft-dev/rustcraft/pulls' }
		]
	};
	return page;
}

function part(id: string, label: string, state: JobState, jobs: [string, JobState][]) {
	return {
		id,
		label,
		state,
		jobs: jobs.map(([name, s]) => ({ name, state: s, url: 'https://github.com/rustcraft-dev/rustcraft/actions' }))
	};
}

function commit(sha: string, message: string, pushed_at: number, check: ShipPage['commits'][number]['check'], nightly: boolean, forge: boolean, vps: ShipPage['commits'][number]['vps']) {
	return { sha, message, pushed_at, check, nightly, forge, vps };
}

const FRAGMENTS: Fragment[] = [
	{ file: '2026-12-15-portal-gun-shoots-far.md', kind: 'feature', area: 'portals', protocol: true, text: 'The portal gun shoots as far as you can see: a shot past its reach flies on and opens its portal where it lands.' },
	{ file: '2026-12-15-portal-crossing-worlds.md', kind: 'feature', area: 'portals', protocol: true, text: 'Walk through a portal into another world of the solar system: you come out under that world’s sky.' },
	{ file: '2026-12-15-local-time-of-day.md', kind: 'feature', area: 'world', protocol: false, text: 'On the round Earth, each place has its own time of day.' },
	{ file: '2026-12-15-bench-vehicles-world.md', kind: 'feature', area: 'game', protocol: false, text: 'The mini-game bench has a Vehicles button: a world where every vehicle waits ready to go.' },
	{ file: '2026-12-15-back-on-your-mount-after-quitting.md', kind: 'fix', area: 'movement', protocol: false, text: 'Quitting the game on a horse, in a boat or on a flying mount no longer leaves you on foot when you come back.' },
	{ file: '2026-12-16-name-in-lower-case.md', kind: 'fix', area: 'ui', protocol: false, text: 'The name of the game is written rustcraft everywhere.' }
];

function job(name: string, state: BuildRun['jobs'][number]['state'], started: number | null, took: number | null) {
	return { name, state, started_at: started, completed_at: started !== null && took !== null ? started + took : null, url: 'https://github.com/rustcraft-dev/rustcraft/actions' };
}

function releaseRun(v: Variant, t: number): BuildRun | null {
	if (v !== 'building' && v !== 'failed') return null;
	const start = v === 'building' ? t - 95 * MIN : t - 5 * HOUR;
	const failed = v === 'failed';
	return {
		id: 50123456789,
		workflow: 'release',
		title: 'Release v0.30 from 0.30.0-nightly.20261216',
		state: failed ? 'failure' : 'running',
		sha: '4c06d12186d7d94e419746a59edb925946988846',
		url: 'https://github.com/rustcraft-dev/rustcraft/actions/runs/50123456789',
		started_at: start,
		updated_at: failed ? start + 2 * HOUR : t - MIN,
		jobs: [
			job('prepare', 'success', start, 4 * MIN),
			job('check', 'success', start + 4 * MIN, 41 * MIN),
			job('archives (linux)', 'success', start + 45 * MIN, 48 * MIN),
			job('archives (windows)', failed ? 'failure' : 'running', start + 45 * MIN, failed ? 70 * MIN : null),
			job('archives (macos)', failed ? 'success' : 'running', start + 45 * MIN, failed ? 61 * MIN : null),
			job('android', 'success', start + 45 * MIN, 22 * MIN),
			job('ios', failed ? 'success' : 'running', start + 45 * MIN, failed ? 35 * MIN : null),
			job('server-image', 'success', start + 45 * MIN, 31 * MIN),
			job('forge', failed ? 'skipped' : 'running', null, null)
		]
	};
}

function forge(v: Variant): ForgePage {
	const t = now();
	const stale = v === 'stale' ? { stale: true } : {};
	if (v === 'null')
		return { url: 'https://dl.rustcraft.dev', reachable: false, channels: [], releases: [], storage: null, gc: null, next: null, runs: null, nightly: null, protocols: null };
	const silent = v === 'silent';
	const withdrawn = v === 'withdrawn';
	const releases: ForgeRelease[] = [
		release('0.30.0-nightly.20261216', 'nightly', '4c06d12186d7d94e419746a59edb925946988846', t - 4 * HOUR, 'current', t + 14 * DAY, ['linux', 'windows', 'macos'], 218),
		...(withdrawn ? [release('0.29.1', 'stable', '9d09e3f8300000000000000000000000000000ab', t - 2 * HOUR, 'withdrawn', null, PLATFORMS, 213)] : []),
		release('0.29.0', 'stable', 'ffcc7f451f6cedb7765ac695285479d38f1101bd', t - DAY + 5 * HOUR, 'current', null, PLATFORMS, 213),
		release('0.29.0-nightly.20261215', 'nightly', '160e5d6326e92da0e2b640b5fb5fadf668608c28', t - DAY - 4 * HOUR, 'kept', t + 13 * DAY, ['linux', 'windows', 'macos'], 213),
		release('0.29.0-nightly.20261214', 'nightly', '31420887c0000000000000000000000000000000', t - 2 * DAY - 4 * HOUR, 'withdrawn', null, ['linux', 'windows', 'macos'], 213),
		release('0.29.0-nightly.20261203', 'nightly', '0b73fcdf80000000000000000000000000000000', t - 13 * DAY, 'expiring', t + DAY, ['linux', 'windows', 'macos'], 205)
	];
	const stableNow = releases.find((r) => r.channel === 'stable' && r.state === 'current')!;
	const nightlyNow = releases.find((r) => r.channel === 'nightly' && r.state === 'current')!;
	return {
		url: 'https://dl.rustcraft.dev',
		reachable: true,
		channels: [
			{ name: 'stable', version: stableNow.version, published_at: stableNow.published_at, signed: true, platforms: stableNow.platforms, keeps: 'forever' },
			{ name: 'nightly', version: nightlyNow.version, published_at: nightlyNow.published_at, signed: true, platforms: nightlyNow.platforms, keeps: '14 days' }
		],
		releases,
		storage: { bytes: 2.8 * GIB, blobs: 3167, stable_bytes: 2.0 * GIB, nightly_bytes: 1.7 * GIB, disk_free: 29e9 },
		gc: { last_run_at: t - 20 * HOUR, last_freed: 0, next_at: t + 4 * HOUR },
		next: silent
			? null
			: {
					main_version: '0.29.0',
					released: withdrawn ? ['0.29.1', '0.29', '0.28', '0.27.1'] : ['0.29', '0.28', '0.27.1'],
					minor: '0.30',
					major: '1.0',
					patch: withdrawn ? '0.29.2' : '0.29.1',
					fragments: FRAGMENTS
				},
		runs: silent
			? null
			: {
					release: releaseRun(v, t),
					nightly: {
						id: 50111111111,
						workflow: 'nightly',
						title: 'Nightly',
						state: 'success',
						sha: '9d09e3f8300000000000000000000000000000ab',
						url: 'https://github.com/rustcraft-dev/rustcraft/actions/runs/50111111111',
						started_at: t - 40 * MIN,
						updated_at: t - 39 * MIN,
						jobs: [job('plan', 'success', t - 40 * MIN, MIN), job('archives', 'skipped', null, null), job('forge', 'skipped', null, null)]
					}
				},
		nightly: silent
			? null
			: {
					paused: v === 'paused',
					idle: { at: t - 40 * MIN, reason: 'The nightly of today is published already: 9d09e3f waits for tomorrow', url: 'https://github.com/rustcraft-dev/rustcraft/actions/runs/50111111111' }
				},
		protocols: [
			{ id: 218, games: 1 },
			{ id: 213, games: 2 },
			{ id: 191, games: 5 }
		],
		...stale
	};
}

function release(
	version: string,
	channel: string,
	sha: string,
	published_at: number,
	state: ForgeRelease['state'],
	expires_at: number | null,
	platforms: string[],
	protocol: number
): ForgeRelease {
	const nightly = version.includes('-');
	const tag = nightly ? 'nightly' : `v${version}`;
	const ext: Record<string, [string, string]> = {
		linux: ['linux-x86_64', 'tar.gz'],
		windows: ['windows-x86_64', 'zip'],
		macos: ['macos-aarch64', 'tar.gz'],
		android: ['android-aarch64', 'apk'],
		ios: ['ios-aarch64', 'ipa']
	};
	return {
		version,
		channel,
		sha,
		published_at,
		bytes: 1.2 * GIB,
		new_bytes: channel === 'stable' ? null : 140e6,
		state,
		expires_at: channel === 'stable' ? null : expires_at,
		platforms,
		protocol: { id: protocol, hash: `0x${protocol.toString(16).padStart(16, '0')}` },
		world_format: 11,
		launcher: '0.8',
		notes: nightly
			? FRAGMENTS.map((fragment) => `- ${fragment.text}`).join('\n')
			: `# rustcraft ${version}\n\nThe Earth is round under a real Sun.\n\n## New\n\n- The game plays on iPhone, iPad and Android.\n- A soundtrack of 46 pieces that follows the place.\n\n## Fixed\n\n- The hub's admin is grouped in six.`,
		downloads: platforms.map((platform) => {
			const [key, kind] = ext[platform];
			return { platform: key, name: `rustcraft-${tag}-${key}.${kind}`, url: `https://dl.rustcraft.dev/v1/files/${sha.slice(0, 12)}${key.replace(/-/g, '')}/rustcraft-${tag}-${key}.${kind}`, size: 190e6 };
		})
	};
}

let actions: Action[] | null = null;

function seedActions(v: Variant): Action[] {
	const t = now();
	const seeded: Action[] = [
		{ id: 'a1b2c3d4e5f60718', kind: 'sites.rebuild', target: 'all', state: 'done', by: 'eztaah', at: t - 35 * MIN, finished_at: t - 33 * MIN, line: 'built site, account, status from apps/web' },
		{ id: 'b1b2c3d4e5f60718', kind: 'forge.gc', target: 'dry-run', state: 'done', by: 'eztaah', at: t - 36 * MIN, finished_at: t - 36 * MIN, line: 'dry run: no channel, nothing removed' },
		{ id: 'c1b2c3d4e5f60718', kind: 'timer.run', target: 'backup', state: 'failed', by: 'eztaah', at: t - 3 * HOUR, finished_at: t - 3 * HOUR, line: 'pg_dump: connection refused' }
	];
	if (v === 'busy')
		seeded.unshift(
			{ id: 'd1b2c3d4e5f60718', kind: 'sites.rebuild', target: 'site', state: 'running', by: 'eztaah', at: t - MIN, finished_at: null, line: 'bun install --frozen-lockfile' },
			{ id: 'e1b2c3d4e5f60718', kind: 'nightly.start', target: '', state: 'queued', by: 'eztaah', at: t - 30, finished_at: null, line: '' }
		);
	return seeded;
}

function services(v: Variant): ServicesPage {
	const t = now();
	actions ??= seedActions(v);
	const paused = actions.find((a) => a.kind.startsWith('autoupdate.') && a.state === 'done')?.kind === 'autoupdate.pause';
	return {
		timers: [
			{ id: 'autoupdate', unit: 'rustcraft-autoupdate.timer', what: 'Deploys main on a green deploy-ok of Check.', state: paused ? 'paused' : 'active', last_at: t - 9 * MIN, last_result: 'success', last_line: `refused ${SHA.red.slice(0, 8)}: deploy-ok failed`, next_at: paused ? null : t + 3 * MIN },
			{ id: 'backup', unit: 'rustcraft-backup.timer', what: 'Dumps the hub’s database.', state: 'failed', last_at: t - 3 * HOUR, last_result: 'failure', last_line: 'pg_dump: connection refused', next_at: t + 20 * HOUR },
			{ id: 'forge-gc', unit: 'rustcraft-forge-gc.timer', what: 'Removes what no channel of the Forge keeps.', state: 'active', last_at: null, last_result: null, last_line: null, next_at: t + 4 * HOUR },
			{ id: 'web-update', unit: 'rustcraft-web-update.timer', what: 'The game in the browser, play.rustcraft.dev.', state: 'active', last_at: t - MIN, last_result: 'success', last_line: 'nothing new', next_at: t + MIN },
			{ id: 'codebase', unit: 'rustcraft-codebase.timer', what: 'The live figures of rustcraft.dev/code.', state: 'active', last_at: t - 2 * MIN, last_result: 'success', last_line: 'done', next_at: t + 2 * MIN },
			{ id: 'docker-firewall', unit: 'rustcraft-docker-firewall.service', what: 'Keeps Docker’s ports behind the firewall.', state: 'inactive', last_at: t - 4 * DAY, last_result: 'success', last_line: null, next_at: null }
		],
		sites: [
			{ id: 'site', url: 'https://rustcraft.dev', built_at: t - 35 * MIN, commit: SHA.vps, status: 200 },
			{ id: 'account', url: 'https://rustcraft.dev/account/', built_at: t - 35 * MIN, commit: SHA.vps, status: 200 },
			{ id: 'status', url: 'https://rustcraft.dev/status/', built_at: t - 35 * MIN, commit: SHA.vps, status: 200 },
			{ id: 'wiki', url: 'https://rustcraft.dev/wiki/', built_at: null, commit: null, status: 200 },
			{ id: 'play', url: 'https://play.rustcraft.dev', built_at: t - 4 * HOUR, commit: SHA.vps, status: 502 }
		],
		actions: actions.slice(0, 20),
		snapshot_at: t - MIN,
		github_actions: v !== 'nogithub'
	};
}

function machine(): MachinePage {
	const t = now();
	const container = (name: string, memory: number, up: string, kind: 'hub' | 'realm' = 'hub') => ({
		name, kind, state: 'running', status: `Up ${up} (healthy)`, image: `rustcraft/${name}`, created: t - DAY, memory
	});
	return {
		hub: { commit: SHA.vps, main: null, behind: 4, compare_url: null, updates: true, busy: false, update: null, built: SHA.vps, previous: SHA.old },
		workflows: [],
		probe: {
			installed: true,
			error: null,
			overview: {
				at: t,
				version: 'dev',
				host: {
					hostname: 'vps',
					uptime_seconds: 4 * DAY,
					load: [0.32, 0.41, 0.38],
					cpus: 4,
					memory: { total: 7.8e9, available: 6.6e9, swap_total: 0, swap_free: 0 },
					disk: { path: '/', total: 148e9, available: 37e9 }
				},
				containers: [
					container('rustcraft-hub-hub-1', 410e6, '8 hours'),
					container('rustcraft-hub-db-1', 220e6, '4 days'),
					container('rustcraft-hub-realm-agent-1', 40e6, '44 hours'),
					container('rustcraft-realm-lobby', 520e6, '8 hours', 'realm')
				],
				docker_error: null,
				sites: [],
				backups: { dir: '/var/backups/rustcraft', error: null, files: [{ name: 'hub-20261215.sql.zst', kind: 'daily', size: 48e6, modified: t - 6 * HOUR }] }
			}
		},
		worlds: [{ container: 'rustcraft-realm-lobby', id: 'lobby', kind: 'lobby', name: 'Lobby', game: null }],
		slots: { realms: 4, official: 6 },
		traffic: { since: t - 10 * HOUR, sent: 1.4e9, relayed: 200e6, gateway: 90e6 }
	};
}

/** Plays an action: queued, then running, then done, each step told on the topic `actions`. */
function play(request: ActionRequest, v: Variant): { id: string } {
	actions ??= seedActions(v);
	const github = GITHUB_KINDS.includes(request.kind);
	if (github && v === 'nogithub')
		throw new ApiError(503, 'github_unavailable', 'The hub has no GitHub token (/run/secrets/github_token): it cannot ask GitHub.');
	const word = confirmWord(request.kind, request.target);
	if (word && request.confirm !== word)
		throw new ApiError(400, 'confirm', `Type ${word} to confirm.`);
	const id = Array.from({ length: 16 }, () => Math.floor(Math.random() * 16).toString(16)).join('');
	const action: Action = { id, kind: request.kind, target: request.target ?? '', state: 'queued', by: 'eztaah', at: now(), finished_at: null, line: '' };
	actions.unshift(action);
	const step = (state: Action['state'], line: string, delay: number) =>
		setTimeout(() => {
			Object.assign(action, { state, line, finished_at: state === 'done' ? now() : null });
			live.notify(['actions']);
		}, delay);
	step('running', 'started', 1500);
	step('done', 'finished (fixture)', 5000);
	return { id };
}

const delay = <T>(value: T) => new Promise<T>((resolve) => setTimeout(() => resolve(value), 150));

/** The fixture's answer to `method path`, or undefined when there is none. */
export function devAnswer(method: string, path: string, body: unknown): Promise<unknown> | undefined {
	const v = variant();
	const route = path.split('?')[0];
	const refused = () => Promise.reject(new ApiError(403, 'forbidden', 'For admins only.'));
	if (method === 'GET') {
		if (v === 'moderator' && /^\/(ship|forge|machine)/.test(route)) return refused();
		switch (route) {
			case '/me':
				return delay<Me>({ id: 'dev', username: 'eztaah', role: v === 'moderator' ? 'moderator' : 'admin', skin: null });
			case '/ship':
				return delay(ship(v));
			case '/forge':
				return delay(forge(v));
			case '/machine/services':
				return delay(services(v));
			case '/machine':
				return delay(machine());
			case '/reach/summary':
				return delay(reachSummary(path, v));
			case '/reach/details':
				return delay(reachDetails(v));
		}
		if (v === 'moderator' && /^\/(claude|telemetry)/.test(route)) return refused();
		const claude = claudeAnswer(route, new URLSearchParams(path.split('?')[1] ?? ''));
		return claude === undefined ? undefined : delay(claude);
	}
	if (method === 'POST' && route === '/requests') {
		if (v === 'moderator') return refused();
		try {
			return delay(play(body as ActionRequest, v));
		} catch (error) {
			return Promise.reject(error);
		}
	}
	return undefined;
}
