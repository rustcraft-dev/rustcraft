<script lang="ts">
	import { href } from '#lib/paths.ts';
	import { t } from '@rustcraft/ui/i18n/page.ts';
	import Words from '#lib/components/Words.svelte';
	import Page from '#lib/components/Page.svelte';
	import Slot from '#lib/components/Slot.svelte';
	import ItemLink from '#lib/components/ItemLink.svelte';
	import { decimal, tierLevel, tx } from '#lib/i18n.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
</script>

<Page
	title={t('wiki.tools.title')}
	description={t('wiki.tools.description')}
	kicker={t('wiki.tools.kicker')}
>
	{#snippet icon()}<Slot id="IronPickaxe" big link={false} />{/snippet}

	<p>
		<Words text={t('wiki.tools.intro')}>{#snippet nothing()}<strong>{t('wiki.tools.drop_nothing')}</strong>{/snippet}</Words>
	</p>

	<h2>{t('wiki.tools.tiers')}</h2>
	<div class="wide">
		<table>
			<thead>
				<tr>
					<th>{t('wiki.tools.tier')}</th>
					{#each data.kinds as k (k)}<th>{tx(`wiki.tool_kind.${k}`, undefined, k)}</th>{/each}
					<th class="n">{t('wiki.tools.speed')}</th>
					<th class="n">{t('wiki.tools.durability')}</th>
					<th>{t('wiki.tools.harvests')}</th>
				</tr>
			</thead>
			<tbody>
				{#each data.tiers as tier (tier.tier)}
					<tr>
						<td><strong>{tx(`wiki.tier.${tier.tier}`, undefined, tier.tier)}</strong></td>
						{#each tier.kinds as id, i (i)}<td>{#if id}<Slot {id} />{/if}</td>{/each}
						<td class="n">×{decimal(tier.speed)}</td>
						<td class="n">{tier.durability}</td>
						<td>{t('wiki.tools.level', { level: tier.level })}</td>
					</tr>
				{/each}
			</tbody>
		</table>
	</div>
	<p>
		<Words text={t('wiki.tools.gold')}
			>{#snippet efficiency()}<a href={href('/enchanting')}>{t('wiki.tools.efficiency')}</a>{/snippet}</Words
		>
	</p>

	<h2>{t('wiki.tools.which')}</h2>
	{#each data.needs as ids, level (level)}
		<h3>{t('wiki.tools.need', { level, tier: tierLevel(level), tier_lower: tierLevel(level).toLowerCase() })}</h3>
		<p class="slots">{#each ids as id (id)}<Slot {id} />{/each}</p>
	{/each}

	<h2>{t('wiki.tools.other')}</h2>
	<ul>
		<li><Words text={t('wiki.tools.flint')}>{#snippet item()}<ItemLink id="FlintAndSteel" />{/snippet}</Words></li>
		<li>
			<Words text={t('wiki.tools.rod')}
				>{#snippet item()}<ItemLink id="FishingRod" />{/snippet}{#snippet fishing()}<a href={href('/guides/fishing')}
						>{t('wiki.tools.fishing')}</a
					>{/snippet}</Words
			>
		</li>
		<li><Words text={t('wiki.tools.bucket')}>{#snippet item()}<ItemLink id="Bucket" />{/snippet}</Words></li>
		<li>
			<Words text={t('wiki.tools.compass')}
				>{#snippet item()}<ItemLink id="Compass" />{/snippet}{#snippet depths()}<ItemLink id="DepthsCompass" />{/snippet}</Words
			>
		</li>
		<li><Words text={t('wiki.tools.portal')}>{#snippet item()}<ItemLink id="PortalGun" />{/snippet}</Words></li>
	</ul>
</Page>

<style>
	.slots {
		display: flex;
		flex-wrap: wrap;
		gap: 2px;
		max-width: none;
	}
	td {
		padding: 3px 8px;
	}
</style>
