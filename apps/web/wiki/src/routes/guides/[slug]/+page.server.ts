// A guide: one written in the Codex's markup (`assets/codex/guides`), which the game shows too, or
// a page of the player guide, `docs/play/<file>.md` of the repository (`#lib/server/docs.ts`).
import { error, redirect } from '@sveltejs/kit';
import { game, recipesFor, withRefs } from '#lib/server/game.ts';
import { MOVED_PAGES, PLAY } from '#lib/server/docs.ts';
import { inWiki } from '#lib/paths.ts';
import { langOfPath } from '@rustcraft/ui/i18n/index.ts';

type Recipe = ReturnType<typeof recipesFor>[number];
import { linkOf } from '#lib/server/nav.ts';
import { plain, type Block } from '#lib/markup.ts';
import type { EntryGenerator } from './$types';

// Two guides of one name would hide one of them: the build stops on it (RENAMED in docs.ts).
const clash = PLAY.find((p) => game.guides.some((g) => g.slug === p.slug));
if (clash) throw new Error(`docs/play and assets/codex/guides both have a guide "${clash.slug}"`);

export const entries: EntryGenerator = () => [
	...game.guides.map((g) => ({ slug: g.slug })),
	...PLAY.map((p) => ({ slug: p.slug })),
	// The old addresses of the pages moved into a guide, which lead there
	...MOVED_PAGES.map((m) => ({ slug: m.slug }))
];

export function load({ params, url }) {
	const moved = MOVED_PAGES.find((m) => m.slug === params.slug);
	if (moved) redirect(308, inWiki(moved.to));
	const guide = game.guides.find((g) => g.slug === params.slug);
	if (!guide) {
		const doc = PLAY.find((p) => p.slug === params.slug);
		if (!doc) error(404, 'No guide has this name');
		return { kind: 'doc' as const, ...doc };
	}
	// The guide in the language of the page, in English when the Codex has it in no other
	const lang = langOfPath('wiki', url.pathname, '/wiki');
	const own = (guide as unknown as Record<string, Block[] | null | undefined>)[lang];
	const [head, ...blocks] = (own ?? guide.en) as Block[];
	const title = head?.type === 'heading' ? plain(head.text) : params.slug;
	const link = linkOf(`/guides/${params.slug}`);
	// The recipes in a row are shown side by side: the first recipe of each item
	const shown: (Block | { type: 'recipes'; recipes: Recipe[] })[] = [];
	for (const b of blocks) {
		if (b.type !== 'recipe') {
			shown.push(b);
			continue;
		}
		const recipe = recipesFor(b.item)[0];
		if (!recipe) continue;
		const last = shown.at(-1);
		if (last?.type === 'recipes') last.recipes.push(recipe);
		else shown.push({ type: 'recipes', recipes: [recipe] });
	}
	return withRefs({
		kind: 'codex' as const,
		title,
		description: link?.blurb ?? opening(blocks) ?? title,
		icon: link?.icon ?? null,
		blocks: shown
	});
}

/** The first paragraph of a guide, cut at a word past 160 characters, for its description. */
function opening(blocks: Block[]): string | null {
	const first = blocks.find((b) => b.type === 'paragraph');
	if (!first || first.type !== 'paragraph') return null;
	const text = plain(first.text).replace(/\s+/g, ' ').trim();
	return text.length > 160 ? `${text.slice(0, text.lastIndexOf(' ', 157))}…` : text || null;
}
