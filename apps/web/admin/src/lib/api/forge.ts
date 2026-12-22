// Ship › Releases (GET /v1/admin/forge, admins only): dl.rustcraft.dev, what the launcher
// installs. Its channels, its releases, the space they take and forge-gc; and what a new release
// needs: the fragments of changelog.d/, the numbers it may take, the runs of release.yml and
// nightly.yml, the games seen by protocol. The hub reads the Forge's public manifests and GitHub,
// and never writes there: a release, a withdrawal, a restore are actions (requests.ts), which
// the CI runs and signs.

import { request } from './client.ts';
import type { ChannelName, JobState, RunState, Stale } from './ship.ts';

export type Platform = 'linux' | 'windows' | 'macos' | 'android' | 'ios' | (string & {});

export interface ForgeChannel {
	name: ChannelName;
	/** Null in an empty channel. */
	version: string | null;
	published_at: number | null;
	/** Whether the manifest's signature checks against the launcher's key. */
	signed: boolean;
	platforms: Platform[];
	/** `forever` or a duration in words (`14 days`). */
	keeps: string;
}

export type ReleaseState = 'current' | 'kept' | 'withdrawn' | 'expiring';

export interface ForgeRelease {
	version: string;
	channel: ChannelName;
	sha: string;
	published_at: number;
	bytes: number;
	/** What it added to the store, beside the files it shares with the one before. */
	new_bytes: number | null;
	state: ReleaseState;
	expires_at: number | null;
	platforms: Platform[];
	/** From its manifest: null when the build did not tell. */
	protocol: { id: number; hash: string | null } | null;
	world_format: number | null;
	/** The launcher built with it (`0.8`), null when none was. */
	launcher: string | null;
	/** Its notes, Markdown: the fragments of a nightly, the page of a stable. */
	notes: string | null;
	/** The archive of each platform. */
	downloads: Download[];
}

export interface Download {
	/** The key of the platform: `linux-x86_64`. */
	platform: string;
	name: string;
	/** `<forge>/v1/files/<sha256>/<name>`, which a browser downloads under its name; null for a
	 * file the Forge stores compressed only (neither `encoding: identity` nor `whole`). */
	url: string | null;
	size: number;
}

/** A fragment of changelog.d/ on main: what the next release's notes say. */
export interface Fragment {
	file: string;
	kind: 'feature' | 'fix' | 'balance' | 'mods' | 'perf' | (string & {});
	area: string;
	/** The change changes the network protocol. */
	protocol: boolean;
	text: string;
}

export interface RunJob {
	name: string;
	state: JobState;
	started_at: number | null;
	completed_at: number | null;
	url: string | null;
}

/** A run of release.yml or nightly.yml. */
export interface BuildRun {
	id: number;
	workflow: 'release' | 'nightly';
	/** Its run-name: `Release v0.30 from 0.30.0-nightly.20261216`. */
	title: string;
	state: RunState;
	sha: string;
	url: string;
	started_at: number | null;
	updated_at: number | null;
	jobs: RunJob[];
}

export interface NextRelease {
	/** The version of the workspace in main's Cargo.toml: `0.30.0`. */
	main_version: string | null;
	/** The versions released, from the tags `v*`: `0.29`, `0.28.1`. */
	released: string[];
	/** What New release offers: `0.30`, `1.0` and `0.29.1`. No major when the minor is one, or from
	 * a hub older than this page. */
	minor: string;
	major?: string | null;
	patch: string | null;
	/** The fragments of changelog.d/ on main; null when GitHub did not tell. */
	fragments: Fragment[] | null;
}

export interface NightlyState {
	/** Whether nightly.yml is disabled on GitHub; null when GitHub did not tell. */
	paused: boolean | null;
	/** The last run that built nothing, and why, as its plan said it. */
	idle: { at: number | null; reason: string | null; url: string } | null;
}

export interface ForgePage extends Stale {
	url: string;
	reachable: boolean;
	channels: ForgeChannel[];
	releases: ForgeRelease[];
	/** `bytes`, `blobs` and `disk_free` come from the machine's snapshot: null without it. */
	storage: {
		bytes: number | null;
		blobs: number | null;
		stable_bytes: number;
		nightly_bytes: number;
		disk_free: number | null;
	} | null;
	gc: { last_run_at: number | null; last_freed: number | null; next_at: number | null } | null;
	/** Null when GitHub did not answer (or the hub has no token to read it). */
	next: NextRelease | null;
	/** The newest run of release.yml and of nightly.yml; null when GitHub did not tell. */
	runs: { release: BuildRun | null; nightly: BuildRun | null } | null;
	nightly: NightlyState | null;
	/** The games seen in 30 days by the protocol they spoke, newest first. */
	protocols: { id: number; games: number }[] | null;
}

export const forgeApi = {
	forge: () => request<ForgePage>('GET', '/forge')
};
