// What each action of Ship and Machine asks before it is sent (api/requests.ts): the word to
// type for a destructive one, and whether it can be sent now. Pure, without SvelteKit, so that a
// test reads it (admin/test/actions.test.ts).

import type { Action, ActionKind } from './api/requests.ts';

/** The kinds the hub hands to GitHub: without its token, it answers them 503. */
export const GITHUB_KINDS: readonly ActionKind[] = [
	'check.rerun',
	'nightly.start',
	'forge.promote',
	'forge.withdraw'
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
		case 'forge.promote':
			return 'promote';
		case 'forge.withdraw':
			return 'withdraw';
		default:
			return null;
	}
}

/** The kinds that are one on the VPS, for the hub's 409: one at a time of each. */
function family(kind: string): string {
	// a pause and a resume of the auto-update are one switch
	return kind.startsWith('autoupdate.') ? 'autoupdate' : kind;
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
	if (github && GITHUB_KINDS.includes(kind)) return github;
	const running = actions.find((action) => inProgress(action) && family(action.kind) === family(kind));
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
	'nightly.start': 'A nightly',
	'forge.promote': 'Promote a nightly',
	'forge.withdraw': 'Withdraw a release'
};

/** An action's name in a sentence or the Live feed. */
export function actionLabel(kind: string): string {
	return LABEL[kind as ActionKind] ?? kind;
}
