import { error } from '@sveltejs/kit';
import {
	blocks,
	blockSources,
	creatures,
	effectName,
	enchantmentName,
	game,
	members,

	mobSources,
	recipesFor,
	slugOf,
	smeltingInputs,
	tradesWith,
	usesOf,
	withRefs
} from '#lib/server/game.ts';
import { itemSeo } from '#lib/server/seo.ts';
import { langOf, ownNote } from '#lib/server/lang.ts';
import { DEFAULT_LANG } from '@rustcraft/ui/i18n/index.ts';
import type { EntryGenerator } from './$types';

const bySlug = new Map(game.items.map((i) => [slugOf(i.id), i]));

export const entries: EntryGenerator = () => game.items.map((i) => ({ slug: slugOf(i.id) }));

export function load({ params, url }) {
	const lang = langOf(url);
	const item = bySlug.get(params.slug);
	if (!item) error(404, 'No item has this name');
	const block = item.block ? (blocks.get(item.block) ?? null) : null;
	const fishing = game.fishing.flatMap((pool) =>
		pool.entries.filter((e) => e.item === item.id).map((e) => ({ pool: pool.name, share: pool.share, ...e, total: pool.entries.reduce((s, x) => s + x.weight, 0) }))
	);
	const alchemyMade = game.alchemy.filter((a) => a.result === item.id);
	const alchemyUses = game.alchemy.filter((a) => a.ingredient === item.id || a.vial === item.id);
	const modifier =
		item.id === game.alchemyLonger ? 'longer' : item.id === game.alchemyStronger ? 'stronger' : null;
	const eatenBy = creatures.filter((m) => m.eats.includes(item.id)).map((m) => m.id);
	const repairs = game.items.filter((i) => i.repair !== null && members(i.repair).includes(item.id)).map((i) => i.id);
	const enchantments = game.enchantments
		.filter((e) => item.enchantments.includes(e.id))
		.map((e) => ({ ...e, name: enchantmentName(e, lang) }));
	// The effect it gives, by name: its id in English, as the page always showed it
	const effect = item.foodEffect?.effect ?? item.potion?.effect;
	const effectShown = effect ? (lang === DEFAULT_LANG ? effect : effectName(effect, lang)) : null;
	const efficiency = game.enchantments.find((e) => e.id === 'Efficiency');
	const ownRepair = item.repair;
	// The furnace's page lists what it smelts and what it burns, longest fuel first
	const station =
		item.id === 'Furnace'
			? {
					smelts: game.items.filter((i) => i.smeltsInto).map((i) => ({ from: i.id, to: i.smeltsInto! })),
					fuels: fuelGroups()
				}
			: null;
	const page = withRefs({
		item,
		block,
		recipes: recipesFor(item.id),
		uses: usesOf(item.id),
		smeltedFrom: smeltingInputs(item.id).map((i) => i.id),
		blockSources: blockSources(item.id),
		mobSources: mobSources(item.id, lang),
		trades: tradesWith(item.id),
		fishing,
		alchemyMade,
		alchemyUses,
		modifier,
		eatenBy,
		repairs,
		ownRepair,
		station,
		enchantments,
		effectShown,
		efficiency: efficiency ? enchantmentName(efficiency, lang) : 'Efficiency',
		spawns: item.spawns,
		placedBlockDrops: block?.drops ?? [],
		notes: ownNote(lang, `codex.item.${item.id}`, item.note),
		cookSeconds: game.cookSeconds,
		distillSeconds: game.distillSeconds,
		breakSeconds: block?.breakTime != null ? block.breakTime * 0.05 : null,
		bestTools: block ? bestTools(block.fasterWith, block.requiredTool) : []
	}, ['Furnace', 'Alembic', 'Anvil', 'EngravingTable', 'FishingRod'], lang);
	// Its picture is drawn by scripts/og.ts, named after the page
	return { ...page, seo: { ...itemSeo(item, lang), image: `/og/items/${params.slug}.png` } };
}

/// The fuels, grouped by how long each burns.
function fuelGroups() {
	const by = new Map<number, string[]>();
	for (const i of game.items) if (i.fuelSeconds) by.set(i.fuelSeconds, [...(by.get(i.fuelSeconds) ?? []), i.id]);
	return [...by].sort((a, b) => b[0] - a[0]).map(([seconds, ids]) => ({ seconds, ids }));
}

/// The tools of each tier that break the block faster, and how long each takes.
function bestTools(kinds: string[], required: { kind: string; level: number } | null) {
	return game.items
		.filter((i) => i.tool && kinds.includes(i.tool.kind))
		.map((i) => ({
			id: i.id,
			speed: i.tool!.speed,
			harvests: !required || (required.kind === i.tool!.kind && i.tool!.miningLevel >= required.level)
		}))
		.sort((a, b) => a.speed - b.speed);
}

export const prerender = true;
