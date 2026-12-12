<script lang="ts">
	import '@fontsource/pixelify-sans/500.css';
	import '@fontsource/pixelify-sans/700.css';
	import '@fontsource-variable/inter';
	import '$ui/tokens.css';
	import digits from '@fontsource/press-start-2p/files/press-start-2p-latin-400-normal.woff2?url';
	import { digitFaces } from '$ui/fonts.ts';
	import SiteHeader from '$ui/SiteHeader.svelte';
	import SiteFooter from '$ui/SiteFooter.svelte';
	import { SITE } from '$ui/links.ts';
	import favicon from '#lib/assets/favicon.svg';
	import Search from '#lib/components/Search.svelte';
	import { CODE, SECTIONS } from '#lib/sections.ts';
	import { page } from '$app/state';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();

	const TABS = [
		...SECTIONS.map((s) => ({ title: s.title, href: `/${s.key}/` })),
		{ title: CODE.title, href: '/code/' }
	];
	const current = (href: string) => page.url.pathname.startsWith(href);
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
	<meta name="theme-color" content="#0b0c10" />
	<!-- eslint-disable-next-line svelte/no-at-html-tags: our own constant CSS -->
	{@html `<style>${digitFaces(digits)}</style>`}
</svelte:head>

<a class="skip" href="#content">Skip to the content</a>

<SiteHeader origin={SITE} current="dev" brand="Rustcraft Dev" brandHref="/">
	{#snippet extra()}<Search id="search" />{/snippet}
</SiteHeader>

<nav class="tabs" aria-label="Sections">
	<div class="inner">
		{#each TABS as tab (tab.href)}
			<a href={tab.href} aria-current={current(tab.href) ? 'page' : undefined}>{tab.title}</a>
		{/each}
		<div class="search"><Search id="search-narrow" /></div>
	</div>
</nav>

<div id="content" class="page">{@render children()}</div>

<SiteFooter origin={SITE} />

<style>
	:global(h1, h2, h3) {
		line-height: 1.15;
	}
	:global(code) {
		font-family: var(--mono);
		font-size: 0.9em;
		background: var(--slot);
		padding: 0.05em 0.3em;
		border: 1px solid var(--line);
	}
	:global(kbd) {
		font-family: var(--display);
		font-size: 0.9em;
		padding: 0 0.4em;
		background: var(--raise);
		border: 2px solid;
		border-color: var(--bevel-hi) var(--bevel-lo) var(--bevel-lo) var(--bevel-hi);
		white-space: nowrap;
	}
	.skip {
		position: absolute;
		left: -9999px;
	}
	.skip:focus {
		left: 12px;
		top: 12px;
		z-index: 60;
		background: var(--bg);
		padding: 8px 12px;
	}
	.page {
		min-height: 60vh;
	}

	.tabs {
		background: var(--panel);
		border-bottom: 1px solid var(--line);
	}
	.tabs .inner {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 4px;
		max-width: calc(var(--width) + 2 * var(--gutter));
		margin-inline: auto;
		padding: 6px var(--gutter);
	}
	.tabs a {
		padding: 8px 12px;
		color: #d9d3c5;
		text-decoration: none;
		font-size: 0.95rem;
		font-weight: 500;
	}
	.tabs a:hover {
		color: var(--text);
		background: rgb(255 255 255 / 0.06);
	}
	.tabs a[aria-current='page'] {
		color: var(--gold);
		box-shadow: inset 0 -2px 0 var(--gold);
	}
	/* The header hides its search on narrow screens: it comes here */
	.tabs .search {
		display: none;
	}
	@media (max-width: 960px) {
		.tabs .search {
			display: block;
			flex: 1 1 100%;
			margin-top: 6px;
		}
		.tabs a {
			padding: 8px;
		}
	}
</style>
