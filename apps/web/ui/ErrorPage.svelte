<!--
	The page of an address a site does not have, or of an error: the same on the site, the wiki,
	the account and the status. `origin` is '' on the site and SITE on the others, as in the header;
	`home` is the site's own home, `wiki` the wiki's.
-->
<script lang="ts">
	import { page } from '$app/state';
	import { ISSUES, WIKI } from './links.ts';
	import { around } from './i18n/index.ts';
	import { localize, t } from './i18n/page.ts';

	let { origin = '', home = '/' }: { origin?: string; home?: string } = $props();

	const missing = $derived(page.status === 404);
	const lost = $derived(around(t('ui.error.lost'), 'link'));
</script>

<svelte:head>
	<title>{missing ? t('ui.error.not_found_title') : t('ui.error.title')} – rustcraft</title>
	<meta name="robots" content="noindex" />
</svelte:head>

<section class="lost">
	<div class="copy">
		<h1>{missing ? t('ui.error.nothing') : t('ui.error.broke')}</h1>
		<p>
			{#if missing}
				{lost[0]}<a href={ISSUES}>{t('ui.error.tell_us')}</a>{lost[1]}
			{:else}
				{page.error?.message ?? t('ui.error.not_shown')}
			{/if}
		</p>
		<div class="row">
			<a class="btn primary" href={localize(home)}>{t('ui.error.home')}</a>
			<a class="btn" href={localize(`${WIKI}/`)}>{t('ui.nav.wiki')}</a>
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
