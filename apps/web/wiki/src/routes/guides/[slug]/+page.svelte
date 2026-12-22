<script lang="ts">
	import Page from '#lib/components/Page.svelte';
	import Slot from '#lib/components/Slot.svelte';
	import Recipe from '#lib/components/Recipe.svelte';
	import Blocks from '#lib/components/markup/Blocks.svelte';
	import Markdown from '#lib/components/Markdown.svelte';
	import type { Block } from '#lib/markup.ts';
	import { t } from '@rustcraft/ui/i18n/page.ts';
	import type { PageProps } from './$types';

	type RecipeData = Parameters<typeof Recipe>[1]['recipe'];

	let { data }: PageProps = $props();
</script>

{#if data.kind === 'doc'}
	<Page title={data.title} seo={t('wiki.guide.seo', { title: data.title })} description={data.description} kicker={t('wiki.guide.kicker')}>
		{#if data.english}
			<p class="untranslated">{t('wiki.page.untranslated')}</p>
			<div lang="en"><Markdown html={data.html} /></div>
		{:else}
			<Markdown html={data.html} />
		{/if}
	</Page>
{:else}
	<Page title={data.title} seo={t('wiki.guide.seo', { title: data.title })} description={data.description}>
		{#snippet icon()}{#if data.icon}<Slot id={data.icon} big link={false} />{/if}{/snippet}
		{#if data.kind === 'codex' && data.upcoming}<p class="untranslated">{t(data.upcoming)}</p>{/if}
		{#if data.english}
			<p class="untranslated">{t('wiki.page.untranslated')}</p>
			<div lang="en">{@render body()}</div>
		{:else}
			{@render body()}
		{/if}
	</Page>
{/if}

{#snippet body()}
	{#if data.kind === 'codex'}
		<Blocks blocks={data.blocks as Block[]}>
			{#snippet extra(b)}
				{@const group = b as unknown as { type: string; recipes?: RecipeData[] }}
				{#if group.type === 'recipes'}
					<div class="recipes">{#each group.recipes ?? [] as recipe (recipe.output)}<Recipe {recipe} />{/each}</div>
				{/if}
			{/snippet}
		</Blocks>
	{/if}
{/snippet}

<style>
	.untranslated {
		color: var(--muted);
		font-size: 0.9rem;
	}
</style>

