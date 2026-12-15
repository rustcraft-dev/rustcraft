<!-- Machine › Logs: the last lines of a container, filtered by level and text. `?logs=<name>`
     opens on one (the Official server and Containers link here). -->
<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import { Button, PageHeader } from '#lib/ui/index.ts';
	import { messageOf } from '#lib/api/index.ts';
	import { machineApi } from '#lib/api/machine.ts';
	import LogViewer from '#lib/components/LogViewer.svelte';
	import { onTopics } from '#lib/live.svelte.ts';
	import { useCommands } from '#lib/palette.svelte.ts';
	import { setQuery } from '#lib/url.ts';

	let names = $state<string[] | null>(null);
	let error = $state<string | null>(null);
	let loading = $state(false);
	let container = $state(page.url.searchParams.get('logs') ?? '');

	async function load() {
		loading = true;
		try {
			const machine = await machineApi.machine();
			const overview = machine.probe.overview;
			names = overview?.containers.map((item) => item.name) ?? [];
			error = machine.probe.installed
				? (machine.probe.error ?? overview?.docker_error ?? null)
				: 'The machine’s probe is not installed: no container to read (apps/hub/README.md).';
		} catch (failure) {
			error = messageOf(failure);
		} finally {
			loading = false;
		}
	}
	onMount(load);
	onTopics(['realms', 'update'], load);

	/** The containers listed, and the one asked by the link if it is gone. */
	const choices = $derived(
		names === null ? [] : container && !names.includes(container) ? [container, ...names] : names
	);
	$effect(() => {
		if (!container && choices.length > 0) container = choices[0];
	});
	// the address follows the choice, so that it can be shared
	$effect(() => {
		if (container && container !== page.url.searchParams.get('logs')) setQuery({ logs: container });
	});

	useCommands('logs', () =>
		(names ?? []).map((name) => ({
			id: `machine:logs:${name}`,
			label: `Logs ${name}`,
			group: 'Logs',
			keywords: ['logs', 'journal', 'container'],
			run: () => (container = name)
		}))
	);
</script>

<svelte:head>
	<title>Logs · Rustcraft hub admin</title>
</svelte:head>

<div class="page">
	<PageHeader eyebrow="Machine" mode="machine" title="Logs" subtitle="The last lines of a container of the machine.">
		{#snippet actions()}<Button onclick={load} disabled={loading}>Refresh</Button>{/snippet}
	</PageHeader>

	{#if error}
		<p class="card form-error" role="alert">{error}</p>
	{/if}

	{#if names === null && !error}
		<p class="muted" aria-live="polite">Loading…</p>
	{:else if choices.length === 0}
		{#if !error}<p class="card muted">No container to read.</p>{/if}
	{:else}
		<section class="card flush" aria-label="Logs of a container">
			<LogViewer containers={choices} bind:container />
		</section>
	{/if}
</div>
