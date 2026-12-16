// The rows of Ship › Releases, the address of a version's page, and the notes of a release read
// as blocks. Pure, without SvelteKit, so that a test reads it (admin/test/forge.test.ts).
import type { ForgeRelease } from './api/forge.ts';

/** A release's row: a nightly promoted before the releases of the admin is in both channels
 * under one version. */
export function releaseKey(release: Pick<ForgeRelease, 'channel' | 'version'>): string {
	return `${release.channel}:${release.version}`;
}

/** The release of a version's page: the one of `channel` when asked, else the stable one, else
 * the first. */
export function pickRelease(
	releases: readonly ForgeRelease[],
	version: string,
	channel: string | null
): ForgeRelease | null {
	const of = releases.filter((release) => release.version === version);
	return (
		of.find((release) => release.channel === channel) ?? of.find((release) => release.channel === 'stable') ?? of[0] ?? null
	);
}

/** The release before `release` in its channel, by date: what it is compared with. */
export function releaseBefore(releases: readonly ForgeRelease[], release: ForgeRelease): ForgeRelease | null {
	return (
		releases
			.filter(
				(other) =>
					other.channel === release.channel &&
					other.state !== 'withdrawn' &&
					other.published_at < release.published_at
			)
			.sort((a, b) => b.published_at - a.published_at)[0] ?? null
	);
}

export type NoteBlock = { kind: 'heading'; text: string } | { kind: 'list'; items: string[] } | { kind: 'text'; text: string };

/** The Markdown of a release's notes as blocks to draw (headings, lists, paragraphs), never as
 * HTML: the page writes them as text. Emphasis and code marks are dropped. */
export function noteBlocks(markdown: string): NoteBlock[] {
	const plain = (text: string) => text.replace(/\*\*|__|`/g, '').trim();
	const blocks: NoteBlock[] = [];
	let paragraph: string[] = [];
	const flush = () => {
		if (paragraph.length) blocks.push({ kind: 'text', text: plain(paragraph.join(' ')) });
		paragraph = [];
	};
	for (const raw of markdown.split('\n')) {
		const line = raw.trimEnd();
		const heading = /^#{1,6}\s+(.*)$/.exec(line);
		const item = /^\s*[-*]\s+(.*)$/.exec(line);
		if (heading) {
			flush();
			blocks.push({ kind: 'heading', text: plain(heading[1]) });
		} else if (item) {
			flush();
			const last = blocks.at(-1);
			if (last?.kind === 'list') last.items.push(plain(item[1]));
			else blocks.push({ kind: 'list', items: [plain(item[1])] });
		} else if (line.trim() === '') {
			flush();
		} else {
			const last = blocks.at(-1);
			// the next line of a list item
			if (paragraph.length === 0 && last?.kind === 'list' && /^\s+/.test(raw)) {
				last.items[last.items.length - 1] += ` ${plain(line)}`;
			} else {
				paragraph.push(line.trim());
			}
		}
	}
	flush();
	return blocks;
}
