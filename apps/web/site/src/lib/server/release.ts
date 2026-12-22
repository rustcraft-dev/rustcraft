import { DEFAULT_LANG, tagOf, type Lang } from '@rustcraft/ui/i18n/langs.ts';
// The versions of the game, read from their release notes (`docs/releases/<version>.md`, written
// by `cargo xtask release`) when the site is built. The notes of a version are on main before its
// files are built: which one is out is what the Forge's stable channel says (`stableRelease`).

const files = import.meta.glob('../../../../../../docs/releases/*.md', {
	query: '?raw',
	import: 'default',
	eager: true
}) as Record<string, string>;

export interface Release {
	version: string;
	/** `YYYY-MM-DD`, or '' when the notes do not say. */
	date: string;
	/** The first paragraph of the notes, after the line of the date. */
	summary: string;
}

const parts = (version: string) => version.split('.').map((n) => Number.parseInt(n, 10) || 0);

function newer(a: string, b: string): number {
	const [x, y] = [parts(a), parts(b)];
	for (let i = 0; i < Math.max(x.length, y.length); i++) {
		const d = (x[i] ?? 0) - (y[i] ?? 0);
		if (d) return d;
	}
	return 0;
}

function parse(version: string, text: string): Release {
	const paragraphs = text
		.split(/\n\s*\n/)
		.map((p) => p.trim())
		.filter((p) => p && !p.startsWith('#'));
	const dated = paragraphs.findIndex((p) => /^Released on \d{4}-\d{2}-\d{2}/.test(p));
	const date = dated >= 0 ? (paragraphs[dated].match(/\d{4}-\d{2}-\d{2}/)?.[0] ?? '') : '';
	const summary = (paragraphs[dated + 1] ?? '').replace(/\s+/g, ' ').replace(/\*\*|`/g, '');
	return { version, date, summary };
}

const versions = Object.entries(files)
	.map(([path, text]) => ({ version: path.split('/').pop()!.replace(/\.md$/, ''), text }))
	.filter(({ version }) => /^\d+(\.\d+)+$/.test(version))
	.sort((a, b) => newer(b.version, a.version));

/**
 * The version out, with its notes: the one the Forge's stable channel offers (`0.30.0`, whose page
 * is `0.30.md`), or the newest page when the Forge could not be read (null).
 */
export function stableRelease(onForge: string | null): Release | null {
	if (!onForge) return versions[0] ? parse(versions[0].version, versions[0].text) : null;
	const page = versions.find(({ version }) => newer(version, onForge) === 0);
	return page ? parse(page.version, page.text) : { version: onForge.replace(/^(\d+\.\d+)\.0$/, '$1'), date: '', summary: '' };
}

/** Whether `version` is out, when `stable` is: false for one whose files are still being built. */
export const isOut = (version: string, stable: Release | null) => !stable || newer(version, stable.version) <= 0;

/** `12 December 2026`, or the same date in `lang`. */
export function longDate(date: string, lang: Lang = DEFAULT_LANG): string {
	if (!date) return '';
	return new Date(`${date}T12:00:00Z`).toLocaleDateString(lang === DEFAULT_LANG ? 'en-GB' : tagOf(lang), {
		day: 'numeric',
		month: 'long',
		year: 'numeric',
		timeZone: 'UTC'
	});
}
