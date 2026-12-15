<script lang="ts">
	import '@rustcraft/ui/tokens.css';
	import favicon from '#lib/assets/favicon.svg';
	import SiteHeader from '@rustcraft/ui/SiteHeader.svelte';
	import SiteFooter from '@rustcraft/ui/SiteFooter.svelte';
	import { navKeyOf } from '@rustcraft/ui/links.ts';
	import { page } from '$app/state';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();

	// The entry of the header a page is under
	const current = $derived(navKeyOf(page.url.pathname));
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
	<meta name="theme-color" content="#100d0b" />
</svelte:head>

<SiteHeader {current} />
<div class="page">{@render children()}</div>
<SiteFooter />

<style>
	.page {
		min-height: 60vh;
	}
</style>
