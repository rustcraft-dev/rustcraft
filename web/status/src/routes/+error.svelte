<!-- The page of an address this site does not have, or of an error. -->
<script lang="ts">
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { ISSUES, SITE } from '$ui/links.ts';

	const missing = $derived(page.status === 404);
</script>

<svelte:head>
	<title>{missing ? 'Page not found' : 'Error'} – Rustcraft</title>
	<meta name="robots" content="noindex" />
</svelte:head>

<section class="band">
	<div class="wrap">
		<p class="kicker">{page.status}</p>
		<h1>{missing ? 'Page not found' : 'Something broke'}</h1>
		<p class="lead">
			{#if missing}
				This page does not exist, or not any more.
			{:else}
				{page.error?.message ?? 'The page could not be shown.'}
			{/if}
		</p>
		<p class="row">
			<a class="btn primary" href={resolve('/')}>Back</a>
			<a class="btn" href="{SITE}/">rustcraft.dev</a>
		</p>
		<p class="report">A link led here? <a href={ISSUES}>Report it</a>.</p>
	</div>
</section>

<style>
	.row {
		display: flex;
		flex-wrap: wrap;
		gap: 12px;
		margin-top: 24px;
	}
	.report {
		color: var(--muted);
		font-size: 0.92rem;
	}
</style>
