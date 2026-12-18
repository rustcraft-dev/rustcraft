// The pages of the admin, as the sidebar and the palette list them, in their six groups: Now,
// Ship (from a commit on main to what players run), Machine (the VPS), World, People, Reports
// (what the games send: performance, crashes, Claude reports, and who sends them).
// A new page is added here: one entry, in its group. A moderator sees only the pages without
// `adminOnly` (the hub refuses them the rest with 403; see the table of Staff and rights).
// The pages that moved when the groups came in redirect from their old addresses (moved.ts).

import { resolve } from '$app/paths';
import type { Mode } from './ui/modes.ts';

/** The numbers the sidebar can show next to a page (see `badge` in Sidebar.svelte). */
export type NavBadge =
	| 'official'
	| 'realms'
	| 'invites'
	| 'moderation'
	| 'pipeline'
	| 'deploys'
	| 'services'
	| 'performance';

export interface NavPage {
	id: string;
	label: string;
	href: string;
	/** The color of its dot. */
	mode: Mode;
	/** Whether the route shown (`page.route.id`) is this page. */
	match: (routeId: string) => boolean;
	/** More words the palette matches. */
	keywords: string[];
	/** Hidden from a moderator. */
	adminOnly?: boolean;
	badge?: NavBadge;
}

export interface NavGroup {
	label: string;
	/** Every page of the group is an admin's: a moderator does not see the group. */
	adminOnly?: boolean;
	pages: NavPage[];
}

const exactly = (id: string) => (routeId: string) => routeId === id;
const under = (id: string) => (routeId: string) =>
	routeId === id || routeId.startsWith(`${id}/`);

export const NAV: NavGroup[] = [
	{
		label: 'Now',
		pages: [
			{
				id: 'overview',
				label: 'Overview',
				href: resolve('/'),
				mode: 'plain',
				match: exactly('/'),
				keywords: ['home', 'pulse', 'map', 'attention', 'today']
			}
		]
	},
	{
		label: 'Ship',
		adminOnly: true,
		pages: [
			{
				id: 'pipeline',
				label: 'Pipeline',
				href: resolve('/ship'),
				mode: 'ship',
				match: exactly('/ship'),
				keywords: ['main', 'check', 'ci', 'nightly', 'commits', 'chain', 'needs you'],
				adminOnly: true,
				badge: 'pipeline'
			},
			{
				id: 'releases',
				label: 'Releases',
				href: resolve('/ship/releases'),
				mode: 'ship',
				// a version's page too
				match: under('/ship/releases'),
				keywords: ['forge', 'channels', 'stable', 'nightly', 'release', 'version', 'withdraw', 'restore', 'launcher', 'dl'],
				adminOnly: true
			},
			{
				id: 'deploys',
				label: 'Deploys',
				href: resolve('/ship/deploys'),
				mode: 'ship',
				match: exactly('/ship/deploys'),
				keywords: ['releases', 'deploy', 'update', 'roll back', 'versions', 'hub'],
				adminOnly: true,
				badge: 'deploys'
			}
		]
	},
	{
		label: 'Machine',
		adminOnly: true,
		pages: [
			{
				id: 'services',
				label: 'Services',
				href: resolve('/machine'),
				mode: 'machine',
				match: exactly('/machine'),
				keywords: ['vps', 'timers', 'autoupdate', 'backups', 'sites', 'memory', 'disk'],
				adminOnly: true,
				badge: 'services'
			},
			{
				id: 'containers',
				label: 'Containers',
				href: resolve('/machine/containers'),
				mode: 'machine',
				match: exactly('/machine/containers'),
				keywords: ['docker', 'restart', 'hub', 'database', 'realm agent'],
				adminOnly: true
			},
			{
				id: 'logs',
				label: 'Logs',
				href: resolve('/machine/logs'),
				mode: 'machine',
				match: exactly('/machine/logs'),
				keywords: ['journal', 'container', 'errors'],
				adminOnly: true
			}
		]
	},
	{
		label: 'World',
		pages: [
			{
				id: 'official',
				label: 'Official server',
				href: resolve('/official'),
				mode: 'official',
				match: exactly('/official'),
				keywords: ['network', 'lobby', 'games', 'events', 'config'],
				badge: 'official'
			},
			{
				id: 'realms',
				label: 'Realms',
				href: resolve('/realms'),
				mode: 'realms',
				match: exactly('/realms'),
				keywords: ['worlds', 'hosted'],
				adminOnly: true,
				badge: 'realms'
			},
			{
				id: 'habitants',
				label: 'Habitants',
				href: resolve('/habitants'),
				mode: 'official',
				match: exactly('/habitants'),
				keywords: ['bots', 'ai', 'personas', 'population']
			},
			{
				id: 'invites',
				label: 'Friend invites',
				href: resolve('/invites'),
				mode: 'invites',
				match: exactly('/invites'),
				keywords: ['relay', 'hosting', 'friends'],
				adminOnly: true,
				badge: 'invites'
			}
		]
	},
	{
		label: 'People',
		pages: [
			{
				id: 'players',
				label: 'Players',
				href: resolve('/players'),
				mode: 'plain',
				match: under('/players'),
				keywords: ['accounts', 'users', 'roles', 'file']
			},
			{
				id: 'reach',
				label: 'Reach',
				href: resolve('/reach'),
				mode: 'reach',
				match: exactly('/reach'),
				keywords: ['acquisition', 'visitors', 'downloads', 'stars', 'discord', 'retention', 'funnel'],
				adminOnly: true
			},
			{
				id: 'moderation',
				label: 'Moderation',
				href: resolve('/moderation'),
				mode: 'plain',
				match: exactly('/moderation'),
				keywords: ['reports', 'mutes', 'warnings', 'sanctions', 'inbox'],
				badge: 'moderation'
			},
			{
				id: 'staff',
				label: 'Staff and rights',
				href: resolve('/staff'),
				mode: 'plain',
				match: exactly('/staff'),
				keywords: ['admins', 'moderators', 'hosts', 'roles', 'rights'],
				adminOnly: true
			},
			{
				id: 'audit',
				label: 'Audit',
				href: resolve('/audit'),
				mode: 'plain',
				match: exactly('/audit'),
				// a moderator reads their own actions (the hub gives them only those)
				keywords: ['insight', 'log', 'history', 'actions']
			}
		]
	},
	{
		label: 'Reports',
		adminOnly: true,
		pages: [
			{
				id: 'performance',
				label: 'Performance',
				href: resolve('/reports/performance'),
				mode: 'perf',
				match: under('/reports/performance'),
				keywords: ['insight', 'telemetry', 'fps', 'hitches', 'lag', 'gpu', 'ticks', 'frames', 'sessions'],
				adminOnly: true,
				badge: 'performance'
			},
			{
				id: 'crashes',
				label: 'Crashes',
				href: resolve('/reports/crashes'),
				mode: 'perf',
				match: exactly('/reports/crashes'),
				keywords: ['insight', 'performance', 'crash', 'panic', 'stack'],
				adminOnly: true
			},
			{
				id: 'claude',
				label: 'Claude',
				href: resolve('/reports/claude'),
				mode: 'claude',
				// a request's page too
				match: under('/reports/claude'),
				keywords: ['insight', 'agent', 'ai', '/claude', 'requests', 'tools', 'incidents', 'black box'],
				adminOnly: true
			},
			{
				id: 'senders',
				label: 'Senders',
				href: resolve('/reports/senders'),
				mode: 'plain',
				match: exactly('/reports/senders'),
				keywords: ['insight', 'consent', 'telemetry', 'who sends', 'privacy'],
				adminOnly: true
			}
		]
	}
];

/** The groups as `admin` sees them: a moderator's have fewer pages, and no Ship or Machine. */
export function navFor(admin: boolean): NavGroup[] {
	return NAV.filter((group) => admin || !group.adminOnly)
		.map((group) => ({
			...group,
			pages: group.pages.filter((page) => admin || !page.adminOnly)
		}))
		.filter((group) => group.pages.length > 0);
}

/** Whether the route (`page.route.id`) is a page for admins only: a moderator who types its
 * address is told so, rather than shown its buttons, which the hub would refuse with 403. */
export function adminOnlyRoute(routeId: string | null): boolean {
	return routeId !== null && NAV.some((group) => group.pages.some((page) => page.adminOnly && page.match(routeId)));
}
