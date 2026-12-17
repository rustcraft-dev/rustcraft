// The picture of a page's link preview (README.md), 1200 × 630 as the networks ask: the Braise
// ground, a picture in a slot at the left when the page has one, then what the page is, its
// name in the game's pixel font, and a few words.
import { ascent, BRAISE, canvas, measure, rect, text, wrap, type Rgb } from './draw.ts';
import type { Image } from './png.ts';

export const WIDTH = 1200;
export const HEIGHT = 630;

export type Card = {
	/** What the page is (`Item`, `Creature`, `Mini-game`), over the name. */
	kicker: string;
	title: string;
	/** A few words under the name. */
	line?: string;
	/** The address at the foot (`rustcraft.dev/wiki`). */
	foot: string;
	/** The colour of the band at the top and of the kicker; the ember by default. */
	colour?: Rgb;
	/** Draws the picture into the square slot (x, y, size), if the page has one. */
	picture?: (image: Image, x: number, y: number, size: number) => void;
};

const SLOT = 400;
const MARGIN = 64;

export function card({ kicker, title, line, foot, colour = BRAISE.accent, picture }: Card): Image {
	const image = canvas(WIDTH, HEIGHT, BRAISE.bg);
	rect(image, 0, 0, WIDTH, 10, colour);
	let left = MARGIN;
	if (picture) {
		const y = (HEIGHT - SLOT) / 2 + 5;
		// The game's slot: a dark face inside a border
		rect(image, MARGIN - 6, y - 6, SLOT + 12, SLOT + 12, BRAISE.line);
		rect(image, MARGIN, y, SLOT, SLOT, BRAISE.side);
		picture(image, MARGIN, y, SLOT);
		left = MARGIN + SLOT + 64;
	}
	const width = WIDTH - MARGIN - left;
	// The name: as large as fits on two lines
	let size = 10;
	const fits = (s: number) => {
		const all = wrap(title, s, width, 99);
		return all.length <= 2 && all.every((l) => measure(l, s) <= width);
	};
	while (size > 5 && !fits(size)) size--;
	const lines = wrap(title, size, width, 2);
	const words = line ? wrap(line, 4, width, 3) : [];
	const lineHeight = ascent(size) + 2 * size;
	const block = 48 + lines.length * lineHeight + (words.length ? 24 + words.length * 46 : 0);
	let y = Math.max(80, (HEIGHT - block) / 2);
	text(image, kicker.toUpperCase(), left, y + 28, 3, colour);
	y += 48;
	for (const l of lines) {
		y += lineHeight;
		text(image, l, left, y - 2 * size, size, BRAISE.fg);
	}
	if (words.length) y += 24;
	for (const w of words) {
		y += 46;
		text(image, w, left, y - 8, 4, BRAISE.muted);
	}
	text(image, foot, WIDTH - MARGIN - measure(foot, 3), HEIGHT - 36, 3, BRAISE.faint);
	return image;
}
