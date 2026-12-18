<!-- The page of a section: its documents by group, with the first words of each. -->
<script lang="ts">
	import { inWiki } from '#lib/paths.ts';
	import { t } from '@rustcraft/ui/i18n/page.ts';
	import Page from '#lib/components/Page.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const groups = $derived(
		data.nav.map((g) => ({ title: g.title, docs: data.docs.filter((d) => d.group === g.title) }))
	);
</script>

<Page
	title={t(data.section.title)}
	description={t(data.section.text)}
	kicker={t(data.section.text)}
>
	{#each groups as group (group.title)}
		<h2>{group.title}</h2>
		<ul class="docs">
			{#each group.docs as doc (doc.href)}
				<li>
					<a href={inWiki(doc.href)}>{doc.title}</a>
					<span>{doc.description}</span>
				</li>
			{/each}
		</ul>
	{/each}
</Page>

<style>
	.docs {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: 12px;
	}
	.docs li {
		display: grid;
		gap: 2px;
		max-width: 80ch;
	}
	.docs a {
		font-weight: 600;
	}
	.docs span {
		color: var(--muted);
		font-size: 0.95rem;
	}
</style>
