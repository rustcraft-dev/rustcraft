<!-- Reports › Senders: who sends what. Each account whose games send their performance or their
     Claude reports, or that turned one on: what its switch and its games say, when it last sent,
     what the hub holds of it. It only shows; what was sent goes with its time, or with the account. -->
<script lang="ts">
	import { messageOf } from '#lib/api/client.ts';
	import Time from '#lib/components/Time.svelte';
	import { claudeApi, megabytes, senderState, type SenderList } from '#lib/claude.ts';
	import { plural } from '#lib/format.ts';
	import { PageHeader, Panel, Pill, Stat, Table } from '#lib/ui/index.ts';

	let list = $state<SenderList | null>(null);
	let error = $state<string | null>(null);

	$effect(() => {
		claudeApi.senders().then(
			(result) => {
				list = result;
				error = null;
			},
			(failure) => {
				error = messageOf(failure);
			}
		);
	});
</script>

<svelte:head>
	<title>Senders · Reports · rustcraft hub admin</title>
</svelte:head>

<div class="page">
	<PageHeader
		eyebrow="Reports"
		title="Senders"
		subtitle="Who sends what, and what the hub keeps of it. Claude reports are kept 30 days, crashes 90, snapshots 14; deleting an account deletes what it sent."
	/>
	{#if error}
		<p class="form-error" role="alert">{error}</p>
	{:else if !list}
		<p class="empty" aria-live="polite">Loading…</p>
	{:else}
		<div class="stats">
			<Stat label="Send performance" value={list.performance} unit="players" note="with an account" />
			<Stat label="Send Claude reports" value={list.claude} unit="players" />
			<Stat label="Held" value={megabytes(list.held_bytes)} note="Claude reports and snapshots" />
			<Stat
				label="With no account"
				value={list.anonymous_installations}
				note={plural(list.anonymous_installations, 'installation') + ' send performance only'}
			/>
		</div>
		<Panel flush label="Senders">
			{#if list.senders.length === 0}
				<p class="empty">No account sends anything.</p>
			{:else}
				<Table label="Senders" minWidth={820}>
					<thead>
						<tr>
							<th scope="col">Player</th>
							<th scope="col">Performance and crashes</th>
							<th scope="col">Claude reports</th>
							<th scope="col">Last sent</th>
							<th scope="col" class="num">Requests held</th>
							<th scope="col" class="num">Held</th>
						</tr>
					</thead>
					<tbody>
						{#each list.senders as sender (sender.account)}
							{@const performance = senderState(sender.performance.state)}
							{@const claude = senderState(sender.claude.state)}
							{@const last = Math.max(sender.performance.last_sent ?? 0, sender.claude.last_sent ?? 0)}
							<tr>
								<td>{sender.player}</td>
								<td><Pill tone={performance.tone}>{performance.label}</Pill></td>
								<td><Pill tone={claude.tone}>{claude.label}</Pill></td>
								<td class="nowrap"><Time at={last > 0 ? last : null} /></td>
								<td class="num">{sender.claude.requests}</td>
								<td class="num nowrap">{megabytes(sender.claude.bytes + sender.performance.snapshot_bytes)}</td>
							</tr>
						{/each}
					</tbody>
				</Table>
			{/if}
		</Panel>
		<p class="faint small">
			“Account” follows the switch of the player's account page; “On, in the game” means a game of
			theirs sends whatever the account says. Performance held counts its snapshots only.
		</p>
	{/if}
</div>

<style>
	.stats {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(190px, 1fr));
		gap: 12px;
	}
</style>
