// The side bar of a section: its documents, by group.
import { error } from '@sveltejs/kit';
import { navOf } from '#lib/server/docs.ts';
import { SECTIONS } from '#lib/sections.ts';

export function load({ params }) {
	const section = SECTIONS.find((s) => s.key === params.section);
	if (!section) error(404, 'No section has this name');
	return { section, nav: navOf(section.key) };
}
