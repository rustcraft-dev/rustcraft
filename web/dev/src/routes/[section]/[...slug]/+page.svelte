<script lang="ts">
	import { REPO } from '$ui/links.ts';
	import Head from '#lib/components/Head.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const doc = $derived(data.doc);
</script>

<Head title={doc.title} description={doc.description} path={doc.href} />

<article>
	<header>
		<p class="kicker">{data.section.title} · {doc.group}</p>
		<h1>{doc.title}</h1>
	</header>
	<!-- The Markdown of the repository (#lib/server/docs.ts): no visitor's text reaches it. -->
	<!-- eslint-disable-next-line svelte/no-at-html-tags -->
	<div class="doc">{@html doc.html}</div>
	<p class="source">
		Written in <a href="{REPO}/blob/main/{doc.path}"><code>{doc.path}</code></a> of the repository.
	</p>
</article>

<style>
	header {
		margin-bottom: 22px;
		padding-bottom: 14px;
		border-bottom: 2px solid var(--line);
	}
	.kicker {
		margin: 0 0 6px;
	}
	h1 {
		margin: 0;
		font-size: clamp(2rem, 4.5vw, 2.8rem);
		text-shadow: 0 3px 0 var(--rust-deep);
	}
	.doc :global(h2) {
		font-size: 1.55rem;
		margin: 40px 0 12px;
		scroll-margin-top: calc(var(--header-h) + 12px);
	}
	.doc :global(h3) {
		font-size: 1.15rem;
		font-weight: 500;
		color: var(--gold);
		margin: 28px 0 8px;
		scroll-margin-top: calc(var(--header-h) + 12px);
	}
	.doc :global(h4) {
		margin: 20px 0 6px;
		scroll-margin-top: calc(var(--header-h) + 12px);
	}
	.doc :global(p),
	.doc :global(ul),
	.doc :global(ol),
	.doc :global(blockquote) {
		max-width: 78ch;
	}
	.doc :global(li + li) {
		margin-top: 4px;
	}
	.doc :global(.wide) {
		overflow-x: auto;
		max-width: 100%;
		margin: 12px 0 20px;
	}
	.doc :global(table) {
		border-collapse: collapse;
		font-size: 0.94rem;
	}
	.doc :global(th),
	.doc :global(td) {
		border: 1px solid var(--line);
		padding: 6px 10px;
		text-align: left;
		vertical-align: top;
	}
	.doc :global(th) {
		background: var(--surface);
	}
	.doc :global(pre) {
		background: var(--panel);
		border: 1px solid var(--line);
		padding: 10px 12px;
		overflow-x: auto;
		font-size: 0.9rem;
		line-height: 1.45;
	}
	.doc :global(pre code) {
		background: none;
		border: none;
		padding: 0;
	}
	.doc :global(blockquote) {
		margin: 12px 0;
		padding: 4px 16px;
		border-left: 4px solid var(--gold);
		background: var(--surface);
	}
	.doc :global(img) {
		max-width: 100%;
		height: auto;
	}
	.doc :global(hr) {
		border: 0;
		border-top: 1px solid var(--line);
		margin: 28px 0;
	}
	.source {
		margin-top: 40px;
		padding-top: 14px;
		border-top: 1px solid var(--line);
		color: var(--muted);
		font-size: 0.9rem;
	}
</style>
