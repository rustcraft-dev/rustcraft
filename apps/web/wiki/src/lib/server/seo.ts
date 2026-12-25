// What the pages of items, creatures and biomes tell search engines and link previews: a title
// that names what the page answers (a recipe, damage, where it spawns), and a description of
// facts read from the game's data, never written by hand. Used by the pages' loads, in the
// language of the page (the words are keys `wiki.seo.*` of @rustcraft/ui/i18n), and by
// scripts/og.ts, which draws the same facts into the picture of each page, in English.
import { DEFAULT_LANG, tagOf, translate, type Key, type Lang, type Params } from '@rustcraft/ui/i18n/index.ts';
import {
	biomeName,
	biomeNote,
	blocks,
	blockSources,
	factsOf,
	game,
	inLanguage,
	itemName,
	lootOf,
	mobName,
	mobSources,
	recipesFor,
	smeltingInputs,
	spaced,
	tagName,
	tr,
	usesOf,
	type Biome,
	type Item,
	type Mob
} from '#lib/server/game.ts';

export type Seo = {
	/** The <title> before ` – rustcraft wiki`. */
	title: string;
	description: string;
	/** What the picture says over the name (`Weapon · Tools`). */
	kicker: string;
	/** The short line of facts under the name in the picture. */
	line: string;
};

/** `a`, `a and b`, `a, b and c`: in English as the wiki always wrote it, as `lang` lists otherwise. */
export const listed = (words: string[], lang: Lang = DEFAULT_LANG) => {
	if (lang !== DEFAULT_LANG && words.length > 1)
		return new Intl.ListFormat(tagOf(lang), { type: 'conjunction' }).format(words);
	return words.length > 1 ? `${words.slice(0, -1).join(', ')} and ${words[words.length - 1]}` : (words[0] ?? '');
};

/** At most `most` of `names`, then `and N more`. */
const some = (names: string[], lang: Lang, most = 3) =>
	names.length > most
		? translate(lang, 'wiki.seo.some', { names: names.slice(0, most).join(', '), n: names.length - most })
		: listed(names, lang);

const unique = <T>(list: T[]) => [...new Set(list)];

/** A sentence after a colon: its first letter small, unless its first word is a name (`TNT`). */
const after = (line: string) => (/^\p{Lu}\p{Ll}/u.test(line) ? line[0].toLowerCase() + line.slice(1) : line);
const capital = (line: string) => line.charAt(0).toUpperCase() + line.slice(1);

/** The sentences, in order, as long as they fit in what a search engine shows (about 200). */
const fit = (sentences: (string | null | false)[], most = 220) => {
	let out = '';
	for (const s of sentences) {
		if (!s) continue;
		const next = out ? `${out} ${s}` : s;
		if (out && next.length > most) break;
		out = next;
	}
	return out;
};

/** An ingredient of a recipe, by name: `Stick`, or `any planks` for a family. */
const cellName = (cell: string, lang: Lang) =>
	cell.startsWith('#')
		? lang === DEFAULT_LANG
			? `any ${spaced(cell.slice(1)).toLowerCase()}`
			: tagName(cell.slice(1), lang).toLowerCase()
		: itemName(cell, lang);

/** The tools a sword is among: a weapon, though the game counts it a tool. */
const WEAPONS = new Set(['Sword']);

type Noun = 'armour' | 'weapon' | 'tool' | 'potion' | 'food' | 'block' | 'item';

/** What an item is, in a word: a weapon, a tool, armour, food, a potion, a block or an item. */
function nounOf(item: Item): Noun {
	if (item.armour) return 'armour';
	if (item.tool && WEAPONS.has(item.tool.kind)) return 'weapon';
	if (item.attackDamage > 1 && !item.tool) return 'weapon';
	if (item.tool) return 'tool';
	if (item.potion) return 'potion';
	if (item.food) return 'food';
	if (item.block) return 'block';
	return 'item';
}
const article = (noun: string) => (noun === 'armour' || noun === 'food' ? noun : /^[aeiou]/.test(noun) ? `an ${noun}` : `a ${noun}`);

/** The tier of a pickaxe a block needs (`a stone or bronze`, `an iron`), as a sentence names it. */
const TIERS = ['Wood or gold', 'Stone or bronze', 'Iron', 'Diamond'];

export function itemSeo(item: Item, lang: Lang = DEFAULT_LANG): Seo {
	const w = (key: Key, params?: Params) => translate(lang, key, params);
	const list = (words: string[]) => listed(words, lang);
	const name = inLanguage(item.name, lang) ?? spaced(item.id);
	const noun = nounOf(item);
	const block = item.block ? (blocks.get(item.block) ?? null) : null;
	const recipes = recipesFor(item.id);
	const uses = usesOf(item.id);
	const smelted = smeltingInputs(item.id);
	// The blocks no item places are states of another (a lit furnace, a torch on a wall): not news
	const fromBlocks = unique(
		blockSources(item.id)
			.filter((s) => s.item !== null)
			.map((s) => itemName(s.item!, lang))
	);
	const fromMobs = unique(mobSources(item.id).map((s) => mobName(s.mob, lang)));
	const weapon = noun === 'weapon';

	const aspects = [
		recipes.length ? 'recipe' : smelted.length ? 'smelting' : fromBlocks.length || fromMobs.length ? 'where' : null,
		weapon ? 'damage' : item.tool ? 'mining_speed' : null,
		item.armour ? 'armour' : null,
		item.food ? 'hunger' : null,
		item.potion ? 'effect' : null,
		block?.requiredTool ? 'mining' : null,
		uses.length ? 'uses' : null,
		item.fuelSeconds ? 'fuel' : null
	]
		.filter((a): a is string => a !== null)
		.map((a) => tr(lang, `wiki.seo.aspect.${a}`));
	const title = aspects.length ? w('wiki.seo.title', { name, aspects: list(aspects.slice(0, 3)) }) : name;

	const stats = [
		item.attackDamage > 1 ? w('wiki.seo.stat.damage', { n: item.attackDamage }) : null,
		item.tool && !weapon ? w('wiki.seo.stat.mining_speed', { n: item.tool.speed }) : null,
		item.armour ? w('wiki.seo.stat.armour', { n: item.armour.points }) : null,
		item.durability ? w('wiki.seo.stat.durability', { n: item.durability }) : null,
		item.food ? w('wiki.seo.stat.hunger', { n: item.food.hunger }) : null,
		block?.light ? w('wiki.seo.stat.light', { n: block.light }) : null
	].filter((s): s is string => s !== null);
	const ingredients = recipes[0]
		? unique(recipes[0].cells.filter((c): c is string => c !== null).map((c) => cellName(c, lang)))
		: [];
	const tool = block?.requiredTool;
	const tier = tool ? TIERS[tool.level] : undefined;
	const needs = tool
		? w('wiki.seo.needs', {
				tier:
					lang === DEFAULT_LANG
						? tier
							? article(tier.toLowerCase())
							: 'a'
						: tr(lang, `wiki.tier_level.${tool.level}`, undefined, '').toLowerCase(),
				kind: tr(lang, `wiki.tool_kind.${tool.kind}`, undefined, tool.kind).toLowerCase()
			})
		: null;
	const made = ingredients.length
		? recipes.length > 1
			? w('wiki.seo.made_among', { list: list(ingredients), n: recipes.length })
			: w('wiki.seo.made', { list: list(ingredients) })
		: null;
	const sources = [
		smelted.length ? w('wiki.seo.smelted_from', { list: some(unique(smelted.map((i) => itemName(i.id, lang))), lang) }) : null,
		fromMobs.length ? w('wiki.seo.dropped_by', { list: some(fromMobs, lang) }) : null,
		fromBlocks.length ? w('wiki.seo.found_breaking', { list: some(fromBlocks, lang) }) : null
	];
	const used = uses.length
		? uses.length === 1
			? w('wiki.seo.used_once', { name: itemName(uses[0].output, lang) })
			: w('wiki.seo.used_in', {
					n: uses.length,
					list: list(unique(uses.map((u) => itemName(u.output, lang))).slice(0, 2))
				})
		: null;
	const nounText = lang === DEFAULT_LANG ? article(noun) : tr(lang, `wiki.seo.noun.${noun}`);
	const opening = stats.length
		? w('wiki.seo.opening_stats', { name, noun: nounText, stats: list(stats) })
		: w('wiki.seo.opening', { name, noun: nounText });
	const description = fit([opening, made, ...sources, needs, used, item.fuelSeconds ? w('wiki.seo.fuel') : null]);
	const line = fit([stats.length ? `${capital(list(stats))}.` : null, made, ...sources, needs, used], 130);
	const Noun = noun[0].toUpperCase() + noun.slice(1);
	const kind = tr(lang, `wiki.seo.kind.${noun}`, undefined, Noun);
	const category = tr(lang, `wiki.category.${item.category}`, undefined, item.category);
	return { title, description, kicker: `${Noun}s` === item.category ? kind : `${kind} · ${category}`, line };
}

/** What a creature is, in a word, as its page says (`wiki.kind.<kind>`). */
export const kindOf = (mob: Mob): 'boss' | 'hostile' | 'villager' | 'fish' | 'animal' =>
	mob.boss ? 'boss' : mob.hostile ? 'hostile' : mob.villager ? 'villager' : mob.aquatic ? 'fish' : 'animal';

export function mobSeo(mob: Mob, lang: Lang = DEFAULT_LANG): Seo {
	const w = (key: Key, params?: Params) => translate(lang, key, params);
	const list = (words: string[]) => listed(words, lang);
	const name = inLanguage(mob.name, lang) ?? spaced(mob.id);
	const facts = factsOf(mob, lang);
	const loot = unique(lootOf(mob.id, lang).map((l) => itemName(l.item, lang)));
	const homes = unique(game.biomes.filter((b) => b.herds.some((h) => h.kind === mob.id)).map((b) => biomeName(b, lang)));
	const kind = kindOf(mob);
	const aspects = [
		'health',
		mob.damage ? 'damage' : null,
		loot.length ? 'drops' : null,
		homes.length || facts.spawns ? 'spawns' : null
	]
		.filter((a): a is string => a !== null)
		.map((a) => tr(lang, `wiki.seo.mob_aspect.${a}`));
	const title = w('wiki.seo.title', { name, aspects: list(aspects.slice(0, 3)) });
	const stats = [
		w('wiki.seo.stat.health', { n: mob.health }),
		mob.damage ? w('wiki.seo.stat.damage', { n: mob.damage }) : null
	].filter(Boolean) as string[];
	const noun = tr(lang, `wiki.seo.mob_noun.${kind}`);
	const sentences = [
		w('wiki.seo.opening_stats', { name, noun, stats: list(stats) }),
		facts.summary || null,
		loot.length ? w('wiki.seo.drops', { list: some(loot, lang) }) : null,
		homes.length ? w('wiki.seo.lives_in', { list: some(homes, lang) }) : null
	];
	const Kind = tr(lang, `wiki.kind.${kind}`);
	return {
		title,
		description: fit(sentences),
		kicker: mob.pack ? `${Kind} · ${spaced(mob.pack)}` : Kind,
		line: fit(
			[
				`${list(stats)}.`,
				loot.length ? w('wiki.seo.drops', { list: some(loot, lang, 2) }) : null,
				homes.length ? w('wiki.seo.lives_in', { list: some(homes, lang, 2) }) : null
			],
			130
		)
	};
}

/** The name of a tree of a biome: one of the named kinds (`wiki.tree.<Kind>`), or a shape's key. */
export function treeName(raw: unknown, lang: Lang = DEFAULT_LANG): string {
	const tree = raw as string | { Shape?: { key?: string } };
	if (typeof tree !== 'string') return (tree.Shape?.key ?? '').replace(/^\w+:/, '').replace(/_/g, ' ');
	return lang === DEFAULT_LANG ? spaced(tree).toLowerCase() : tr(lang, `wiki.tree.${tree}`, undefined, spaced(tree)).toLowerCase();
}

export function biomeSeo(b: Biome, lang: Lang = DEFAULT_LANG): Seo {
	const w = (key: Key, params?: Params) => translate(lang, key, params);
	const list = (words: string[]) => listed(words, lang);
	const name = biomeName(b, lang);
	const note = biomeNote(b.key, lang);
	const herds = unique(b.herds.map((h) => mobName(h.kind, lang)));
	// A tree is named (`Oak`), or drawn from a shape that has a key (`rustcraft:young_spruce`)
	const trees = unique(b.flora.trees.map(([t]) => treeName(t, lang))).filter(Boolean);
	const ground = w('wiki.seo.ground', {
		surface: itemName(b.ground.surface, lang).toLowerCase(),
		below: itemName(b.ground.sub_surface, lang).toLowerCase()
	});
	const aspects = [herds.length ? 'creatures' : null, trees.length ? 'trees' : null, 'blocks']
		.filter((a): a is string => a !== null)
		.map((a) => tr(lang, `wiki.seo.biome_aspect.${a}`));
	return {
		title: w('wiki.seo.biome_title', { name, aspects: list(aspects) }),
		description: fit([
			note ? w('wiki.seo.biome_note', { name, note: after(note) }) : w('wiki.seo.biome', { name }),
			ground,
			herds.length ? w('wiki.seo.creatures', { list: some(herds, lang) }) : null,
			trees.length ? w('wiki.seo.trees', { list: list(trees) }) : null
		]),
		kicker: w('wiki.search.kind_biome'),
		line: fit([note, herds.length ? w('wiki.seo.creatures', { list: some(herds, lang, 2) }) : null], 130)
	};
}
