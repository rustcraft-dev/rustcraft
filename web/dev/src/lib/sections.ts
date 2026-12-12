// The sections of the site, in the order of the home page and of the header's menu.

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

/** The page of the live numbers of the codebase. */
export const CODE = {
	title: 'Code',
	text: 'The codebase as it is on main: lines, languages, folders and commits.'
};

/** A document of the site, as the navigation and the search see it. */
export type DocLink = { title: string; href: string };

/** A group of documents in the side bar of a section. */
export type NavGroup = { title: string; links: DocLink[] };
