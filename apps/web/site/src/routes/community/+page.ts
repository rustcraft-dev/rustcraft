// The page of the community is gone (2026-12-15): the Discord and GitHub are in the header and
// the press kit in the footer. Its address leads home, prerendered as a redirect.
import { redirect } from '@sveltejs/kit';

export const prerender = true;
export const trailingSlash = 'always';

export function load() {
	redirect(308, '/');
}
