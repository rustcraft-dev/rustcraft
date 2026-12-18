<!-- Reach: where players come from, and whether they stay. The eight figures of the week, every
     day over 30 or 90 days, the funnel from a visit to a player who comes back, where visitors come
     from, the downloads, the versions played and the return by week of sign-up, the stars and
     Discord, and what each source keeps. Counts per day only, kept for good. A source the hub does
     not have shows why, never a number. Admins only. -->
<script lang="ts">
	import { messageOf } from '#lib/api/index.ts';
	import {
		reachApi,
		type ReachDay,
		type ReachDetails,
		type ReachRange,
		type ReachSummary,
		type SourceId,
		type SourceState
	} from '#lib/api/reach.ts';
	import {
		FUNNEL_ORDER,
		KPI_ORDER,
		SOURCE_LABEL,
		change,
		count,
		firstCollected,
		midnight,
		percent,
		shownKpi,
		sourceOf,
		totalsBy,
		why
	} from '#lib/reach.ts';
	import TimeChart, { type Band, type Line } from '#lib/components/TimeChart.svelte';
	import { day, isoDayShort } from '#lib/format.ts';
	import { setQuery } from '#lib/url.ts';
	import { Chip, PageHeader, Panel, Pill, Stat, Table, type Tone } from '#lib/ui/index.ts';
	import type { PageProps } from './$types';

	let { data: route }: PageProps = $props();
	const days = $derived(route.days);

	let summary = $state<ReachSummary | null>(null);
	let details = $state<ReachDetails | null>(null);
	let error = $state<string | null>(null);

	let latest = 0;
	async function load(range: ReachRange) {
		const ticket = ++latest;
		try {
			const [s, d] = await Promise.all([reachApi.summary(range), reachApi.details(range)]);
			if (ticket !== latest) return;
			summary = s;
			details = d;
			error = null;
		} catch (failure) {
			if (ticket !== latest) return;
			error = messageOf(failure);
		}
	}

	$effect(() => {
		load(days);
	});

	const sources = $derived(summary?.sources ?? details?.sources ?? []);
	const source = (id: SourceId) => sourceOf(sources, id);
	/** Why a panel of a source is empty. */
	const emptyWhy = (id: SourceId) => {
		const state = source(id);
		return why(state.status, state.reason);
	};

	// Every day

	type Series = keyof Omit<ReachDay, 'day'>;
	const SERIES: { id: Series; label: string; color: string; right: boolean }[] = [
		{ id: 'site_visitors', label: 'Site visitors', color: '--mode-official', right: false },
		{ id: 'github_visitors', label: 'GitHub visitors', color: '--info-dot', right: false },
		{ id: 'downloads', label: 'Downloads', color: '--mode-perf', right: true },
		{ id: 'new_accounts', label: 'New accounts', color: '--mode-reach', right: true },
		{ id: 'players', label: 'Players', color: '--mode-invites', right: true }
	];
	let shown = $state<Record<Series, boolean>>({
		site_visitors: true,
		github_visitors: true,
		downloads: true,
		new_accounts: true,
		players: false
	});

	const daily = $derived(summary?.daily ?? []);
	const dayX = $derived(daily.map((row) => midnight(row.day)));
	const lines = $derived<Line[]>(
		SERIES.filter((series) => shown[series.id]).map((series) => ({
			label: series.label,
			values: daily.map((row) => row[series.id]),
			color: series.color,
			right: series.right,
			width: 2,
			format: (value: number) => count(Math.round(value))
		}))
	);
	/** Which series have any value at all: one without can be turned on, but draws nothing. */
	const hasValues = (id: Series) => daily.some((row) => row[id] !== null);
	const collectedFrom = $derived(firstCollected(daily, SERIES.filter((s) => shown[s.id]).map((s) => s.id)));
	const before = $derived<Band[]>(
		dayX.length > 0 && collectedFrom !== null && midnight(collectedFrom) > dayX[0]
			? [{ from: dayX[0], to: midnight(collectedFrom), color: 'rgba(227, 89, 63, 0.22)' }]
			: []
	);

	// Funnel

	const funnel = $derived(
		FUNNEL_ORDER.map((step) => ({
			...step,
			value: summary?.funnel.find((row) => row.step === step.step)?.value ?? null
		}))
	);
	const funnelTop = $derived(Math.max(1, ...funnel.map((row) => row.value ?? 0)));

	// Lists

	const referrers = $derived(details?.referrers ?? []);
	const paths = $derived(details?.paths ?? []);
	const countries = $derived(details?.countries ?? []);
	const byKey = (rows: { key: string; value: number }[] | undefined) =>
		totalsBy(rows ?? [], (row) => row.key, (row) => row.value);
	const byPlatform = $derived(byKey(details?.downloads_by?.platform));
	const byVersion = $derived(byKey(details?.downloads_by?.version));
	const byChannel = $derived(byKey(details?.downloads_by?.channel));
	const hasDownloads = $derived(byPlatform.length + byVersion.length + byChannel.length > 0);
	const githubFiles = $derived([...(details?.github_releases ?? [])].sort((a, b) => b.total - a.total));
	const launches = $derived(details?.launches ?? []);
	const launchesBy = (kind: string) =>
		totalsBy(launches.filter((row) => row.kind === kind), (row) => row.platform, (row) => row.value);
	const protocols = $derived(
		[...(details?.protocols ?? [])].sort((a, b) => (b.protocol ?? -1) - (a.protocol ?? -1))
	);
	const discordDays = $derived(details?.discord ?? []);
	const retention = $derived(details?.retention ?? []);
	const stars = $derived(details?.stars ?? []);
	const invites = $derived([...(details?.discord_invites ?? [])].sort((a, b) => b.uses - a.uses));

	const top = (rows: { count: number }[]) => Math.max(1, ...rows.map((row) => row.count));

	function tone(status: string): Tone {
		if (status === 'ok') return 'ok';
		if (status === 'blocked' || status === 'error') return 'danger';
		return 'off';
	}
	const STATE_LABEL: Record<string, string> = {
		ok: 'collecting',
		blocked: 'blocked',
		error: 'failing',
		not_collected: 'not collected'
	};
	/** The sources, ours first in their order, then any the hub adds. */
	const listedSources = $derived([
		...(Object.keys(SOURCE_LABEL) as SourceId[]).map(source),
		...sources.filter((state) => !(state.source in SOURCE_LABEL))
	]);
	const lastRun = (state: SourceState) => {
		if (!state.last_run) return null;
		const at = Date.parse(state.last_run);
		return Number.isFinite(at) ? at / 1000 : null;
	};
	const sourceLabel = (id: string) => SOURCE_LABEL[id as SourceId] ?? id;
</script>

<svelte:head>
	<title>Reach · rustcraft hub admin</title>
</svelte:head>

<div class="page">
	<PageHeader
		title="Reach"
		mode="reach"
		subtitle="Where players come from, and whether they stay. Counts per day, kept for good: never an address, a cookie or a device."
	>
		<div class="periods" role="group" aria-label="Period of the daily chart">
			{#each [30, 90] as const as range (range)}
				<Chip color="var(--mode-reach)" pressed={days === range} onclick={() => setQuery({ days: range === 30 ? null : range })}
					>{range} days</Chip
				>
			{/each}
		</div>
	</PageHeader>

	{#if error}
		<p class="error" role="alert">{error}</p>
	{/if}

	{#if summary}
		<section class="kpis" aria-label="The week, {isoDayShort(summary.week.from)} to {isoDayShort(summary.week.to)}">
			{#each KPI_ORDER as item (item.id)}
				{@const kpi = summary.week.kpis.find((each) => each.id === item.id)}
				{@const figure = shownKpi(kpi)}
				{#if figure.kind === 'value'}
					{@const moved = change(figure.value, kpi?.previous ?? null, item.percent)}
					<Stat
						label={item.label}
						value={item.percent ? percent(figure.value) : count(figure.value)}
						note={(moved === null
							? 'no week before to compare'
							: `${moved >= 0 ? '+' : ''}${moved}${item.percent ? ' points' : ' %'} on the week before`) +
							(figure.partial ? ' · since the source began' : '')}
					/>
				{:else}
					<Stat label={item.label} value="—" note={figure.why} />
				{/if}
			{/each}
		</section>

		<div class="grid wide-narrow">
			<Panel title="Every day" note="last {days} days, UTC">
				{#snippet footer()}
					Shaded: the days before the hub collected the series shown. Visitors on the left axis, the
					other counts on the right.
				{/snippet}
				<div class="series" role="group" aria-label="Series of the chart">
					{#each SERIES as series (series.id)}
						<Chip
							color="var({series.color})"
							dot="var({series.color})"
							pressed={shown[series.id]}
							onclick={(on) => (shown[series.id] = on)}
							>{series.label}{hasValues(series.id) ? '' : ' (none)'}</Chip
						>
					{/each}
				</div>
				{#if lines.length === 0 || collectedFrom === null}
					<p class="muted">Nothing collected yet for the series shown.</p>
				{:else}
					<TimeChart
						label="Visitors, downloads, accounts and players each day"
						x={dayX}
						xKind="day"
						left="visitors"
						right="count"
						height={300}
						{lines}
						bands={before}
					/>
				{/if}
			</Panel>

			<Panel title="From a visit to a player who stays" note="{isoDayShort(summary.week.from)} to {isoDayShort(summary.week.to)}">
				{#snippet footer()}
					Orders of size, not the same people followed: each step is counted apart.
				{/snippet}
				<ol class="funnel">
					{#each funnel as row (row.step)}
						<li>
							<span class="k">{row.label}</span>
							{#if row.value === null}
								<span class="bar none"></span>
								<span class="n faint">—</span>
							{:else}
								<span class="bar"><span style:width="{(row.value / funnelTop) * 100}%"></span></span>
								<span class="n">{count(row.value)}</span>
							{/if}
						</li>
					{/each}
				</ol>
			</Panel>
		</div>

		<div class="grid thirds">
			<Panel title="GitHub referrers" note={details?.traffic_day ? `14 days to ${isoDayShort(details.traffic_day)}` : 'last 14 days'}>
				{#if referrers.length === 0}
					<p class="muted">{emptyWhy('github_traffic')}</p>
				{:else}
					{@render rows(referrers.map((r) => ({ key: r.referrer, count: r.views, sub: r.uniques == null ? null : `${count(r.uniques)} unique` })), 'GitHub referrers')}
				{/if}
			</Panel>
			<Panel title="GitHub pages" note={details?.traffic_day ? `14 days to ${isoDayShort(details.traffic_day)}` : 'last 14 days'}>
				{#if paths.length === 0}
					<p class="muted">{emptyWhy('github_traffic')}</p>
				{:else}
					{@render rows(paths.map((p) => ({ key: p.path.replace(/^\/rustcraft-dev\/rustcraft/, '') || '/', count: p.views, sub: p.uniques == null ? null : `${count(p.uniques)} unique` })), 'GitHub pages')}
				{/if}
			</Panel>
			<Panel title="Site requests by country" note="last {days} days">
				{#if countries.length === 0}
					<p class="muted">{emptyWhy('cloudflare')}</p>
				{:else}
					{@render rows(countries.map((c) => ({ key: c.country, count: c.requests, sub: null })), 'Site requests by country')}
				{/if}
			</Panel>
		</div>

		<Panel title="Downloads" note="through hub.rustcraft.dev/get, last {days} days">
			{#snippet footer()}
				Counted by the hub each time a download button leads to the Forge; a direct link to
				dl.rustcraft.dev is not counted. GitHub's releases are totals since each was published.
			{/snippet}
			<div class="grid thirds inner">
				{#if hasDownloads}
					<div>
						<h3>By platform</h3>
						{@render rows(byPlatform.map((r) => ({ ...r, sub: null })), 'Downloads by platform')}
					</div>
					<div>
						<h3>By version</h3>
						{@render rows(byVersion.map((r) => ({ ...r, sub: null })), 'Downloads by version')}
					</div>
					<div>
						<h3>By channel</h3>
						{@render rows(byChannel.map((r) => ({ ...r, sub: null })), 'Downloads by channel')}
					</div>
				{:else}
					<div>
						<h3>From the Forge</h3>
						<p class="muted">{emptyWhy('forge')}</p>
					</div>
				{/if}
				<div>
					<h3>Launcher, first launches</h3>
					{#if launches.length === 0}
						<p class="muted">{emptyWhy('launcher')}</p>
					{:else}
						{@render rows(launchesBy('first').map((r) => ({ ...r, sub: null })), 'First launches of the launcher by platform')}
						<h3 class="next">After an update</h3>
						{@render rows(launchesBy('update').map((r) => ({ ...r, sub: null })), 'Launches after an update by platform')}
					{/if}
				</div>
				<div>
					<h3>GitHub releases, in all</h3>
					{#if githubFiles.length === 0}
						<p class="muted">{emptyWhy('github')}</p>
					{:else}
						{@render rows(githubFiles.slice(0, 8).map((f) => ({ key: f.key, count: f.total, sub: null })), 'Downloads of the files of GitHub releases')}
					{/if}
				</div>
			</div>
		</Panel>

		<div class="grid halves">
			<Panel title="Versions played" note="accounts, 30 days">
				{#if protocols.length === 0}
					<p class="muted">{emptyWhy('hub')}</p>
				{:else}
					{@render rows(
						protocols.map((p) => ({
							key: p.protocol === null ? 'too old to tell' : `protocol ${p.protocol}`,
							count: p.accounts,
							sub: null
						})),
						'Accounts by protocol played'
					)}
				{/if}
			</Panel>
			<Panel title="Back after a day, a week, a month" note="by week of sign-up">
				{#snippet footer()}
					From the sign-in log: one line per account and day, gone after 400 days.
				{/snippet}
				{#if retention.length === 0}
					<p class="muted">{emptyWhy('hub')}</p>
				{:else}
					<Table label="Return by week of sign-up" minWidth={360}>
						<thead>
							<tr>
								<th scope="col">Week of</th>
								<th scope="col" class="n">Accounts</th>
								<th scope="col" class="n">Day 1</th>
								<th scope="col" class="n">Day 7</th>
								<th scope="col" class="n">Day 30</th>
							</tr>
						</thead>
						<tbody>
							{#each retention as row (row.week)}
								<tr>
									<th scope="row">{isoDayShort(row.week)}</th>
									<td class="n">{count(row.accounts)}</td>
									{#each [row.d1, row.d7, row.d30] as back, index (index)}
										<td class="n" title={back === null ? 'too recent to tell' : undefined}>{back === null ? '·' : percent(back)}</td>
									{/each}
								</tr>
							{/each}
						</tbody>
					</Table>
				{/if}
			</Panel>
		</div>

		<div class="grid halves">
			<Panel title="GitHub stars" note={stars.length > 0 ? `${count(stars[stars.length - 1].total)} in all` : undefined}>
				{#if stars.length === 0}
					<p class="muted">{emptyWhy('github')}</p>
				{:else}
					<TimeChart
						label="GitHub stars in all, day by day"
						x={stars.map((row) => midnight(row.day))}
						xKind="day"
						left="stars"
						height={200}
						lines={[{ label: 'Stars in all', values: stars.map((row) => row.total), color: '--mode-invites', width: 2, format: (v) => count(v) }]}
					/>
				{/if}
			</Panel>
			<Panel
				title="Discord"
				note={discordDays.length > 0
					? `${count(discordDays[discordDays.length - 1].members)} members${discordDays[discordDays.length - 1].online === null ? '' : `, ${count(discordDays[discordDays.length - 1].online ?? 0)} online`}`
					: undefined}
			>
				{#snippet footer()}
					One invite link per place: its uses, in all, tell where members came from.
				{/snippet}
				{#if discordDays.length === 0 && invites.length === 0}
					<p class="muted">{emptyWhy('discord')}</p>
				{:else}
					{#if discordDays.length > 1}
						<TimeChart
							label="Discord members each day"
							x={discordDays.map((row) => midnight(row.day))}
							xKind="day"
							left="members"
							height={150}
							lines={[{ label: 'Members', values: discordDays.map((row) => row.members), color: '--mode-realms', width: 2, format: (v) => count(v) }]}
						/>
					{/if}
					<h3 class="next">Joins by invite</h3>
					{#if invites.length === 0}
						<p class="muted">No invite read yet.</p>
					{:else}
						{@render rows(invites.map((i) => ({ key: i.code, count: i.uses, sub: null })), 'Discord joins by invite')}
					{/if}
				{/if}
			</Panel>
		</div>

		<Panel title="Kept for good" note="what each source keeps, since when">
			{#snippet footer()}
				Counts per day only. The hub never keeps an address, a cookie, a device or a browser.
			{/snippet}
			<Table label="The sources of Reach" minWidth={620}>
				<thead>
					<tr>
						<th scope="col">Source</th>
						<th scope="col">State</th>
						<th scope="col">Kept</th>
						<th scope="col">Last run</th>
					</tr>
				</thead>
				<tbody>
					{#each listedSources as state (state.source)}
						{@const ran = lastRun(state)}
						<tr>
							<th scope="row">{sourceLabel(state.source)}</th>
							<td>
								<Pill tone={tone(state.status)}>{STATE_LABEL[state.status] ?? state.status}</Pill>
								{#if state.status !== 'ok' || state.reason}
									<div class="sub">{why(state.status, state.reason)}</div>
								{/if}
							</td>
							<td>
								{state.kept_since ? `since ${day(midnight(state.kept_since))}` : 'nothing yet'}
								{#if state.keeps}<div class="sub">{state.keeps === 'forever' ? 'for good' : state.keeps}</div>{/if}
							</td>
							<td class="mono-small">{ran === null ? '—' : new Date(ran * 1000).toISOString().slice(0, 16).replace('T', ' ')}</td>
						</tr>
					{/each}
				</tbody>
			</Table>
		</Panel>
	{:else if !error}
		<p class="muted">Loading…</p>
	{/if}
</div>

{#snippet rows(items: { key: string; count: number; sub: string | null }[], label: string)}
	{@const most = top(items)}
	<ul class="rows" aria-label={label}>
		{#each items as item (item.key)}
			<li>
				<span class="k">{item.key}{#if item.sub}<span class="sub">{item.sub}</span>{/if}</span>
				<span class="bar"><span style:width="{(item.count / most) * 100}%"></span></span>
				<span class="n">{count(item.count)}</span>
			</li>
		{/each}
	</ul>
{/snippet}

<style>
	.error {
		margin: 0;
		color: var(--danger);
	}
	.periods,
	.series {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}
	.periods {
		margin-top: 10px;
	}
	.series {
		margin-bottom: 12px;
	}
	.kpis {
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		gap: 12px;
	}
	@media (max-width: 900px) {
		.kpis {
			grid-template-columns: repeat(2, minmax(0, 1fr));
			gap: 8px;
		}
	}
	.grid {
		display: grid;
		gap: 16px;
		align-items: start;
	}
	.wide-narrow {
		grid-template-columns: minmax(0, 2fr) minmax(0, 1fr);
	}
	.halves {
		grid-template-columns: repeat(2, minmax(0, 1fr));
	}
	.thirds {
		grid-template-columns: repeat(3, minmax(0, 1fr));
	}
	.inner {
		gap: 20px;
	}
	@media (max-width: 1100px) {
		.wide-narrow,
		.thirds {
			grid-template-columns: minmax(0, 1fr);
		}
	}
	@media (max-width: 800px) {
		.halves {
			grid-template-columns: minmax(0, 1fr);
		}
	}
	h3 {
		margin: 0 0 8px;
		font-size: 0.875rem;
		color: var(--fg-strong);
	}
	h3.next {
		margin-top: 16px;
	}
	.funnel,
	.rows {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 8px;
	}
	.funnel li,
	.rows li {
		display: grid;
		grid-template-columns: minmax(0, 1.3fr) minmax(0, 1fr) 4em;
		align-items: center;
		gap: 10px;
		font-size: 13px;
	}
	.k {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		color: var(--fg);
	}
	.sub {
		display: block;
		font-size: 12px;
		color: var(--muted);
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.k .sub {
		display: inline;
		margin-inline-start: 8px;
	}
	.bar {
		height: 10px;
		background: var(--line-soft);
	}
	.bar > span {
		display: block;
		height: 100%;
		min-width: 2px;
		background: var(--mode-reach);
	}
	.bar.none {
		background: repeating-linear-gradient(45deg, var(--line-soft) 0 3px, transparent 3px 7px);
	}
	.n {
		text-align: end;
		font-variant-numeric: tabular-nums;
	}
	.faint {
		color: var(--faint);
	}
</style>
