// The pictures the press kit lists, from the folders scripts/pictures.ts copies into static/game,
// and the colours of Braise, from their one source, assets/ui/braise.toml.
import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';

const list = (folder: string, ext: RegExp) =>
	readdirSync(resolve(folder))
		.filter((file) => ext.test(file))
		.sort();

/** The colours of braise.toml (its `[color.*]` tables), with their notes (its `[doc]`). */
function colours() {
	const text = readFileSync(resolve('../../../assets/ui/braise.toml'), 'utf8');
	const found: { name: string; value: string; group: string }[] = [];
	const docs: Record<string, string> = {};
	let table = '';
	for (const line of text.split('\n')) {
		const head = line.match(/^\[([\w.]+)\]/);
		if (head) {
			table = head[1];
			continue;
		}
		const pair = line.match(/^([\w-]+)\s*=\s*"([^"]*)"/);
		if (!pair) continue;
		if (table.startsWith('color.')) found.push({ name: pair[1], value: pair[2], group: table.slice(6) });
		else if (table === 'doc') docs[pair[1]] = pair[2];
	}
	return found.map((c) => ({ ...c, note: docs[c.name] ?? '' }));
}

export function load() {
	return {
		portraits: list('../../../assets/graphics/creatures', /\.png$/).map((f) => f.replace(/\.png$/, '')),
		shots: list('../../launcher/assets', /\.jpg$/),
		colours: colours()
	};
}
