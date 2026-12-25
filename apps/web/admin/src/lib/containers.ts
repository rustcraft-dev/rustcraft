// What each container of the machine is, for Machine › Services (the memory by what uses it) and
// Machine › Containers (the table): read from the worlds the hub knows and from the names.

import type { Container, World } from './api/machine.ts';
import type { ActionAsk } from './requests.svelte.ts';
import type { Tone } from './ui/modes.ts';

export type ContainerGroup = 'realm' | 'lobby' | 'game' | 'database' | 'hub';

export interface ContainerKind {
	group: ContainerGroup;
	/** What it is, in a row of the table. */
	what: string;
	/** Its slice of the memory bar: worlds alone, the games by name, the rest together. */
	slice: string;
	color: string;
	world: World | null;
}

/** The order of the slices of the memory bar. */
export const GROUP_ORDER: readonly ContainerGroup[] = ['realm', 'lobby', 'game', 'database', 'hub'];

/** The containers a `container.restart` may name (the hub refuses the others: not the hub, not
 * the database). */
export const RESTARTABLE: readonly string[] = ['realm-agent'];

/** The id a restart names for `container`, or null when it cannot be restarted from here. */
export function restartTarget(container: Container): string | null {
	// compose names it `<project>-realm-agent-1`
	return RESTARTABLE.find((id) => container.name.includes(id)) ?? null;
}

/** The restart of the container `name`, by its id `target`. */
export function restart(name: string, target: string): ActionAsk {
	return {
		kind: 'container.restart',
		target,
		title: `Restart ${target}?`,
		description: `Docker restarts ${name}. The worlds keep running; none starts or stops until it is back, in a few seconds.`,
		confirmLabel: 'Restart'
	};
}

export function kindOf(container: Container, worlds: Map<string, World>): ContainerKind {
	const world = worlds.get(container.name) ?? null;
	if (world?.kind === 'hosted')
		return { group: 'realm', what: `Realm · ${world.name}`, slice: `Realm ${world.name}`, color: 'var(--mode-realms)', world };
	if (world?.kind === 'lobby')
		return { group: 'lobby', what: 'Official server · lobby', slice: 'Lobby', color: 'var(--mode-official)', world };
	if (world?.kind === 'game') {
		const game = world.game ?? world.name;
		return { group: 'game', what: `Official server · ${game}`, slice: game, color: 'var(--mode-official)', world };
	}
	const hub = (what: string): ContainerKind => ({ group: 'hub', what, slice: 'Hub, agent, other', color: 'var(--mode-hub-label)', world: null });
	if (container.kind === 'realm')
		return { group: 'realm', what: 'A world the hub no longer knows', slice: 'Other worlds', color: 'var(--mode-realms)', world: null };
	const name = container.name;
	if (/realm-agent/.test(name)) return hub('Starts and stops worlds');
	if (/(^|[-_])db([-_]|$)|postgres/.test(name))
		return { group: 'database', what: 'The database', slice: 'Database', color: 'var(--mode-hub)', world: null };
	if (/probe/.test(name)) return hub('The machine’s probe');
	if (/caddy/.test(name)) return hub('The web server');
	if (/hub/.test(name)) return hub('The hub');
	return hub(container.image);
}

/** `2 days` out of Docker's `Up 2 days (healthy)`. */
export function upFor(container: Container): string {
	const match = /^Up (.+?)( \(.*\))?$/.exec(container.status);
	return match ? match[1] : container.status;
}

export function stateTone(container: Container): Tone {
	if (container.state === 'running') return /unhealthy/.test(container.status) ? 'warn' : 'ok';
	return container.state === 'exited' ? 'off' : 'warn';
}

export function stateWord(container: Container): string {
	if (container.state !== 'running') return container.state;
	if (/\(healthy\)/.test(container.status)) return 'Healthy';
	if (/unhealthy/.test(container.status)) return 'Unhealthy';
	return 'Running';
}
