<!-- Reports › Claude: what players asked /claude, what it did and where it went wrong, from the
     games whose player sends their Claude reports. Four tabs (Overview, Requests, Tools,
     Incidents), each a route; the head holds the period (`?days=`, kept from tab to tab) and the
     digest for an agent. A request's page has its own head. -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { digestHref } from '#lib/claude.ts';
	import { PERIODS, daysOf } from '#lib/telemetry.ts';
	import { setQuery } from '#lib/url.ts';
	import { Chip, LinkButton, PageHeader, Tabs, type TabItem } from '#lib/ui/index.ts';

	let { children }: { children: Snippet } = $props();

	const TABS = [
		{ id: 'overview', label: 'Overview', href: '/reports/claude' },
		{ id: 'requests', label: 'Requests', href: '/reports/claude/requests' },
		{ id: 'tools', label: 'Tools', href: '/reports/claude/tools' },
		{ id: 'incidents', label: 'Incidents', href: '/reports/claude/incidents' }
	] as const;
	const tabs: TabItem[] = TABS.map(({ id, label }) => ({ id, label }));

	const routeId = $derived(page.route.id ?? '');
	/** The tab of the route shown; none on a request's page. */
	const current = $derived(TABS.find((tab) => tab.href === routeId)?.id ?? null);

	const days = $derived(daysOf(page.url.searchParams));
	const query = $derived(days === 14 ? '' : `?days=${days}`);

	function open(id: string) {
		const tab = TABS.find((each) => each.id === id);
		if (tab) goto(resolve(tab.href) + query);
	}

	const digest = $derived(digestHref(Date.now() / 1000 - days * 86400));
</script>

{#if current}
	<div class="page">
		<PageHeader
			eyebrow="Reports"
			mode="claude"
			title="Claude"
			subtitle="What players asked /claude, what it did, and where it went wrong. Sent by the players who turned on Claude reports, kept 30 days."
		>
			{#snippet actions()}
				<LinkButton href={digest} external title="The period in plain text, for an agent, failed requests first"
					>Digest for an agent</LinkButton
				>
			{/snippet}
			<div class="periods" role="group" aria-label="Period">
				{#each PERIODS.filter((period) => Number(period.value) <= 30) as period (period.value)}
					<Chip
						color="var(--mode-claude)"
						pressed={String(days) === period.value}
						onclick={() => setQuery({ days: period.value === '14' ? null : period.value })}
						>{period.label}</Chip
					>
				{/each}
			</div>
		</PageHeader>
		<Tabs label="Claude" {tabs} value={current} onchange={open}>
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
