// PNG read and written with node:zlib alone, for the pictures of the link previews (README.md):
// the game's textures and portraits in, the pictures out. Reads the PNGs the game has (8-bit
// grey, RGB, RGBA, grey and alpha, and palettes of 1 to 8 bits, not interlaced); writes 8-bit RGB.
import { deflateSync, inflateSync } from 'node:zlib';

/** An image of `width` × `height` pixels, 4 bytes each (RGBA), row by row. */
export type Image = { width: number; height: number; data: Uint8Array };

const SIGNATURE = Uint8Array.of(0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a);

export function decodePng(file: Uint8Array): Image {
	const view = new DataView(file.buffer, file.byteOffset, file.byteLength);
	for (let i = 0; i < 8; i++) if (file[i] !== SIGNATURE[i]) throw new Error('not a PNG');
	let width = 0,
		height = 0,
		depth = 0,
		colour = 0,
		interlace = 0;
	let palette = new Uint8Array(0);
	let alpha = new Uint8Array(0);
	const idat: Uint8Array[] = [];
	for (let at = 8; at < file.length; ) {
		const length = view.getUint32(at);
		const type = String.fromCharCode(...file.subarray(at + 4, at + 8));
		const body = file.subarray(at + 8, at + 8 + length);
		if (type === 'IHDR') {
			width = view.getUint32(at + 8);
			height = view.getUint32(at + 12);
			depth = body[8];
			colour = body[9];
			interlace = body[12];
		} else if (type === 'PLTE') palette = body;
		else if (type === 'tRNS') alpha = body;
		else if (type === 'IDAT') idat.push(body);
		else if (type === 'IEND') break;
		at += 12 + length;
	}
	if (interlace) throw new Error('interlaced PNGs are not read');
	if (depth === 16) throw new Error('16-bit PNGs are not read');
	const channels = { 0: 1, 2: 3, 3: 1, 4: 2, 6: 4 }[colour];
	if (!channels) throw new Error(`PNG colour type ${colour} is not read`);
	const raw = inflateSync(Buffer.concat(idat));
	const bits = channels * depth;
	const stride = Math.ceil((width * bits) / 8);
	const step = Math.max(1, bits / 8);
	const rows = new Uint8Array(stride * height);
	let prev = new Uint8Array(stride);
	for (let y = 0; y < height; y++) {
		const filter = raw[y * (stride + 1)];
		const line = raw.subarray(y * (stride + 1) + 1, (y + 1) * (stride + 1));
		const out = rows.subarray(y * stride, (y + 1) * stride);
		for (let x = 0; x < stride; x++) {
			const a = x >= step ? out[x - step] : 0;
			const b = prev[x];
			const c = x >= step ? prev[x - step] : 0;
			let v = line[x];
			if (filter === 1) v += a;
			else if (filter === 2) v += b;
			else if (filter === 3) v += (a + b) >> 1;
			else if (filter === 4) {
				const p = a + b - c;
				const pa = Math.abs(p - a),
					pb = Math.abs(p - b),
					pc = Math.abs(p - c);
				v += pa <= pb && pa <= pc ? a : pb <= pc ? b : c;
			}
			out[x] = v;
		}
		prev = out;
	}
	const data = new Uint8Array(width * height * 4);
	const sample = (row: Uint8Array, i: number) =>
		depth === 8 ? row[i] : (row[(i * depth) >> 3] >> (8 - depth - ((i * depth) & 7))) & ((1 << depth) - 1);
	for (let y = 0; y < height; y++) {
		const row = rows.subarray(y * stride, (y + 1) * stride);
		for (let x = 0; x < width; x++) {
			const o = (y * width + x) * 4;
			if (colour === 3) {
				const i = sample(row, x);
				data.set(palette.subarray(i * 3, i * 3 + 3), o);
				data[o + 3] = i < alpha.length ? alpha[i] : 255;
			} else if (colour === 0 || colour === 4) {
				const max = (1 << depth) - 1;
				const g = Math.round((sample(row, x * channels) * 255) / max);
				data[o] = data[o + 1] = data[o + 2] = g;
				data[o + 3] = colour === 4 ? row[x * 2 + 1] : 255;
			} else {
				data[o] = row[x * channels];
				data[o + 1] = row[x * channels + 1];
				data[o + 2] = row[x * channels + 2];
				data[o + 3] = colour === 6 ? row[x * 4 + 3] : 255;
			}
		}
	}
	return { width, height, data };
}

const CRC = new Uint32Array(256).map((_, n) => {
	let c = n;
	for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
	return c;
});

function crc32(bytes: Uint8Array): number {
	let c = 0xffffffff;
	for (const b of bytes) c = CRC[(c ^ b) & 0xff] ^ (c >>> 8);
	return (c ^ 0xffffffff) >>> 0;
}

function chunk(type: string, body: Uint8Array): Uint8Array {
	const out = new Uint8Array(12 + body.length);
	const view = new DataView(out.buffer);
	view.setUint32(0, body.length);
	for (let i = 0; i < 4; i++) out[4 + i] = type.charCodeAt(i);
	out.set(body, 8);
	view.setUint32(8 + body.length, crc32(out.subarray(4, 8 + body.length)));
	return out;
}

/**
 * The image as an RGB PNG, its alpha dropped. Each row is filtered with Up, which leaves the flat
 * grounds and the enlarged pixels of these pictures as runs of zeros: small files, quickly made.
 */
export function encodePng(image: Image): Uint8Array {
	const { width, height, data } = image;
	const stride = width * 3;
	const raw = new Uint8Array((stride + 1) * height);
	for (let y = 0; y < height; y++) {
		const o = y * (stride + 1);
		raw[o] = y ? 2 : 0;
		for (let x = 0; x < width; x++) {
			for (let c = 0; c < 3; c++) {
				const v = data[(y * width + x) * 4 + c];
				raw[o + 1 + x * 3 + c] = y ? v - data[((y - 1) * width + x) * 4 + c] : v;
			}
		}
	}
	const header = new Uint8Array(13);
	const view = new DataView(header.buffer);
	view.setUint32(0, width);
	view.setUint32(4, height);
	header.set([8, 2, 0, 0, 0], 8);
	return Buffer.concat([
		SIGNATURE,
		chunk('IHDR', header),
		chunk('IDAT', deflateSync(raw, { level: 9 })),
		chunk('IEND', new Uint8Array(0))
	]);
}
