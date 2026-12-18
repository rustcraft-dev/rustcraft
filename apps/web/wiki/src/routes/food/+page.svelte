<script lang="ts">
	import { href } from '#lib/paths.ts';
	import { t } from '@rustcraft/ui/i18n/page.ts';
	import Words from '#lib/components/Words.svelte';
	import Page from '#lib/components/Page.svelte';
	import Slot from '#lib/components/Slot.svelte';
	import ItemLink from '#lib/components/ItemLink.svelte';
	import { num } from '#lib/format.ts';
	import { decimal, duration } from '#lib/i18n.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
</script>

<Page
	title={t('wiki.food.title')}
	description={t('wiki.food.description')}
	kicker={t('wiki.food.kicker')}
>
	{#snippet icon()}<Slot id="RoastBeef" big link={false} />{/snippet}

	<p>
		<Words text={t('wiki.food.intro')}
			>{#snippet hunger()}<strong>{t('wiki.food.hunger_word')}</strong>{/snippet}{#snippet saturation()}<strong
					>{t('wiki.food.saturation_word')}</strong
				>{/snippet}{#snippet health()}<a href={href('/guides/health')}>{t('wiki.food.health')}</a>{/snippet}</Words
		>
	</p>

	<div class="wide">
		<table>
			<thead>
				<tr
					><th>{t('wiki.food.food')}</th><th class="n">{t('wiki.food.hunger')}</th><th class="n">{t('wiki.food.saturation')}</th><th
						>{t('wiki.food.get')}</th
					><th>{t('wiki.food.notes')}</th></tr
				>
			</thead>
			<tbody>
				{#each data.foods as f (f.id)}
					<tr>
						<td><ItemLink id={f.id} /></td>
						<td class="n">{f.hunger}</td>
						<td class="n">{decimal(num(f.saturation))}</td>
						<td>
							{#if f.cooked}<Words text={t('wiki.food.smelt')}>{#snippet raw()}<ItemLink id={f.cooked!} />{/snippet}</Words
								>{:else if f.crafted}<a href={href(`/items/${f.id.replace(/([a-z])([A-Z])/g, '$1-$2').toLowerCase()}`)}
									>{t('wiki.food.crafted')}</a
								>{:else}{t('wiki.food.found')}{/if}
						</td>
						<td>
							{#if f.effect}<a href={href(`/effects#${f.effect.effect}`)}>{f.effectShown} {f.effect.level > 1 ? 'II' : 'I'}</a
								>, {duration(f.effect.seconds)}.{/if}
							{#if f.remains}<Words text={t('wiki.food.leaves')}>{#snippet remains()}<ItemLink id={f.remains!} />{/snippet}</Words
								>{/if}
						</td>
					</tr>
				{/each}
			</tbody>
		</table>
	</div>
	<p>
		<Words text={t('wiki.food.milk')}>{#snippet milk()}<ItemLink id="MilkBucket" />{/snippet}</Words>
	</p>
</Page>
