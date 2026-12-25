// The addresses the admin's pages had before its rework, before its six groups (Now, Ship, Machine,
// World, People, Reports) and before Insight became Reports, and where each one is now. An old link (a bookmark,
// a mail of the hub, a page of the docs) still opens its page: each old route redirects through `movedTo`, which keeps the rest of
// the path and the query.
//
// Pure, without SvelteKit, so that a test reads it (admin/test/moved.test.ts).

/** Old prefix, new prefix: the first that matches wins, so the longer come first. */
export const MOVED: readonly (readonly [string, string])[] = [
	['/worlds', '/realms'],
	['/network', '/official'],
	['/accounts', '/players'],
	['/releases', '/ship/deploys'],
	// Ship › Forge became Ship › Releases with the releases made from the admin
	['/ship/forge', '/ship/releases'],
	['/log', '/audit'],
	// Insight became Reports, with Crashes a page of its own, and Audit went to People
	['/insight/audit', '/audit'],
	['/insight/performance/crashes', '/reports/crashes'],
	['/insight/performance', '/reports/performance'],
	['/performance/crashes', '/reports/crashes'],
	['/performance', '/reports/performance']
];

/** Where `path` (under the admin's base, with its query if any) is now, or null if it did not
 * move. `/performance/sessions/4?days=7` becomes `/reports/performance/sessions/4?days=7`. */
export function movedTo(path: string): string | null {
	const at = path.search(/[?#]/);
	const pathname = at < 0 ? path : path.slice(0, at);
	const rest = at < 0 ? '' : path.slice(at);
	for (const [from, to] of MOVED) {
		if (pathname === from || pathname.startsWith(`${from}/`))
			return to + pathname.slice(from.length) + rest;
	}
	return null;
}
