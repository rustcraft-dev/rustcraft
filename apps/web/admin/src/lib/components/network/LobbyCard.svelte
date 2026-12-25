<script lang="ts">
	import { Button } from '@ui-sdk/svelte/button';
	import { toast } from '@ui-sdk/svelte/toast';
	import { ask } from '#lib/confirm.ts';
	import { clock, plural } from '#lib/format.ts';
	import { duration, LOBBY_LABEL, LOBBY_TONE, networkApi, type NetworkOverview } from '#lib/api/official.ts';
	import { useCommands } from '#lib/palette.svelte.ts';
	import { Panel, Pill } from '#lib/ui/index.ts';

	let {
		overview,
		reload,
		wake
	}: { overview: NetworkOverview; reload: () => unknown; wake: () => unknown } = $props();

	const lobby = $derived(overview.lobby);
	const sleep = $derived(overview.sleep);
	const awake = $derived(lobby.state === 'open' || lobby.state === 'starting');

	/** Why it sleeps, or how it fared. */
	const why = $derived.by(() => {
		switch (lobby.state) {
			case 'asleep':
				if (lobby.since === null) return 'No lobby has run yet · wakes when a player joins';
				if (lobby.idle_stopped_after !== null)
					return `Stopped at ${clock(lobby.since)} after ${duration(lobby.idle_stopped_after)} without a player · wakes when a player joins`;
				return `Stopped at ${clock(lobby.since)} · wakes when a player joins`;
			case 'failed':
				return `Failed at ${lobby.since === null ? '?' : clock(lobby.since)}${lobby.failed_reason ? `: ${lobby.failed_reason}` : ''} · the next player starts another`;
			case 'starting':
				return 'Its server is starting; players wait for it.';
			case 'stopping':
				return 'Its server is stopping.';
			case 'open':
				return `${plural(lobby.lobbies, 'lobby', 'lobbies')} open · sleeps after ${duration(sleep.idle_seconds)} without a player`;
		}
	});

	// Sleep settings

	let editing = $state(false);
	let idleMinutes = $state(10);
	let graceSeconds = $state(30);

	function edit() {
		idleMinutes = Math.round(sleep.idle_seconds / 60);
		graceSeconds = sleep.ending_grace_seconds;
		editing = true;
	}

	async function saveSleep(event: SubmitEvent) {
		event.preventDefault();
		const idle = Math.round(idleMinutes * 60);
		const ok = await ask({
			title: 'Change when the network sleeps?',
			description: `Lobbies and games stop after ${duration(idle)} without a player, and a game whose round ended after ${graceSeconds} s. The monitor uses it at its next check.`,
			confirmLabel: 'Save',
			run: () => networkApi.setSleep(idle, graceSeconds)
		});
		if (ok) {
			editing = false;
			toast.success('Saved.');
			await reload();
		}
	}

	useCommands('network:lobby', () =>
		awake
			? []
			: [
					{
						id: 'network:wake',
						label: 'Wake the lobby',
						group: 'Official server',
						hint: LOBBY_LABEL[lobby.state],
						keywords: ['start', 'lobby', 'official'],
						run: wake
					}
				]
	);
</script>

<Panel title="Lobby and its sleep">
	{#snippet aside()}
		<Pill tone={LOBBY_TONE[lobby.state]}>{LOBBY_LABEL[lobby.state]}</Pill>
		{#if !awake}
			<Button data-variant="solid" onclick={wake}>Wake it now</Button>
		{/if}
	{/snippet}
	<p class="muted">{why}</p>
	<dl class="facts">
		<dt>Players</dt>
		<dd>{lobby.players} in lobbies · {overview.players} on the network</dd>
		<dt>Slots</dt>
		<dd>{overview.slots_used} of {overview.slots} in use</dd>
		<dt>Sleeps after</dt>
		<dd>
			{#if editing}
				<form class="sleep-form" onsubmit={saveSleep}>
					<label>
						<span>Without a player</span>
						<input
							class="plain-input"
							type="number"
							min={sleep.idle_bounds[0] / 60}
							max={sleep.idle_bounds[1] / 60}
							step="1"
							required
							bind:value={idleMinutes}
						/> min
					</label>
					<label>
						<span>Round over</span>
						<input
							class="plain-input"
							type="number"
							min={sleep.ending_grace_bounds[0]}
							max={sleep.ending_grace_bounds[1]}
							step="1"
							required
							bind:value={graceSeconds}
						/> s
					</label>
					<Button type="submit" data-variant="solid">Save</Button>
					<Button type="button" onclick={() => (editing = false)}>Cancel</Button>
				</form>
				<span class="faint"
					>Defaults: {duration(sleep.default_idle_seconds)}, {sleep.default_ending_grace_seconds} s. Realms
					keep theirs.</span
				>
			{:else}
				{duration(sleep.idle_seconds)} without a player · {sleep.ending_grace_seconds} s once a round is over
				<Button onclick={edit}>Change</Button>
			{/if}
		</dd>
	</dl>
</Panel>

<style>
	.sleep-form {
		display: flex;
		flex-wrap: wrap;
		gap: 8px 12px;
		align-items: center;
	}
	.sleep-form label {
		display: inline-flex;
		gap: 6px;
		align-items: center;
	}
	.sleep-form label span {
		color: var(--muted);
	}
	input[type='number'] {
		width: 6em;
	}
</style>
