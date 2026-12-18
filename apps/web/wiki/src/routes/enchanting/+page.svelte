<script lang="ts">
	import { href } from '#lib/paths.ts';
	import { t } from '@rustcraft/ui/i18n/page.ts';
	import Words from '#lib/components/Words.svelte';
	import { tx } from '#lib/i18n.ts';
	import Page from '#lib/components/Page.svelte';
	import Slot from '#lib/components/Slot.svelte';
	import Recipe from '#lib/components/Recipe.svelte';
	import ItemLink from '#lib/components/ItemLink.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	// What each enchantment goes on (`wiki.enchanting.fits.<Id>`), and a note for some (`.note.<Id>`)
	const fits = (id: string) => tx(`wiki.enchanting.fits.${id}`, undefined, '');
	const note = (id: string) => tx(`wiki.enchanting.note.${id}`, undefined, '');
	// Levels to pay to reach each level, from the one below
	const COST = [3, 5, 8];
	// What the merges and repairs before add to the price of the next
	const PENALTY = [0, 1, 3, 7, 15, 31, 63];
</script>

<Page
	title={t('wiki.enchanting.title')}
	description={t('wiki.enchanting.description')}
	kicker={t('wiki.enchanting.kicker')}
>
	{#snippet icon()}<Slot id="EngravingTable" big link={false} />{/snippet}

	<h2>{t('wiki.enchanting.table')}</h2>
	<p>
		<Words text={t('wiki.enchanting.table_text')}>{#snippet table()}<ItemLink id="EngravingTable" />{/snippet}</Words>
	</p>
	<p>
		{t('wiki.enchanting.shelves')}
	</p>
	<p>
		{t('wiki.enchanting.rare')}
	</p>
	{#if data.table}<div class="recipes"><Recipe recipe={data.table} /></div>{/if}
	<table>
		<thead
			><tr><th>{t('wiki.enchanting.level')}</th><th class="n">{t('wiki.enchanting.costs')}</th><th class="n"
					>{t('wiki.enchanting.in_all')}</th
				></tr
			></thead
		>
		<tbody>
			{#each COST as c, i (i)}
				<tr><td>{['I', 'II', 'III'][i]}</td><td class="n">{t('wiki.enchanting.levels', { n: c })}</td><td class="n"
						>{t('wiki.enchanting.levels', { n: COST.slice(0, i + 1).reduce((a, b) => a + b, 0) })}</td
					></tr>
			{/each}
		</tbody>
	</table>

	<h2>{t('wiki.enchanting.enchantments')}</h2>
	<div class="wide">
		<table>
			<thead><tr><th>{t('wiki.enchanting.enchantment')}</th><th>{t('wiki.enchanting.on')}</th><th>I</th><th>II</th><th>III</th></tr></thead>
			<tbody>
				{#each data.enchantments as e (e.id)}
					<tr id={e.id}>
						<td><strong>{e.name}</strong></td>
						<td>{fits(e.id)}{#if note(e.id)}<br /><small>{note(e.id)}</small>{/if}</td>
						{#each e.levels as l, i (i)}<td>{l}</td>{/each}
					</tr>
				{/each}
			</tbody>
		</table>
	</div>

	<h2>{t('wiki.enchanting.anvil')}</h2>
	{#if data.anvil}<div class="recipes"><Recipe recipe={data.anvil} /></div>{/if}
	<p>
		<Words text={t('wiki.enchanting.anvil_text')}>{#snippet anvil()}<ItemLink id="Anvil" />{/snippet}</Words>
	</p>
	<dl class="jobs">
		<dt>{t('wiki.enchanting.repair')}</dt>
		<dd>
			{t('wiki.enchanting.repair_text')}
		</dd>
		<dt>{t('wiki.enchanting.merge')}</dt>
		<dd>
			{t('wiki.enchanting.merge_text')}
		</dd>
		<dt>{t('wiki.enchanting.rename')}</dt>
		<dd>{t('wiki.enchanting.rename_text')}</dd>
	</dl>
	<p>
		{t('wiki.enchanting.dearer')}
	</p>
	<table>
		<thead><tr><th>{t('wiki.enchanting.times')}</th>{#each PENALTY as _, i (i)}<th class="n">{i}</th>{/each}</tr></thead>
		<tbody><tr><td>{t('wiki.enchanting.extra')}</td>{#each PENALTY as p, i (i)}<td class="n">{p}</td>{/each}</tr></tbody>
	</table>

	<h3>{t('wiki.enchanting.materials')}</h3>
	<table>
		<thead><tr><th>{t('wiki.enchanting.material')}</th><th>{t('wiki.enchanting.repairs')}</th></tr></thead>
		<tbody>
			{#each data.repairs as [material, ids] (material)}
				<tr>
					<td><ItemLink id={material} /></td>
					<td class="slots">{#each ids as id (id)}<Slot {id} />{/each}</td>
				</tr>
			{/each}
		</tbody>
	</table>
	<p>
		<Words text={t('wiki.enchanting.experience')}
			>{#snippet progression()}<a href={href('/guides/progression')}>{t('wiki.enchanting.progression')}</a>{/snippet}</Words
		>
	</p>
</Page>

<style>
	.jobs {
		max-width: 72ch;
	}
	.jobs dt {
		font-family: var(--display);
		color: var(--rust);
		margin-top: 10px;
	}
	.jobs dd {
		margin: 2px 0 0;
	}
	.slots :global(.slot) {
		margin: 1px;
	}
	small {
		color: var(--muted);
	}
</style>
