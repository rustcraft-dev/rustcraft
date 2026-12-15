<!-- Performance: one page in six tabs (Overview, Crashes, Sessions, Hitches, Machines, Servers), each tab
     the route it always had, so that links and the palette lead to it. The head holds the period
     (`?days=`, kept from tab to tab) and the digest for an agent. The file of a session or of a
     server has its own head, under the tab it belongs to. -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { isoTime } from '#lib/format.ts';
	import { PERIODS, daysOf } from '#lib/telemetry.ts';
	import { setQuery } from '#lib/url.ts';
	import { Chip, LinkButton, PageHeader, Tabs, type TabItem } from '#lib/ui/index.ts';

	let { children }: { children: Snippet } = $props();

	const TABS = [
		{ id: 'overview', label: 'Overview', href: '/insight/performance', exact: true },
		{ id: 'crashes', label: 'Crashes', href: '/insight/performance/crashes', exact: true },
		{ id: 'sessions', label: 'Sessions', href: '/insight/performance/sessions', exact: true },
		{ id: 'hitches', label: 'Hitches', href: '/insight/performance/culprits', exact: true },
		{ id: 'machines', label: 'Machines', href: '/insight/performance/machines', exact: true },
		{ id: 'servers', label: 'Servers', href: '/insight/performance/servers', exact: true }
	] as const;
	const tabs: TabItem[] = TABS.map(({ id, label }) => ({ id, label }));

	const routeId = $derived(page.route.id ?? '');
	/** The tab of the route shown; none on the file of a session or a server. */
	const current = $derived(TABS.find((tab) => tab.href === routeId)?.id ?? null);

	const days = $derived(daysOf(page.url.searchParams));
	const query = $derived(days === 14 ? '' : `?days=${days}`);

	function open(id: string) {
		const tab = TABS.find((each) => each.id === id);
		if (tab) goto(resolve(tab.href) + query);
	}

	const digest = $derived(
		`/v1/admin/telemetry/digest?since=${encodeURIComponent(isoTime(Date.now() / 1000 - days * 86400))}`
	);
</script>

{#if current}
	<div class="page">
		<PageHeader
			eyebrow="Insight"
			mode="perf"
			title="Performance"
			subtitle="How the game runs on the machines of the players who send their measures."
		>
			{#snippet actions()}
				<LinkButton href={digest} external title="The period in plain text, for an agent"
					>Digest for an agent</LinkButton
				>
			{/snippet}
			<div class="periods" role="group" aria-label="Period">
				{#each PERIODS as period (period.value)}
					<Chip
						color="var(--mode-perf)"
						pressed={String(days) === period.value}
						onclick={() => setQuery({ days: period.value === '14' ? null : period.value })}
						>{period.label}</Chip
					>
				{/each}
			</div>
		</PageHeader>
		<Tabs label="Performance" {tabs} value={current} onchange={open}>
			{#snippet children()}
				<div class="tab">{@render pageContent()}</div>
			{/snippet}
		</Tabs>
	</div>
{:else}
	{@render children()}
{/if}

{#snippet pageContent()}
	{@render children()}
{/snippet}

<style>
	.periods {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
		margin-top: 10px;
	}
	.tab {
		display: flex;
		flex-direction: column;
		gap: 16px;
		padding-top: 16px;
	}
</style>
