// The page of a section: its documents, with the first words of each.
import { DOCS } from '#lib/server/docs.ts';
import { SECTIONS } from '#lib/sections.ts';
import type { EntryGenerator } from './$types';

export const entries: EntryGenerator = () => SECTIONS.map((s) => ({ section: s.key }));

export function load({ params }) {
	return {
		docs: DOCS.filter((d) => d.section === params.section).map((d) => ({
			group: d.group,
			title: d.title,
			href: d.href,
			description: d.description
		}))
	};
}
