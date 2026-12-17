// Draws the pictures of the link previews of the pages that have no picture of their own
// (apps/web/ui/og/README.md) into static/og (ignored by git): one per game of the official
// network, read from its manifest (games/<id>/pack.toml), and those of the release notes and the
// pages of the code. Run before `build`.
import { mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { card } from '@rustcraft/ui/og/card.ts';
import { rgb } from '@rustcraft/ui/og/draw.ts';
import { encodePng } from '@rustcraft/ui/og/png.ts';
import { colourOf } from '../src/lib/network.ts';
import { parseToml, type Table } from '../src/lib/server/toml.ts';

const repo = (path: string) => fileURLToPath(new URL(`../../../../${path}`, import.meta.url));
const target = fileURLToPath(new URL('../static/og/', import.meta.url));
rmSync(target, { recursive: true, force: true });
mkdirSync(`${target}game`, { recursive: true });

const text = (v: unknown) => (typeof v === 'string' ? v : '');
let drawn = 0;
const write = (path: string, picture: Parameters<typeof card>[0]) => {
	writeFileSync(target + path, encodePng(card(picture)));
	drawn++;
};

const ids = readdirSync(repo('games'), { withFileTypes: true })
	.filter((d) => d.isDirectory())
	.map((d) => d.name)
	.sort();
ids.forEach((folder, i) => {
	let source: string;
	try {
		source = readFileSync(repo(`games/${folder}/pack.toml`), 'utf8');
	} catch {
		return;
	}
	const { root } = parseToml(source);
	const id = text(root.id);
	if (!id || id === 'lobby') return;
	const name = text((root.name as Table | undefined)?.en) || id;
	write(`game/${id}.png`, {
		kicker: 'Mini-game · official server',
		title: name,
		line: text((root.summary as Table | undefined)?.en),
		foot: `rustcraft.dev/game/${id}`,
		colour: rgb(colourOf(id, i))
	});
});

write('changelog.png', {
	kicker: 'rustcraft',
	title: 'Release notes',
	line: 'What each version adds, changes and fixes, and the nightly.',
	foot: 'rustcraft.dev/changelog'
});
write('codebase.png', {
	kicker: 'rustcraft',
	title: 'The codebase',
	line: 'The repository in numbers, as it is on main.',
	foot: 'rustcraft.dev/codebase'
});
write('repo.png', {
	kicker: 'rustcraft',
	title: 'The repository',
	line: 'The checks of main, the latest commits, the open issues and pull requests.',
	foot: 'rustcraft.dev/repo'
});
console.log(`${drawn} pictures of link previews drawn into ${target}`);
