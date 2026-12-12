<script lang="ts">
	import Head from '#lib/components/Head.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const groups = $derived(
		data.nav.map((g) => ({ title: g.title, docs: data.docs.filter((d) => d.group === g.title) }))
	);
</script>

<Head title={data.section.title} description={data.section.text} path="/{data.section.key}/" />

<header>
	<h1>{data.section.title}</h1>
	<p class="lead">{data.section.text}</p>
</header>

{#each groups as group (group.title)}
	<h2>{group.title}</h2>
	<ul class="docs">
		{#each group.docs as doc (doc.href)}
			<li>
				<a href={doc.href}>{doc.title}</a>
				<span>{doc.description}</span>
			</li>
		{/each}
	</ul>
{/each}

<style>
	header {
		margin-bottom: 8px;
		padding-bottom: 14px;
		border-bottom: 2px solid var(--line);
	}
	h1 {
		margin: 0 0 8px;
		font-size: clamp(2rem, 4.5vw, 2.8rem);
		text-shadow: 0 3px 0 var(--rust-deep);
	}
	.lead {
		margin: 0;
	}
	h2 {
		margin: 32px 0 10px;
		font-size: 1.4rem;
	}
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
