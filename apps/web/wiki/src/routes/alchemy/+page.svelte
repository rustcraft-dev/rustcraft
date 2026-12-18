<script lang="ts">
	import { href } from '#lib/paths.ts';
	import { t } from '@rustcraft/ui/i18n/page.ts';
	import Words from '#lib/components/Words.svelte';
	import { decimal, duration, tx } from '#lib/i18n.ts';
	import Page from '#lib/components/Page.svelte';
	import Slot from '#lib/components/Slot.svelte';
	import Recipe from '#lib/components/Recipe.svelte';
	import ItemLink from '#lib/components/ItemLink.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	// What each potion's effect does, in a few words (`wiki.alchemy.effect.<Effect>`)
	const effect = (p: { potion: { effect: string }; effectName: string }) =>
		tx(`wiki.alchemy.effect.${p.potion.effect}`, undefined, p.effectName);
</script>

<Page
	title={t('wiki.alchemy.title')}
	description={t('wiki.alchemy.description')}
	kicker={t('wiki.alchemy.kicker', { n: decimal(data.seconds) })}
>
	{#snippet icon()}<Slot id="Alembic" big link={false} />{/snippet}

	<p>
		<Words text={t('wiki.alchemy.intro', { n: decimal(data.seconds) })}
			>{#snippet alembic()}<ItemLink id="Alembic" />{/snippet}</Words
		>
	</p>

	<div class="recipes">
		<Recipe recipe={data.alembic} />
		<Recipe recipe={data.vial} />
	</div>

	<h2>{t('wiki.alchemy.steps')}</h2>
	<ol>
		<li>
			<Words text={t('wiki.alchemy.step_vials')}
				>{#snippet vial()}<ItemLink id="GlassVial" />{/snippet}{#snippet water()}<ItemLink id="WaterVial" />{/snippet}</Words
			>
		</li>
		<li>
			<Words text={t('wiki.alchemy.step_base')}
				>{#snippet ingredient()}<ItemLink id={data.base.ingredient} />{/snippet}{#snippet base()}<ItemLink
						id={data.base.result}
					/>{/snippet}</Words
			>
		</li>
		<li>{t('wiki.alchemy.step_potion')}</li>
		<li>
			<Words text={t('wiki.alchemy.step_modifiers')}
				>{#snippet longer()}<ItemLink id={data.longer} />{/snippet}{#snippet stronger()}<ItemLink
						id={data.stronger}
					/>{/snippet}</Words
			>
		</li>
	</ol>

	<h2>{t('wiki.alchemy.potions')}</h2>
	<div class="wide">
		<table>
			<thead>
				<tr
					><th>{t('wiki.seo.kind.potion')}</th><th>{t('wiki.alchemy.ingredient')}</th><th>{t('wiki.item.effect')}</th><th class="n"
						>{t('wiki.alchemy.lasts')}</th
					><th>{t('wiki.alchemy.longer')}</th><th>{t('wiki.alchemy.stronger')}</th></tr
				>
			</thead>
			<tbody>
				{#each data.potions as p (p.result)}
					<tr>
						<td><ItemLink id={p.result} /></td>
						<td><ItemLink id={p.ingredient} /></td>
						<td><a href={href(`/effects#${p.potion.effect}`)}>{effect(p)}</a></td>
						<td class="n">{p.potion.seconds ? duration(p.potion.seconds) : t('wiki.alchemy.instant')}</td>
						<td>{p.potion.longer ? duration(p.potion.seconds * 2) : '–'}</td>
						<td>{p.potion.stronger ? (p.potion.seconds ? `II, ${duration(p.potion.seconds / 2)}` : 'II') : '–'}</td>
					</tr>
				{/each}
			</tbody>
		</table>
	</div>

	<h2>{t('wiki.alchemy.splash')}</h2>
	<p>
		{t('wiki.alchemy.splash_text')}
	</p>

	<h2>{t('wiki.alchemy.meet')}</h2>
	<p>
		<Words text={t('wiki.alchemy.meet_text')}
			>{#snippet milk()}<ItemLink id="MilkBucket" />{/snippet}{#snippet effects()}<a href={href('/effects')}
					>{t('wiki.alchemy.status_effects')}</a
				>{/snippet}</Words
		>
	</p>
</Page>
