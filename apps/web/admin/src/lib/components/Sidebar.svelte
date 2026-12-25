<!-- The sidebar: the brand, the search (Ctrl K), the pages in their six groups with their dots
     and badges, and at the foot whether the page is live, the hub's build and who is signed in.
     The pages are in src/lib/nav.ts; the badges' numbers are read here, from what the API
     already gives (the pulse, the inbox of reports, the presence, the invites, what Ship needs,
     the timers), and stay empty when unknown. -->
<script lang="ts">
	import { onMount } from 'svelte';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { api, request, type Pulse } from '#lib/api/index.ts';
	import { perfApi } from '#lib/api/perf.ts';
	import { short } from '#lib/api/releases.ts';
	import { servicesApi } from '#lib/api/services.ts';
	import { shipApi } from '#lib/api/ship.ts';
	import { live, onTopics } from '#lib/live.svelte.ts';
	import { navFor, type NavBadge } from '#lib/nav.ts';
	import { isAdmin, session } from '#lib/session.svelte.ts';
	import { Button, ModeDot } from '#lib/ui/index.ts';
	import { invitesApi } from '#lib/api/invites.ts';
	import Palette from './Palette.svelte';
	import { skinOf } from '@rustcraft/ui/face.ts';

	/** The skins' pictures, the account site's copies, built in: the policy allows no other host. */
	const SKIN_PICTURES = import.meta.glob<string>('../../../../account/static/skins/*.png', {
		eager: true,
		query: '?url',
		import: 'default'
	});
	function skinPicture(chosen: string | null | undefined): string | undefined {
		return SKIN_PICTURES[`../../../../account/static/skins/${skinOf(chosen)}.png`];
	}

	let { onlogout }: { onlogout: () => void } = $props();

	/** The site, and the account page the signed-in person's row leads to. */
	const SITE = 'https://rustcraft.dev/';
	const ACCOUNT = `${SITE}account/`;

	const groups = $derived(navFor(isAdmin()));

	let pulse = $state<Pulse | null>(null);
	let openReports = $state<number | null>(null);
	let realmPlayers = $state<number | null>(null);
	let invitePlayers = $state<number | null>(null);
	/** Whether the build the hub runs is marked worse by the telemetry: an admin's only. */
	let perfWorse = $state(false);
	let shipNeeds = $state<number | null>(null);
	let failedTimers = $state<number | null>(null);

	async function loadPulse() {
		try {
			pulse = await api.pulse();
		} catch {
			// The badges stay as they were: the page shown says what failed.
		}
	}
	async function loadReports() {
		try {
			const inbox = await api.inbox();
			openReports = inbox.cases.reduce((sum, item) => sum + item.reports.length, 0);
		} catch {
			openReports = null;
		}
	}
	async function loadRealms() {
		if (!isAdmin()) return;
		try {
			// the presence counts them as the realms' servers do, without measuring the disk
			const presence = await request<{ totals: { realm: number } }>('GET', '/presence');
			realmPlayers = presence.totals.realm;
		} catch {
			realmPlayers = null;
		}
	}

	/** The hosts and the friends that came, through the relay: an admin's only. */
	async function loadInvites() {
		if (!isAdmin()) return;
		try {
			const { tiles } = await invitesApi.invites();
			invitePlayers = tiles.open + tiles.friends;
		} catch {
			invitePlayers = null;
		}
	}

	/** The health of the build, read with the pulse: the telemetry tells no topic of its own. */
	async function loadPerf() {
		if (!isAdmin()) return;
		try {
			const health = await perfApi.health();
			perfWorse = health.build?.running === true && health.build.state === 'worse';
		} catch {
			perfWorse = false;
		}
	}

	/** What the pipeline needs of an admin. */
	async function loadShip() {
		if (!isAdmin()) return;
		try {
			shipNeeds = (await shipApi.ship()).needs_you.length;
		} catch {
			shipNeeds = null;
		}
	}
	async function loadTimers() {
		if (!isAdmin()) return;
		try {
			const { timers } = await servicesApi.services();
			failedTimers = timers.filter((timer) => timer.state === 'failed').length;
		} catch {
			failedTimers = null;
		}
	}

	onMount(() => {
		loadPulse();
		loadPerf();
		loadReports();
		loadRealms();
		loadInvites();
		loadShip();
		loadTimers();
	});
	onTopics(['pulse', 'network', 'update'], loadPulse);
	onTopics(['pulse', 'update'], loadPerf);
	onTopics(['reports'], loadReports);
	onTopics(['realms'], loadRealms);
	onTopics(['invites'], loadInvites);
	onTopics(['pulse', 'update', 'actions'], loadShip);
	onTopics(['pulse', 'update', 'actions'], loadTimers);

	/** What a badge shows, and whether it is an alert. Empty when there is nothing, or nothing known. */
	function badge(kind: NavBadge | undefined): { text: string; alert: boolean } | null {
		const shown = (count: number | null | undefined, alert = false) =>
			count ? { text: String(count), alert } : null;
		switch (kind) {
			case 'official':
				return shown(pulse?.network.players);
			case 'realms':
				return shown(realmPlayers);
			case 'moderation':
				return shown(openReports, true);
			case 'pipeline':
				return shown(shipNeeds, true);
			case 'services':
				return shown(failedTimers, true);
			case 'deploys': {
				const hub = pulse?.hub;
				if (!hub) return null;
				const problems =
					(hub.ci?.state === 'failure' ? 1 : 0) +
					((hub.behind ?? 0) > 0 ? 1 : 0) +
					(hub.update?.state === 'failed' ? 1 : 0);
				return shown(problems, true);
			}
			case 'invites':
				return shown(invitePlayers);
			// an alert without a number: the build in service got worse
			case 'performance':
				return perfWorse ? { text: '!', alert: true } : null;
			case undefined:
				return null;
		}
	}

	/** What a badge's number means, for a screen reader. */
	const BADGE_SAYS: Record<NavBadge, string> = {
		official: ' players',
		realms: ' players',
		invites: ' players',
		moderation: ' open reports',
		pipeline: ' things that need you',
		deploys: ' to look at',
		services: ' failed timers',
		performance: ': the build in service is worse'
	};
</script>

<aside class="side">
	<!-- Who is signed in, at the top of the bar as in the launcher: it leads to their account -->
	{#if session.me}
		<a class="brand acct" href={ACCOUNT} title="Your account on rustcraft.dev">
			<span class="face" aria-hidden="true"
				><span class="head" style:background-image="url({skinPicture(session.me.skin)})"
				></span></span
			>
			<span class="acct-text">
				<span class="acct-name">{session.me.username}</span>
				<span class="where">{session.me.role}, hub admin</span>
			</span>
			<span class="chev" aria-hidden="true">›</span>
		</a>
	{:else}
		<a class="brand" href={resolve('/')}>
			<span class="name">rustcraft</span>
			<span class="where">hub admin</span>
		</a>
	{/if}
	<div class="search"><Palette /></div>
	<nav aria-label="Admin">
		{#each groups as group (group.label)}
			<div class="group">
				<span class="group-label" aria-hidden="true">{group.label}</span>
				<ul aria-label={group.label}>
					{#each group.pages as item (item.id)}
						{@const count = badge(item.badge)}
						<li>
							<a
								href={item.href}
								aria-current={page.route.id && item.match(page.route.id) ? 'page' : undefined}
							>
								<ModeDot mode={item.mode} />
								<span class="label">{item.label}</span>
								{#if count}
									<span class="badge-count" data-alert={count.alert}
										>{count.text}<span class="visually-hidden">{BADGE_SAYS[item.badge ?? 'official']}</span></span
									>
								{/if}
							</a>
						</li>
					{/each}
				</ul>
			</div>
		{/each}
	</nav>
	<a class="site" href={SITE}>rustcraft.dev ↗</a>
	<div class="foot">
		<div class="live" data-on={live.connected}>
			<span class="live-dot" aria-hidden="true"></span>
			<span>{live.connected ? 'Live' : 'Reconnecting…'}</span>
		</div>
		{#if pulse}
			<div class="build">
				build {short(pulse.hub.commit)}{#if pulse.hub.behind === 0}&nbsp;= main{/if}
			</div>
		{/if}
		{#if session.me}
			<div class="who">
				<span class="me"
					>Signed in as <span class="name-me">{session.me.username}</span> · {session.me.role}</span
				>
				<Button size="sm" onclick={onlogout}>Log out</Button>
			</div>
		{/if}
	</div>
</aside>

<style>
	.side {
		position: sticky;
		top: 0;
		height: 100dvh;
		display: flex;
		flex-direction: column;
		gap: 20px;
		padding: 22px 14px 20px;
		border-inline-end: 1px solid var(--surface-2);
		background: var(--side);
		overflow-x: hidden;
		overflow-y: auto;
	}
	.brand {
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding: 0 10px;
		color: var(--fg);
		text-decoration: none;
	}
	.brand:hover {
		color: var(--fg-strong);
		text-decoration: none;
	}
	/* The row of the person signed in */
	.acct {
		flex-direction: row;
		align-items: center;
		gap: 10px;
		padding: 6px;
		border: 2px solid transparent;
	}
	.acct:hover {
		background: var(--surface-2);
		border-color: var(--line);
	}
	.face {
		display: grid;
		place-items: center;
		width: 32px;
		height: 32px;
		flex: none;
		border: 2px solid var(--line);
		background: var(--surface-2);
	}
	/* The front of the head, from the skin's 64x64 layout (8 pixels at 8, 8): 3.5 times over, as
	   in the header of the sites (apps/web/ui/SiteHeader.svelte) */
	.head {
		width: 28px;
		height: 28px;
		background: no-repeat -28px -28px / 224px auto;
		image-rendering: pixelated;
	}
	.acct-text {
		display: flex;
		flex-direction: column;
		min-width: 0;
		flex: 1;
	}
	.acct-name {
		color: var(--fg-strong);
		font-weight: 500;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.chev {
		color: var(--faint);
		font-size: 1.1rem;
	}
	.site {
		display: flex;
		align-items: center;
		min-height: 36px;
		padding: 0 10px;
		color: var(--fg-2);
		text-decoration: none;
	}
	.site:hover {
		background: var(--surface-2);
		color: var(--fg-strong);
		text-decoration: none;
	}
	.name {
		font-family: var(--display);
		font-size: 1.5rem;
		font-weight: 600;
		letter-spacing: 0.02em;
		line-height: 1.1;
	}
	.where {
		font-family: var(--mono);
		font-size: 0.6875rem;
		color: var(--muted);
	}
	nav {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 22px;
	}
	.group-label {
		display: block;
		padding: 0 10px 5px;
		font-family: var(--display);
		font-size: 0.6875rem;
		font-weight: 600;
		letter-spacing: 0.1em;
		text-transform: uppercase;
		color: var(--faint);
	}
	ul {
		display: flex;
		flex-direction: column;
		gap: 3px;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	nav a {
		position: relative;
		display: flex;
		align-items: center;
		gap: 10px;
		min-height: 36px;
		padding: 0 10px;
		color: var(--fg-2);
		text-decoration: none;
		white-space: nowrap;
	}
	nav a:hover {
		background: var(--surface-2);
		color: var(--fg-strong);
		text-decoration: none;
	}
	nav a[aria-current='page'] {
		background: var(--surface-2);
		color: var(--fg-strong);
		font-weight: 600;
	}
	/* The orange stroke of the current row, as in the launcher */
	nav a[aria-current='page']::before {
		content: '';
		position: absolute;
		left: 0;
		top: 0;
		bottom: 0;
		width: 3px;
		background: var(--accent);
	}
	.label {
		flex: 1 1 auto;
	}
	.badge-count {
		min-width: 20px;
		padding: 1px 6px;
		background: var(--surface-2);
		color: var(--fg-2);
		font-family: var(--mono);
		font-size: 0.6875rem;
		font-weight: 500;
		text-align: center;
	}
	nav a[aria-current='page'] .badge-count {
		background: var(--line-soft);
	}
	.badge-count[data-alert='true'],
	nav a[aria-current='page'] .badge-count[data-alert='true'] {
		background: var(--warn-bg);
		color: var(--warn);
	}
	.foot {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 12px 10px 0;
		border-top: 1px solid var(--line-soft);
		font-size: 0.75rem;
		color: var(--muted);
	}
	.live {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.live-dot {
		width: 8px;
		height: 8px;
		background: var(--faint);
	}
	.live[data-on='true'] .live-dot {
		background: var(--ok-dot);
	}
	.build {
		font-family: var(--mono);
		font-size: 0.6875rem;
	}
	.who {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 6px 8px;
	}
	.name-me {
		color: var(--fg);
	}

	@media (max-width: 760px) {
		.side {
			position: static;
			height: auto;
			display: grid;
			grid-template-columns: auto minmax(0, 1fr);
			grid-template-areas:
				'brand search'
				'nav nav'
				'foot foot';
			align-items: center;
			gap: 10px 12px;
			padding: 12px 16px 10px;
			border-inline-end: none;
			border-bottom: 1px solid var(--surface-2);
			overflow: visible;
		}
		.brand {
			grid-area: brand;
			padding: 0;
		}
		.name {
			font-size: 1.25rem;
		}
		.search {
			grid-area: search;
			min-width: 0;
		}
		.site {
			display: none;
		}
		nav {
			grid-area: nav;
			flex-direction: row;
			gap: 2px;
			overflow-x: auto;
			margin: 0 -16px;
			padding: 0 16px 4px;
		}
		.group {
			flex: none;
		}
		ul {
			flex-direction: row;
			gap: 2px;
		}
		.group-label {
			display: none;
		}
		.foot {
			grid-area: foot;
			flex-direction: row;
			flex-wrap: wrap;
			align-items: center;
			gap: 6px 14px;
			padding: 8px 0 0;
		}
		.who {
			flex: 1;
		}
		.build {
			display: none;
		}
	}
	@media (max-width: 430px) {
		.where {
			display: none;
		}
	}
</style>
