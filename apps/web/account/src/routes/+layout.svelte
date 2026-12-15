<script lang="ts">
	import '@rustcraft/ui/tokens.css';
	import favicon from '#lib/assets/favicon.svg';
	import SiteHeader from '@rustcraft/ui/SiteHeader.svelte';
	import SiteFooter from '@rustcraft/ui/SiteFooter.svelte';
	import { SITE } from '@rustcraft/ui/links.ts';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
	<meta name="theme-color" content="#100d0b" />
	<!-- The account is private to each player -->
	<meta name="robots" content="noindex" />
</svelte:head>

<SiteHeader origin={SITE} current="account" />
<div class="page">{@render children()}</div>
<SiteFooter origin={SITE} />

<style>
	.page {
		min-height: 60vh;
	}
</style>
