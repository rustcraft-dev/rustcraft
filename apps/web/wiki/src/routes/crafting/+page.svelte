<script lang="ts">
	import Page from '#lib/components/Page.svelte';
	import Recipe from '#lib/components/Recipe.svelte';
	import ItemLink from '#lib/components/ItemLink.svelte';
	import Slot from '#lib/components/Slot.svelte';
	import { ref } from '#lib/refs.ts';
	import { t } from '@rustcraft/ui/i18n/page.ts';
	import Words from '#lib/components/Words.svelte';
	import { tx } from '#lib/i18n.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	// The title of each category's group, as the page of the items names it
	const label = (c: string) => tx(`wiki.items.group.${c}`, undefined, c);
	let query = $state('');
	let small = $state(false);
	const fold = (s: string) =>
		s
			.normalize('NFD')
			.replace(/[̀-ͯ]/g, '')
			.toLowerCase();
	let shown = $derived.by(() => {
		const q = fold(query.trim());
		return data.recipes.filter((r) => {
			if (small && r.table) return false;
			if (!q) return true;
			const names = [r.output, ...r.cells.filter((c) => c !== null)].map((id) => fold(ref(id)?.name ?? id));
			return names.some((n) => n.includes(q));
		});
	});
</script>

<Page
	title={t('wiki.crafting.title')}
	description={t('wiki.crafting.description', { n: data.recipes.length })}
	kicker={t('wiki.crafting.kicker', { n: data.recipes.length })}
>
	<p>
		<Words text={t('wiki.crafting.intro')}
			>{#snippet key()}<kbd>E</kbd>{/snippet}{#snippet table()}<ItemLink id="CraftingTable" />{/snippet}</Words
		>
	</p>
	<p>
		<Words text={t('wiki.crafting.browser', { any: ref('#Planks')?.name ?? 'Any planks' })}
			>{#snippet browser()}<strong>{t('wiki.crafting.item_browser')}</strong>{/snippet}</Words
		>
	</p>

	<h2>{t('wiki.crafting.recipes')}</h2>
	<div class="filters">
		<input type="search" bind:value={query} placeholder={t('wiki.crafting.filter')} aria-label={t('wiki.crafting.filter_label')} />
		<label><input type="checkbox" bind:checked={small} /> {t('wiki.crafting.small')}</label>
	</div>

	{#each data.order as c (c)}
		{@const list = shown.filter((r) => r.category === c)}
		{#if list.length}
			<h3>{label(c)} <span class="count">{list.length}</span></h3>
			<div class="recipes">
				{#each list as recipe, i (i)}<Recipe {recipe} />{/each}
			</div>
		{/if}
	{:else}
		<p>{t('wiki.crafting.none')}</p>
	{/each}
	{#if !shown.length}<p>{t('wiki.crafting.none_for', { query })}</p>{/if}

	<h2>{t('wiki.crafting.families')}</h2>
	<p>{t('wiki.crafting.families_text')}</p>
	<ul class="families">
		{#each Object.entries(data.tags) as [tag, members] (tag)}
			<li>
				<strong>{ref(`#${tag}`)?.name}</strong>
				<span class="members">{#each members as id (id)}<Slot {id} />{/each}</span>
			</li>
		{/each}
	</ul>
</Page>

<style>
	.filters {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 10px 20px;
	}
	.filters input[type='search'] {
		font: inherit;
		color: var(--fg);
		background: var(--slot-deep);
		border: 2px solid var(--line);
		padding: 8px 12px;
		width: min(420px, 100%);
	}
	.filters input[type='search']:focus {
		outline: none;
		border-color: var(--rust);
	}
	.count {
		color: var(--muted);
		font-size: 0.9rem;
	}
	.families {
		list-style: none;
		padding: 0;
		display: grid;
		gap: 10px;
	}
	.families li {
		display: flex;
		align-items: center;
		gap: 14px;
		flex-wrap: wrap;
	}
	.families strong {
		min-width: 150px;
	}
	.members {
		display: flex;
		flex-wrap: wrap;
		gap: 2px;
	}
</style>
