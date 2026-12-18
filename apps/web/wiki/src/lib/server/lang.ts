// The texts of the game in each language, read from `assets/lang/<code>.ron` when the wiki is
// built: what the export of the game (`#lib/data/game.json`) gives in English only, such as the
// names of the biomes and of the enchantments, or the Codex's lines of the creatures and the
// biomes, the wiki takes from there in the language of a page. Read with node:fs rather than a
// glob of Vite, so that the scripts of the build (scripts/og.ts, under bun) can import it.
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { DEFAULT_LANG, langOfPath, type Lang } from '@rustcraft/ui/i18n/index.ts';
import type { Block, Line, Span, Target } from '#lib/markup.ts';

/** The language of a page of the wiki, from its address. */
export const langOf = (url: URL): Lang => langOfPath('wiki', url.pathname, '/wiki');

// From the wiki's folder (where vite and the scripts run), as #lib/server/game.ts reads the portraits
const FOLDER = join(process.cwd(), '../../../assets/lang');

/** `"key": "text",` of a file of the game, its escapes undone. */
function read(file: string): Map<string, string> {
	const texts = new Map<string, string>();
	for (const [, key, text] of readFileSync(join(FOLDER, file), 'utf8').matchAll(
		/^\s*"([^"]+)"\s*:\s*"((?:[^"\\]|\\.)*)"\s*,?\s*$/gm
	))
		texts.set(key, text.replace(/\\(.)/g, (_, c: string) => (c === 'n' ? '\n' : c === 't' ? '\t' : c)));
	return texts;
}

const files = new Map(
	readdirSync(FOLDER)
		.filter((file) => file.endsWith('.ron'))
		.map((file) => [file.slice(0, -'.ron'.length), read(file)] as const)
);

/**
 * The game's own text of `key` in `lang`, when `lang` is not English and its file has one: the
 * English text stays the one the export gives, so that the English pages show what they did.
 */
export function own(lang: Lang, key: string): string | null {
	if (lang === DEFAULT_LANG) return null;
	return files.get(lang)?.get(key) || null;
}

/** The target of a link of the Codex's markup (`Target::parse` of crates/codex/src/markup.rs). */
function target(text: string): Target | null {
	const at = text.indexOf(':');
	if (at < 0) return text ? { kind: 'item', id: text } : null;
	const kind = text.slice(0, at);
	const id = text.slice(at + 1);
	if (!id) return null;
	return kind === 'mob' || kind === 'effect' || kind === 'biome' || kind === 'guide' || kind === 'page'
		? { kind, id }
		: null;
}

/**
 * A line of the Codex's markup (`markup::inline` of crates/codex/src/markup.rs): `[[target|words]]`,
 * `**strong**` and `*emphasis*`. A text it cannot read is null, and the page keeps the English.
 */
export function inline(text: string): Line | null {
	const spans: Span[] = [];
	let em = false;
	let strong = false;
	let word = '';
	const flush = () => {
		if (word) spans.push({ text: word, ...(em ? { em } : {}), ...(strong ? { strong } : {}) });
		word = '';
	};
	let rest = text;
	while (rest) {
		if (rest.startsWith('[[')) {
			const end = rest.indexOf(']]');
			if (end < 0) return null;
			const inside = rest.slice(2, end);
			const bar = inside.indexOf('|');
			const link = target((bar < 0 ? inside : inside.slice(0, bar)).trim());
			if (!link) return null;
			flush();
			spans.push({
				...(bar < 0 ? {} : { text: inside.slice(bar + 1).trim() }),
				...(em ? { em } : {}),
				...(strong ? { strong } : {}),
				link
			});
			rest = rest.slice(end + 2);
		} else if (rest.startsWith('**')) {
			flush();
			strong = !strong;
			rest = rest.slice(2);
		} else if (rest.startsWith('*')) {
			flush();
			em = !em;
			rest = rest.slice(1);
		} else {
			const ch = String.fromCodePoint(rest.codePointAt(0)!);
			word += ch;
			rest = rest.slice(ch.length);
		}
	}
	if (em || strong) return null;
	flush();
	return spans;
}

/** The game's line of `key` in `lang`, in markup, or `english` when it has none of its own. */
export const ownLine = (lang: Lang, key: string, english: Line | null): Line | null => {
	const text = own(lang, key);
	return (text ? inline(text) : null) ?? english;
};

/**
 * The game's note of `key` in `lang` as blocks of the Codex's markup: one paragraph, as the notes
 * of the items are written; `english` for a note of more than one line or one the wiki cannot read.
 */
export function ownNote(lang: Lang, key: string, english: Block[] | null): Block[] | null {
	const text = own(lang, key);
	if (!text || text.includes('\n') || /^(#|-|\||\{\{|\d+\.)/.test(text.trim())) return english;
	const line = inline(text.trim());
	return line ? [{ type: 'paragraph', text: line }] : english;
}
