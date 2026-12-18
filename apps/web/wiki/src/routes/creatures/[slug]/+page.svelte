<script lang="ts">
	import { href, inWiki } from '#lib/paths.ts';
	import { DEFAULT_LANG } from '@rustcraft/ui/i18n/index.ts';
	import { lang, t } from '@rustcraft/ui/i18n/page.ts';
	import Words from '#lib/components/Words.svelte';
	import { decimal, percent, sep, tx } from '#lib/i18n.ts';
	import { REPO } from '@rustcraft/ui/links.ts';
	import Page from '#lib/components/Page.svelte';
	import Infobox from '#lib/components/Infobox.svelte';
	import Slot from '#lib/components/Slot.svelte';
	import ItemLink from '#lib/components/ItemLink.svelte';
	import Line from '#lib/components/markup/Line.svelte';
	import { num, range } from '#lib/format.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	let mob = $derived(data.mob);
	let facts = $derived(data.facts);
	let name = $derived((lang() === DEFAULT_LANG ? mob.name.en : (mob.name[lang()] || mob.name.en)) ?? mob.id);
	// Its name in the other language: the French one on an English page, the English one elsewhere
	let otherName = $derived(lang() === DEFAULT_LANG ? mob.name.fr : mob.name.en);
	// The coats of `crates/shared/src/world/mobs.rs` (`Coat::base`) and the model of each
	const COATS = [
		{ name: 'Bay', model: 'Horse', speed: 8.5, endurance: 8 },
		{ name: 'Chestnut', model: 'HorseChestnut', speed: 9.5, endurance: 6.5 },
		{ name: 'Black', model: 'HorseBlack', speed: 10, endurance: 5 },
		{ name: 'Grey', model: 'HorseGrey', speed: 8, endurance: 11 },
		{ name: 'White', model: 'HorseWhite', speed: 9, endurance: 8.5 },
		{ name: 'Dun', model: 'HorseDun', speed: 7.5, endurance: 13 }
	];
	const coat = (c: string) => tx(`wiki.creature.coat.${c}`, undefined, c);
	let kind = $derived(
		t(
			mob.boss
				? 'wiki.kind.boss'
				: mob.hostile
					? 'wiki.kind.hostile'
					: mob.villager
						? 'wiki.kind.villager'
						: mob.aquatic
							? 'wiki.kind.fish'
							: 'wiki.kind.animal'
		)
	);
	const alt = $derived(t('wiki.creature.picture_alt', { name: name.toLowerCase(), Name: name }));
</script>

<Page
	title={name}
	seo={data.seo.title}
	description={data.seo.description}
	kicker={facts.summary || undefined}
	image={data.seo.image}
	imageAlt={alt}
	crumbs={[{ name: t('wiki.creatures.title'), path: '/creatures' }]}
>
	{#snippet icon()}<Slot id="mob:{mob.id}" big link={false} />{/snippet}

	<Infobox title={name}>
		{#snippet picture()}{#if data.portrait}<img class="portrait" src={inWiki(`/creatures/${mob.id}.png`)} {alt} width="220" height="220" />{:else}<Slot id="mob:{mob.id}" big link={false} size={48} />{/if}{/snippet}
		<dt>{t('wiki.creature.kind')}</dt>
		<dd>{kind}</dd>
		{#if data.origin}
			<dt>{t('wiki.creature.from')}</dt>
			<dd>{#if data.origin.href}<a href={href(data.origin.href)}>{data.origin.name}</a>{:else}{data.origin.name}{/if}</dd>
		{/if}
		<dt>{t('wiki.creature.health')}</dt>
		<dd>{t('wiki.creature.health_value', { health: mob.health, hearts: decimal(mob.health / 2) })}</dd>
		{#if facts.damage}<dt>{t('wiki.item.damage')}</dt><dd>{facts.damage}</dd>{/if}
		{#if facts.effect}<dt>{t('wiki.creature.blow')}</dt><dd>{facts.effect}</dd>{/if}
		{#if facts.xp}<dt>{t('wiki.creature.xp')}</dt><dd>{facts.xp}</dd>{/if}
		{#if facts.speed}<dt>{t('wiki.creature.speed')}</dt><dd>{facts.speed}</dd>{/if}
		{#if facts.sight}<dt>{t('wiki.creature.sight')}</dt><dd>{t('wiki.creature.blocks', { n: facts.sight })}</dd>{/if}
		<dt>{t('wiki.creature.size')}</dt>
		<dd>{t('wiki.creature.size_value', { width: decimal(num(mob.size[0], 1)), height: decimal(num(mob.size[1], 1)) })}</dd>
		{#if mob.tameable}<dt>{t('wiki.creature.tameable')}</dt><dd>{t('wiki.creature.tameable_value')}</dd>{/if}
		{#if mob.mount}<dt>{t('wiki.creature.ridden')}</dt><dd>{t('wiki.creature.ridden_value')}</dd>{/if}
		{#if mob.leashable}<dt>{t('wiki.creature.lead')}</dt><dd>{t('wiki.item.yes')}</dd>{/if}
		{#if mob.egg}<dt>{t('wiki.creature.egg')}</dt><dd><ItemLink id={mob.egg} label={t('wiki.creature.egg_label')} /></dd>{/if}
		{#if otherName && otherName !== name}<dt>{t(lang() === DEFAULT_LANG ? 'wiki.creature.in_french' : 'wiki.creature.in_english')}</dt><dd
				>{otherName}</dd
			>{/if}
	</Infobox>

	{#if data.origin}
		{@const origin = data.origin}
		<p>
			<Words text={t(origin.href ? 'wiki.creature.from_game' : 'wiki.creature.from_pack')}
				>{#snippet pack()}{#if origin.href}<a href={href(origin.href)}>{origin.name}</a>{:else}{origin.name}{/if}{/snippet}{#snippet folder()}<a
						href="{REPO}/tree/main/{origin.folder}"><code>{origin.folder}</code></a
					>{/snippet}</Words
			>
		</p>
	{/if}

	{#if facts.spawns}
		<h2>{t('wiki.creature.where')}</h2>
		<p><Line line={facts.spawns} /></p>
	{/if}
	{#if data.habitats.length}
		<table>
			<thead
				><tr
					><th>{t('wiki.search.kind_biome')}</th><th class="n">{t('wiki.creature.herd')}</th><th class="n"
						>{t('wiki.creature.chance_chunk')}</th
					></tr
				></thead
			>
			<tbody>
				{#each data.habitats as h (h.href)}
					<tr>
						<td><a href={href(h.href)}>{h.name}</a></td>
						<td class="n">{range(h.fewest, h.most)}</td>
						<td class="n">{percent(h.chance)}</td>
					</tr>
				{/each}
			</tbody>
		</table>
	{/if}

	{#if facts.behaviour}
		<h2>{t('wiki.creature.behaviour')}</h2>
		<p><Line line={facts.behaviour} /></p>
	{/if}

	{#if mob.id === 'Horse'}
		<h2>{t('wiki.creature.coats')}</h2>
		<p>
			<Words text={t('wiki.creature.coats_text')}
				>{#snippet riding()}<a href={href('/guides/animals')}>{t('wiki.creature.riding')}</a>{/snippet}</Words
			>
		</p>
		<ul class="coats">
			{#each COATS as c (c.name)}
				<li>
					<img
						src={inWiki(`/creatures/${c.model}.png`)}
						alt={t('wiki.creature.coat_alt', { coat: coat(c.name).toLowerCase() })}
						width="128"
						height="128"
					/>
					<strong>{coat(c.name)}</strong>
					<span>{t('wiki.creature.coat_value', { speed: decimal(c.speed), endurance: decimal(c.endurance) })}</span>
				</li>
			{/each}
		</ul>
	{/if}

	{#if mob.eats.length}
		<h2>{t('wiki.item.food')}</h2>
		<p>
			<Words text={t('wiki.creature.eats')}
				>{#snippet food()}{#each mob.eats as id, i (id)}{sep(i, mob.eats.length)}<ItemLink {id} />{/each}{/snippet}</Words
			>
			{#if mob.tameable}{t('wiki.creature.tames')}{/if}
			{t('wiki.creature.breeds')}
		</p>
	{/if}

	<h2>{t('wiki.creature.drops')}</h2>
	{#if data.loot.length}
		<table>
			<thead
				><tr
					><th>{t('wiki.seo.kind.item')}</th><th class="n">{t('wiki.item.count')}</th><th class="n">{t('wiki.item.chance')}</th></tr
				></thead
			>
			<tbody>
				{#each data.loot as l (l.item)}
					<tr>
						<td><ItemLink id={l.item} /></td>
						<td class="n">{range(l.min, l.max)}</td>
						<td class="n"
							>{l.chance ? percent(l.chance) : (l.note ?? (l.min === 0 ? t('wiki.loot.not_always') : t('wiki.loot.always')))}</td
						>
					</tr>
				{/each}
			</tbody>
		</table>
		{#if mob.hostile && !mob.boss}
			<p>
				<Words text={t('wiki.creature.depths_loot')}
					>{#snippet depths()}<a href={href('/guides/depths')}>{t('wiki.item.the_depths')}</a>{/snippet}</Words
				>
			</p>
		{:else if mob.animal}
			<p>{t('wiki.creature.young')}</p>
		{/if}
	{:else}
		<p>{t('wiki.creature.nothing')}</p>
	{/if}

	{#if mob.trades.length}
		<h2>{t('wiki.creature.trades')}</h2>
		<table>
			<thead
				><tr
					><th>{t('wiki.creature.you_give')}</th><th>{t('wiki.creature.you_get')}</th><th class="n">{t('wiki.item.per_day')}</th></tr
				></thead
			>
			<tbody>
				{#each mob.trades as trade, i (i)}
					<tr>
						<td><ItemLink id={trade.cost.item} count={trade.cost.count} /></td>
						<td>
							{#if 'item' in trade.goods}<ItemLink id={trade.goods.item} count={trade.goods.count} />{:else}{t(
									'wiki.creature.directions'
								)}{/if}
						</td>
						<td class="n">{trade.stock}</td>
					</tr>
				{/each}
			</tbody>
		</table>
		<p>
			<Words text={t('wiki.creature.stock')}
				>{#snippet trading()}<a href={href('/guides/trading')}>{t('wiki.creature.trading')}</a>{/snippet}</Words
			>
		</p>
	{/if}
</Page>

<style>
	.portrait {
		width: 220px;
		height: 220px;
		background: radial-gradient(circle at 50% 60%, rgb(255 240 220 / 0.08), transparent 65%);
	}
	.coats {
		list-style: none;
		padding: 0;
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
		gap: 10px;
	}
	.coats li {
		display: flex;
		flex-direction: column;
		align-items: center;
		text-align: center;
		padding: 8px;
		background: var(--panel);
		border: 2px solid var(--line);
	}
	.coats span {
		font-size: 0.9rem;
		color: var(--muted);
	}
</style>
