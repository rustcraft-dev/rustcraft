<!--
	The head of a page of the site: its <title>, description and preview (Seo.svelte), and a band
	with its title over an optional picture of the game. Every page but the home page opens with one.
	`seo` gives what the page tells search engines when it differs (a longer <title>, its picture).
-->
<script lang="ts">
	import type { ComponentProps, Snippet } from 'svelte';
	import Seo from './Seo.svelte';

	let {
		title,
		description,
		kicker,
		image,
		seo = {},
		children
	}: {
		title: string;
		description: string;
		kicker?: string;
		image?: string;
		seo?: Partial<ComponentProps<typeof Seo>>;
		children?: Snippet;
	} = $props();

	const full = $derived(title === 'rustcraft' ? title : `${title} – rustcraft`);
</script>

<Seo title={full} {description} {...seo} />

<section class="page-head" class:pictured={image} style:--image={image ? `url(${image})` : undefined}>
	<div class="wrap">
		{#if kicker}<p class="kicker">{kicker}</p>{/if}
		<h1>{title}</h1>
		<p class="lead">{description}</p>
		{#if children}<div class="more">{@render children()}</div>{/if}
	</div>
</section>

<style>
	.page-head {
		position: relative;
		padding: 40px var(--gutter) 24px;
	}
	.page-head.pictured {
		background:
			linear-gradient(90deg, #15110ff0 0, #15110fa8 45%, #15110f40 80%),
			linear-gradient(0deg, var(--bg) 0, #15110f00 50%),
			var(--image) center / cover;
		padding-top: clamp(64px, 9vw, 120px);
	}
	h1 {
		margin: 0 0 10px;
		font-size: clamp(2rem, 4vw, 2.6rem);
	}
	.lead {
		margin: 0;
		color: var(--fg-2);
	}
	.more {
		margin-top: 18px;
		display: flex;
		gap: 10px;
		flex-wrap: wrap;
		align-items: center;
	}
</style>
