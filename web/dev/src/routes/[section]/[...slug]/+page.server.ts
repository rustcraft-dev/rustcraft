// A document of a section (#lib/server/docs.ts).
import { error } from '@sveltejs/kit';
import { DOCS } from '#lib/server/docs.ts';
import type { EntryGenerator } from './$types';

export const entries: EntryGenerator = () =>
	DOCS.map((d) => ({ section: d.section, slug: d.href.split('/').slice(2, -1).join('/') }));

export function load({ params }) {
	// With trailingSlash 'always', the rest of the path keeps its last slash
	const slug = params.slug.replace(/^\/+|\/+$/g, '');
	const doc = DOCS.find((d) => d.href === `/${params.section}/${slug}/`);
	if (!doc) error(404, 'No document has this name');
	return { doc };
}
