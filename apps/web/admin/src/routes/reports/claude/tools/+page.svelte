<!-- Claude, Tools: each tool of the bridge Claude called in the period, the ones that fail most
     first: its calls, the share that failed (marked above the hub's mark), its median time, and
     its most frequent failure. -->
<script lang="ts">
	import { page } from '$app/state';
	import { messageOf } from '#lib/api/client.ts';
	import { claudeApi, type ClaudeTool } from '#lib/claude.ts';
	import { daysOf, ms, percent } from '#lib/telemetry.ts';
	import { Panel, Pill, Table } from '#lib/ui/index.ts';

	const days = $derived(daysOf(page.url.searchParams));
	let list = $state<{ failing_above: number; tools: ClaudeTool[] } | null>(null);
	let error = $state<string | null>(null);

	$effect(() => {
		const asked = days;
		claudeApi.tools(asked).then(
			(result) => {
				if (asked !== days) return;
				list = result;
				error = null;
			},
			(failure) => {
				if (asked === days) error = messageOf(failure);
			}
		);
	});
</script>

<svelte:head>
	<title>Tools · Claude · rustcraft hub admin</title>
</svelte:head>

{#if error}
	<p class="form-error" role="alert">{error}</p>
{:else if !list}
	<p class="empty" aria-live="polite">Loading…</p>
{:else if list.tools.length === 0}
	<p class="empty">No tool was called in this period.</p>
{:else}
	<Panel title="Each tool" flush>
		<Table label="Each tool" minWidth={760}>
			<thead>
				<tr>
					<th scope="col">Tool</th>
					<th scope="col" class="num">Calls</th>
					<th scope="col" class="num">Failed</th>
					<th scope="col" class="num">Median</th>
					<th scope="col">Most frequent failure</th>
				</tr>
			</thead>
			<tbody>
				{#each list.tools as tool (tool.tool)}
					<tr>
						<td class="mono-small">{tool.tool}</td>
						<td class="num">{tool.calls}</td>
						<td class="num">
							{#if tool.failing}<Pill tone="danger">{percent(tool.failure_rate)}</Pill>{:else}{percent(
									tool.failure_rate
								)}{/if}
						</td>
						<td class="num nowrap">{tool.median_ms === null ? '—' : `${ms(tool.median_ms, 0)} ms`}</td>
						<td>{tool.top_failure || '—'}</td>
					</tr>
				{/each}
			</tbody>
		</Table>
		{#snippet footer()}
			A tool that fails more than {percent(list?.failing_above ?? 0)} of its calls is marked: that is where
			a prompt or a tool needs work first.
		{/snippet}
	</Panel>
{/if}
