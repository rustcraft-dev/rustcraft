<script lang="ts">
	import { href } from '#lib/paths.ts';
	import { t } from '@rustcraft/ui/i18n/page.ts';
	import Words from '#lib/components/Words.svelte';
	import { decimal } from '#lib/i18n.ts';
	import Page from '#lib/components/Page.svelte';
	import Slot from '#lib/components/Slot.svelte';
	import ItemLink from '#lib/components/ItemLink.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
</script>

<Page
	title={t('wiki.weapons.title')}
	description={t('wiki.weapons.description')}
	kicker={t('wiki.weapons.kicker')}
>
	{#snippet icon()}<Slot id="IronSword" big link={false} />{/snippet}

	<p>
		<Words text={t('wiki.weapons.intro')}
			>{#snippet combat()}<a href={href('/guides/combat')}>{t('wiki.weapons.combat')}</a>{/snippet}</Words
		>
	</p>

	<h2>{t('wiki.weapons.melee')}</h2>
	<p>{t('wiki.weapons.sorted')}</p>
	<div class="wide">
		<table>
			<thead>
				<tr
					><th>{t('wiki.weapons.weapon')}</th><th class="n">{t('wiki.weapons.damage')}</th><th class="n">{t('wiki.weapons.recharge')}</th><th
						class="n">{t('wiki.weapons.per_second')}</th
					><th class="n">{t('wiki.tools.durability')}</th></tr
				>
			</thead>
			<tbody>
				{#each data.weapons as w (w.id)}
					<tr>
						<td><ItemLink id={w.id} /></td>
						<td class="n">{w.damage}</td>
						<td class="n">{decimal(w.recharge)} s</td>
						<td class="n">{decimal((w.damage / w.recharge).toFixed(1))}</td>
						<td class="n">{w.durability ?? '–'}</td>
					</tr>
				{/each}
			</tbody>
		</table>
	</div>
	<ul>
		<li>{t('wiki.weapons.sweep')}</li>
		<li><Words text={t('wiki.weapons.spear')}>{#snippet item()}<ItemLink id="Spear" />{/snippet}</Words></li>
		<li><Words text={t('wiki.weapons.mace')}>{#snippet item()}<ItemLink id="Mace" />{/snippet}</Words></li>
		<li>{t('wiki.weapons.axes')}</li>
	</ul>

	<h2>{t('wiki.weapons.ranged')}</h2>
	<dl class="ranged">
		<dt><ItemLink id="Bow" /></dt>
		<dd>
			<Words text={t('wiki.weapons.bow')}
				>{#snippet power()}<a href={href('/enchanting')}>{t('wiki.weapons.bow_power')}</a>{/snippet}{#snippet arrow()}<ItemLink
						id="Arrow"
					/>{/snippet}</Words
			>
		</dd>
		<dt><ItemLink id="Crossbow" /></dt>
		<dd><Words text={t('wiki.weapons.crossbow')}>{#snippet bolt()}<ItemLink id="Bolt" />{/snippet}</Words></dd>
		<dt><ItemLink id="ThrowingAxe" /></dt>
		<dd>{t('wiki.weapons.throwing')}</dd>
		<dt><ItemLink id="Shield" /></dt>
		<dd>
			{t('wiki.weapons.shield')}
		</dd>
	</dl>
</Page>

<style>
	.ranged {
		max-width: 72ch;
	}
	.ranged dt {
		margin-top: 12px;
		font-weight: 600;
	}
	.ranged dd {
		margin: 4px 0 0;
	}
</style>
