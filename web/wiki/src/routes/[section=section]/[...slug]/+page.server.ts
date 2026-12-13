// A document of a section (#lib/server/docs.ts). A page of the player guide listed in a section
// is shown at /guides/<page>: its address under the section leads there.
import { error, redirect } from '@sveltejs/kit';
import { DOCS } from '#lib/server/docs.ts';
import { inWiki } from '#lib/paths.ts';
import type { EntryGenerator } from './$types';

/** The part of an address under its section: `/mods/first-mod/` is `first-mod`. */
const slugIn = (href: string) => href.split('/').slice(2, -1).join('/');

export const entries: EntryGenerator = () =>
	DOCS.map((d) => ({ section: d.section, slug: slugIn(d.alias ?? d.href) }));

export function load({ params }) {
	// With trailingSlash 'always', the rest of the path keeps its last slash
	const here = `/${params.section}/${params.slug.replace(/^\/+|\/+$/g, '')}/`;
	const doc = DOCS.find((d) => (d.alias ?? d.href) === here);
	if (!doc) error(404, 'No document has this name');
	if (doc.alias) redirect(308, inWiki(doc.href));
	return { doc };
}
