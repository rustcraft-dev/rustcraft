// What an action asks before it is sent (src/lib/actions.ts).
import { expect, test } from 'bun:test';
import { blockedBy, confirmWord, GITHUB_KINDS } from '../src/lib/actions.ts';
import type { ActionKind } from '../src/lib/api/requests.ts';

test('a destructive action asks for its word, its dry run does not', () => {
	for (const kind of ['cache.purge', 'container.restart', 'forge.withdraw', 'forge.restore', 'release.cancel', 'release.start'] as ActionKind[])
		expect(confirmWord(kind, '0.30')).not.toBeNull();
	expect(confirmWord('nightly.pause')).toBeNull();
	expect(confirmWord('forge.gc', 'run')).not.toBeNull();
	expect(confirmWord('forge.gc', 'dry-run')).toBeNull();
	expect(confirmWord('nightly.start')).toBeNull();
});

test('an action is blocked while one of its family is under way, not once it ended', () => {
	const running = [{ kind: 'sites.rebuild', target: 'site', state: 'running' as const }];
	expect(blockedBy('sites.rebuild', running, null)).not.toBeNull();
	expect(blockedBy('timer.run', running, null)).toBeNull();
	// the hub answers 409 for any action of the VPS of the same family
	const timer = [{ kind: 'timer.run', target: 'backup', state: 'queued' as const }];
	expect(blockedBy('timer.pause', timer, null)).not.toBeNull();
	expect(blockedBy('sites.rebuild', [{ ...running[0], state: 'done' as const }], null)).toBeNull();
	expect(blockedBy('sites.rebuild', [{ ...running[0], state: 'failed' as const }], null)).toBeNull();
});

test('a pause of the auto-update waits for a resume under way', () => {
	expect(blockedBy('autoupdate.pause', [{ kind: 'autoupdate.resume', target: '', state: 'queued' }], null)).not.toBeNull();
});

test('without the GitHub token only the actions of GitHub are blocked, with its reason', () => {
	const why = 'no token';
	for (const kind of GITHUB_KINDS) expect(blockedBy(kind, [], why)).toBe(why);
	expect(blockedBy('sites.rebuild', [], why)).toBeNull();
});

test('an action of GitHub under way blocks nothing: the hub counts only those of the VPS', () => {
	const releasing = [{ kind: 'release.start', target: '0.30', state: 'running' as const }];
	expect(blockedBy('forge.gc', releasing, null)).toBeNull();
	expect(blockedBy('forge.withdraw', releasing, null)).toBeNull();
});
