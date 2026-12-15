// The page of the codebase moved to /codebase/ (2026-12-15); its old address leads there,
// prerendered as a redirect.
import { redirect } from '@sveltejs/kit';

export const prerender = true;
export const trailingSlash = 'always';

export function load() {
	redirect(308, '/codebase/');
}
