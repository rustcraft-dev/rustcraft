// An old address of the admin (src/lib/moved.ts): it redirects to where its page is now.
import { redirectMoved } from '#lib/redirect.ts';
import type { PageLoad } from './$types';

export const load: PageLoad = ({ url }) => redirectMoved(url);
