// What each action of Ship and Machine asks before it is sent (api/requests.ts): the word to
// type for a destructive one, and whether it can be sent now. Pure, without SvelteKit, so that a
// test reads it (admin/test/actions.test.ts).

import type { Action, ActionKind } from './api/requests.ts';
import { versionLabel } from './releases.ts';

/** The kinds the hub hands to GitHub: without its token, it answers them 503. */
export const GITHUB_KINDS: readonly ActionKind[] = [
	'check.rerun',
	'check.start',
	'nightly.start',
	'nightly.pause',
	'nightly.resume',
	'release.start',
	'release.cancel',
	'release.rerun',
	'forge.withdraw',
	'forge.restore'
];

/** The word the hub checks for a destructive action, or null for one that needs none. */
export function confirmWord(kind: ActionKind, target?: string): string | null {
	switch (kind) {
		case 'forge.gc':
			// the dry run removes nothing
			return target === 'run' ? 'gc' : null;
		case 'cache.purge':
			return 'purge';
		case 'container.restart':
			return 'restart';
		case 'forge.withdraw':
			return 'withdraw';
		case 'forge.restore':
			return 'restore';
		case 'release.cancel':
			return 'cancel';
		case 'release.start':
			// the version as it reads: `v0.30`
			return target ? versionLabel(target) : null;
		default:
			return null;
	}
}

/** The family of a kind, as the hub's 409 counts them: one action of the VPS at a time per
 * family, the start of the kind (`timer.run` and `timer.pause` are one; `forge.gc` is the only
 * one of `forge.` the VPS runs). The actions of GitHub are not counted. */
function family(kind: string): string {
	return kind.split('.')[0];
}

export function inProgress(action: Pick<Action, 'state'>): boolean {
	return action.state === 'queued' || action.state === 'running';
}

/** Why `kind` cannot be sent now, or null when it can: an action of its kind is under way, or
 * GitHub is out of reach (`github` is the hub's message of its 503). */
export function blockedBy(
	kind: ActionKind,
	actions: readonly Pick<Action, 'kind' | 'target' | 'state'>[],
	github: string | null
): string | null {
	if (GITHUB_KINDS.includes(kind)) return github;
	const running = actions.find(
		(action) =>
			inProgress(action) &&
			!GITHUB_KINDS.includes(action.kind as ActionKind) &&
			family(action.kind) === family(kind)
	);
	if (running)
		return `${actionLabel(running.kind)}${running.target ? ` (${running.target})` : ''} is already ${running.state === 'queued' ? 'waiting to run' : 'running'}.`;
	return null;
}

const LABEL: Record<ActionKind, string> = {
	'autoupdate.pause': 'Pause the auto-update',
	'autoupdate.resume': 'Resume the auto-update',
	'timer.run': 'Run a timer',
	'timer.pause': 'Pause a timer',
	'timer.resume': 'Resume a timer',
	'sites.rebuild': 'Rebuild the sites',
	'forge.gc': 'forge-gc',
	'cache.purge': 'Purge the Cloudflare cache',
	'container.restart': 'Restart a container',
	'check.rerun': 'Rerun Check',
	'check.start': 'Run Check on main',
	'nightly.start': 'A nightly',
	'nightly.pause': 'Pause the nightly',
	'nightly.resume': 'Resume the nightly',
	'release.start': 'A release',
	'release.cancel': 'Cancel a build',
	'release.rerun': 'Rerun the failed jobs of a build',
	'forge.withdraw': 'Withdraw a release',
	'forge.restore': 'Restore a release'
};

/** An action's name in a sentence or the Live feed. */
export function actionLabel(kind: string): string {
	return LABEL[kind as ActionKind] ?? kind;
}
