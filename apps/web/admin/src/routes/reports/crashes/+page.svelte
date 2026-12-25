<!-- Reports › Crashes: every crash the games and the servers sent in the period, by cause, the
     causes with the latest crash first, each one's runs under it. A run opens its whole report,
     in plain text. It was a tab of Performance; its old address leads here (moved.ts). -->
<script lang="ts">
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { useRead } from '#lib/reader.svelte.ts';
	import PeriodChips from '#lib/components/PeriodChips.svelte';
	import Time from '#lib/components/Time.svelte';
	import { plural } from '#lib/format.ts';
	import { LinkButton, PageHeader, Panel, Stat, Table } from '#lib/ui/index.ts';
	import {
		crashHref,
		daysOf,
		digestHref,
		percent,
		span,
		telemetryApi,
		type Crash
	} from '#lib/telemetry.ts';

	const days = $derived(daysOf(page.url.searchParams));

	const read = useRead(() => telemetryApi.crashes(days));
	const list = $derived(read.data);

	const causes = $derived.by(() => {
		const by = new Map<string, Crash[]>();
		for (const crash of list?.crashes ?? []) {
			const runs = by.get(crash.signature);
			if (runs) runs.push(crash);
			else by.set(crash.signature, [crash]);
		}
		return [...by];
	});

	function who(crash: Crash): string {
		return crash.realm ?? crash.player ?? crash.installation?.slice(0, 8) ?? '—';
	}

	/** The runs that ended without a crash; the crashes listed are the latest `limit` at most. */
	const crashFree = $derived(
		list && list.runs > 0 ? Math.max(0, list.runs - list.crashes.length) / list.runs : null
	);
	const players = $derived(new Set((list?.crashes ?? []).map((crash) => crash.realm ?? crash.player ?? crash.installation)).size);
</script>

<svelte:head>
	<title>Crashes · Reports · rustcraft hub admin</title>
</svelte:head>

<div class="page">
<PageHeader
	eyebrow="Reports"
	mode="perf"
	title="Crashes"
	subtitle="Every crash the games and the servers sent, grouped by cause. Each report holds the stacks and the end of the log."
>
	{#snippet actions()}
		<LinkButton href={digestHref(days)} external title="The period in plain text, for an agent">Digest for an agent</LinkButton>
	{/snippet}
	<PeriodChips mode="perf" />
</PageHeader>

{#if list && !read.error}
	<div class="tiles">
		<Stat label="Crashes" value={list.crashes.length} note={plural(causes.length, 'cause', 'causes')} />
		<Stat label="Runs reported" value={list.runs} note={plural(players, 'sender', 'senders') + ' crashed'} />
		<Stat label="Crash-free runs" value={percent(crashFree)} note="of the period" />
	</div>
{/if}

{#if read.error}
	<p class="form-error" role="alert">{read.error}</p>
{:else if !list}
	<p class="empty" aria-live="polite">Loading…</p>
{:else}
	<p class="faint">
		{plural(list.crashes.length, 'crash', 'crashes')}{list.crashes.length >= list.limit
			? `, the latest ${list.limit}`
			: ''}, {plural(causes.length, 'cause', 'causes')}, {plural(list.runs, 'run', 'runs')} reported.
	</p>
	{#each causes as [signature, crashes] (signature)}
		<Panel title={signature} count={crashes.length} flush>
			<Table label={signature} minWidth={900}>
				<thead>
					<tr>
						<th scope="col">When</th>
						<th scope="col">Who</th>
						<th scope="col">Outcome</th>
						<th scope="col">System</th>
						<th scope="col">GPU</th>
						<th scope="col">Build</th>
						<th scope="col" class="num">Ran for</th>
						<th scope="col">Report</th>
					</tr>
				</thead>
				<tbody>
					{#each crashes as crash (crash.run)}
						<tr>
							<td class="nowrap"><Time at={crash.ended_at} /></td>
							<td>
								{who(crash)}{#if crash.realm}<span class="faint">{' · server'}</span>{/if}
							</td>
							<td title={crash.reason}>
								{crash.outcome}{#if crash.exit_code !== null}<span class="faint"
										>{` (${crash.exit_code})`}</span
									>{/if}
							</td>
							<td title={crash.platform}>{crash.os === 'unknown' ? crash.platform : crash.os}</td>
							<td>{crash.gpu}</td>
							<td class="mono-small">{crash.build_version} {crash.build_commit}</td>
							<td class="num nowrap">{span(crash.ended_at - crash.started_at)}</td>
							<td class="nowrap">
								<LinkButton href={crashHref(crash.run)} external>Report</LinkButton>
								{#if crash.session && !crash.realm}
									<a href={resolve('/reports/performance/sessions/[id]', { id: crash.session })}>Session</a>
								{/if}
							</td>
						</tr>
					{/each}
				</tbody>
			</Table>
		</Panel>
	{:else}
		<p class="empty">No crash in this period.</p>
	{/each}
{/if}
</div>
