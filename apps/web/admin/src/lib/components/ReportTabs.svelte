<!-- A page of Reports in tabs, each a route, so that links and the palette lead to them: its head
     holds the period (`?days=`, kept from tab to tab) and the digest for an agent. A route under
     a tab (the file of a session, of a request) has its own head. -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { RouteId } from '$app/types';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { daysOf } from '#lib/telemetry.ts';
	import { LinkButton, PageHeader, Tabs, type Mode } from '#lib/ui/index.ts';
	import PeriodChips from './PeriodChips.svelte';

	/** A page of Reports without a parameter in its address. */
	type ReportRoute = Exclude<Extract<RouteId, `/reports/${string}`>, `${string}[${string}`>;

	interface Props {
		mode: Mode;
		title: string;
		subtitle: string;
		tabs: { id: string; label: string; href: ReportRoute }[];
		/** The address of the digest of the last `days`. */
		digest: (days: number) => string;
		digestTitle: string;
		/** The longest period offered, in days. */
		longest?: number;
		children: Snippet;
	}

	let { mode, title, subtitle, tabs, digest, digestTitle, longest, children }: Props = $props();

	/** The tab of the route shown; none on a file under it. */
	const current = $derived(tabs.find((tab) => tab.href === page.route.id)?.id ?? null);

	const days = $derived(daysOf(page.url.searchParams));
	const query = $derived(days === 14 ? '' : `?days=${days}`);

	function open(id: string) {
		const tab = tabs.find((each) => each.id === id);
		if (tab) goto(resolve(tab.href) + query);
	}
</script>

{#if current}
	<div class="page">
		<PageHeader eyebrow="Reports" {mode} {title} {subtitle}>
			{#snippet actions()}
				<LinkButton href={digest(days)} external title={digestTitle}>Digest for an agent</LinkButton>
			{/snippet}
			<PeriodChips {mode} {longest} />
		</PageHeader>
		<Tabs label={title} {tabs} value={current} onchange={open}>
			<div class="tab">{@render children()}</div>
		</Tabs>
	</div>
{:else}
	{@render children()}
{/if}

<style>
	.tab {
		display: flex;
		flex-direction: column;
		gap: 16px;
		padding-top: 16px;
	}
</style>
