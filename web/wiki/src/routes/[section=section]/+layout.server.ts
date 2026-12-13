// A section: the side bar of the wiki shows its documents, by group, under its entry.
import { navOf } from '#lib/server/docs.ts';
import { SECTIONS } from '#lib/sections.ts';

export function load({ params }) {
	const section = SECTIONS.find((s) => s.key === params.section)!;
	return { section, nav: navOf(section.key) };
}
