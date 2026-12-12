import { readPosts } from '#lib/server/devlog.ts';
import { readReleases } from '#lib/server/releases.ts';
import type { PageServerLoad } from './$types';

export const trailingSlash = 'always';

/** An entry of the news: a released version (its notes in /changelog/) or a post of the devlog. */
export type Entry = {
	kind: 'release' | 'post';
	/** `2026-12-12` */
	date: string;
	title: string;
	/** Plain text for a post, HTML (the release's own summary) for a version. */
	summary: string;
	href: string;
	/** For a version: how many changes its notes list. */
	count: number;
	draft: boolean;
};

export const load: PageServerLoad = () => {
	const releases: Entry[] = readReleases()
		.filter((release) => release.date)
		.map((release) => ({
			kind: 'release',
			date: release.date,
			title: `Rustcraft ${release.version}`,
			// The whole entry is a link: the links of the summary would nest in it.
			summary: release.summary.replace(/<\/?a\b[^>]*>/g, ''),
			href: `/changelog/#${release.version}`,
			count: release.count,
			draft: false
		}));
	const posts: Entry[] = readPosts().map((post) => ({
		kind: 'post',
		date: post.date,
		title: post.title,
		summary: post.summary,
		href: `/devlog/${post.slug}/`,
		count: 0,
		draft: post.draft
	}));
	// The newest first; on the same day, the post that tells of a version before its notes.
	const entries = [...releases, ...posts].sort(
		(a, b) => b.date.localeCompare(a.date) || (a.kind === b.kind ? 0 : a.kind === 'post' ? -1 : 1)
	);
	return { entries };
};
