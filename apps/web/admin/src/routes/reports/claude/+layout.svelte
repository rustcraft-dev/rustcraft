<!-- Reports › Claude: what players asked /claude, what it did and where it went wrong, from the
     games whose player sends their Claude reports. Four tabs (Overview, Requests, Tools,
     Incidents), each a route; the head holds the period (`?days=`, kept from tab to tab) and the
     digest for an agent. A request's page has its own head. -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { digestHref } from '#lib/claude.ts';
	import ReportTabs from '#lib/components/ReportTabs.svelte';

	let { children }: { children: Snippet } = $props();
</script>

<ReportTabs
	mode="claude"
	title="Claude"
	subtitle="What players asked /claude, what it did, and where it went wrong. Sent by the players who turned on Claude reports, kept 30 days."
	tabs={[
		{ id: 'overview', label: 'Overview', href: '/reports/claude' },
		{ id: 'requests', label: 'Requests', href: '/reports/claude/requests' },
		{ id: 'tools', label: 'Tools', href: '/reports/claude/tools' },
		{ id: 'incidents', label: 'Incidents', href: '/reports/claude/incidents' }
	]}
	digest={(days) => digestHref(Date.now() / 1000 - days * 86400)}
	digestTitle="The period in plain text, for an agent, failed requests first"
	longest={30}
	{children}
/>
