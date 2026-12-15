// Deploy main on the VPS (POST /v1/admin/releases/deploy), as Ship › Deploys, Ship › Pipeline and
// the palette ask it: one question, the same words everywhere. Deploying is not one of the
// actions of POST /v1/admin/requests: the hub's updater has its own request.

import { releasesApi } from './api/releases.ts';
import { ask } from './confirm.ts';
import { plural } from './format.ts';

/** Asks, then deploys; resolves true once the hub took it. */
export function askDeploy(options: { behind?: number | null; upToDate?: boolean; commit?: string } = {}) {
	const { behind, upToDate, commit } = options;
	return ask({
		title: commit ? `Deploy ${commit}?` : 'Deploy main?',
		description: `The machine fetches main${behind ? ` (${plural(behind, 'commit')} ahead)` : ''}, builds the images while the server stays open, then stops every world (they save, players are disconnected), restarts the hub and checks it answers. It takes about ten minutes, of which the server is closed a few seconds; when main changes only the game's server, nothing stops and the next worlds start on the new version. If the new hub does not answer, it goes back by itself.${upToDate ? ' The hub already runs main: nothing will be rebuilt.' : ''}`,
		confirmLabel: 'Deploy main',
		run: () => releasesApi.deploy()
	});
}
