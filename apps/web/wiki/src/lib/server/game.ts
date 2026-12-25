// The game's data, as `crates/codex/examples/wiki_export.rs` writes it, and the relations between its
// tables that the pages show: what makes an item, what it goes into, where it drops. Server-only:
// a page receives what it shows from its load, never the whole file.
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { plain, type Block as TextBlock, type Line } from '#lib/markup.ts';
import type { Ref } from '#lib/refs.ts';
import { DEFAULT_LANG, isKey, tagOf, translate, type Lang, type Params } from '@rustcraft/ui/i18n/index.ts';
import { own, ownLine } from '#lib/server/lang.ts';

/** A text of the wiki's dictionary in `lang`, by a key built at run time; `fallback` when it has none. */
export const tr = (lang: Lang, key: string, params?: Params, fallback = key) =>
	isKey(key) ? translate(lang, key, params) : fallback;

/** A text of the game in each language the export gives, by code: `en` and `fr` at least. */
export type Text = { en: string | null; fr: string | null; [lang: string]: string | null | undefined };

/** `text` in `lang`, or in English when the game has it in no other. */
export const inLanguage = (text: Text, lang: string): string | null => text[lang] || text.en;

export type Item = {
	id: string;
	slug: string;
	name: Text;
	category: string;
	icon: string | null;
	iconTop: string | null;
	block: string | null;
	maxStack: number;
	attackDamage: number;
	/// How long a blow with it takes to recharge.
	rechargeSeconds: number;
	durability: number | null;
	food: { hunger: number; saturation: number } | null;
	foodEffect: { effect: string; level: number; seconds: number } | null;
	eatenRemains: string | null;
	tool: { kind: string; tier: string; speed: number; miningLevel: number } | null;
	armour: { piece: string; material: string; points: number; durability: number } | null;
	horseArmour: number | null;
	spawns: string | null;
	fuelSeconds: number | null;
	smeltsInto: string | null;
	potion: { effect: string; seconds: number; splash: boolean; stronger: boolean; longer: boolean } | null;
	repair: string | null;
	enchantments: string[];
	/// What the Codex says of it, in markup (`codex.item.*` of `assets/lang`).
	note: TextBlock[] | null;
};

export type Block = {
	id: string;
	breakTime: number | null;
	requiredTool: { kind: string; level: number } | null;
	fasterWith: string[];
	drops: { chance: number; item: string; count: number }[];
	light: number;
	container: boolean;
	usable: boolean;
	texture: string | null;
};

/// A cell of a recipe: an item id, `#Tag` for any item of a family, or null for an empty cell.
export type Recipe = {
	output: string;
	count: number;
	width: number;
	height: number;
	cells: (string | null)[];
	table: boolean;
};

export type Trade = {
	cost: { item: string; count: number };
	goods: { item: string; count: number } | { directions: true };
	stock: number;
};

export type Mob = {
	id: string;
	name: Text;
	/// The pack that adds it (`abyss`, `bedwars`...), or null for the base game.
	pack: string | null;
	health: number;
	hostile: boolean;
	aquatic: boolean;
	boss: boolean;
	villager: boolean;
	vehicle: boolean;
	animal: boolean;
	tameable: boolean;
	mount: boolean;
	leashable: boolean;
	carriesChest: boolean;
	weakToAxes: boolean;
	size: [number, number, number];
	eats: string[];
	egg: string | null;
	trades: Trade[];
	/// What the Codex says of it (`codex.mob.*` of `assets/lang`).
	codex: { summary: Line | null; spawns: Line | null; behaviour: Line | null; speed: Line | null };
	loot: { item: string; count: { min: number; max: number } | { chance: number }; when: 'Always' | 'NotSheared' | 'Saddled' | 'Otherwise' }[];
	damage: number | null;
	effect: { effect: string; level: number; seconds: number } | null;
	xp: number;
	sight: { sight: number; forget: number; speed: number } | null;
	walk: number;
};

type Span = { min: number; max: number };
type Chance = { edge: number; heart: number };

export type Biome = {
	key: string;
	name: string;
	climate: Record<string, Span>[];
	tags: string[];
	altitude_variants: [number, string][];
	sub_biomes: [string, number][];
	border: { biome: string; width: number } | null;
	ground: { surface: string; sub_surface: string; frozen: boolean };
	flora: {
		flowers: number;
		tall_grass: Chance;
		ferns: Chance;
		cacti: number;
		ice_spikes: number;
		trees: [string, Chance][];
		giant_trees: boolean;
	};
	herds: { kind: string; chance: number; fewest: number; most: number }[];
	look: { colormap: [number, number]; precipitation: string; map_colour: [number, number, number] };
	village: string | null;
};

export type Game = {
	ticksPerSecond: number;
	cookSeconds: number;
	distillSeconds: number;
	alchemyLonger: string;
	alchemyStronger: string;
	items: Item[];
	blocks: Block[];
	recipes: Recipe[];
	tags: Record<string, string[]>;
	alchemy: { vial: string; ingredient: string; result: string }[];
	mobs: Mob[];
	biomes: Biome[];
	biomeNotes: Record<string, Line | null>;
	enchantments: { id: string; name: string; levels: string[]; items: string[] }[];
	effects: { id: string; name: Text; beneficial: boolean; instant: boolean; does: Text }[];
	achievements: { id: string; title: Text; goal: Text }[];
	/// What a fishing rod brings back (`crates/shared/src/world/fishing.rs`): first the kind of catch,
	/// by its share, then an entry of its pool by weight.
	fishing: { name: string; share: number; entries: { item: string; weight: number; count: number; night: boolean }[] }[];
	guides: ({ slug: string; en: TextBlock[] } & Partial<Record<Exclude<Lang, 'en'>, TextBlock[]>>)[];
};

// The data includes the Codex in every language. Read it at prerender time instead of
// letting the bundler and the TypeScript checker load it as a module.
export const game = JSON.parse(readFileSync(join(process.cwd(), 'src/lib/data/game.json'), 'utf8')) as Game;

const byId = <T extends { id: string }>(list: T[]) => new Map(list.map((x) => [x.id, x]));
export const items = byId(game.items);
export const blocks = byId(game.blocks);
export const mobs = byId(game.mobs);

/// The URL part of a name: `oak_log` and `OakLog` become `oak-log`.
export const slugOf = (id: string) =>
	id
		.replace(/([a-z0-9])([A-Z])/g, '$1-$2')
		.replace(/_/g, '-')
		.toLowerCase();

/// `IcePlain` reads `Ice Plain`.
export const spaced = (name: string) => name.replace(/([a-z])([A-Z])/g, '$1 $2');

export const itemName = (id: string, lang: Lang = DEFAULT_LANG) => {
	const item = items.get(id);
	return (item && inLanguage(item.name, lang)) ?? spaced(id);
};
export const mobName = (id: string, lang: Lang = DEFAULT_LANG) => {
	const mob = mobs.get(id);
	return (mob && inLanguage(mob.name, lang)) ?? spaced(id);
};

export const biomeSlug = (key: string) => key.replace(/^rustcraft:/, '').replace(/_/g, '-');
export const biomeName = (biome: Biome, lang: Lang = DEFAULT_LANG) =>
	own(lang, `biome.${biome.key.replace(/^rustcraft:/, '')}`) ?? spaced(biome.name);

/** The name of an effect (`Poison`) in `lang`. */
export const effectName = (id: string, lang: Lang = DEFAULT_LANG) => {
	const effect = game.effects.find((e) => e.id === id);
	return (effect && inLanguage(effect.name, lang)) ?? id;
};

type Enchantment = Game['enchantments'][number];

/** The name of an enchantment in `lang` (`enchantment.<Id>` of the game's files). */
export const enchantmentName = (e: Enchantment, lang: Lang = DEFAULT_LANG) => own(lang, `enchantment.${e.id}`) ?? e.name;

/**
 * What each level of an enchantment does, in `lang`: the number of the English line put in the
 * game's line of that language (`enchantment.<Id>.effect`, `+{n} % de vitesse de minage`).
 */
export function enchantmentLevels(e: Enchantment, lang: Lang = DEFAULT_LANG): string[] {
	const line = own(lang, `enchantment.${e.id}.effect`);
	if (!line) return e.levels;
	return e.levels.map((level) => {
		const n = /\d+(?:\.\d+)?/.exec(level)?.[0];
		return n ? line.replace('{n}', new Intl.NumberFormat(tagOf(lang)).format(+n)) : level;
	});
}
export const biomeByKey = new Map(game.biomes.map((b) => [b.key, b]));

/// The creatures the wiki has a page for: not the boat, which is an item.
export const creatures = game.mobs.filter((m) => !m.vehicle);

// The textures the game tints by biome, drawn in the colours of the plains.
const GRASS = '#7fb35a';
const FOLIAGE = '#5f9e35';
const TINTS: Record<string, string> = {
	OakLeaves: FOLIAGE,
	JungleLeaves: FOLIAGE,
	WillowLeaves: FOLIAGE,
	AcaciaLeaves: FOLIAGE,
	BirchLeaves: FOLIAGE,
	SpruceLeaves: '#61875a',
	TallGrass: GRASS,
	Fern: GRASS,
	Vine: FOLIAGE,
	Grass: GRASS
};

export function itemRef(item: Item, lang: Lang = DEFAULT_LANG): Ref {
	return {
		kind: 'item',
		id: item.id,
		href: `/items/${slugOf(item.id)}`,
		name: inLanguage(item.name, lang) ?? spaced(item.id),
		icon: item.icon,
		top: item.iconTop,
		tint: TINTS[item.id] ?? null,
		cube: item.block !== null && item.icon?.startsWith('blocks/') === true && isCube(item.block)
	};
}

// The creatures whose portrait Blender has rendered (apps/web/wiki/README.md): a creature added since
// has none until they are rendered again, and its pages show its egg instead. Read from the
// folder of the wiki (where vite and scripts/og.ts run), so that a script can import this module.
const PORTRAITS = new Set(
	readdirSync(join(process.cwd(), '../../../assets/graphics/creatures'))
		.filter((file) => file.endsWith('.png'))
		.map((file) => file.slice(0, -'.png'.length))
);

export const hasPortrait = (id: string) => PORTRAITS.has(id);

export function mobRef(mob: Mob, lang: Lang = DEFAULT_LANG): Ref {
	const egg = mob.egg ? items.get(mob.egg) : undefined;
	return {
		kind: 'mob',
		id: mob.id,
		href: `/creatures/${slugOf(mob.id)}`,
		name: inLanguage(mob.name, lang) ?? spaced(mob.id),
		icon: egg?.icon ?? null,
		top: null,
		tint: null,
		cube: false,
		picture: hasPortrait(mob.id) ? `/creatures/${mob.id}.png` : undefined
	};
}

/// Whether a block is drawn as a whole cube: the plants, the panes, the furniture and the like
/// are flat icons.
function isCube(block: string): boolean {
	const b = blocks.get(block);
	if (!b?.texture) return false;
	return !FLAT.test(block);
}
const FLAT =
	/(Sapling|Flower|Dandelion|Poppy|Tulip|TallGrass|Fern|Vine|Torch|Door|Trapdoor|Pane|Rail|Ladder|Mushroom|Sprout|Bush|Reef|Kelp|Seagrass|Rye|Wheat|Carrot|Potato|Heather|Lavender|LeafLitter|Cocoa|Fire|Banner|Lantern|Lily|Cactus$|Sugar|Shrub|Chair|Table$|Bedroll|Carpet|CaveVine|Cluster|Pod)/;

/// Every ref in `lang`, for the links of every page: small enough to send once.
const refsByLang = new Map<Lang, Record<string, Ref>>();
export function refsIn(lang: Lang): Record<string, Ref> {
	let found = refsByLang.get(lang);
	if (!found) {
		found = Object.fromEntries([
			...game.items.map((i) => [i.id, itemRef(i, lang)] as const),
			...creatures.map((m) => [`mob:${m.id}`, mobRef(m, lang)] as const)
		]);
		refsByLang.set(lang, found);
	}
	return found;
}

/// Every ref, in English.
export const refs: Record<string, Ref> = refsIn(DEFAULT_LANG);

/// The items a recipe cell takes.
export const members = (cell: string) =>
	cell.startsWith('#') ? (game.tags[cell.slice(1)] ?? []) : [cell];

export const recipesFor = (id: string) => game.recipes.filter((r) => r.output === id);
export const usesOf = (id: string) =>
	game.recipes.filter((r) => r.cells.some((c) => c !== null && members(c).includes(id)));

/** The fuels grouped by how long each burns, longest first. */
export function fuelGroups() {
	const by = new Map<number, string[]>();
	for (const i of game.items) if (i.fuelSeconds) by.set(i.fuelSeconds, [...(by.get(i.fuelSeconds) ?? []), i.id]);
	return [...by].sort((a, b) => b[0] - a[0]).map(([seconds, ids]) => ({ seconds, ids }));
}

export const smeltingInputs = (id: string) => game.items.filter((i) => i.smeltsInto === id);

/// The blocks whose breaking may give `id`, how many and the odds of it. A block gives one of its
/// lines: several of the same item are numbers it may come in.
export function blockSources(id: string) {
	return game.blocks.flatMap((b) => {
		const total = b.drops.reduce((sum, d) => sum + d.chance, 0);
		const lines = b.drops.filter((d) => d.item === id);
		// A block that drops itself is no news on its page
		if (!lines.length || b.id === id) return [];
		const counts = lines.map((d) => d.count);
		return [
			{
				block: b.id,
				item: itemFor(b.id),
				chance: lines.reduce((sum, d) => sum + d.chance, 0) / total,
				min: Math.min(...counts),
				max: Math.max(...counts)
			}
		];
	});
}

/// The item a block is placed from, if one is.
export const itemFor = (block: string) => game.items.find((i) => i.block === block)?.id ?? null;

/// A line of the loot of a creature, as the pages show it.
export type LootEntry = { item: string; min: number; max: number; chance?: number; note?: string };

/// What a creature drops (`MobKind::loot`), and what it may wear.
export function lootOf(id: string, lang: Lang = DEFAULT_LANG): LootEntry[] {
	const mob = mobs.get(id);
	if (!mob) return [];
	const lines: LootEntry[] = mob.loot.map((l, i) => {
		const entry: LootEntry =
			'min' in l.count ? { item: l.item, min: l.count.min, max: l.count.max } : { item: l.item, min: 1, max: 1, chance: l.count.chance };
		if (l.when === 'NotSheared') entry.note = translate(lang, 'wiki.loot.unless_sheared');
		if (l.when === 'Saddled') entry.note = translate(lang, 'wiki.loot.if_saddled');
		// The line before failed: its chance's complement
		const before = mob.loot[i - 1]?.count;
		if (l.when === 'Otherwise' && before && 'chance' in before) entry.chance = 1 - before.chance;
		return entry;
	});
	if (mob.carriesChest) lines.push({ item: 'Chest', min: 1, max: 1, note: translate(lang, 'wiki.loot.if_it_carries_one') });
	return lines;
}

export function mobSources(id: string, lang: Lang = DEFAULT_LANG) {
	return creatures.flatMap((m) => lootOf(m.id, lang).filter((l) => l.item === id).map((l) => ({ mob: m.id, ...l })));
}

const ROMAN = ['', 'I', 'II', 'III', 'IV', 'V'];

/// What the creature pages say of a creature in `lang`, its texts in markup.
export function factsOf(mob: Mob, lang: Lang = DEFAULT_LANG) {
	const effect = mob.effect;
	const line = (field: keyof Mob['codex']) => ownLine(lang, `codex.mob.${mob.id}.${field}`, mob.codex[field]);
	return {
		summary: plain(line('summary')),
		spawns: line('spawns'),
		behaviour: line('behaviour'),
		speed: plain(line('speed')),
		damage: mob.damage,
		effect: effect
			? translate(lang, 'wiki.creature.blow_effect', {
					effect: effectName(effect.effect, lang),
					level: ROMAN[effect.level] ?? effect.level,
					seconds: effect.seconds
				})
			: null,
		xp: mob.xp,
		sight: mob.sight ? (mob.sight.sight === mob.sight.forget ? `${mob.sight.sight}` : `${mob.sight.sight} / ${mob.sight.forget}`) : null
	};
}

/// A biome's few words, in `lang`.
export const biomeNote = (key: string, lang: Lang = DEFAULT_LANG) => {
	const bare = key.replace(/^rustcraft:/, '');
	return plain(ownLine(lang, `codex.biome.${bare}`, game.biomeNotes[bare]));
};

export function tradesWith(id: string) {
	return creatures.flatMap((m) =>
		m.trades
			.filter((t) => t.cost.item === id || ('item' in t.goods && t.goods.item === id))
			.map((t) => ({ mob: m.id, trade: t }))
	);
}

/// `data` with the refs of every item and creature it names, for the links and icons its page
/// draws: a page sends those it shows, not all of them.
export function withRefs<T extends object>(
	data: T,
	extra: string[] = [],
	lang: Lang = DEFAULT_LANG
): T & { refs: Record<string, Ref> } {
	const refs = refsIn(lang);
	const picked: Record<string, Ref> = {};
	const add = (s: string) => {
		if (s.startsWith('#')) {
			for (const m of game.tags[s.slice(1)] ?? []) add(m);
			picked[s] = tagRef(s.slice(1), lang);
			return;
		}
		if (refs[s]) picked[s] = refs[s];
		if (refs[`mob:${s}`]) picked[`mob:${s}`] = refs[`mob:${s}`];
	};
	const walk = (v: unknown): void => {
		if (typeof v === 'string') add(v);
		else if (Array.isArray(v)) v.forEach(walk);
		else if (v && typeof v === 'object') Object.values(v).forEach(walk);
	};
	walk(data);
	extra.forEach(add);
	return { ...data, refs: picked };
}

/// The name of a family of items: the game's (`browser.any`, `tag.<Tag>`) in a language that has
/// it, `Any planks` of the wiki's dictionary (`wiki.tag.<Tag>`) otherwise.
export function tagName(tag: string, lang: Lang = DEFAULT_LANG): string {
	const any = own(lang, 'browser.any');
	const family = own(lang, `tag.${tag}`);
	if (any && family) return any.replace('{tag}', family);
	return translate(lang, 'wiki.tag.any', { family: tr(lang, `wiki.tag.${tag}`, undefined, tag) });
}

/// A family of items, drawn with its first member's icon.
function tagRef(tag: string, lang: Lang): Ref {
	const first = refsIn(lang)[game.tags[tag]?.[0] ?? ''];
	return {
		...(first ?? itemRef(game.items[0], lang)),
		id: `#${tag}`,
		href: `/items?tag=${tag}`,
		name: tagName(tag, lang)
	};
}
