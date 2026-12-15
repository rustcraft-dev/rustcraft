// `/machine?logs=<container>`, the old link to the logs of a container: Logs has its own page.
import { redirect } from '@sveltejs/kit';
import { resolve } from '$app/paths';
import type { PageLoad } from './$types';

export const load: PageLoad = ({ url }) => {
	const logs = url.searchParams.get('logs');
	if (logs !== null) redirect(308, `${resolve('/machine/logs')}?logs=${encodeURIComponent(logs)}`);
};
