// Deploy on the VPS (POST /v1/admin/releases/deploy), as Ship › Deploys, Ship › Pipeline and
// the palette ask it: one question, the same words everywhere. Where the auto-update follows the
// stable channel (the official server), the hub deploys the newest stable, not main. Deploying is not one of the
// actions of POST /v1/admin/requests: the hub's updater has its own request.

import { releasesApi } from './api/releases.ts';
import { ask } from './confirm.ts';
import { plural } from './format.ts';
import { versionLabel } from './releases.ts';

/** Asks, then deploys; resolves true once the hub took it. */
export function askDeploy(
	options: {
		behind?: number | null;
		upToDate?: boolean;
		commit?: string;
		/** The stable the server follows: deployed instead of main. */
		stable?: { version: string; commit: string } | null;
	} = {}
) {
	const { behind, upToDate, commit, stable } = options;
	if (stable) {
		const label = versionLabel(stable.version);
		return ask({
			title: `Deploy the stable ${label}?`,
			description: `The server follows the stable channel: the machine goes to the commit of ${label} (${stable.commit.slice(0, 8)}), builds the images while the server stays open, then stops every world (they save, players are disconnected), restarts the hub and checks it answers. It never goes back to an older commit. If the new hub does not answer, it goes back by itself.${upToDate ? ` The hub already runs ${label}.` : ''}`,
			confirmLabel: `Deploy ${label}`,
			run: () => releasesApi.deploy()
		});
	}
	return ask({
		title: commit ? `Deploy ${commit}?` : 'Deploy main?',
		description: `The machine fetches main${behind ? ` (${plural(behind, 'commit')} ahead)` : ''}, builds the images while the server stays open, then stops every world (they save, players are disconnected), restarts the hub and checks it answers. It takes about ten minutes, of which the server is closed a few seconds; when main changes only the game's server, nothing stops and the next worlds start on the new version. If the new hub does not answer, it goes back by itself.${upToDate ? ' The hub already runs main: nothing will be rebuilt.' : ''}`,
		confirmLabel: 'Deploy main',
		run: () => releasesApi.deploy()
	});
}
