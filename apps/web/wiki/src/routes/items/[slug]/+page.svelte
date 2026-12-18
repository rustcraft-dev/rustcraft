<script lang="ts">
	import { href } from '#lib/paths.ts';
	import { REPO } from '@rustcraft/ui/links.ts';
	import { DEFAULT_LANG } from '@rustcraft/ui/i18n/index.ts';
	import { lang, t, tn } from '@rustcraft/ui/i18n/page.ts';
	import Page from '#lib/components/Page.svelte';
	import Infobox from '#lib/components/Infobox.svelte';
	import Slot from '#lib/components/Slot.svelte';
	import Recipe from '#lib/components/Recipe.svelte';
	import ItemLink from '#lib/components/ItemLink.svelte';
	import Words from '#lib/components/Words.svelte';
	import Blocks from '#lib/components/markup/Blocks.svelte';
	import { num, range } from '#lib/format.ts';
	import { decimal, duration, percent, sep, tierLevel, tx } from '#lib/i18n.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	let item = $derived(data.item);
	let block = $derived(data.block);
	let name = $derived((lang() === DEFAULT_LANG ? item.name.en : (item.name[lang()] ?? item.name.en)) ?? item.id);
	// Its name in the other language: the French one on an English page, the English one elsewhere
	let other = $derived(
		lang() === DEFAULT_LANG
			? item.name.fr && item.name.fr !== name
				? t('wiki.item.in_french', { name: item.name.fr })
				: undefined
			: item.name.en && item.name.en !== name
				? t('wiki.item.in_english', { name: item.name.en })
				: undefined
	);

	const SHOWN_USES = 12;
	let allUses = $state(false);
	let uses = $derived(allUses ? data.uses : data.uses.slice(0, SHOWN_USES));

	let obtained = $derived(
		data.recipes.length +
			data.smeltedFrom.length +
			data.blockSources.length +
			data.mobSources.length +
			data.fishing.length +
			data.alchemyMade.length +
			data.trades.filter((tr) => 'item' in tr.trade.goods && tr.trade.goods.item === item.id).length
	);

	/// What a pickaxe of the right tier is called, for the block's line.
	const tierName = (level: number) => tierLevel(level);
	/// A kind of tool (`Pickaxe`), in the language of the page.
	const kindName = (kind: string) => tx(`wiki.tool_kind.${kind}`, undefined, kind);
	/// A block no item places (a lit furnace), named from its id.
	const blockName = (id: string) => id.replace(/([a-z])([A-Z])/g, (_, a, b) => `${a} ${b.toLowerCase()}`);
	const SHOWN_FUELS = 8;
	const seconds = (hits: number, speed: number) => duration(Math.ceil(hits / speed) * 0.05);
	const give = $derived(`/give ${item.slug}`);
</script>

<Page
	title={name}
	seo={data.seo.title}
	description={data.seo.description}
	kicker={other}
	image={data.seo.image}
	imageAlt={t('wiki.item.image_alt', { name })}
	crumbs={[{ name: t('wiki.items.title'), path: '/items' }]}
>
	{#snippet icon()}<Slot id={item.id} big link={false} />{/snippet}

	<nav class="crumb" aria-label={t('wiki.crumb.label')}>
		<a href={href('/')}>{t('wiki.page.crumb_root')}</a> › <a href={href('/items')}>{t('wiki.items.title')}</a> ›
		<a href={href(`/items?category=${item.category}`)}>{tx(`wiki.category.${item.category}`, undefined, item.category)}</a> › {name}
	</nav>

	<Infobox title={name}>
		{#snippet picture()}<Slot id={item.id} big link={false} size={48} />{/snippet}
		<dt>{t('wiki.item.category')}</dt>
		<dd><a href={href(`/items?category=${item.category}`)}>{tx(`wiki.category.${item.category}`, undefined, item.category)}</a></dd>
		<dt>{t('wiki.item.stacks')}</dt>
		<dd>{item.maxStack}</dd>
		{#if item.tool}
			{@const tier = tx(`wiki.tier.${item.tool.tier}`, undefined, item.tool.tier)}
			{@const kind = kindName(item.tool.kind)}
			<dt>{t('wiki.item.tool')}</dt>
			<dd>
				{t('wiki.item.tool_value', {
					tier,
					tier_lower: tier.toLowerCase(),
					kind: kind.toLowerCase(),
					Kind: kind
				})}
			</dd>
			<dt>{t('wiki.item.mining_speed')}</dt>
			<dd>×{decimal(item.tool.speed)}</dd>
			<dt>{t('wiki.item.harvests')}</dt>
			<dd>{t('wiki.item.harvests_value', { tier: tierName(item.tool.miningLevel).toLowerCase() })}</dd>
		{/if}
		{#if item.attackDamage > 1}
			<dt>{t('wiki.item.damage')}</dt>
			<dd>{decimal(item.attackDamage)}</dd>
		{/if}
		{#if item.armour}
			<dt>{t('wiki.item.armour')}</dt>
			<dd>{t('wiki.item.armour_value', { points: item.armour.points, percent: item.armour.points * 4 })}</dd>
		{/if}
		{#if item.horseArmour}
			<dt>{t('wiki.item.horse_armour')}</dt>
			<dd>{t('wiki.item.points', { points: item.horseArmour })}</dd>
		{/if}
		{#if item.durability}
			<dt>{t('wiki.item.durability')}</dt>
			<dd>{item.durability}</dd>
		{/if}
		{#if item.food}
			<dt>{t('wiki.item.food')}</dt>
			<dd>{t('wiki.item.food_value', { hunger: item.food.hunger, saturation: decimal(num(item.food.saturation)) })}</dd>
		{/if}
		{#if item.foodEffect}
			<dt>{t('wiki.item.effect')}</dt>
			<dd>
				<a href={href(`/effects#${item.foodEffect.effect}`)}>{data.effectShown}</a>
				{item.foodEffect.level > 1 ? 'II' : 'I'}, {duration(item.foodEffect.seconds)}
			</dd>
		{/if}
		{#if item.potion}
			<dt>{t('wiki.item.effect')}</dt>
			<dd>
				<a href={href(`/effects#${item.potion.effect}`)}>{data.effectShown}</a>{item.potion.seconds
					? `, ${duration(item.potion.seconds)}`
					: ''}
			</dd>
			<dt>{t('wiki.item.thrown')}</dt>
			<dd>{item.potion.splash ? t('wiki.item.thrown_yes') : t('wiki.item.thrown_no')}</dd>
		{/if}
		{#if block}
			{#if data.breakSeconds !== null}
				<dt>{t('wiki.item.breaks_in')}</dt>
				<dd>{duration(data.breakSeconds)}</dd>
			{:else}
				<dt>{t('wiki.item.breaks')}</dt>
				<dd>{t('wiki.item.never')}</dd>
			{/if}
			{#if block.requiredTool}
				<dt>{t('wiki.item.needs')}</dt>
				<dd>
					{t('wiki.item.needs_value', {
						tier: tierName(block.requiredTool.level),
						kind: kindName(block.requiredTool.kind).toLowerCase()
					})}
				</dd>
			{:else if block.fasterWith.length}
				<dt>{t('wiki.item.faster_with')}</dt>
				<dd>{block.fasterWith.map((k) => kindName(k).toLowerCase()).join(t('wiki.list.comma'))}</dd>
			{/if}
			{#if block.light}
				<dt>{t('wiki.item.light')}</dt>
				<dd>{t('wiki.item.light_value', { light: block.light })}</dd>
			{/if}
		{/if}
		{#if item.fuelSeconds}
			<dt>{t('wiki.item.fuel')}</dt>
			<dd>
				{t('wiki.item.fuel_value', {
					time: duration(item.fuelSeconds),
					n: decimal(+(item.fuelSeconds / data.cookSeconds).toFixed(2))
				})}
			</dd>
		{/if}
		<dt>{t('wiki.item.id')}</dt>
		<dd><code>{item.slug}</code></dd>
		<dt>{t('wiki.item.command')}</dt>
		<dd><code>/give {item.slug} 1</code></dd>
	</Infobox>

	{#if data.notes}
		<div class="notes"><Blocks blocks={data.notes} /></div>
	{/if}

	{#if data.spawns}
		<p class="note">
			<span
				><Words text={t('wiki.item.spawns')}>{#snippet mob()}<ItemLink id={data.spawns!} />{/snippet}</Words></span
			>
		</p>
	{/if}

	<h2>{t('wiki.item.how_to_get')}</h2>
	{#if !obtained}
		<p>
			{#if item.category === 'Mobs' || item.id.endsWith('SpawnEgg')}
				<Words text={t('wiki.item.only_creative')}>{#snippet command()}<code>{give}</code>{/snippet}</Words>
			{:else if block && block.drops.some((d) => d.item === item.id)}
				{t('wiki.item.drops_itself')}
			{:else}
				<Words text={t('wiki.item.nothing_makes')}>{#snippet command()}<code>{give}</code>{/snippet}</Words>
			{/if}
		</p>
	{/if}

	{#if data.recipes.length}
		<h3>{t('wiki.item.crafting')}</h3>
		<div class="recipes">
			{#each data.recipes as recipe, i (i)}<Recipe {recipe} />{/each}
		</div>
	{/if}

	{#if data.smeltedFrom.length}
		<h3>{t('wiki.item.smelting')}</h3>
		<p>
			<Words text={t('wiki.item.smelt', { time: duration(data.cookSeconds) })}
				>{#snippet items()}{#each data.smeltedFrom as id, i (id)}{sep(i, data.smeltedFrom.length, 'or')}<ItemLink
							{id}
						/>{/each}{/snippet}{#snippet furnace()}<ItemLink id="Furnace" />{/snippet}</Words
			>
		</p>
	{/if}

	{#if data.alchemyMade.length}
		<h3>{t('wiki.item.alchemy')}</h3>
		{#each data.alchemyMade as a (a.ingredient)}
			<p>
				<Words text={t('wiki.item.distil', { time: duration(data.distillSeconds) })}
					>{#snippet ingredient()}<ItemLink id={a.ingredient} />{/snippet}{#snippet vial()}<ItemLink
							id={a.vial}
						/>{/snippet}{#snippet alembic()}<ItemLink id="Alembic" />{/snippet}</Words
				>
			</p>
		{/each}
	{/if}

	{#if data.blockSources.length}
		<h3>{t('wiki.item.breaking_blocks')}</h3>
		<table>
			<thead
				><tr
					><th>{t('wiki.item.block')}</th><th class="n">{t('wiki.item.count')}</th><th class="n">{t('wiki.item.chance')}</th></tr
				></thead
			>
			<tbody>
				{#each data.blockSources as s (s.block)}
					<tr>
						<td>{#if s.item}<ItemLink id={s.item} />{:else}{blockName(s.block)}{/if}</td>
						<td class="n">{s.count}</td>
						<td class="n">{percent(s.chance)}</td>
					</tr>
				{/each}
			</tbody>
		</table>
	{/if}

	{#if data.mobSources.length}
		<h3>{t('wiki.item.creatures')}</h3>
		<table>
			<thead
				><tr
					><th>{t('wiki.item.creature')}</th><th class="n">{t('wiki.item.count')}</th><th class="n">{t('wiki.item.chance')}</th></tr
				></thead
			>
			<tbody>
				{#each data.mobSources as s (s.mob)}
					<tr>
						<td><ItemLink id={s.mob} /></td>
						<td class="n">{range(s.min, s.max)}</td>
						<td class="n"
							>{s.chance ? percent(s.chance) : (s.note ?? (s.min === 0 ? t('wiki.loot.not_always') : t('wiki.loot.always')))}</td
						>
					</tr>
				{/each}
			</tbody>
		</table>
		<p>
			<Words text={t('wiki.item.deeper_loot')}
				>{#snippet depths()}<a href={href('/guides/depths')}>{t('wiki.item.the_depths')}</a>{/snippet}</Words
			>
		</p>
	{/if}

	{#if data.fishing.length}
		<h3>{t('wiki.item.fishing')}</h3>
		{#each data.fishing as f (f.pool)}
			<p>
				<Words
					text={t(f.night ? 'wiki.item.fished_night' : 'wiki.item.fished', {
						count: f.count > 1 ? t('wiki.item.fished_many', { n: f.count }) : t('wiki.item.fished_one'),
						percent: percent((f.share * f.weight) / f.total)
					})}
					>{#snippet rod()}<ItemLink id="FishingRod" />{/snippet}{#snippet fishing()}<a href={href('/guides/fishing')}
							>{t('wiki.item.fishing_link')}</a
						>{/snippet}</Words
				>
			</p>
		{/each}
	{/if}

	{#if data.trades.length}
		<h3>{t('wiki.item.trading')}</h3>
		<table>
			<thead
				><tr
					><th>{t('wiki.item.villager')}</th><th>{t('wiki.item.gives')}</th><th>{t('wiki.item.for')}</th><th class="n"
						>{t('wiki.item.per_day')}</th
					></tr
				></thead
			>
			<tbody>
				{#each data.trades as tr, i (i)}
					<tr>
						<td><ItemLink id={tr.mob} /></td>
						<td>
							{#if 'item' in tr.trade.goods}<ItemLink id={tr.trade.goods.item} count={tr.trade.goods.count} />{:else}{t(
									'wiki.item.directions'
								)}{/if}
						</td>
						<td><ItemLink id={tr.trade.cost.item} count={tr.trade.cost.count} /></td>
						<td class="n">{tr.trade.stock}</td>
					</tr>
				{/each}
			</tbody>
		</table>
	{/if}

	{#if block && block.drops.length && !block.drops.every((d) => d.item === item.id && d.count === 1)}
		<h2>{t('wiki.item.what_it_drops')}</h2>
		<p>{t(block.requiredTool ? 'wiki.item.broken_with_pickaxe' : 'wiki.item.broken')}</p>
		<ul>
			{#each block.drops as d (d.item)}
				<li>
					<ItemLink id={d.item} count={d.count} />
					{#if block.drops.length > 1}({percent(
							d.chance / block.drops.reduce((s, x) => s + x.chance, 0)
						)}){/if}
				</li>
			{/each}
		</ul>
	{/if}

	{#if block && data.breakSeconds !== null && data.bestTools.length}
		<h2>{t('wiki.item.breaking_it')}</h2>
		<div class="wide">
			<table>
				<thead
					><tr
						><th>{t('wiki.item.tool')}</th><th class="n">{t('wiki.item.time')}</th><th>{t('wiki.item.drops_q')}</th></tr
					></thead
				>
				<tbody>
					<tr>
						<td>{t('wiki.item.bare_hands')}</td>
						<td class="n">{seconds(block.breakTime ?? 0, 1)}</td>
						<td>{block.requiredTool ? t('wiki.item.no') : t('wiki.item.yes')}</td>
					</tr>
					{#each data.bestTools as tool (tool.id)}
						<tr>
							<td><ItemLink id={tool.id} /></td>
							<td class="n">{seconds(block.breakTime ?? 0, tool.speed)}</td>
							<td>{tool.harvests ? t('wiki.item.yes') : t('wiki.item.no')}</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
		<p>
			<Words text={t('wiki.item.efficiency')}
				>{#snippet efficiency()}<a href={href('/enchanting')}>{data.efficiency}</a>{/snippet}</Words
			>
		</p>
	{/if}

	{#if data.station}
		<h2>{t('wiki.item.what_it_smelts')}</h2>
		<p>
			<Words text={t('wiki.item.smelts_every', { time: duration(data.cookSeconds) })}
				>{#snippet smelting()}<a href={href('/smelting')}>{t('wiki.item.smelting_link')}</a>{/snippet}</Words
			>
		</p>
		<div class="wide">
			<table>
				<thead><tr><th>{t('wiki.item.put_in')}</th><th>{t('wiki.item.gives')}</th></tr></thead>
				<tbody>
					{#each data.station.smelts as s (s.from)}
						<tr><td><ItemLink id={s.from} /></td><td><ItemLink id={s.to} /></td></tr>
					{/each}
				</tbody>
			</table>
		</div>
		<h3>{t('wiki.item.fuels')}</h3>
		<div class="wide">
			<table>
				<thead
					><tr
						><th class="n">{t('wiki.item.burns')}</th><th class="n">{t('wiki.item.smelts')}</th><th>{t('wiki.item.fuel')}</th></tr
					></thead
				>
				<tbody>
					{#each data.station.fuels as f (f.seconds)}
						<tr>
							<td class="n">{duration(f.seconds)}</td>
							<td class="n">{decimal(+(f.seconds / data.cookSeconds).toFixed(2))}</td>
							<td>
								{#each f.ids.slice(0, SHOWN_FUELS) as id, i (id)}{i ? t('wiki.list.comma') : ''}<ItemLink {id} />{/each}{f.ids.length >
								SHOWN_FUELS
									? t('wiki.item.and_more', { n: f.ids.length - SHOWN_FUELS })
									: ''}
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	{/if}

	{#if data.uses.length || item.smeltsInto || data.alchemyUses.length || data.modifier || item.fuelSeconds || data.eatenBy.length || data.repairs.length}
		<h2>{t('wiki.item.what_for')}</h2>
	{/if}

	{#if data.uses.length}
		<h3>{tn('wiki.item.uses', data.uses.length)}</h3>
		<div class="recipes">
			{#each uses as recipe, i (i)}<Recipe {recipe} />{/each}
		</div>
		{#if data.uses.length > SHOWN_USES && !allUses}
			<button class="more" onclick={() => (allUses = true)}>{t('wiki.item.show_all_uses', { n: data.uses.length })}</button>
		{/if}
	{/if}

	{#if item.smeltsInto}
		<h3>{t('wiki.item.smelting')}</h3>
		<p>
			<Words text={t('wiki.item.smelts_into', { time: duration(data.cookSeconds) })}
				>{#snippet furnace()}<ItemLink id="Furnace" />{/snippet}{#snippet result()}<ItemLink
						id={item.smeltsInto!}
					/>{/snippet}</Words
			>
		</p>
	{/if}

	{#if item.fuelSeconds}
		<h3>{t('wiki.item.fuel')}</h3>
		<p>
			{tn('wiki.item.burns_for', +(item.fuelSeconds / data.cookSeconds).toFixed(2), { time: duration(item.fuelSeconds) }, decimal)}
		</p>
	{/if}

	{#if data.alchemyUses.length || data.modifier}
		<h3>{t('wiki.item.alchemy')}</h3>
		{#each data.alchemyUses as a (a.vial + a.ingredient)}
			<p>
				{#if a.ingredient === item.id}
					<Words text={t('wiki.item.distilled_into')}
						>{#snippet vial()}<ItemLink id={a.vial} />{/snippet}{#snippet result()}<ItemLink id={a.result} />{/snippet}</Words
					>
				{:else}
					<Words text={t('wiki.item.distil_into_it')}
						>{#snippet ingredient()}<ItemLink id={a.ingredient} />{/snippet}{#snippet result()}<ItemLink
								id={a.result}
							/>{/snippet}</Words
					>
				{/if}
			</p>
		{/each}
		{#if data.modifier === 'longer'}
			<p>{t('wiki.item.longer')}</p>
		{:else if data.modifier === 'stronger'}
			<p>{t('wiki.item.stronger')}</p>
		{/if}
	{/if}

	{#if data.eatenBy.length}
		<h3>{t('wiki.item.feeding')}</h3>
		<p>
			<Words text={t('wiki.item.eaten_by')}
				>{#snippet animals()}{#each data.eatenBy as id, i (id)}{sep(i, data.eatenBy.length)}<ItemLink
							{id}
						/>{/each}{/snippet}{#snippet animals_link()}<a href={href('/guides/animals')}>{t('wiki.item.taming')}</a
					>{/snippet}</Words
			>
		</p>
	{/if}

	{#if data.repairs.length}
		<h3>{t('wiki.item.repairing')}</h3>
		<p>
			<Words text={t('wiki.item.repairs')}
				>{#snippet anvil()}<ItemLink id="Anvil" />{/snippet}{#snippet items()}{#each data.repairs as id, i (id)}{sep(
							i,
							data.repairs.length
						)}<ItemLink {id} />{/each}{/snippet}</Words
			>
		</p>
	{/if}

	{#if data.enchantments.length || data.ownRepair}
		<h2>{t('wiki.item.enchanting_repair')}</h2>
		{#if data.enchantments.length}
			<p>
				<Words text={t('wiki.item.takes')}
					>{#snippet enchantments()}{#each data.enchantments as e, i (e.id)}{sep(i, data.enchantments.length)}<a
								href={href(`/enchanting#${e.id}`)}>{e.name}</a
							>{/each}{/snippet}{#snippet table()}<ItemLink id="EngravingTable" />{/snippet}</Words
				>
			</p>
		{/if}
		{#if data.ownRepair}
			<p>
				<Words text={t('wiki.item.repaired_with')}
					>{#snippet anvil()}<ItemLink id="Anvil" />{/snippet}{#snippet material()}<ItemLink
							id={data.ownRepair!}
						/>{/snippet}</Words
				>
			</p>
		{/if}
	{/if}

	<p class="source">
		<Words text={t('wiki.item.source')}
			>{#snippet folder()}<a href="{REPO}/tree/main/assets/content"><code>assets/content/</code></a>{/snippet}{#snippet command()}<code
					>bun run data</code
				>{/snippet}{#snippet dir()}<code>web/wiki</code>{/snippet}</Words
		>
	</p>
</Page>

<style>
	.crumb {
		color: var(--muted);
		font-size: 13px;
		margin: -6px 0 16px;
	}
	.source {
		margin-top: 36px;
		padding-top: 14px;
		border-top: 1px solid var(--line);
		color: var(--muted);
		font-size: 0.9rem;
	}
	.more {
		font: inherit;
		font-family: var(--display);
		color: var(--fg);
		background: var(--slot);
		border: 2px solid var(--line);
		padding: 6px 14px;
		cursor: pointer;
	}
	.more:hover {
		border-color: var(--rust);
	}
	.notes {
		max-width: 72ch;
	}
</style>
