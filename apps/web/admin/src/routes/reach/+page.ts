// Reach: the period of the daily chart, from `?days=` (30 by default, or 90).
import type { ReachRange } from '#lib/api/reach.ts';
import type { PageLoad } from './$types';

export const load: PageLoad = ({ url }) => ({
	days: (url.searchParams.get('days') === '90' ? 90 : 30) as ReachRange
});
