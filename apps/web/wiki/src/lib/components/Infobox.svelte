<!-- The box at the side of an article, as a panel of the game: a picture, a title, rows. -->
<script lang="ts">
	import type { Snippet } from 'svelte';

	import { t } from '@rustcraft/ui/i18n/page.ts';

	let { title, picture, children }: { title: string; picture?: Snippet; children: Snippet } = $props();
</script>

<aside class="infobox" aria-label={t('wiki.infobox.label', { title })}>
	<h2>{title}</h2>
	{#if picture}<div class="picture">{@render picture()}</div>{/if}
	<dl>{@render children()}</dl>
</aside>

<style>
	/* A panel of Braise: the picture on the darkest ground, then the rows */
	.infobox {
		float: right;
		clear: right;
		width: 280px;
		margin: 0 0 20px 32px;
		background: var(--surface);
		border: 2px solid var(--line);
	}
	.infobox h2 {
		margin: 0;
		padding: 12px 14px 10px;
		font: 600 16px var(--font-display);
		color: var(--fg-strong);
	}
	.picture {
		display: grid;
		place-items: center;
		min-height: 150px;
		background: var(--side);
		border-block: 2px solid var(--line);
	}
	dl {
		margin: 0;
		padding: 6px 14px;
		display: grid;
		grid-template-columns: auto 1fr;
		font-size: 13px;
	}
	dl :global(dt),
	dl :global(dd) {
		padding: 7px 0;
		border-bottom: 1px solid var(--line-soft);
	}
	dl :global(dt) {
		color: var(--faint);
	}
	dl :global(dd) {
		margin: 0;
		text-align: right;
		color: var(--fg-strong);
	}
	@media (max-width: 700px) {
		.infobox {
			float: none;
			width: auto;
			margin: 0 0 24px;
		}
	}
</style>
