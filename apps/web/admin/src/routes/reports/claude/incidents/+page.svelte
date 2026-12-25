<!-- Claude, Incidents: the incidents of the bodies Claude played in the period (stuck, dead),
     grouped by what the body was after and why it stopped, the most frequent first, each with a
     request it happened in. -->
<script lang="ts">
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { useRead } from '#lib/reader.svelte.ts';
	import { claudeApi } from '#lib/claude.ts';
	import { daysOf } from '#lib/telemetry.ts';
	import { Panel, Table } from '#lib/ui/index.ts';

	const days = $derived(daysOf(page.url.searchParams));
	const read = useRead(() => claudeApi.incidents(days));
	const incidents = $derived(read.data?.incidents ?? null);
</script>

<svelte:head>
	<title>Incidents · Claude · rustcraft hub admin</title>
</svelte:head>

{#if read.error}
	<p class="form-error" role="alert">{read.error}</p>
{:else if !incidents}
	<p class="empty" aria-live="polite">Loading…</p>
{:else if incidents.length === 0}
	<p class="empty">No body played by Claude got stuck or died in this period.</p>
{:else}
	<Panel title="Incidents of bodies played by Claude, by what they wanted and why they stopped" flush>
		<Table label="Incidents" minWidth={760}>
			<thead>
				<tr>
					<th scope="col">Incident</th>
					<th scope="col">What it wanted</th>
					<th scope="col">Why it stopped</th>
					<th scope="col" class="num">Times</th>
					<th scope="col" class="num">Players</th>
					<th scope="col">Example</th>
				</tr>
			</thead>
			<tbody>
				{#each incidents as incident (`${incident.goal} ${incident.reason}`)}
					<tr>
						<td>
							{incident.type || '—'}{#if incident.summary}<div class="faint small">{incident.summary}</div>{/if}
						</td>
						<td>{incident.goal || '—'}</td>
						<td>{incident.reason || '—'}</td>
						<td class="num">{incident.times}</td>
						<td class="num">{incident.players}</td>
						<td class="nowrap">
							<a href={resolve('/reports/claude/requests/[id]', { id: String(incident.example) })}
								>Request #{incident.example}</a
							>
						</td>
					</tr>
				{/each}
			</tbody>
		</Table>
	</Panel>
{/if}
