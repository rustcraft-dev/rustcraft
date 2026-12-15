// The load function of an old route (see moved.ts): a permanent redirect to where its page is now.
import { redirect } from '@sveltejs/kit';
import { resolve } from '$app/paths';
import { movedTo } from './moved.ts';

export function redirectMoved(url: URL): never {
	const base = resolve('/');
	const root = base.endsWith('/') ? base.slice(0, -1) : base;
	const inside = url.pathname.startsWith(root) ? url.pathname.slice(root.length) : url.pathname;
	const to = movedTo(inside + url.search);
	redirect(308, root + (to ?? '/'));
}
