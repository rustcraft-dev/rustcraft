// The index the search box reads: every document, and each of its sections.
import { json } from '@sveltejs/kit';
import { DOCS } from '#lib/server/docs.ts';
import { CODE, SECTIONS } from '#lib/sections.ts';

export const prerender = true;

export function GET() {
	const section = (key: string) => SECTIONS.find((s) => s.key === key)!.title;
	return json([
		...SECTIONS.map((s) => ({ t: s.title, h: `/${s.key}/`, k: 'Section' })),
		{ t: CODE.title, h: '/code/', k: 'Section' },
		...DOCS.map((d) => ({ t: d.title, h: d.href, k: section(d.section) })),
		...DOCS.flatMap((d) =>
			d.headings.map((h) => ({ t: h.text, h: `${d.href}#${h.id}`, k: d.title, sub: true }))
		)
	]);
}
