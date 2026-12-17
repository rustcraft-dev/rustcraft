<!-- A mini-game of the official server: its manifest at the side, its page written in
     docs/play/games/<id>.md. -->
<script lang="ts">
	import { REPO } from '@rustcraft/ui/links.ts';
	import { inWiki } from '#lib/paths.ts';
	import Page from '#lib/components/Page.svelte';
	import Infobox from '#lib/components/Infobox.svelte';
	import ItemLink from '#lib/components/ItemLink.svelte';
	import Markdown from '#lib/components/Markdown.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const page = $derived(data.page!);
</script>

<Page
	title={data.name.en}
	seo={data.lobby ? `${data.name.en}, the lobby of the official server` : `${data.name.en}: rules and how to play`}
	description="{data.name.en}, {data.lobby ? 'the lobby' : 'a mini-game'} of rustcraft's official server: {/^[A-Z][a-z]/.test(data.summary) ? data.summary[0].toLowerCase() + data.summary.slice(1) : data.summary}"
	kicker={data.summary}
	image={data.lobby ? undefined : `/og/games/${data.id}.png`}
	imageAlt="{data.name.en}, a mini-game of the rustcraft official server"
	crumbs={[{ name: 'Mini-games', path: '/games' }]}
>
	<nav class="crumb" aria-label="Breadcrumb">
		<a href={inWiki('/')}>Wiki</a> › <a href={inWiki('/games')}>Mini-games</a> › {data.name.en}
	</nav>
	<Infobox title={data.name.en}>
		<dt>{data.lobby ? 'Place' : 'Mini-game'}</dt>
		<dd>The official server</dd>
		{#if data.players}<dt>Players</dt><dd>{data.players}</dd>{/if}
		{#if data.name.fr && data.name.fr !== data.name.en}<dt>In French</dt><dd>{data.name.fr}</dd>{/if}
		{#if !data.lobby}<dt>Join</dt><dd><code>/play {data.id}</code></dd>{/if}
		<dt>Pack</dt>
		<dd><a href="{REPO}/tree/main/games/{data.id}"><code>games/{data.id}</code></a></dd>
	</Infobox>

	<Markdown html={page.html} />

	{#if data.creatures.length}
		<h2>Its creatures</h2>
		<ul>
			{#each data.creatures as id (id)}<li><ItemLink id="mob:{id}" /></li>{/each}
		</ul>
	{/if}

	<nav class="pager" aria-label="Other games">
		<a href={inWiki(data.previous.href)}>‹ {data.previous.name}</a>
		<a href={inWiki('/games')}>All mini-games</a>
		<a href={inWiki(data.next.href)}>{data.next.name} ›</a>
	</nav>
	<p class="source">
		Written in <a href="{REPO}/blob/main/{page.path}"><code>{page.path}</code></a>; the name and the
		line come from <code>games/{data.id}/pack.toml</code>.
	</p>
</Page>

<style>
	.crumb {
		color: var(--muted);
		font-size: 13px;
		margin: -6px 0 16px;
	}
	.pager {
		display: flex;
		justify-content: space-between;
		gap: 12px;
		flex-wrap: wrap;
		margin-top: 36px;
		padding-top: 14px;
		border-top: 1px solid var(--line);
	}
	.source {
		color: var(--muted);
		font-size: 0.9rem;
	}
</style>
