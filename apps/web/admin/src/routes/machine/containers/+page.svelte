<!-- Machine › Containers: every container of the compose project, what it is, its state, its
     memory, and a way to its logs. -->
<script lang="ts">
	import { onMount } from 'svelte';
	import { resolve } from '$app/paths';
	import { Button, LinkButton, PageHeader, Panel, Table } from '#lib/ui/index.ts';
	import { messageOf } from '#lib/api/index.ts';
	import { bytes, machineApi, type MachinePage } from '#lib/api/machine.ts';
	import { kindOf, restartTarget, stateTone, stateWord, upFor } from '#lib/containers.ts';
	import ActionButton from '#lib/components/ActionButton.svelte';
	import { onTopics } from '#lib/live.svelte.ts';
	import { requests, useRequests } from '#lib/requests.svelte.ts';

	let machine = $state<MachinePage | null>(null);
	let error = $state<string | null>(null);
	let loading = $state(false);

	let latest = 0;
	async function load() {
		const ticket = ++latest;
		loading = true;
		try {
			const next = await machineApi.machine();
			if (ticket !== latest) return;
			machine = next;
			error = null;
		} catch (failure) {
			if (ticket === latest) error = messageOf(failure);
		} finally {
			if (ticket === latest) loading = false;
		}
	}
	onMount(load);
	onTopics(['update', 'realms'], load);
	useRequests();

	const probe = $derived(machine?.probe ?? null);
	const overview = $derived(probe?.overview ?? null);
	const worlds = $derived(new Map((machine?.worlds ?? []).map((world) => [world.container, world])));
	const rows = $derived(
		(overview?.containers ?? []).map((container) => ({ container, kind: kindOf(container, worlds) }))
	);

	function logsOf(name: string): string {
		return `${resolve('/machine/logs')}?logs=${encodeURIComponent(name)}`;
	}
</script>

<svelte:head>
	<title>Containers · Rustcraft hub admin</title>
</svelte:head>

<div class="page">
	<PageHeader
		eyebrow="Machine"
		mode="machine"
		title="Containers"
		subtitle="What Docker runs on the machine: the hub, its database, the agent and the worlds."
	>
		{#snippet actions()}<Button onclick={load} disabled={loading}>Refresh</Button>{/snippet}
	</PageHeader>

	{#if error}
		<p class="card form-error" role="alert">{error}</p>
	{/if}

	{#if machine}
		{#if !probe?.installed}
			<Panel title="Probe not installed">
				<p class="muted">
					The machine's probe lists the containers. It is not installed here, or its socket is not
					mounted: see “The machine's probe” in apps/hub/README.md.
				</p>
			</Panel>
		{:else if probe.error || !overview}
			<p class="card form-error" role="alert">The probe did not answer: {probe.error ?? 'no overview'}</p>
		{:else}
			<Panel title="Containers" note="compose project of the hub" flush>
				{#if overview.docker_error}
					<p class="empty form-error" role="alert">Docker did not answer: {overview.docker_error}</p>
				{:else if rows.length === 0}
					<p class="empty">No container of the project.</p>
				{:else}
					<Table label="Containers" minWidth={680}>
						<thead>
							<tr>
								<th scope="col">Container</th>
								<th scope="col">What it is</th>
								<th scope="col">State</th>
								<th scope="col" class="num">Memory</th>
								<th scope="col">Up for</th>
								<th scope="col"><span class="visually-hidden">Actions</span></th>
							</tr>
						</thead>
						<tbody>
							{#each rows as { container, kind } (container.name)}
								{@const target = restartTarget(container)}
								<tr>
									<th scope="row" class="mono-small">{container.name}</th>
									<td>
										<span class="what"
											><span class="swatch" aria-hidden="true" style:background={kind.color}></span>{kind.what}</span
										>
									</td>
									<td><span class="state" data-tone={stateTone(container)}>{stateWord(container)}</span></td>
									<td class="num nowrap">{bytes(container.memory)}</td>
									<td class="nowrap">{container.state === 'running' ? upFor(container) : '—'}</td>
									<td class="actions">
										<span class="buttons">
											<LinkButton size="sm" href={logsOf(container.name)} aria-label="Logs of {container.name}"
												>Logs</LinkButton
											>
											{#if target}
												<ActionButton
													variant="destructive"
													blocked={requests.blocked('container.restart')}
													onclick={() =>
														requests.run({
															kind: 'container.restart',
															target,
															title: `Restart ${target}?`,
															description: `Docker restarts ${container.name}. The worlds keep running; none starts or stops until it is back, in a few seconds.`,
															confirmLabel: 'Restart'
														})}>Restart…<span class="visually-hidden"> {target}</span></ActionButton
												>
											{/if}
										</span>
									</td>
								</tr>
							{/each}
						</tbody>
					</Table>
				{/if}
			</Panel>
		{/if}
	{:else if !error}
		<p class="muted" aria-live="polite">Loading…</p>
	{/if}
</div>

<style>
	.buttons {
		display: inline-flex;
		gap: 8px;
	}
	.what {
		display: inline-flex;
		align-items: center;
	}
	.swatch {
		display: inline-block;
		width: 9px;
		height: 9px;
		margin-right: 7px;
		flex: none;
	}
	.state[data-tone='ok'] {
		color: var(--ok);
	}
	.state[data-tone='warn'] {
		color: var(--warn);
	}
	.state[data-tone='off'] {
		color: var(--muted);
	}
</style>
