// The answers of a hub for the Claude pages and Senders, for `vite dev` only (fixtures.ts calls
// it): made up, in the format of docs/reference/architecture/telemetry.md, "Claude reports". The
// names of the players are invented; the request about finishing the game follows a real one.

import type {
	ClaudeIncident,
	ClaudeOverview,
	ClaudeRequest,
	ClaudeRequestPage,
	ClaudeTool,
	SenderList
} from '../claude.ts';

const now = () => Math.floor(Date.now() / 1000);
const HOUR = 3600;

function requests(): ClaudeRequest[] {
	const at = now();
	const base = { session: 'f3a1c2d4-0000-4000-8000-000000000001', follows: null, origin: 'player', model: 'opus' };
	return [
		{ ...base, id: 2141, n: 4, player: 'eztaah', kind: 'play', message: 'prends le controle de mon joueur et termine le jeu', outcome: 'abandoned', build_commit: 'aa5e3d6fa', signals: ['hand_taken', 'body_stuck', 'outlier'], cost_usd: 1.41, duration_ms: 341_000, turns: 7, started_at: at - 2 * HOUR },
		{ ...base, id: 2140, n: 3, player: 'eztaah', kind: 'question', message: "c'est quoi la recette du four ?", outcome: 'succeeded', build_commit: 'aa5e3d6fa', signals: [], cost_usd: 0.02, duration_ms: 8_000, turns: 1, started_at: at - 2 * HOUR - 60 },
		{ ...base, id: 2133, n: 2, player: 'Brindille', kind: 'build', message: 'construis-moi une petite maison ici', outcome: 'corrected', build_commit: 'aa5e3d6fa', signals: ['rephrased'], cost_usd: 0.3, duration_ms: 124_000, turns: 4, started_at: at - 5 * HOUR },
		{ ...base, id: 2127, n: 1, player: 'Kestrel_9', kind: 'propose', message: "propose-moi 3 tours pour l'entrée", outcome: 'succeeded', build_commit: '7f2885f1c', signals: ['proposal_refused'], cost_usd: 0.19, duration_ms: 72_000, turns: 3, started_at: at - 6 * HOUR },
		{ ...base, id: 2120, n: 6, player: 'Brindille', origin: 'routine', kind: 'routine', message: 'chaque soir, allume les torches autour de la base', outcome: 'succeeded', build_commit: '7f2885f1c', signals: [], cost_usd: 0.06, duration_ms: 41_000, turns: 2, started_at: at - 26 * HOUR },
		{ ...base, id: 2114, n: 2, player: 'Mouette', kind: 'script', message: 'fais un script qui trie mes coffres', outcome: 'failed', build_commit: '7f2885f1c', signals: ['repeated_error', 'said_not_done'], cost_usd: 0.44, duration_ms: 210_000, turns: 6, started_at: at - 30 * HOUR }
	];
}

function overview(days: number): ClaudeOverview {
	const list = requests();
	const well = list.filter((r) => r.outcome === 'succeeded' && r.signals.length === 0).length;
	return {
		days,
		requests: list.length,
		players: new Set(list.map((r) => r.player)).size,
		sessions: 4,
		went_well: well / list.length,
		with_signals: list.filter((r) => r.signals.length > 0).length,
		cost_usd: list.reduce((sum, r) => sum + r.cost_usd, 0),
		kinds: ['question', 'routine', 'propose', 'build', 'script', 'play'].map((kind, index) => ({
			kind,
			requests: 6 - index,
			went_well: [0.94, 0.88, 0.75, 0.68, 0.52, 0.31][index]
		})),
		signals: [
			{ signal: 'hand_taken', count: 19 },
			{ signal: 'rephrased', count: 14 },
			{ signal: 'body_stuck', count: 12 },
			{ signal: 'repeated_error', count: 8 },
			{ signal: 'said_not_done', count: 6 },
			{ signal: 'proposal_refused', count: 4 }
		],
		builds: [
			{ commit: 'aa5e3d6fa', first_at: now() - 8 * HOUR, requests: 41, went_well: 0.63, cost_usd: 0.11, verdict: 'worse' },
			{ commit: '7f2885f1c', first_at: now() - 40 * HOUR, requests: 77, went_well: 0.74, cost_usd: 0.08, verdict: 'not_worse' },
			{ commit: '3fb6473aa', first_at: now() - 70 * HOUR, requests: 6, went_well: 0.72, cost_usd: 0.09, verdict: 'few' }
		],
		latest: list.filter((r) => r.signals.length > 0)
	};
}

const TOOLS: ClaudeTool[] = [
	{ tool: 'run_script', calls: 37, failed: 8, failure_rate: 0.216, failing: true, median_ms: 340, top_failure: 'script error: unknown function sort_by' },
	{ tool: 'body_break', calls: 412, failed: 38, failure_rate: 0.092, failing: true, median_ms: 48, top_failure: 'out of reach' },
	{ tool: 'build', calls: 188, failed: 7, failure_rate: 0.037, failing: false, median_ms: 1200, top_failure: 'no block to lay: the player has none' },
	{ tool: 'body_go', calls: 351, failed: 10, failure_rate: 0.028, failing: false, median_ms: 51, top_failure: 'no way found' },
	{ tool: 'recipe', calls: 96, failed: 0, failure_rate: 0, failing: false, median_ms: 48, top_failure: null }
];

const INCIDENTS: ClaudeIncident[] = [
	{ type: 'stuck', goal: 'torches, stage 2 of 9', reason: 'vertical shaft', times: 9, players: 4, example: 2141, summary: 'It wanted torches before it had stone: the coal it chose lay 15 blocks straight down.' },
	{ type: 'stuck', goal: 'iron gear, stage 4 of 9', reason: 'running water', times: 5, players: 2, example: 2141, summary: '' }
];

function request(id: number): ClaudeRequestPage | undefined {
	const row = requests().find((r) => r.id === id);
	if (!row) return undefined;
	const play = row.kind === 'play';
	return {
		...row,
		session: {
			id: row.session,
			consent: 'account',
			build_version: '0.30',
			build_profile: 'release',
			platform: 'linux',
			seed: '2640073401',
			mode: 'survival',
			difficulty: 'normal',
			models: { main: 'opus' }
		},
		record: {},
		context: '[Game: {"biome":"forest","block":[388,78,268],"hour":7.5,"health":20,"food":20}]',
		prompt: 'v31 3f2a',
		timeline: play
			? [
					{ t_ms: 1_000, src: 'claude', ev: 'called', tool: 'take_hand' },
					{ t_ms: 30_000, src: 'brain', ev: 'stage_passed', stage: '1/9', took_s: 29 },
					{ t_ms: 41_000, src: 'brain', ev: 'need_raised', need: 'torches', underground: true, by: 'under_a_roof', surface_y: 79, feet_y: 78, torches: 0 },
					{ t_ms: 41_500, src: 'brain', ev: 'target_chosen', block: 'coal_ore', at: [385, 64, 263], from: 'memory' },
					{ t_ms: 42_000, src: 'legs', ev: 'path_refused', rule: 'vertical shaft', nearest: [385, 79, 263] },
					{ t_ms: 49_000, src: 'signal', ev: 'body_stuck', times: 3 },
					{ t_ms: 341_000, src: 'player', ev: 'hand_taken', by: 'move key' }
				]
			: [{ t_ms: 900, src: 'tool', ev: 'effect', tool: 'build', laid: 412 }],
		timeline_cut: false,
		claude: [],
		effects: [],
		incidents: play ? [{ type: 'stuck', goal: 'torches, stage 2 of 9', reason: 'vertical shaft', summary: INCIDENTS[0].summary }] : [],
		images: [],
		tools: { body_break: { calls: 50, failed: 2, ms: [], why: { 'out of reach': 2 } } },
		case: `(id: "request-${row.id}", request: ${JSON.stringify(row.message)},\n world: Seed(seed: 2640073401),\n checks: [], minutes: 5)`,
		trial: play ? '(id: "stuck-coal-under-feet", world: Seed(seed: 2640073401, at: (388, 78, 268)),\n goal: Finish, expect: StagePassed(2, within_minutes: 3))' : null
	} as ClaudeRequestPage;
}

function senders(): SenderList {
	const at = now();
	const sender = (player: string, perf: 'account_on' | 'on' | 'account_off', claude: 'account_on' | 'on' | 'account_off', ago: number, bytes: number) => ({
		account: `acc-${player}`,
		player,
		performance: { state: perf, account: perf === 'account_on', last_sent: at - ago, snapshot_bytes: bytes / 2 },
		claude: { state: claude, account: claude === 'account_on', consent: claude === 'on' ? 'on' : 'account', last_sent: claude === 'account_off' ? null : at - ago, requests: claude === 'account_off' ? 0 : 12, bytes: claude === 'account_off' ? 0 : bytes }
	});
	return {
		performance: 4,
		claude: 3,
		held_bytes: 9_400_000,
		anonymous_installations: 7,
		senders: [
			sender('eztaah', 'on', 'on', 2 * HOUR, 3_100_000),
			sender('Brindille', 'account_on', 'on', 5 * HOUR, 1_400_000),
			sender('Kestrel_9', 'on', 'account_off', 6 * HOUR, 800_000),
			sender('Mouette', 'on', 'account_on', 26 * HOUR, 2_200_000)
		],
		limit: 500
	};
}

/** The answer of `route` (under /v1/admin), or undefined when it is not one of these pages'. */
export function claudeAnswer(route: string, query: URLSearchParams): unknown {
	const days = Number(query.get('days') ?? 14);
	if (route === '/claude/overview') return overview(days);
	if (route === '/claude/requests') {
		const kind = query.get('kind');
		const signals = query.get('signals') === 'true';
		const list = requests().filter((r) => (!kind || r.kind === kind) && (!signals || r.signals.length > 0));
		return { days, requests: list, limit: 200 };
	}
	if (route === '/claude/tools') return { days, failing_above: 0.08, tools: TOOLS };
	if (route === '/claude/incidents') return { days, incidents: INCIDENTS };
	if (route === '/telemetry/senders') return senders();
	const one = /^\/claude\/requests\/(\d+)$/.exec(route);
	if (one) return request(Number(one[1]));
	return undefined;
}
