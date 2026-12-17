// What the pages of items, creatures and biomes tell search engines and link previews: a title
// that names what the page answers (a recipe, damage, where it spawns), and a description of
// facts read from the game's data, never written by hand. Used by the pages' loads and by
// scripts/og.ts, which draws the same facts into the picture of each page.
import { TIER_LEVEL } from '#lib/format.ts';
import {
	biomeName,
	biomeNote,
	blocks,
	blockSources,
	factsOf,
	game,
	itemName,
	lootOf,
	mobName,
	mobSources,
	recipesFor,
	smeltingInputs,
	spaced,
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

/** `a`, `a and b`, `a, b and c`. */
export const listed = (words: string[]) =>
	words.length > 1 ? `${words.slice(0, -1).join(', ')} and ${words[words.length - 1]}` : (words[0] ?? '');

/** At most `most` of `names`, then `and N more`. */
const some = (names: string[], most = 3) =>
	names.length > most ? `${names.slice(0, most).join(', ')} and ${names.length - most} more` : listed(names);

const unique = <T>(list: T[]) => [...new Set(list)];

/** A sentence after a colon: its first letter small, unless its first word is a name (`TNT`). */
const after = (line: string) => (/^[A-Z][a-z]/.test(line) ? line[0].toLowerCase() + line.slice(1) : line);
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
const cellName = (cell: string) =>
	cell.startsWith('#') ? `any ${spaced(cell.slice(1)).toLowerCase()}` : itemName(cell);

/** The tools a sword is among: a weapon, though the game counts it a tool. */
const WEAPONS = new Set(['Sword']);

/** What an item is, in a word: a weapon, a tool, armour, food, a potion, a block or an item. */
function nounOf(item: Item): string {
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

export function itemSeo(item: Item): Seo {
	const name = item.name.en ?? spaced(item.id);
	const noun = nounOf(item);
	const block = item.block ? (blocks.get(item.block) ?? null) : null;
	const recipes = recipesFor(item.id);
	const uses = usesOf(item.id);
	const smelted = smeltingInputs(item.id);
	// The blocks no item places are states of another (a lit furnace, a torch on a wall): not news
	const fromBlocks = unique(
		blockSources(item.id)
			.filter((s) => s.item !== null)
			.map((s) => itemName(s.item!))
	);
	const fromMobs = unique(mobSources(item.id).map((s) => mobName(s.mob)));
	const weapon = noun === 'weapon';

	const aspects = [
		recipes.length ? 'recipe' : smelted.length ? 'smelting' : fromBlocks.length || fromMobs.length ? 'where to find it' : null,
		weapon ? 'damage' : item.tool ? 'mining speed' : null,
		item.armour ? 'armour points' : null,
		item.food ? 'hunger' : null,
		item.potion ? 'effect' : null,
		block?.requiredTool ? 'how to mine it' : null,
		uses.length ? 'uses' : null,
		item.fuelSeconds ? 'fuel' : null
	].filter((a): a is string => a !== null);
	const title = aspects.length ? `${name}: ${listed(aspects.slice(0, 3))}` : name;

	const stats = [
		item.attackDamage > 1 ? `${item.attackDamage} damage` : null,
		item.tool && !weapon ? `mining speed ×${item.tool.speed}` : null,
		item.armour ? `${item.armour.points} armour points` : null,
		item.durability ? `${item.durability} durability` : null,
		item.food ? `${item.food.hunger} hunger` : null,
		block?.light ? `light ${block.light} of 15` : null
	].filter((s): s is string => s !== null);
	const ingredients = recipes[0]
		? unique(recipes[0].cells.filter((c): c is string => c !== null).map(cellName))
		: [];
	const tier = block?.requiredTool ? TIER_LEVEL[block.requiredTool.level] : undefined;
	const needs = block?.requiredTool
		? `Mined with ${tier ? article(tier.toLowerCase()) : 'a'} ${block.requiredTool.kind.toLowerCase()} or better.`
		: null;
	const made = ingredients.length
		? `Crafted from ${listed(ingredients)}${recipes.length > 1 ? `, among ${recipes.length} recipes` : ''}.`
		: null;
	const sources = [
		smelted.length ? `Smelted from ${some(unique(smelted.map((i) => itemName(i.id))))}.` : null,
		fromMobs.length ? `Dropped by ${some(fromMobs)}.` : null,
		fromBlocks.length ? `Found by breaking ${some(fromBlocks)}.` : null
	];
	const used = uses.length
		? `Used in ${uses.length === 1 ? `the recipe of ${itemName(uses[0].output)}` : `${uses.length} recipes, such as ${listed(unique(uses.map((u) => itemName(u.output))).slice(0, 2))}`}.`
		: null;
	const opening = `${name}: ${article(noun)} of rustcraft${stats.length ? `, ${listed(stats)}` : ''}.`;
	const description = fit([opening, made, ...sources, needs, used, item.fuelSeconds ? `A fuel of the furnace.` : null]);
	const line = fit([stats.length ? `${capital(listed(stats))}.` : null, made, ...sources, needs, used], 130);
	const Noun = noun[0].toUpperCase() + noun.slice(1);
	return { title, description, kicker: Noun === item.category ? Noun : `${Noun} · ${item.category}`, line };
}

/** What a creature is, in a word, as its page says. */
export const kindOf = (mob: Mob) =>
	mob.boss ? 'Boss' : mob.hostile ? 'Hostile' : mob.villager ? 'Villager' : mob.aquatic ? 'Fish' : 'Animal';

export function mobSeo(mob: Mob): Seo {
	const name = mob.name.en ?? spaced(mob.id);
	const facts = factsOf(mob);
	const loot = unique(lootOf(mob.id).map((l) => itemName(l.item)));
	const homes = unique(game.biomes.filter((b) => b.herds.some((h) => h.kind === mob.id)).map(biomeName));
	const kind = kindOf(mob);
	const aspects = [
		'health',
		mob.damage ? 'damage' : null,
		loot.length ? 'drops' : null,
		homes.length || facts.spawns ? 'where it spawns' : null
	].filter((a): a is string => a !== null);
	const title = `${name}: ${listed(aspects.slice(0, 3))}`;
	const stats = [`${mob.health} health`, mob.damage ? `${mob.damage} damage` : null].filter(Boolean) as string[];
	const noun = kind === 'Boss' ? 'a boss' : kind === 'Villager' ? 'a villager' : kind === 'Fish' ? 'a fish' : kind === 'Hostile' ? 'a hostile creature' : 'an animal';
	const sentences = [
		`${name}: ${noun} of rustcraft, ${listed(stats)}.`,
		facts.summary || null,
		loot.length ? `Drops ${some(loot)}.` : null,
		homes.length ? `Lives in ${some(homes)}.` : null
	];
	return {
		title,
		description: fit(sentences),
		kicker: mob.pack ? `${kind} · ${spaced(mob.pack)}` : kind,
		line: fit([`${listed(stats)}.`, loot.length ? `Drops ${some(loot, 2)}.` : null, homes.length ? `Lives in ${some(homes, 2)}.` : null], 130)
	};
}

export function biomeSeo(b: Biome): Seo {
	const name = biomeName(b);
	const note = biomeNote(b.key);
	const herds = unique(b.herds.map((h) => mobName(h.kind)));
	// A tree is named (`Oak`), or drawn from a shape that has a key (`rustcraft:young_spruce`)
	const trees = unique(
		b.flora.trees.map(([t]) => {
			const tree = t as string | { Shape?: { key?: string } };
			return typeof tree === 'string' ? spaced(tree).toLowerCase() : (tree.Shape?.key ?? '').replace(/^\w+:/, '').replace(/_/g, ' ');
		})
	).filter(Boolean);
	const ground = `Its ground is ${itemName(b.ground.surface).toLowerCase()} over ${itemName(b.ground.sub_surface).toLowerCase()}.`;
	const aspects = [herds.length ? 'creatures' : null, trees.length ? 'trees' : null, 'blocks'].filter((a): a is string => a !== null);
	return {
		title: `${name} biome: ${listed(aspects)}`,
		description: fit([
			`The ${name} biome of rustcraft${note ? `: ${after(note)}` : '.'}`,
			ground,
			herds.length ? `Creatures: ${some(herds)}.` : null,
			trees.length ? `Trees: ${listed(trees)}.` : null
		]),
		kicker: 'Biome',
		line: fit([note, herds.length ? `Creatures: ${some(herds, 2)}.` : null], 130)
	};
}
