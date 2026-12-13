// The sections for those who build on the game: write mods, run a server, work on the code.
// Their pages are documents of the repository (#lib/server/docs.ts), at /<key>/ and under it;
// they are the last group of the side bar (#lib/nav.ts).

export type SectionKey = 'mods' | 'server' | 'reference' | 'contribute';

export const SECTIONS: { key: SectionKey; title: string; text: string }[] = [
	{
		key: 'mods',
		title: 'Mods and content',
		text: 'Packs, mods in WebAssembly, mini-games, and blocks added as data.'
	},
	{
		key: 'server',
		title: 'Servers',
		text: 'Run a dedicated server, or a realm on the hub.'
	},
	{
		key: 'reference',
		title: 'Reference',
		text: 'The architecture, the command line, the chat commands, the mod API, the protocol and the content format.'
	},
	{
		key: 'contribute',
		title: 'Contribute',
		text: 'Build the game, run the tests, write commits, cut a release; the decisions taken.'
	}
];

/** A document of a section, as its side bar sees it. */
export type DocLink = { title: string; href: string };

/** A group of documents in the side bar of a section. */
export type NavGroup = { title: string; links: DocLink[] };
