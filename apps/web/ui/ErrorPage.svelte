<!--
	The page of an address a site does not have, or of an error: the same on the site, the wiki,
	the account and the status. `origin` is '' on the site and SITE on the others, as in the header;
	`home` is the site's own home, `wiki` the wiki's.
-->
<script lang="ts">
	import { page } from '$app/state';
	import { ISSUES, WIKI } from './links.ts';

	let { origin = '', home = '/' }: { origin?: string; home?: string } = $props();

	const missing = $derived(page.status === 404);
</script>

<svelte:head>
	<title>{missing ? 'Page not found' : 'Error'} – rustcraft</title>
	<meta name="robots" content="noindex" />
</svelte:head>

<section class="lost">
	<div class="copy">
		<h1>{missing ? 'Nothing here' : 'Something broke'}</h1>
		<p>
			{#if missing}
				This page does not exist, or not any more. If a link led you here, <a href={ISSUES}
					>tell us</a
				>.
			{:else}
				{page.error?.message ?? 'The page could not be shown.'}
			{/if}
		</p>
		<div class="row">
			<a class="btn primary" href={home}>Home</a>
			<a class="btn" href="{WIKI}/">Wiki</a>
		</div>
	</div>
	<div class="picture" style:background-image="url({origin}/game/shots/abyss.jpg)"></div>
</section>

<style>
	.lost {
		display: grid;
		grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
		align-items: center;
		gap: 24px 36px;
		min-height: 60vh;
		padding: 48px max(5vw, 16px);
	}
	h1 {
		margin: 0;
		font-size: clamp(1.8rem, 3vw, 2.2rem);
	}
	p {
		margin: 8px 0 14px;
		color: var(--fg-2);
		max-width: 46ch;
	}
	.row {
		display: flex;
		gap: 8px;
	}
	.picture {
		height: 300px;
		background: var(--side) center / cover;
		border: 2px solid var(--line);
	}
	@media (max-width: 720px) {
		.lost {
			grid-template-columns: minmax(0, 1fr);
		}
		.picture {
			height: 180px;
		}
	}
</style>
