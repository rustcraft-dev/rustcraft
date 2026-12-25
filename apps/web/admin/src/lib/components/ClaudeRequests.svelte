<!-- A table of requests made to /claude: when, who, the kind, the message, how it ended, its time,
     its cost and its signals. The message opens the request's page. -->
<script lang="ts">
	import { resolve } from '$app/paths';
	import Time from '#lib/components/Time.svelte';
	import { dollars, kindLabel, outcomeOf, signalLabel, type ClaudeRequest } from '#lib/claude.ts';
	import { waitText } from '#lib/format.ts';
	import { Pill, Table } from '#lib/ui/index.ts';

	let { requests, label }: { requests: ClaudeRequest[]; label: string } = $props();
</script>

<Table {label} minWidth={960}>
	<thead>
		<tr>
			<th scope="col">When</th>
			<th scope="col">Who</th>
			<th scope="col">Kind</th>
			<th scope="col">Request</th>
			<th scope="col">Outcome</th>
			<th scope="col" class="num">Time</th>
			<th scope="col" class="num">Cost</th>
			<th scope="col">Signals</th>
		</tr>
	</thead>
	<tbody>
		{#each requests as request (request.id)}
			{@const outcome = outcomeOf(request.outcome)}
			<tr>
				<td class="nowrap"><Time at={request.started_at} /></td>
				<td>{request.player ?? '—'}</td>
				<td class="nowrap">{kindLabel(request.kind)}</td>
				<td class="message">
					<a href={resolve('/reports/claude/requests/[id]', { id: String(request.id) })}>« {request.message} »</a>
				</td>
				<td><Pill tone={outcome.tone}>{outcome.label}</Pill></td>
				<td class="num nowrap">{waitText(request.duration_ms / 1000)}</td>
				<td class="num nowrap">{dollars(request.cost_usd)}</td>
				<td>
					<div class="signals">
						{#each request.signals as signal (signal)}<Pill tone="warn" dot={false}>{signalLabel(signal)}</Pill>{:else}<span
								class="faint">—</span
							>{/each}
					</div>
				</td>
			</tr>
		{/each}
	</tbody>
</Table>

<style>
	.message {
		max-width: 360px;
		overflow-wrap: anywhere;
	}
	.signals {
		display: flex;
		flex-wrap: wrap;
		gap: 4px;
	}
</style>
