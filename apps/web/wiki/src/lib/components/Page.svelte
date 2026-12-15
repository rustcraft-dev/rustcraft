<!-- The head of an article: its title, with an icon, and its <title> and description. `path`,
     the page's address from the root of the wiki, gives it its canonical link. -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { WIKI } from '@rustcraft/ui/links.ts';

	let {
		title,
		description,
		kicker,
		path,
		icon,
		children
	}: {
		title: string;
		description: string;
		kicker?: string;
		path?: string;
		icon?: Snippet;
		children: Snippet;
	} = $props();
</script>

<svelte:head>
	<title>{title} – Rustcraft Wiki</title>
	<meta name="description" content={description} />
	{#if path}<link rel="canonical" href="{WIKI}{path}" />{/if}
	<meta property="og:title" content="{title} – Rustcraft Wiki" />
	<meta property="og:description" content={description} />
	<meta property="og:site_name" content="Rustcraft Wiki" />
</svelte:head>

<article>
	<header>
		{#if icon}<span class="icon">{@render icon()}</span>{/if}
		<div>
			<h1>{title}</h1>
			{#if kicker}<p class="kicker">{kicker}</p>{/if}
		</div>
	</header>
	{@render children()}
</article>

<style>
	header {
		display: flex;
		align-items: center;
		gap: 16px;
		margin-bottom: 14px;
	}
	h1 {
		margin: 0;
		font-size: clamp(2rem, 4vw, 2.5rem);
	}
	.kicker {
		margin: 4px 0 0;
		color: var(--faint);
		font-size: 14px;
	}
	article {
		color: var(--fg-2);
		font-size: 15px;
	}
	article :global(h2) {
		font-size: 1.4rem;
		margin: 26px 0 10px;
	}
	article :global(h3) {
		font-size: 1.1rem;
		color: var(--fg-strong);
		margin: 22px 0 8px;
	}
	article :global(p),
	article :global(ul:not([class])),
	article :global(ol:not([class])) {
		max-width: 72ch;
	}
	article :global(table) {
		border-collapse: collapse;
		margin: 8px 0 20px;
		font-size: 0.95rem;
	}
	article :global(th),
	article :global(td) {
		padding: 6px 12px;
		border-bottom: 1px solid var(--line-soft);
		text-align: left;
		vertical-align: middle;
	}
	article :global(th) {
		background: var(--side);
		color: var(--muted);
		font: 12px var(--font-display);
		letter-spacing: 0.06em;
		text-transform: uppercase;
	}
	article :global(td.n),
	article :global(th.n) {
		text-align: right;
		font-variant-numeric: tabular-nums;
	}
	article :global(.wide) {
		overflow-x: auto;
		max-width: 100%;
	}
	article :global(.recipes) {
		display: flex;
		flex-wrap: wrap;
		gap: 14px;
		margin: 8px 0 16px;
	}
	article :global(.note) {
		border-left: 3px solid var(--focus);
		background: var(--surface);
		padding: 10px 16px;
		max-width: 72ch;
	}
	article :global(.note p) {
		margin: 0;
	}
	article::after {
		content: '';
		display: block;
		clear: both;
	}
</style>
