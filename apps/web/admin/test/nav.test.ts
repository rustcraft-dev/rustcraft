// What a moderator is shown of the navigation (src/lib/nav.ts).
import { expect, mock, test } from 'bun:test';

mock.module('$app/paths', () => ({ resolve: (path: string) => `/admin${path}` }));
const { NAV, adminOnlyRoute, navFor } = await import('../src/lib/nav.ts');

const pages = (groups: typeof NAV) => groups.flatMap((group) => group.pages);

test('a moderator sees no page of Ship or Machine, nor any page for admins only', () => {
	const shown = navFor(false);
	expect(shown.some((group) => group.adminOnly)).toBe(false);
	expect(pages(shown).some((page) => page.adminOnly)).toBe(false);
	for (const group of NAV.filter((group) => group.adminOnly))
		expect(shown.some((shownGroup) => shownGroup.label === group.label)).toBe(false);
});

test('the address of a page for admins only is refused to a moderator, and only those', () => {
	for (const page of pages(NAV)) {
		const route = page.href.replace(/^\/admin/, '') || '/';
		expect(adminOnlyRoute(route)).toBe(!!page.adminOnly);
	}
	expect(adminOnlyRoute(null)).toBe(false);
});

test('an admin sees every page', () => {
	expect(pages(navFor(true)).length).toBe(pages(NAV).length);
});

test('the pages of a group for admins only are all for admins only', () => {
	for (const group of NAV.filter((group) => group.adminOnly))
		for (const page of group.pages) expect(page.adminOnly).toBe(true);
});

test('each route is the page of one row of the navigation at most', () => {
	const routes = pages(NAV).map((page) => page.href.replace(/^\/admin/, '') || '/');
	for (const route of routes) expect(pages(NAV).filter((page) => page.match(route)).length).toBe(1);
});

test('every old address leads to a page of the navigation', async () => {
	const { MOVED, movedTo } = await import('../src/lib/moved.ts');
	for (const [from] of MOVED) {
		const to = movedTo(from)!;
		expect(pages(NAV).some((page) => page.match(to))).toBe(true);
	}
});

test('a page that left Insight is still found by the old name of its group', async () => {
	const { MOVED, movedTo } = await import('../src/lib/moved.ts');
	for (const [from] of MOVED.filter(([from]) => from.startsWith('/insight/'))) {
		const page = pages(NAV).find((page) => page.match(movedTo(from)!))!;
		expect(page.keywords).toContain('insight');
	}
});
