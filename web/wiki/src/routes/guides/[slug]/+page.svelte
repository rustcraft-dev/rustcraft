<script lang="ts">
	import Page from '#lib/components/Page.svelte';
	import Slot from '#lib/components/Slot.svelte';
	import Recipe from '#lib/components/Recipe.svelte';
	import Blocks from '#lib/components/markup/Blocks.svelte';
	import type { Block } from '#lib/markup.ts';
	import type { PageProps } from './$types';

	type RecipeData = Parameters<typeof Recipe>[1]['recipe'];

	let { data }: PageProps = $props();
</script>

{#if data.kind === 'doc'}
	<Page title={data.title} description={data.description} kicker="Player guide">
		<!-- The Markdown of docs/play/, written in the repository: no player's text reaches it. -->
		<!-- eslint-disable-next-line svelte/no-at-html-tags -->
		<div class="doc">{@html data.html}</div>
	</Page>
{:else}
	<Page title={data.title} description={data.description}>
		{#snippet icon()}{#if data.icon}<Slot id={data.icon} big link={false} />{/if}{/snippet}
		<Blocks blocks={data.blocks as Block[]}>
			{#snippet extra(b)}
				{@const group = b as unknown as { type: string; recipes?: RecipeData[] }}
				{#if group.type === 'recipes'}
					<div class="recipes">{#each group.recipes ?? [] as recipe (recipe.output)}<Recipe {recipe} />{/each}</div>
				{/if}
			{/snippet}
		</Blocks>
	</Page>
{/if}

<style>
	.doc :global(table) {
		border-collapse: collapse;
		margin: 14px 0;
		display: block;
		overflow-x: auto;
	}
	.doc :global(th),
	.doc :global(td) {
		border: 1px solid var(--line);
		padding: 6px 10px;
		text-align: left;
		vertical-align: top;
	}
	.doc :global(th) {
		background: var(--surface);
	}
	.doc :global(pre) {
		background: var(--panel);
		border: 1px solid var(--line);
		padding: 10px 12px;
		overflow-x: auto;
	}
	.doc :global(pre code) {
		background: none;
		border: none;
		padding: 0;
	}
	.doc :global(img) {
		max-width: 100%;
		height: auto;
	}
	.doc :global(h2) {
		margin-top: 28px;
	}
</style>
