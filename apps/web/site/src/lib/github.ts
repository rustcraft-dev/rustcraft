// The state of the repository on GitHub for `/repo/`, read by the browser from GitHub's public
// API, without a token. GitHub allows 60 requests an hour to an address without one (CORS is
// open): a load asks 4 of them (the runs of main's workflows, main's latest commits, the open
// issues and pull requests, the releases), and keeps what it read for 5 minutes in the tab's
// sessionStorage, so that moving between the pages or reloading asks nothing more. The answers are
// cut down to what the page draws before they are kept. A section whose request failed is `null`;
// when GitHub refuses for the limit, `limitedUntil` says until when.
import { FORGE, REPO } from '@rustcraft/ui/links.ts';
import { versionLabel } from '@rustcraft/ui/version.ts';

const API = REPO.replace('https://github.com/', 'https://api.github.com/repos/');
const TIMEOUT_MS = 10_000;
const CACHE_KEY = 'rustcraft-repo-state-v1';
export const CACHE_MS = 5 * 60_000;

export interface Run {
	workflow: string;
	/** The workflow's file, which tells two workflows of the same name apart. */
	path: string;
	status: string;
	/** success, failure, cancelled, skipped...; `null` while it runs. */
	conclusion: string | null;
	started: string;
	updated: string;
	url: string;
	sha: string;
	event: string;
}

/** A workflow, from the runs of main read: its latest run first. */
export interface Workflow {
	name: string;
	path: string;
	runs: Run[];
}

export interface Commit {
	sha: string;
	title: string;
	author: string;
	time: string;
	url: string;
}

export interface Item {
	number: number;
	title: string;
	url: string;
	author: string;
	created: string;
	labels: string[];
}

export interface Release {
	tag: string;
	name: string;
	url: string;
	published: string;
	prerelease: boolean;
	assets: number;
}

export interface RepoState {
	/** When it was read from GitHub (ms). */
	read: number;
	workflows: Workflow[] | null;
	commits: Commit[] | null;
	/** The open issues and pull requests; `more` when there are more than the page read. */
	open: { issues: Item[]; pulls: Item[]; more: boolean } | null;
	releases: Release[] | null;
	/** GitHub refused a request for the limit of the address: the time it lifts (ms). */
	limitedUntil: number | null;
}

/** What GitHub answered, or why not. */
type Answer = { ok: true; value: unknown } | { ok: false; limitedUntil: number | null };

async function ask(path: string): Promise<Answer> {
	const abort = new AbortController();
	const timer = setTimeout(() => abort.abort(), TIMEOUT_MS);
	try {
		const response = await fetch(`${API}${path}`, {
			signal: abort.signal,
			headers: { Accept: 'application/vnd.github+json' },
			credentials: 'omit'
		});
		if (response.ok) return { ok: true, value: await response.json() };
		const left = response.headers.get('x-ratelimit-remaining');
		const reset = Number(response.headers.get('x-ratelimit-reset'));
		const limited = (response.status === 403 || response.status === 429) && left === '0';
		return { ok: false, limitedUntil: limited && reset ? reset * 1000 : null };
	} catch {
		return { ok: false, limitedUntil: null };
	} finally {
		clearTimeout(timer);
	}
}

type Json = Record<string, unknown>;
const str = (v: unknown) => (typeof v === 'string' ? v : '');
const list = (v: unknown): Json[] =>
	Array.isArray(v) ? v.filter((x): x is Json => typeof x === 'object' && x !== null) : [];
const login = (v: unknown) => str((v as Json | null)?.login);

function workflows(value: unknown): Workflow[] {
	const runs: Run[] = list((value as Json | null)?.workflow_runs)
		// Dependabot's own runs are not workflows of the repository
		.filter((r) => r.event !== 'dynamic')
		.map((r) => ({
			workflow: str(r.name),
			path: str(r.path),
			status: str(r.status),
			conclusion: typeof r.conclusion === 'string' ? r.conclusion : null,
			started: str(r.run_started_at) || str(r.created_at),
			updated: str(r.updated_at),
			url: str(r.html_url),
			sha: str(r.head_sha),
			event: str(r.event)
		}));
	const byPath = new Map<string, Workflow>();
	for (const run of runs) {
		const known = byPath.get(run.path);
		if (known) known.runs.push(run);
		else byPath.set(run.path, { name: run.workflow, path: run.path, runs: [run] });
	}
	// The runs come newest first: so do the workflows, by their latest run
	return [...byPath.values()];
}

function commits(value: unknown): Commit[] {
	return list(value).map((c) => {
		const commit = (c.commit ?? {}) as Json;
		const author = (commit.author ?? {}) as Json;
		const committer = (commit.committer ?? {}) as Json;
		return {
			sha: str(c.sha),
			title: str(commit.message).split('\n')[0],
			author: login(c.author) || str(author.name),
			time: str(committer.date) || str(author.date),
			url: str(c.html_url)
		};
	});
}

const PER_PAGE = 100;

function open(value: unknown): RepoState['open'] {
	const all = list(value);
	const item = (i: Json): Item => ({
		number: Number(i.number),
		title: str(i.title),
		url: str(i.html_url),
		author: login(i.user),
		created: str(i.created_at),
		labels: list(i.labels).map((l) => str(l.name))
	});
	return {
		issues: all.filter((i) => !i.pull_request).map(item),
		pulls: all.filter((i) => i.pull_request).map(item),
		more: all.length >= PER_PAGE
	};
}

/** The releases of the Forge's two channels, the stable ones first, newest first in each: GitHub's
 * releases are an archive (docs/reference/forge.md). */
async function forgeReleases(): Promise<Answer> {
	const read = async (channel: string) => {
		const res = await fetch(`${FORGE}/v1/channels/${channel}.json`, {
			signal: AbortSignal.timeout(TIMEOUT_MS)
		});
		if (!res.ok) throw new Error(`${channel}: ${res.status}`);
		const listed = (await res.json()) as { releases?: unknown };
		return list(listed.releases).map((r) => ({ ...r, prerelease: channel !== 'stable' }));
	};
	try {
		const [stable, nightly] = await Promise.all([read('stable'), read('nightly')]);
		return { ok: true, value: [...stable, ...nightly] };
	} catch {
		return { ok: false, limitedUntil: null };
	}
}

function releases(value: unknown): Release[] {
	return list(value).map((r) => {
		const version = str(r.version);
		const label = versionLabel(version);
		const stable = r.prerelease !== true;
		return {
			tag: label,
			name: stable ? `rustcraft ${label}` : label,
			url: stable ? `/changelog/#${label.slice(1)}` : '/download/',
			published: str(r.built_at),
			prerelease: !stable,
			assets: Object.keys(r.archives && typeof r.archives === 'object' ? r.archives : {}).length
		};
	});
}

function cached(): RepoState | null {
	try {
		const kept = JSON.parse(sessionStorage.getItem(CACHE_KEY) ?? 'null') as RepoState | null;
		if (!kept || typeof kept.read !== 'number') return null;
		const until = kept.limitedUntil ?? 0;
		return Date.now() - kept.read < CACHE_MS || Date.now() < until ? kept : null;
	} catch {
		return null;
	}
}

function keep(state: RepoState) {
	try {
		sessionStorage.setItem(CACHE_KEY, JSON.stringify(state));
	} catch {
		// Storage refused (private mode, full): the next load asks GitHub again
	}
}

/** The state of the repository: from the tab's cache when it is recent, else from GitHub. */
export async function fetchRepoState(): Promise<RepoState> {
	const kept = cached();
	if (kept) return kept;
	const [runs, latest, issues, tags] = await Promise.all([
		ask('/actions/runs?branch=main&per_page=40&exclude_pull_requests=true'),
		ask('/commits?sha=main&per_page=10'),
		ask(`/issues?state=open&per_page=${PER_PAGE}`),
		forgeReleases()
	]);
	const answers = [runs, latest, issues, tags];
	const limits = answers.map((a) => (a.ok ? null : a.limitedUntil)).filter((t) => t !== null);
	const state: RepoState = {
		read: Date.now(),
		workflows: runs.ok ? workflows(runs.value) : null,
		commits: latest.ok ? commits(latest.value) : null,
		open: issues.ok ? open(issues.value) : null,
		releases: tags.ok ? releases(tags.value) : null,
		limitedUntil: limits.length ? Math.max(...limits) : null
	};
	// Keep a full answer, and a refusal for the limit (asking again before it lifts is refused
	// again); an answer with a section missing for another reason is asked again next time.
	if (answers.every((a) => a.ok) || state.limitedUntil) keep(state);
	return state;
}

const CHECKS_KEY = 'rustcraft-main-checks-v1';

/** How main's checks stand: its workflows' last finished runs, and those running. */
export interface Checks {
	tone: 'good' | 'bad' | 'busy';
	failed: number;
	running: number;
	total: number;
}

/** How main's checks stand from its workflows, or `null` without a run. */
export function checksOf(list: Workflow[]): Checks | null {
	if (!list.length) return null;
	const ends = list
		.map((w) =>
			w.runs.find(
				(r) => r.status === 'completed' && r.conclusion !== 'cancelled' && r.conclusion !== 'skipped'
			)
		)
		.filter((r): r is Run => !!r);
	const failed = ends.filter((r) =>
		['failure', 'timed_out', 'startup_failure'].includes(r.conclusion ?? '')
	).length;
	const running = list.filter((w) => w.runs[0].status !== 'completed').length;
	const tone = failed ? 'bad' : running ? 'busy' : 'good';
	return { tone, failed, running, total: list.length };
}

/**
 * How main's checks stand, for the pill of `/codebase/`: from the state `/repo/` keeps when it is
 * recent, else from the one request of the runs (kept 5 minutes too). `null` when GitHub could not
 * be read.
 */
export async function fetchMainChecks(): Promise<Checks | null> {
	const full = cached();
	if (full?.workflows) return checksOf(full.workflows);
	try {
		const kept = JSON.parse(sessionStorage.getItem(CHECKS_KEY) ?? 'null') as {
			read: number;
			checks: Checks | null;
		} | null;
		if (kept && Date.now() - kept.read < CACHE_MS) return kept.checks;
	} catch {
		// nothing kept
	}
	const runs = await ask('/actions/runs?branch=main&per_page=40&exclude_pull_requests=true');
	if (!runs.ok) return null;
	const checks = checksOf(workflows(runs.value));
	try {
		sessionStorage.setItem(CHECKS_KEY, JSON.stringify({ read: Date.now(), checks }));
	} catch {
		// the next load asks again
	}
	return checks;
}

/** The time between two instants given as text, in seconds; 0 when one is missing. */
export function seconds(from: string, to: string | number): number {
	const a = Date.parse(from);
	const b = typeof to === 'number' ? to : Date.parse(to);
	return Number.isFinite(a) && Number.isFinite(b) ? Math.max(0, (b - a) / 1000) : 0;
}

/** `42 s`, `13 min`, `1 h 05`. */
export function duration(s: number): string {
	if (s < 60) return `${Math.round(s)} s`;
	if (s < 3600) return `${Math.round(s / 60)} min`;
	const h = Math.floor(s / 3600);
	return `${h} h ${String(Math.round((s % 3600) / 60)).padStart(2, '0')}`;
}
