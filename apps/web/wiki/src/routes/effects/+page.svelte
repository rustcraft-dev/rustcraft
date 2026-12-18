<script lang="ts">
	import Page from '#lib/components/Page.svelte';
	import ItemLink from '#lib/components/ItemLink.svelte';
	import { duration } from '#lib/i18n.ts';
	import { t } from '@rustcraft/ui/i18n/page.ts';
	import Words from '#lib/components/Words.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
</script>

<Page
	title={t('wiki.effects.title')}
	description={t('wiki.effects.description')}
	kicker={t('wiki.effects.kicker')}
>
	<ul>
		<li>{t('wiki.effects.stronger')}</li>
		<li><Words text={t('wiki.effects.milk')}>{#snippet milk()}<ItemLink id="MilkBucket" />{/snippet}</Words></li>
		<li>{t('wiki.effects.creative')}</li>
	</ul>

	{#each data.effects as e (e.id)}
		<section id={e.id}>
			<h2>
				{e.title}
				<span class="kind" class:good={e.beneficial}>{e.beneficial ? t('wiki.effects.good') : t('wiki.effects.harmful')}</span>
			</h2>
			<p>{e.text}</p>
			{#if e.potions.length || e.foods.length || e.mobs.length}
				<p class="from">
					<span>{t('wiki.effects.from')}</span>
					{#each e.potions as id (id)}<ItemLink {id} />{/each}
					{#each e.foods as f (f.id)}<span
							><Words text={t('wiki.effects.food', { level: f.level, time: duration(f.seconds) })}
								>{#snippet food()}<ItemLink id={f.id} />{/snippet}</Words
							></span
						>{/each}
					{#each e.mobs as m (m.id)}<span
							><Words text={t('wiki.effects.blow', { text: m.text })}>{#snippet mob()}<ItemLink id={m.id} />{/snippet}</Words
							></span
						>{/each}
				</p>
			{/if}
		</section>
	{/each}
</Page>

<style>
	section {
		scroll-margin-top: 80px;
	}
	.kind {
		font-size: 0.85rem;
		font-family: var(--body);
		font-weight: 500;
		color: var(--bad);
		vertical-align: middle;
		margin-left: 8px;
	}
	.kind.good {
		color: var(--good);
	}
	.from {
		display: flex;
		flex-wrap: wrap;
		gap: 6px 18px;
		color: var(--muted);
	}
</style>
