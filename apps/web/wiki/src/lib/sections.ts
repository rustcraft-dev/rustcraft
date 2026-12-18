// The sections for those who build on the game: write mods, run a server, work on the code.
// Their pages are documents of the repository (#lib/server/docs.ts), at /<key>/ and under it;
// they are the last group of the side bar (#lib/nav.ts). Their title and their line are keys of
// the dictionaries (@rustcraft/ui/i18n); their documents are in English, as the repository is.

import type { Key } from '@rustcraft/ui/i18n/index.ts';

export type SectionKey = 'mods' | 'server' | 'reference' | 'contribute';

export const SECTIONS: { key: SectionKey; title: Key; text: Key }[] = [
	{
		key: 'mods',
		title: 'wiki.section.mods',
		text: 'wiki.section.mods_text'
	},
	{
		key: 'server',
		title: 'wiki.section.server',
		text: 'wiki.section.server_text'
	},
	{
		key: 'reference',
		title: 'wiki.section.reference',
		text: 'wiki.section.reference_text'
	},
	{
		key: 'contribute',
		title: 'wiki.section.contribute',
		text: 'wiki.section.contribute_text'
	}
];

/** A document of a section, as its side bar sees it. */
export type DocLink = { title: string; href: string };

/** A group of documents in the side bar of a section. */
export type NavGroup = { title: string; links: DocLink[] };
