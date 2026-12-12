<script lang="ts">
	import '@fontsource/pixelify-sans/500.css';
	import '@fontsource/pixelify-sans/700.css';
	import '@fontsource-variable/inter';
	import '$ui/tokens.css';
	import favicon from '#lib/assets/favicon.svg';
	import digits from '@fontsource/press-start-2p/files/press-start-2p-latin-400-normal.woff2?url';
	import { digitFaces } from '$ui/fonts.ts';
	import SiteHeader from '$ui/SiteHeader.svelte';
	import SiteFooter from '$ui/SiteFooter.svelte';
	import { SITE } from '$ui/links.ts';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
	<meta name="theme-color" content="#0b0c10" />
	<!-- The account is private to each player -->
	<meta name="robots" content="noindex" />
	<!-- eslint-disable-next-line svelte/no-at-html-tags: our own constant CSS -->
	{@html `<style>${digitFaces(digits)}</style>`}
</svelte:head>

<SiteHeader origin={SITE} current="account" />
<div class="page">{@render children()}</div>
<SiteFooter origin={SITE} />

<style>
	.page {
		min-height: 60vh;
	}
</style>
