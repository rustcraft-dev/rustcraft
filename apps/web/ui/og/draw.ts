// What the pictures of the link previews are drawn with (README.md): flat rectangles, the game's
// textures enlarged pixel for pixel, a block drawn as the inventory's cube, and text in the
// game's pixel font (glyphs.json, written by `just assetgen run web_glyphs`).
import { readFileSync } from 'node:fs';
import { decodePng, type Image } from './png.ts';

type Glyph = { advance: number; rows: string[] };
const FONT = JSON.parse(readFileSync(new URL('./glyphs.json', import.meta.url), 'utf8')) as {
	top: number;
	bottom: number;
	glyphs: Record<string, Glyph>;
};

export type Rgb = [number, number, number];

/** `#rrggbb` as its three values. */
export const rgb = (hex: string): Rgb => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16)) as Rgb;

/** The colours of Braise (assets/ui/braise.toml) the pictures use. */
export const BRAISE = {
	side: rgb('#100d0b'),
	bg: rgb('#15110f'),
	surface: rgb('#231b17'),
	line: rgb('#4f3f34'),
	fg: rgb('#f3e9dc'),
	muted: rgb('#b9ac9e'),
	faint: rgb('#9c9085'),
	accent: rgb('#ff6a1a')
};

export function canvas(width: number, height: number, ground: Rgb): Image {
	const image = { width, height, data: new Uint8Array(width * height * 4) };
	rect(image, 0, 0, width, height, ground);
	return image;
}

export function rect(image: Image, x: number, y: number, w: number, h: number, colour: Rgb) {
	const x0 = Math.max(0, Math.round(x)),
		y0 = Math.max(0, Math.round(y));
	const x1 = Math.min(image.width, Math.round(x + w)),
		y1 = Math.min(image.height, Math.round(y + h));
	if (x1 <= x0 || y1 <= y0) return;
	// One pixel, doubled along the first row, then the row copied down
	const d = image.data;
	const row = y0 * image.width * 4;
	d[row + x0 * 4] = colour[0];
	d[row + x0 * 4 + 1] = colour[1];
	d[row + x0 * 4 + 2] = colour[2];
	d[row + x0 * 4 + 3] = 255;
	for (let n = 1; n < x1 - x0; n *= 2)
		d.copyWithin(row + (x0 + n) * 4, row + x0 * 4, row + (x0 + Math.min(n, x1 - x0 - n)) * 4);
	for (let yy = y0 + 1; yy < y1; yy++)
		d.copyWithin(yy * image.width * 4 + x0 * 4, row + x0 * 4, row + x1 * 4);
}

/** Lays the pixel (r, g, b, a) over the image at (x, y). */
function over(image: Image, x: number, y: number, r: number, g: number, b: number, a: number) {
	if (a === 0 || x < 0 || y < 0 || x >= image.width || y >= image.height) return;
	const o = (y * image.width + x) * 4;
	const d = image.data;
	const k = a / 255;
	d[o] = Math.round(r * k + d[o] * (1 - k));
	d[o + 1] = Math.round(g * k + d[o + 1] * (1 - k));
	d[o + 2] = Math.round(b * k + d[o + 2] * (1 - k));
}

/** A PNG file read as an image; a texture of frames (taller than wide) as its first frame. */
export function readImage(path: string): Image {
	const image = decodePng(readFileSync(path));
	if (image.height > image.width) {
		const size = image.width * image.width * 4;
		return { width: image.width, height: image.width, data: image.data.slice(0, size) };
	}
	return image;
}

/**
 * `source` drawn at (x, y), each of its pixels a square of `scale` (nearest neighbour), its colours
 * multiplied by `tint`.
 */
export function blit(image: Image, source: Image, x: number, y: number, scale: number, tint?: Rgb | null) {
	const t = tint ?? [255, 255, 255];
	for (let sy = 0; sy < source.height; sy++)
		for (let sx = 0; sx < source.width; sx++) {
			const o = (sy * source.width + sx) * 4;
			const [r, g, b, a] = source.data.subarray(o, o + 4);
			if (!a) continue;
			for (let dy = 0; dy < scale; dy++)
				for (let dx = 0; dx < scale; dx++)
					over(image, x + sx * scale + dx, y + sy * scale + dy, (r * t[0]) / 255, (g * t[1]) / 255, (b * t[2]) / 255, a);
		}
}

/** `source` stretched to `w` × `h` at (x, y), nearest neighbour: for a picture that is not pixel art. */
export function blitSized(image: Image, source: Image, x: number, y: number, w: number, h: number) {
	for (let dy = 0; dy < h; dy++) {
		const sy = Math.min(source.height - 1, Math.floor((dy * source.height) / h));
		for (let dx = 0; dx < w; dx++) {
			const sx = Math.min(source.width - 1, Math.floor((dx * source.width) / w));
			const o = (sy * source.width + sx) * 4;
			over(image, x + dx, y + dy, source.data[o], source.data[o + 1], source.data[o + 2], source.data[o + 3]);
		}
	}
}

/**
 * A block as the inventory draws it: a cube seen from above, `top` on its top face and `side` on
 * the two others, darker. `width` is the cube's width; it is a little taller.
 */
export function cube(image: Image, side: Image, top: Image, x: number, y: number, width: number, tint?: Rgb | null) {
	// The vertical edges a little longer than half the width, as the inventory's cubes
	const w = width,
		h = width * 0.56,
		cx = x + w / 2;
	const t = tint ?? [255, 255, 255];
	const face = (tex: Image, u: number, v: number, shade: number, px: number, py: number) => {
		if (u < 0 || u >= 1 || v < 0 || v >= 1) return false;
		const tx = Math.min(tex.width - 1, Math.floor(u * tex.width));
		const ty = Math.min(tex.height - 1, Math.floor(v * tex.height));
		const o = (ty * tex.width + tx) * 4;
		const a = tex.data[o + 3];
		if (!a) return false;
		over(image, px, py, (tex.data[o] * t[0] * shade) / 255, (tex.data[o + 1] * t[1] * shade) / 255, (tex.data[o + 2] * t[2] * shade) / 255, a);
		return true;
	};
	for (let py = Math.floor(y); py < y + w / 2 + h; py++)
		for (let px = Math.floor(x); px < x + w; px++) {
			const dx = px + 0.5 - cx,
				dy = py + 0.5 - y;
			// The top face: a rhombus from (cx, y), w wide and w/2 tall
			if (face(top, dx / w + (dy * 2) / w, (dy * 2) / w - dx / w, 1, px, py)) continue;
			if (dx < 0) {
				const u = (dx + w / 2) / (w / 2);
				face(side, u, (dy - w / 4 - (u * w) / 4) / h, 0.8, px, py);
			} else {
				const u = dx / (w / 2);
				face(side, u, (dy - w / 2 + (u * w) / 4) / h, 0.62, px, py);
			}
		}
}

const glyphOf = (ch: string) => FONT.glyphs[ch] ?? FONT.glyphs[ch.normalize('NFD')[0]] ?? FONT.glyphs['?'];

/** The width of `text` in the pixel font, each of its pixels `size` wide. */
export const measure = (text: string, size: number) =>
	[...text].reduce((w, ch) => w + glyphOf(ch).advance, 0) * size;

/** The height of a line of the pixel font, its pixels `size` tall, from its top to its baseline. */
export const ascent = (size: number) => FONT.top * size;

/** `text` in the pixel font, its baseline at `y`. */
export function text(image: Image, line: string, x: number, y: number, size: number, colour: Rgb) {
	let at = x;
	for (const ch of line) {
		const glyph = glyphOf(ch);
		glyph.rows.forEach((row, r) => {
			for (let c = 0; c < row.length; c++)
				if (row[c] === '#') rect(image, at + c * size, y - (FONT.top - r) * size, size, size, colour);
		});
		at += glyph.advance * size;
	}
}

/** `words` cut into lines no wider than `width`, at most `most` of them, the last ended by … */
export function wrap(words: string, size: number, width: number, most: number): string[] {
	const lines: string[] = [];
	let line = '';
	for (const word of words.split(/\s+/).filter(Boolean)) {
		const next = line ? `${line} ${word}` : word;
		if (measure(next, size) <= width || !line) line = next;
		else {
			lines.push(line);
			line = word;
		}
	}
	if (line) lines.push(line);
	if (lines.length <= most) return lines;
	const kept = lines.slice(0, most);
	let last = kept[most - 1];
	while (last && measure(`${last}…`, size) > width) last = last.replace(/\s*\S+$/, '');
	kept[most - 1] = `${last}…`;
	return kept;
}
