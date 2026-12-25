<!-- Performance: one page in five tabs (Overview, Sessions, Hitches, Machines, Servers), each tab
     the route it always had, so that links and the palette lead to it. The head holds the period
     (`?days=`, kept from tab to tab) and the digest for an agent. The file of a session or of a
     server has its own head, under the tab it belongs to. The crashes have their page apart
     (/reports/crashes). -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { digestHref } from '#lib/telemetry.ts';
	import ReportTabs from '#lib/components/ReportTabs.svelte';

	let { children }: { children: Snippet } = $props();
</script>

<ReportTabs
	mode="perf"
	title="Performance"
	subtitle="How the game runs on the machines of the players who send their measures."
	tabs={[
		{ id: 'overview', label: 'Overview', href: '/reports/performance' },
		{ id: 'sessions', label: 'Sessions', href: '/reports/performance/sessions' },
		{ id: 'hitches', label: 'Hitches', href: '/reports/performance/culprits' },
		{ id: 'machines', label: 'Machines', href: '/reports/performance/machines' },
		{ id: 'servers', label: 'Servers', href: '/reports/performance/servers' }
	]}
	digest={digestHref}
	digestTitle="The period in plain text, for an agent"
	{children}
/>
