// Ship › Forge (GET /v1/admin/forge, admins only): dl.rustcraft.dev, what the launcher
// installs. Its channels, its releases, the space they take and forge-gc. The shapes are those
// of the contract of the rework (section 2). The hub reads the Forge's public manifests and
// never writes there: promoting and withdrawing are actions (requests.ts), which the CI signs.

import { request } from './client.ts';
import type { ChannelName, Stale } from './ship.ts';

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
}

export const forgeApi = {
	forge: () => request<ForgePage>('GET', '/forge')
};
