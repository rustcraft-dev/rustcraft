<!-- The page of an address the site does not have, or of an error. -->
<script lang="ts">
	import { page } from '$app/state';
	import { ISSUES } from '$ui/links.ts';

	const missing = $derived(page.status === 404);
</script>

<svelte:head>
	<title>{missing ? 'Page not found' : 'Error'} – Rustcraft Dev</title>
	<meta name="robots" content="noindex" />
</svelte:head>

<section class="band">
	<div class="wrap">
		<p class="code">{page.status}</p>
		<h1>{missing ? 'Page not found' : 'Error'}</h1>
		<p class="lead">
			{#if missing}
				This page does not exist, or not any more.
			{:else}
				{page.error?.message ?? 'The page could not be shown.'}
			{/if}
		</p>
		<p><a class="btn" href="/">Home</a></p>
		<p class="muted">A link of the site led here? <a href={ISSUES}>Report it</a>.</p>
	</div>
</section>

<style>
	.code {
		margin: 0;
		color: var(--gold);
		font: 700 clamp(3rem, 10vw, 6rem) / 1 var(--display);
	}
	h1 {
		margin: 8px 0 12px;
	}
	.muted {
		color: var(--muted);
		font-size: 0.92rem;
	}
</style>
