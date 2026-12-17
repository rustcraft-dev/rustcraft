// The Claude pages' calls (GET /v1/admin/claude/*) and the Senders page's
// (GET /v1/admin/telemetry/senders): what the games with "Claude reports" on sent of each request
// made to /claude (docs/reference/architecture/telemetry.md, "Claude reports"). Times are unix
// seconds, durations milliseconds, costs US dollars.

import { request } from './api/client.ts';
import type { Tone } from './ui/modes.ts';

export interface ClaudeRequest {
	id: number;
	session: string;
	player: string | null;
	/** Its number in its session; `follows` the one it corrects. */
	n: number;
	follows: number | null;
	origin: string;
	kind: string;
	outcome: string;
	message: string;
	model: string;
	build_commit: string;
	signals: string[];
	cost_usd: number;
	duration_ms: number;
	turns: number;
	started_at: number;
}

export interface KindFigures {
	kind: string;
	requests: number;
	went_well: number;
}

export interface BuildFigures {
	commit: string;
	first_at: number;
	requests: number;
	went_well: number;
	cost_usd: number;
	verdict: 'worse' | 'not_worse' | 'few';
}

export interface ClaudeOverview {
	days: number;
	requests: number;
	players: number;
	sessions: number;
	/** The share of the requests with no signal that succeeded. */
	went_well: number;
	with_signals: number;
	cost_usd: number;
	kinds: KindFigures[];
	signals: { signal: string; count: number }[];
	/** The last first. */
	builds: BuildFigures[];
	latest: ClaudeRequest[];
}

export interface ClaudeTool {
	tool: string;
	calls: number;
	failed: number;
	failure_rate: number;
	/** Above the mark (8 %): where a prompt or a tool needs work first. */
	failing: boolean;
	median_ms: number | null;
	top_failure: string | null;
}

export interface ClaudeIncident {
	type: string;
	goal: string;
	reason: string;
	times: number;
	players: number;
	/** A request it happened in. */
	example: number;
	summary: string;
}

/** A line of the black box: `t_ms`, `src`, `ev`, and its own fields. */
export type BlackBoxLine = Record<string, unknown> & { t_ms?: number; src?: string; ev?: string };

/** The session of a request, on its page. */
export interface ClaudeSessionInfo {
	id: string;
	/** The game's choice its last report went with: `account` or `on`. */
	consent: string;
	build_version: string;
	build_profile: string;
	platform: string;
	seed: string | null;
	mode: string | null;
	difficulty: string | null;
	models: Record<string, string>;
}

export interface ClaudeIncidentLine extends Record<string, unknown> {
	type?: string;
	goal?: string;
	reason?: string;
	summary?: string;
}

/** A request whole, as its page shows it. */
export interface ClaudeRequestPage extends Omit<ClaudeRequest, 'session'> {
	session: ClaudeSessionInfo;
	record: Record<string, unknown>;
	context: string;
	prompt: string;
	timeline: BlackBoxLine[];
	timeline_cut: boolean;
	claude: BlackBoxLine[];
	effects: BlackBoxLine[];
	incidents: ClaudeIncidentLine[];
	images: string[];
	/** Its tools, by name: calls, failures, their times and reasons. */
	tools: Record<string, { calls: number; failed: number; ms: number[]; why: Record<string, number> }>;
	/** The bench case to replay it (`agent/bench/cases.ron`), to read before keeping. */
	case: string;
	/** The arena trial of its first incident, when the game made one. */
	trial: string | null;
}

export interface Sender {
	account: string;
	player: string;
	performance: {
		state: SenderState;
		account: boolean;
		last_sent: number | null;
		snapshot_bytes: number;
	};
	claude: {
		state: SenderState;
		account: boolean;
		consent: string | null;
		last_sent: number | null;
		requests: number;
		bytes: number;
	};
}

export type SenderState = 'account_on' | 'on' | 'account_off';

export interface SenderList {
	performance: number;
	claude: number;
	held_bytes: number;
	anonymous_installations: number;
	senders: Sender[];
	limit: number;
}

export const claudeApi = {
	overview: (days: number) => request<ClaudeOverview>('GET', '/claude/overview', undefined, { days }),
	requests: (query: { days: number; kind?: string; signals?: boolean }) =>
		request<{ days: number; requests: ClaudeRequest[]; limit: number }>(
			'GET',
			'/claude/requests',
			undefined,
			{ days: query.days, kind: query.kind, signals: query.signals ? 'true' : null }
		),
	request: (id: number) => request<ClaudeRequestPage>('GET', `/claude/requests/${id}`),
	tools: (days: number) =>
		request<{ days: number; failing_above: number; tools: ClaudeTool[] }>('GET', '/claude/tools', undefined, {
			days
		}),
	incidents: (days: number) =>
		request<{ days: number; incidents: ClaudeIncident[] }>('GET', '/claude/incidents', undefined, { days }),
	senders: () => request<SenderList>('GET', '/telemetry/senders')
};

/** The kinds of request, in the order the filters show them. */
export const KINDS = ['question', 'build', 'propose', 'script', 'routine', 'play'] as const;

const KIND_LABEL: Record<string, string> = {
	question: 'Question',
	build: 'Build',
	propose: 'Propose',
	script: 'Script',
	routine: 'Routine',
	play: 'Play for the player',
	other: 'Other'
};

export function kindLabel(kind: string): string {
	return KIND_LABEL[kind] ?? kind;
}

const OUTCOME: Record<string, [string, Tone]> = {
	succeeded: ['succeeded', 'ok'],
	corrected: ['corrected', 'warn'],
	failed: ['failed', 'danger'],
	abandoned: ['abandoned', 'danger'],
	running: ['running', 'info']
};

export function outcomeOf(outcome: string): { label: string; tone: Tone } {
	const [label, tone] = OUTCOME[outcome] ?? [outcome, 'off'];
	return { label, tone };
}

const SIGNAL_LABEL: Record<string, string> = {
	undone: 'Undone',
	rephrased: 'Rephrased',
	proposal_refused: 'Proposal refused',
	hand_taken: 'Player took the hand back',
	repeated_error: 'Repeated error',
	said_not_done: 'Said ≠ done',
	body_stuck: 'Body stuck',
	outlier: 'Out of the ordinary',
	no_effect: 'No effect on the world'
};

export function signalLabel(signal: string): string {
	return SIGNAL_LABEL[signal] ?? signal.replaceAll('_', ' ');
}

/** 0.086 $, 1.41 $. */
export function dollars(value: number): string {
	if (!Number.isFinite(value)) return '—';
	return `${value < 1 ? value.toFixed(3) : value.toFixed(2)} $`;
}

/** 8 s, 2 min 04. */
export function duration(ms: number): string {
	const seconds = Math.round(ms / 1000);
	if (seconds < 60) return `${seconds} s`;
	const minutes = Math.floor(seconds / 60);
	if (minutes < 60) return `${minutes} min ${String(seconds % 60).padStart(2, '0')}`;
	return `${Math.floor(minutes / 60)} h ${String(minutes % 60).padStart(2, '0')}`;
}

/** 4:05, a time within a request, from its milliseconds. */
export function elapsed(ms: number): string {
	const whole = Math.max(0, Math.floor(ms / 1000));
	return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, '0')}`;
}

/** 3.1 MB. */
export function megabytes(bytes: number): string {
	if (bytes < 100_000) return `${Math.round(bytes / 1000)} KB`;
	return `${(bytes / 1_000_000).toFixed(1)} MB`;
}

/** A line of the black box in a few words: its fields but the common ones. */
export function lineText(line: BlackBoxLine, chars = 240): string {
	const COMMON = new Set(['t_ms', 'tick', 'day', 'req', 'thread', 'src', 'ev']);
	const rest = Object.entries(line)
		.filter(([key]) => !COMMON.has(key))
		.map(([key, value]) => `${key}: ${typeof value === 'string' ? value : JSON.stringify(value)}`)
		.join(' · ');
	const text = `${line.ev ?? ''}${rest ? ` · ${rest}` : ''}`;
	return text.length > chars ? `${text.slice(0, chars)}…` : text;
}

/** Whether a line of the chronology is one to look at: a signal, a failure, a refusal. */
export function hotLine(line: BlackBoxLine): boolean {
	return line.src === 'signal' || line.ok === false || /refused|stuck|failed|give_up/.test(String(line.ev ?? ''));
}

/** The plain text of the period, for an agent. */
export function digestHref(sinceSeconds: number): string {
	return `/v1/admin/claude/digest?since=${encodeURIComponent(new Date(sinceSeconds * 1000).toISOString().replace(/\.\d+Z$/, 'Z'))}`;
}

/** The plain text of one request, for an agent. */
export function requestTextHref(id: number): string {
	return `/v1/admin/claude/requests/${id}/text`;
}

export function imageHref(id: number, kind: string): string {
	return `/v1/admin/claude/requests/${id}/images/${encodeURIComponent(kind)}`;
}

/** What a sender's state reads as, and its tone. */
export function senderState(state: SenderState): { label: string; tone: Tone } {
	switch (state) {
		case 'account_on':
			return { label: 'Account (on)', tone: 'ok' };
		case 'on':
			return { label: 'On, in the game', tone: 'ok' };
		default:
			return { label: 'Account (off)', tone: 'off' };
	}
}
