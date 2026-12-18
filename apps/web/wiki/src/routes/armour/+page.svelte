<script lang="ts">
	import { href } from '#lib/paths.ts';
	import { t } from '@rustcraft/ui/i18n/page.ts';
	import Words from '#lib/components/Words.svelte';
	import { tx } from '#lib/i18n.ts';
	import Page from '#lib/components/Page.svelte';
	import Slot from '#lib/components/Slot.svelte';
	import ItemLink from '#lib/components/ItemLink.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
</script>

<Page
	title={t('wiki.armour.title')}
	description={t('wiki.armour.description')}
	kicker={t('wiki.armour.kicker')}
>
	{#snippet icon()}<Slot id="IronChestplate" big link={false} />{/snippet}

	<p>
		<Words text={t('wiki.armour.intro')}
			>{#snippet protection()}<a href={href('/enchanting')}>{t('wiki.armour.protection')}</a>{/snippet}</Words
		>
	</p>
	<p>
		{t('wiki.armour.softens')}
	</p>

	<h2>{t('wiki.armour.suits')}</h2>
	<div class="wide">
		<table>
			<thead>
				<tr>
					<th>{t('wiki.enchanting.material')}</th>
					{#each data.pieces as p (p)}<th>{tx(`wiki.piece.${p}`, undefined, p)}</th>{/each}
					<th class="n">{t('wiki.armour.full')}</th>
				</tr>
			</thead>
			<tbody>
				{#each data.sets as s (s.material)}
					<tr>
						<td><strong>{tx(`wiki.material.${s.material}`, undefined, s.material)}</strong></td>
						{#each s.pieces as p (p.id)}
							<td>
								<span class="piece"><Slot id={p.id} /><span
										>{t('wiki.armour.pts', { n: p.points })}<br /><small>{t('wiki.armour.hits', { n: p.durability })}</small></span
									></span>
							</td>
						{/each}
						<td class="n">{t('wiki.armour.pts', { n: s.total })}, {s.total * 4} %</td>
					</tr>
				{/each}
			</tbody>
		</table>
	</div>
	<p>
		<Words text={t('wiki.armour.repair')}
			>{#snippet anvil()}<ItemLink id="Anvil" />{/snippet}{#snippet leather()}<ItemLink id="Leather" />{/snippet}{#snippet
				bronze()}<ItemLink id="BronzeIngot" />{/snippet}{#snippet iron()}<ItemLink id="IronIngot" />{/snippet}{#snippet
				diamond()}<ItemLink id="Diamond" />{/snippet}</Words
		>
	</p>

	<h2>{t('wiki.armour.horse')}</h2>
	<p>{t('wiki.armour.horse_text')}</p>
	<table>
		<thead
			><tr><th>{t('wiki.armour.armour')}</th><th class="n">{t('wiki.armour.points')}</th><th class="n">{t('wiki.armour.absorbs')}</th></tr
			></thead
		>
		<tbody>
			{#each data.horse as h (h.id)}
				<tr><td><ItemLink id={h.id} /></td><td class="n">{h.points}</td><td class="n">{h.points * 4} %</td></tr>
			{/each}
		</tbody>
	</table>
	<p>{t('wiki.armour.horse_found')}</p>
</Page>

<style>
	.piece {
		display: flex;
		align-items: center;
		gap: 8px;
		white-space: nowrap;
	}
	small {
		color: var(--muted);
	}
</style>
