<!-- The head of an article: its title, with an icon, and what it tells search engines and link
     previews (@rustcraft/ui/Seo.svelte): its <title> (`seo`, when it says more than the title),
     description, canonical address, picture (the wiki's own by default), and its breadcrumb
     (`crumbs`, the pages above it from the wiki's root) as structured data. -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import Seo from '@rustcraft/ui/Seo.svelte';
	import { WIKI } from '@rustcraft/ui/links.ts';
	import { inWiki } from '#lib/paths.ts';
	import { localize, t } from '@rustcraft/ui/i18n/page.ts';

	let {
		title,
		seo,
		description,
		kicker,
		image = '/og/wiki.png',
		imageAlt,
		crumbs = [],
		jsonLd = [],
		icon,
		children
	}: {
		title: string;
		/** The <title> before ` – rustcraft wiki`, when it differs from the title. */
		seo?: string;
		description: string;
		kicker?: string;
		/** The picture of its preview, from the root of the wiki. */
		image?: string;
		imageAlt?: string;
		/** The pages above this one, from the wiki's root (`{ name: 'Items', path: '/items' }`). */
		crumbs?: { name: string; path: string }[];
		jsonLd?: object[];
		icon?: Snippet;
		children: Snippet;
	} = $props();

	const breadcrumb = $derived(
		crumbs.length
			? [
					{
						'@type': 'BreadcrumbList',
						itemListElement: [{ name: t('wiki.page.crumb_root'), path: '/' }, ...crumbs, { name: title, path: null }].map((c, i) => ({
							'@type': 'ListItem',
							position: i + 1,
							name: c.name,
							...(c.path ? { item: localize(c.path === '/' ? `${WIKI}/` : `${WIKI}${c.path}`) } : {})
						}))
					}
				]
			: []
	);
</script>

<Seo
	title={t('wiki.page.title', { title: seo ?? title })}
	{description}
	siteName="rustcraft wiki"
	type="article"
	image={inWiki(image)}
	imageAlt={imageAlt ?? (image === '/og/wiki.png' ? t('wiki.page.image_alt') : title)}
	jsonLd={[...breadcrumb, ...jsonLd]}
/>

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
		/* the name of a constant in a title is wider than a phone */
		overflow-wrap: anywhere;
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
	/* On a phone, a wide table scrolls on its own, and a long path or name breaks */
	article :global(table) {
		display: block;
		overflow-x: auto;
		max-width: 100%;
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
	article :global(code) {
		overflow-wrap: anywhere;
	}
	article :global(pre code) {
		overflow-wrap: normal;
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
