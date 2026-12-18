<script lang="ts">
	import Page from '#lib/components/Page.svelte';
	import Slot from '#lib/components/Slot.svelte';
	import ItemLink from '#lib/components/ItemLink.svelte';
	import { t } from '@rustcraft/ui/i18n/page.ts';
	import Words from '#lib/components/Words.svelte';
	import { decimal, duration } from '#lib/i18n.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	// One row per result: the ores and the logs share theirs
	let byOutput = $derived(
		Object.entries(
			data.smelts.reduce<Record<string, string[]>>((acc, s) => {
				(acc[s.output] ??= []).push(s.input);
				return acc;
			}, {})
		)
	);
	let fuelGroups = $derived(
		Object.entries(
			data.fuels.reduce<Record<number, string[]>>((acc, f) => {
				(acc[f.seconds] ??= []).push(f.id);
				return acc;
			}, {})
		).sort((a, b) => +b[0] - +a[0])
	);
</script>

<Page
	title={t('wiki.smelting.title')}
	description={t('wiki.smelting.description')}
	kicker={t('wiki.smelting.kicker', { n: decimal(data.cookSeconds) })}
>
	{#snippet icon()}<Slot id="Furnace" big link={false} />{/snippet}

	<p>
		<Words text={t('wiki.smelting.intro')}
			>{#snippet furnace()}<ItemLink id="Furnace" />{/snippet}{#snippet cobblestone()}<ItemLink
					id="Cobblestone"
				/>{/snippet}{#snippet time()}<strong>{t('wiki.smelting.seconds', { n: decimal(data.cookSeconds) })}</strong
				>{/snippet}</Words
		>
	</p>
	<ul>
		<li>{t('wiki.smelting.lit')}</li>
		<li>{t('wiki.smelting.out_of_fuel')}</li>
		<li>
			{t('wiki.smelting.away')}
		</li>
		<li>{t('wiki.smelting.breaking')}</li>
		<li>{t('wiki.smelting.experience')}</li>
	</ul>

	<h2>{t('wiki.crafting.recipes')}</h2>
	<div class="wide">
		<table>
			<thead><tr><th>{t('wiki.item.put_in')}</th><th>{t('wiki.smelting.get_out')}</th></tr></thead>
			<tbody>
				{#each byOutput as [output, inputs] (output)}
					<tr>
						<td class="ins">{#each inputs as id (id)}<ItemLink {id} />{/each}</td>
						<td><ItemLink id={output} /></td>
					</tr>
				{/each}
			</tbody>
		</table>
	</div>

	<h2>{t('wiki.item.fuels')}</h2>
	<table>
		<thead
			><tr><th>{t('wiki.item.fuel')}</th><th class="n">{t('wiki.item.burns')}</th><th class="n">{t('wiki.item.smelts')}</th></tr
			></thead
		>
		<tbody>
			{#each fuelGroups as [seconds, ids] (seconds)}
				<tr>
					<td class="ins">{#each ids as id (id)}<Slot {id} />{/each}</td>
					<td class="n">{duration(+seconds)}</td>
					<td class="n">{t('wiki.smelting.items', { n: decimal(+(+seconds / data.cookSeconds).toFixed(2)) })}</td>
				</tr>
			{/each}
		</tbody>
	</table>
	<p>
		<Words text={t('wiki.smelting.lava')}
			>{#snippet lava()}<ItemLink id="LavaBucket" />{/snippet}{#snippet bucket()}<ItemLink id="Bucket" />{/snippet}</Words
		>
	</p>
</Page>

<style>
	.ins {
		display: flex;
		flex-wrap: wrap;
		gap: 4px 14px;
		max-width: 640px;
	}
	td.ins {
		display: table-cell;
	}
	td.ins > :global(*) {
		margin: 2px 12px 2px 0;
	}
</style>
