<!-- Claude, Requests: the requests of the period, the last first, filtered by kind (`?kind=`) and to
     those with a signal (`?signals=1`). -->
<script lang="ts">
	import { page } from '$app/state';
	import { messageOf } from '#lib/api/client.ts';
	import ClaudeRequests from '#lib/components/ClaudeRequests.svelte';
	import { KINDS, claudeApi, kindLabel, type ClaudeRequest } from '#lib/claude.ts';
	import { daysOf } from '#lib/telemetry.ts';
	import { setQuery } from '#lib/url.ts';
	import { Chip } from '#lib/ui/index.ts';

	const days = $derived(daysOf(page.url.searchParams));
	const kind = $derived(page.url.searchParams.get('kind') ?? '');
	const signals = $derived(page.url.searchParams.get('signals') === '1');

	let list = $state<{ requests: ClaudeRequest[]; limit: number } | null>(null);
	let error = $state<string | null>(null);

	$effect(() => {
		const asked = `${days} ${kind} ${signals}`;
		const now = () => `${days} ${kind} ${signals}`;
		claudeApi.requests({ days, kind: kind || undefined, signals }).then(
			(result) => {
				if (asked !== now()) return;
				list = result;
				error = null;
			},
			(failure) => {
				if (asked === now()) error = messageOf(failure);
			}
		);
	});
</script>

<svelte:head>
	<title>Requests · Claude · rustcraft hub admin</title>
</svelte:head>

<div class="filters">
	<div class="chips" role="group" aria-label="Kind of request">
		<Chip color="var(--mode-claude)" pressed={kind === ''} onclick={() => setQuery({ kind: null })}>All</Chip>
		{#each KINDS as each (each)}
			<Chip color="var(--mode-claude)" pressed={kind === each} onclick={() => setQuery({ kind: each })}
				>{kindLabel(each)}</Chip
			>
		{/each}
	</div>
	<Chip color="var(--danger)" pressed={signals} onclick={() => setQuery({ signals: signals ? null : '1' })}
		>With signals only</Chip
	>
</div>

{#if error}
	<p class="form-error" role="alert">{error}</p>
{:else if !list}
	<p class="empty" aria-live="polite">Loading…</p>
{:else if list.requests.length === 0}
	<p class="empty">No request of this kind in the period.</p>
{:else}
	{#if list.requests.length >= list.limit}
		<p class="faint">The latest {list.limit}.</p>
	{/if}
	<ClaudeRequests requests={list.requests} label="Requests" />
{/if}

<style>
	.filters {
		display: flex;
		flex-wrap: wrap;
		gap: 6px 20px;
		align-items: center;
	}
	.chips {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}
</style>
