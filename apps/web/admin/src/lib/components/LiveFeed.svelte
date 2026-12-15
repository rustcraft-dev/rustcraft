<!-- The panel "Live": the actions asked from Ship and Machine as they run, the latest first,
     from `requests` (requests.svelte.ts), which the topic `actions` keeps fresh. The Audit page
     keeps them for good. -->
<script lang="ts">
	import { resolve } from '$app/paths';
	import { Panel } from '#lib/ui/index.ts';
	import { actionLabel } from '#lib/actions.ts';
	import type { ActionKind, ActionState } from '#lib/api/requests.ts';
	import { fullTime, when } from '#lib/format.ts';
	import { requests } from '#lib/requests.svelte.ts';

	let {
		kinds,
		limit = 8,
		note = 'every action of this page, as it runs'
	}: {
		/** Only the actions whose kind starts with one of these (`forge.`, `sites.rebuild`). */
		kinds?: string[];
		limit?: number;
		note?: string;
	} = $props();

	const shown = $derived(
		requests.actions
			.filter((action) => !kinds || kinds.some((kind) => action.kind.startsWith(kind)))
			.slice(0, limit)
	);

	const WORD: Record<ActionState, string> = {
		queued: 'waiting',
		running: 'running',
		done: 'done',
		failed: 'failed'
	};
</script>

<Panel title="Live" {note}>
	{#if shown.length === 0}
		<p class="muted">No action asked yet.</p>
	{:else}
		<ol class="feed" aria-live="polite" aria-label="The last actions">
			{#each shown as action (action.id)}
				<li>
					<time class="at" datetime={new Date(action.at * 1000).toISOString()} title={fullTime(action.at)}
						>{when(action.at)}</time
					>
					<span class="kind">{actionLabel(action.kind as ActionKind)}{action.target ? ` · ${action.target}` : ''}</span>
					<span class="state" data-state={action.state}>{WORD[action.state] ?? action.state}</span>
					<span class="line">{action.line ?? ''}{action.by ? ` (${action.by})` : ''}</span>
				</li>
			{/each}
		</ol>
	{/if}
	{#snippet footer()}<a href={resolve('/insight/audit')}>Every action, in Audit</a>{/snippet}
</Panel>

<style>
	.feed {
		display: flex;
		flex-direction: column;
		gap: 6px;
		margin: 0;
		padding: 12px 14px;
		list-style: none;
		background: var(--side);
		font-family: var(--mono);
		font-size: 13px;
		color: var(--fg-2);
	}
	.feed li {
		display: flex;
		flex-wrap: wrap;
		gap: 4px 12px;
		min-width: 0;
	}
	.at {
		color: var(--faint);
	}
	.kind {
		color: var(--fg);
	}
	.state[data-state='done'] {
		color: var(--ok);
	}
	.state[data-state='failed'] {
		color: var(--danger);
	}
	.state[data-state='running'],
	.state[data-state='queued'] {
		color: var(--warn);
	}
	.line {
		flex: 1 1 200px;
		min-width: 0;
		overflow-wrap: anywhere;
	}
</style>
