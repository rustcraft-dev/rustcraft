// Draws the picture of the link preview of each page of an item, a creature, a biome and a
// mini-game, and the wiki's own (apps/web/ui/og/README.md), into static/og (ignored by git): the
// texture of the item enlarged pixel for pixel (a block as the inventory's cube), the creature's
// portrait, the biome's ground on its colour, with the name and the facts of the page
// (#lib/server/seo.ts). Run before `build`, from the wiki's folder; about 10 s for a thousand.
import { mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { card } from '@rustcraft/ui/og/card.ts';
import { blit, blitSized, cube, readImage, rect, rgb, type Rgb } from '@rustcraft/ui/og/draw.ts';
import { encodePng, type Image } from '@rustcraft/ui/og/png.ts';
import { biomeName, biomeSlug, creatures, game, hasPortrait, items, refs, slugOf } from '#lib/server/game.ts';
import { biomeSeo, itemSeo, mobSeo } from '#lib/server/seo.ts';

const repo = (path: string) => new URL(`../../../../${path}`, import.meta.url).pathname;
const textures = repo('assets/graphics/base_textures/');
const target = new URL('../static/og/', import.meta.url).pathname;
rmSync(target, { recursive: true, force: true });
for (const folder of ['items', 'creatures', 'biomes', 'games']) mkdirSync(target + folder, { recursive: true });

const FOOT = 'rustcraft.dev/wiki';
let drawn = 0;
const write = (path: string, picture: Parameters<typeof card>[0]) => {
	writeFileSync(target + path, encodePng(card(picture)));
	drawn++;
};

const cache = new Map<string, Image | null>();
/** A texture of the game (`items/Apple.png`), or null when it has none. */
function texture(path: string | null | undefined): Image | null {
	if (!path) return null;
	if (!cache.has(path)) {
		try {
			cache.set(path, readImage(textures + path));
		} catch {
			cache.set(path, null);
		}
	}
	return cache.get(path)!;
}
const tintOf = (css: string | null): Rgb | null => (css?.startsWith('#') ? rgb(css) : null);

/** `source` enlarged to `size`, pixel for pixel, in the middle of the slot at (x, y). */
function centred(image: Image, source: Image, x: number, y: number, slot: number, size: number, tint?: Rgb | null) {
	const scale = Math.max(1, Math.floor(size / source.width));
	const w = source.width * scale;
	blit(image, source, Math.round(x + (slot - w) / 2), Math.round(y + (slot - source.height * scale) / 2), scale, tint);
}

/** An item's icon, as the wiki's slots draw it: a block as a cube, the rest flat. */
function drawItem(id: string) {
	const ref = refs[id];
	const side = texture(ref?.icon);
	if (!ref || !side) return undefined;
	const top = texture(ref.top) ?? side;
	const tint = tintOf(ref.tint);
	return (image: Image, x: number, y: number, slot: number) => {
		if (ref.cube) cube(image, side, top, x + 60, y + 48, slot - 120, tint);
		else centred(image, side, x, y, slot, slot - 80, tint);
	};
}

for (const item of game.items) {
	const seo = itemSeo(item);
	write(`items/${slugOf(item.id)}.png`, {
		kicker: seo.kicker,
		title: item.name.en ?? item.id,
		line: seo.line,
		foot: FOOT,
		picture: drawItem(item.id)
	});
}

for (const mob of creatures) {
	const seo = mobSeo(mob);
	const portrait = hasPortrait(mob.id) ? readImage(repo(`assets/graphics/creatures/${mob.id}.png`)) : null;
	const egg = mob.egg && items.get(mob.egg) ? drawItem(mob.egg) : undefined;
	write(`creatures/${slugOf(mob.id)}.png`, {
		kicker: seo.kicker,
		title: mob.name.en ?? mob.id,
		line: seo.line,
		foot: FOOT,
		picture: portrait ? (image, x, y, slot) => blitSized(image, portrait, x, y, slot, slot) : egg
	});
}

for (const b of game.biomes) {
	const seo = biomeSeo(b);
	const ground = drawItem(b.ground.surface);
	const colour = b.look.map_colour as Rgb;
	write(`biomes/${biomeSlug(b.key)}.png`, {
		kicker: seo.kicker,
		title: biomeName(b),
		line: seo.line,
		foot: FOOT,
		picture: (image, x, y, slot) => {
			// The biome's colour on the map, as its page's swatch, its ground on it
			rect(image, x, y, slot, slot, colour.map((c) => Math.round(c * 0.55)) as Rgb);
			ground?.(image, x, y, slot);
		}
	});
}

// The mini-games, from their manifests (games/<id>/pack.toml: `name = { en = "..." }`)
const field = (toml: string, key: string) =>
	toml.match(new RegExp(`^${key}\\s*=\\s*\\{[^}]*\\ben\\s*=\\s*"([^"]*)"`, 'm'))?.[1] ?? '';
for (const folder of readdirSync(repo('games'), { withFileTypes: true })) {
	if (!folder.isDirectory()) continue;
	let toml: string;
	try {
		toml = readFileSync(repo(`games/${folder.name}/pack.toml`), 'utf8');
	} catch {
		continue;
	}
	const id = toml.match(/^id\s*=\s*"([^"]+)"/m)?.[1];
	if (!id || id === 'lobby') continue;
	write(`games/${id}.png`, {
		kicker: 'Mini-game · official server',
		title: field(toml, 'name') || id,
		line: field(toml, 'summary'),
		foot: FOOT
	});
}

write('wiki.png', {
	kicker: 'rustcraft',
	title: 'rustcraft wiki',
	line: `${game.items.length} items, ${game.recipes.length} recipes, ${creatures.length} creatures and ${game.biomes.length} biomes, read from the game.`,
	foot: FOOT,
	picture: drawItem('Grass') ?? drawItem(game.items[0].id)
});

console.log(`${drawn} pictures of link previews drawn into ${target}`);
