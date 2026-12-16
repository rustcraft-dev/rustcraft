// A link the hub gives (`needs_you`, the attention of the Overview): a page of this admin by its
// path (`/ship/releases`, or an old one that moved), or a page elsewhere (`https://…`).
import { resolve } from '$app/paths';
import { movedTo } from './moved.ts';

export function isExternal(href: string): boolean {
	return /^https?:\/\//.test(href);
}

/** The address to open for `href`. */
export function adminHref(href: string): string {
	if (isExternal(href) || !href.startsWith('/')) return href;
	const base = resolve('/');
	const root = base.endsWith('/') ? base.slice(0, -1) : base;
	return root + (movedTo(href) ?? href);
}
