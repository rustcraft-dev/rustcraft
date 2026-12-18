<script lang="ts">
	import { href } from '#lib/paths.ts';
	import { t } from '@rustcraft/ui/i18n/page.ts';
	import Words from '#lib/components/Words.svelte';
	import { percent, tx } from '#lib/i18n.ts';
	import Page from '#lib/components/Page.svelte';
	import Infobox from '#lib/components/Infobox.svelte';
	import Slot from '#lib/components/Slot.svelte';
	import ItemLink from '#lib/components/ItemLink.svelte';
	import { range } from '#lib/format.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	let b = $derived(data.biome);
	const chance = (c: { edge: number; heart: number }) =>
		c.edge === c.heart
			? percent(c.heart)
			: t('wiki.biome.edge_heart', { edge: percent(c.edge), heart: percent(c.heart) });
	/// A tree's name: a named kind's (`wiki.tree.<Kind>`), or the one its load gives a shape.
	const treeName = (tr: { tree: string; name: string | null }) => tr.name ?? tx(`wiki.tree.${tr.tree}`, undefined, tr.tree);
	const rain = (r: string) => tx(`wiki.biome.rain.${r}`, undefined, r);

	let plants = $derived(
		[
			b.flora.flowers ? { id: 'Dandelion', text: t('wiki.biome.flowers', { share: percent(b.flora.flowers) }) } : null,
			b.flora.tall_grass.heart ? { id: 'TallGrass', text: t('wiki.biome.tall_grass', { chance: chance(b.flora.tall_grass) }) } : null,
			b.flora.ferns.heart ? { id: 'Fern', text: t('wiki.biome.ferns', { chance: chance(b.flora.ferns) }) } : null,
			b.flora.cacti ? { id: 'Cactus', text: t('wiki.biome.cacti', { share: percent(b.flora.cacti) }) } : null,
			b.flora.ice_spikes ? { id: 'Ice', text: t('wiki.biome.ice_spikes', { share: percent(b.flora.ice_spikes) }) } : null
		].filter((p) => p !== null)
	);
</script>

<Page
	title={data.name}
	seo={data.seo.title}
	description={data.seo.description}
	kicker={data.note}
	image={data.seo.image}
	imageAlt={t('wiki.biome.image_alt', { name: data.name })}
	crumbs={[{ name: t('wiki.biomes.title'), path: '/biomes' }]}
>
	{#snippet icon()}<span class="swatch" style:background={data.colour}><Slot id={b.ground.surface} link={false} /></span>{/snippet}

	<Infobox title={data.name}>
		{#snippet picture()}<span class="swatch big" style:background={data.colour}><Slot id={b.ground.surface} big link={false} /></span>{/snippet}
		<dt>{t('wiki.biome.surface')}</dt>
		<dd><ItemLink id={b.ground.surface} /></dd>
		<dt>{t('wiki.biome.below')}</dt>
		<dd><ItemLink id={b.ground.sub_surface} /></dd>
		<dt>{t('wiki.biome.rain')}</dt>
		<dd>{rain(b.look.precipitation)}</dd>
		{#if b.ground.frozen}<dt>{t('wiki.biome.water')}</dt><dd>{t('wiki.biome.frozen')}</dd>{/if}
		<dt>{t('wiki.biome.villages')}</dt>
		<dd>
			{b.village
				? t('wiki.biome.village_style', { style: tx(`wiki.biome.village.${b.village}`, undefined, b.village) })
				: t('wiki.biome.none')}
		</dd>
		<dt>{t('wiki.biome.locate')}</dt>
		<dd><code>/locate biome {b.key.replace('rustcraft:', '')}</code></dd>
	</Infobox>

	{#if data.parents.length || data.border}
		<p>
			{#if data.border}{@const border = data.border}<Words text={t('wiki.biome.border')}
					>{#snippet biome()}<a href={href(border.href)}>{border.name}</a>{/snippet}</Words
				>{/if}
			{#each data.parents as p (p.href)}
				<Words text={t('wiki.biome.inside')}>{#snippet biome()}<a href={href(p.href)}>{p.name}</a>{/snippet}</Words>
			{/each}
		</p>
	{/if}

	<h2>{t('wiki.biome.trees')}</h2>
	{#if !data.trees.length && !plants.length && !b.flora.giant_trees}
		<p>{t('wiki.biome.nothing_grows')}</p>
	{:else}
		<ul>
			{#each data.trees as tree (tree.tree)}
				<li>
					{#if tree.sapling}<ItemLink id={tree.sapling} label={treeName(tree)} />{:else}{treeName(tree)}{/if},
					{t('wiki.biome.of_columns', { chance: chance(tree.chance) })}
				</li>
			{/each}
			{#if b.flora.giant_trees}<li>{t('wiki.biome.giant_trees')}</li>{/if}
			{#each plants as p (p.id)}
				<li><ItemLink id={p.id} label={p.text} /></li>
			{/each}
		</ul>
	{/if}

	<h2>{t('wiki.creatures.group.Animals')}</h2>
	{#if b.herds.length}
		<table>
			<thead
				><tr
					><th>{t('wiki.kind.animal')}</th><th class="n">{t('wiki.creature.herd')}</th><th class="n">{t('wiki.creature.chance_chunk')}</th></tr
				></thead
			>
			<tbody>
				{#each b.herds as h (h.kind)}
					<tr>
						<td><ItemLink id={h.kind} /></td>
						<td class="n">{range(h.fewest, h.most)}</td>
						<td class="n">{percent(h.chance)}</td>
					</tr>
				{/each}
			</tbody>
		</table>
		<p>{t('wiki.biome.herd_rolled')}</p>
	{:else}
		<p>{t('wiki.biome.no_herds')}</p>
	{/if}

	{#if data.subBiomes.length || data.altitude.length}
		<h2>{t('wiki.biome.nearby')}</h2>
		<ul>
			{#each data.subBiomes as s (s.href)}
				<li>
					<Words text={t('wiki.biome.patches', { share: percent(s.share) })}
						>{#snippet biome()}<a href={href(s.href)}>{s.name}</a>{/snippet}</Words
					>
				</li>
			{/each}
			{#each data.altitude as a (a.href)}
				<li>
					<Words text={t('wiki.biome.above', { height: a.height })}
						>{#snippet biome()}<a href={href(a.href)}>{a.name}</a>{/snippet}</Words
					>
				</li>
			{/each}
		</ul>
	{/if}
</Page>

<style>
	.swatch {
		display: inline-grid;
		place-items: center;
		width: 64px;
		height: 64px;
	}
	.swatch.big {
		width: 96px;
		height: 96px;
	}
</style>
