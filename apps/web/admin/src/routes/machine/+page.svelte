<!-- Machine › Services: the one VPS behind everything. Its gauges and memory (GET
     /v1/admin/machine), what runs on it on its own (the systemd timers), the sites built on it,
     its backups, and the switches to hold it (GET /v1/admin/machine/services). Every button
     sends an action (POST /v1/admin/requests), whose state shows in Live. The containers and
     their logs have pages of their own (Containers, Logs). -->
<script lang="ts">
	import { resolve } from '$app/paths';
	import { Button, LinkButton, PageHeader, Panel, Stat } from '#lib/ui/index.ts';
	import { messageOf } from '#lib/api/index.ts';
	import { bytes, duration, machineApi, type MachinePage } from '#lib/api/machine.ts';
	import { servicesApi, type BuiltSite, type ServicesPage, type Timer } from '#lib/api/services.ts';
	import { perfApi } from '#lib/api/perf.ts';
	import type { ActionKind } from '#lib/api/requests.ts';
	import ActionButton from '#lib/components/ActionButton.svelte';
	import LiveFeed from '#lib/components/LiveFeed.svelte';
	import Time from '#lib/components/Time.svelte';
	import { GROUP_ORDER, kindOf, restartTarget, upFor, type ContainerGroup } from '#lib/containers.ts';
	import { fullTime, plural, sinceNow, when } from '#lib/format.ts';
	import { onTopics } from '#lib/live.svelte.ts';
	import { useCommands } from '#lib/palette.svelte.ts';
	import { requests, useRequests, type ActionAsk } from '#lib/requests.svelte.ts';

	let machine = $state<MachinePage | null>(null);
	let services = $state<ServicesPage | null>(null);
	let loading = $state(false);
	let error = $state<string | null>(null);
	let servicesError = $state<string | null>(null);
	/** The volume of the telemetry's full reports and its cap, when the probe measured it. */
	let reports = $state<{ bytes: number; budget: number } | null>(null);

	let latest = 0;
	async function load() {
		const ticket = ++latest;
		loading = true;
		const [next, own] = await Promise.allSettled([machineApi.machine(), servicesApi.services()]);
		if (ticket !== latest) return;
		if (next.status === 'fulfilled') {
			machine = next.value;
			error = null;
		} else {
			error = messageOf(next.reason);
		}
		if (own.status === 'fulfilled') {
			services = own.value;
			requests.actions = own.value.actions;
			servicesError = null;
		} else {
			servicesError = messageOf(own.reason);
		}
		loading = false;
		// the full reports of the telemetry, on a volume of their own: a plus, measured by the probe
		const [volumes, health] = await Promise.allSettled([machineApi.volumes(), perfApi.health()]);
		if (ticket !== latest) return;
		const volume =
			volumes.status === 'fulfilled'
				? volumes.value.overview?.volumes.find((item) => item.name.endsWith('_telemetry-snapshots'))
				: undefined;
		reports =
			volume && volume.size !== null && health.status === 'fulfilled'
				? { bytes: volume.size, budget: health.value.snapshot_budget }
				: null;
	}
	// reads on mount and on each event of `actions`
	useRequests(load);
	onTopics(['update', 'pulse', 'realms'], load);

	const probe = $derived(machine?.probe ?? null);
	const overview = $derived(probe?.overview ?? null);
	const host = $derived(overview?.host ?? null);
	const worlds = $derived(new Map((machine?.worlds ?? []).map((world) => [world.container, world])));
	const rows = $derived(
		(overview?.containers ?? []).map((container) => ({ container, kind: kindOf(container, worlds) }))
	);

	// The switch of the auto-update
	const autoupdate = $derived(services?.timers.find((timer) => timer.id === 'autoupdate') ?? null);
	const paused = $derived(autoupdate?.state === 'paused');
	const PAUSE: ActionAsk = {
		kind: 'autoupdate.pause',
		title: 'Pause the auto-update?',
		description: 'The VPS stops deploying main by itself until it is resumed.',
		confirmLabel: 'Pause auto-update'
	};
	const RESUME: ActionAsk = {
		kind: 'autoupdate.resume',
		title: 'Resume the auto-update?',
		description: 'The VPS deploys main again on a green deploy-ok of Check.',
		confirmLabel: 'Resume auto-update'
	};
	const switchBlocked = $derived(
		!autoupdate
			? 'The hub does not tell the auto-update’s timer.'
			: autoupdate.state === 'missing'
				? 'The auto-update is not installed on the VPS.'
				: requests.blocked(paused ? 'autoupdate.resume' : 'autoupdate.pause')
	);

	// The timers
	const TIMER_TONE: Record<Timer['state'], string> = {
		active: 'var(--ok-dot)',
		paused: 'var(--warn-dot)',
		failed: 'var(--danger-dot)',
		inactive: 'var(--off-dot)',
		missing: 'var(--off-dot)'
	};
	function timerRun(timer: Timer): ActionAsk {
		return {
			kind: 'timer.run',
			target: timer.id,
			title: `Run ${timer.id} now?`,
			description: `${timer.unit.replace(/\.timer$/, '.service')} starts once now, beside its schedule.`,
			confirmLabel: `Run ${timer.id}`
		};
	}
	function timerHold(timer: Timer): ActionAsk {
		if (timer.id === 'autoupdate') return timer.state === 'paused' ? RESUME : PAUSE;
		const resume = timer.state === 'paused';
		return {
			kind: resume ? 'timer.resume' : 'timer.pause',
			target: timer.id,
			title: `${resume ? 'Resume' : 'Pause'} ${timer.id}?`,
			description: resume ? `${timer.unit} starts again on its schedule.` : `${timer.unit} stops until it is resumed.`,
			confirmLabel: `${resume ? 'Resume' : 'Pause'} ${timer.id}`
		};
	}
	function timerBlocked(timer: Timer, kind: ActionKind): string | null {
		if (timer.state === 'missing') return `${timer.unit} is not installed on the VPS.`;
		return requests.blocked(kind);
	}
	function lastOf(timer: Timer): string {
		if (!timer.last_at) return 'never run';
		const result = timer.last_result === 'failure' ? 'failed' : timer.last_result === 'success' ? 'done' : '';
		return `${when(timer.last_at)} ${timer.last_line ?? result}`.trim();
	}
	function nextOf(timer: Timer): string {
		if (timer.state === 'paused') return 'paused';
		if (timer.state === 'missing') return 'not installed';
		return timer.next_at ? `next ${sinceNow(timer.next_at)}` : 'at boot or by hand';
	}

	// The sites
	/** The ones the VPS builds itself, which `sites.rebuild` names. */
	const REBUILDS = ['site', 'account', 'status'];
	const SITE_NAME: Record<string, string> = { site: 'Site', account: 'Account', status: 'Status', wiki: 'Wiki', play: 'Play' };
	function rebuild(target: string): ActionAsk {
		const which = target === 'all' ? 'the site, the account and the status' : `the ${target}`;
		return {
			kind: 'sites.rebuild',
			target,
			title: `Rebuild ${which}?`,
			description: `The VPS pulls main and builds ${which} from apps/web, in place.`,
			confirmLabel: target === 'all' ? 'Rebuild the sites' : `Rebuild ${target}`
		};
	}
	const PURGE: ActionAsk = {
		kind: 'cache.purge',
		target: 'all',
		title: 'Purge the Cloudflare cache?',
		description:
			'Cloudflare forgets every page and file it keeps of rustcraft.dev; the next visits read them from the VPS again, slower for a while.',
		confirmLabel: 'Purge the cache'
	};
	function builtOf(site: BuiltSite): string {
		if (site.built_at) return `built ${when(site.built_at)}`;
		return site.id === 'wiki' ? 'sent by the CI' : 'not built here';
	}
	/** The probe's last check of a site, by its address. */
	const probeSites = $derived(new Map((overview?.sites ?? []).map((site) => [site.url.replace(/\/$/, ''), site])));

	// The containers, in short (the table is on Containers)
	const services_ = $derived(rows.filter(({ kind }) => !kind.world));
	function restart(name: string, target: string): ActionAsk {
		return {
			kind: 'container.restart',
			target,
			title: `Restart ${target}?`,
			description: `Docker restarts ${name}. The worlds keep running; none starts or stops until it is back, in a few seconds.`,
			confirmLabel: 'Restart'
		};
	}

	// Memory, by what uses it
	const memoryTotal = $derived(host?.memory?.total ?? 0);
	const memoryUsed = $derived(host?.memory ? host.memory.total - host.memory.available : 0);
	const slices = $derived.by(() => {
		const sums = new Map<string, { label: string; bytes: number; color: string; group: ContainerGroup }>();
		for (const { container, kind } of rows) {
			if (!container.memory || container.state !== 'running') continue;
			const slice = sums.get(kind.slice) ?? { label: kind.slice, bytes: 0, color: kind.color, group: kind.group };
			slice.bytes += container.memory;
			sums.set(kind.slice, slice);
		}
		const list = [...sums.values()].sort(
			(a, b) => GROUP_ORDER.indexOf(a.group) - GROUP_ORDER.indexOf(b.group) || b.bytes - a.bytes
		);
		const counted = list.reduce((sum, slice) => sum + slice.bytes, 0);
		if (memoryUsed > counted)
			list.push({ label: 'The system and the rest', bytes: memoryUsed - counted, color: 'var(--off-dot)', group: 'hub' });
		return list;
	});

	/** An estimate of the memory if every slot ran a world, from the worlds running now. */
	const estimate = $derived.by(() => {
		if (!machine || !host?.memory) return null;
		const running = rows.filter(({ container, kind }) => container.state === 'running' && container.memory && kind.world);
		const average = (group: (g: ContainerGroup) => boolean) => {
			const of = running.filter(({ kind }) => group(kind.group));
			return of.length === 0 ? null : of.reduce((sum, row) => sum + (row.container.memory ?? 0), 0) / of.length;
		};
		const official = average((group) => group === 'lobby' || group === 'game');
		const realm = average((group) => group === 'realm');
		if (official === null && realm === null) return null;
		const worldsNow = running.reduce((sum, row) => sum + (row.container.memory ?? 0), 0);
		const need =
			memoryUsed -
			worldsNow +
			(official ?? realm ?? 0) * machine.slots.official +
			(realm ?? official ?? 0) * machine.slots.realms;
		return { need, guessed: official === null || realm === null };
	});

	function percent(part: number, whole: number): number {
		return whole > 0 ? part / whole : 0;
	}
	function gb(count: number): string {
		return (count / 1e9).toFixed(count >= 10e9 ? 0 : 1);
	}

	const trafficNote = $derived(
		[
			machine?.traffic.relayed
				? `The relay of friend invites forwarded ${bytes(machine.traffic.relayed)} of it, both ways.`
				: null,
			machine?.traffic.gateway
				? `The gateway of the browser game carried ${bytes(machine.traffic.gateway)}, both ways.`
				: null,
			'Since midnight UTC.'
		]
			.filter((part) => part !== null)
			.join(' ')
	);

	const backups = $derived(overview?.backups ?? null);
	const daily = $derived(backups?.files.filter((file) => file.kind === 'daily') ?? []);
	const lastBackup = $derived(
		backups?.files.reduce<(typeof backups.files)[number] | null>(
			(best, file) => (!best || file.modified > best.modified ? file : best),
			null
		) ?? null
	);

	useCommands('services', () =>
		(services?.timers ?? [])
			.filter((timer) => timer.state !== 'missing' && timer.id !== 'autoupdate')
			.map((timer) => ({
				id: `services:run:${timer.id}`,
				label: `Run ${timer.id} now`,
				group: 'Services',
				keywords: ['timer', 'systemd'],
				run: () => requests.run(timerRun(timer))
			}))
	);
</script>

<svelte:head>
	<title>Services · Rustcraft hub admin</title>
</svelte:head>

<div class="page">
	<PageHeader
		eyebrow="Machine"
		mode="machine"
		title="Services"
		subtitle="The one VPS behind everything: what runs on it, on its own, and the switches to hold it."
	>
		{#snippet actions()}
			<Button onclick={load} disabled={loading}>Refresh</Button>
			<ActionButton
				variant={paused ? 'solid' : 'plain'}
				blocked={switchBlocked}
				onclick={() => requests.run(paused ? RESUME : PAUSE)}
				>{paused ? 'Auto-update paused · Resume' : 'Auto-update on · Pause'}</ActionButton
			>
		{/snippet}
	</PageHeader>

	{#if error}
		<p class="card form-error" role="alert">{error}</p>
	{/if}

	{#if machine}
		{#if !probe?.installed}
			<Panel title="Probe not installed">
				<p class="muted">
					The machine's probe tells its health, containers, logs and backups. It is not installed here, or its
					socket is not mounted: see “The machine's probe” in apps/hub/README.md. The rest of the hub works
					without it.
				</p>
			</Panel>
		{:else if probe.error || !overview || !host}
			<p class="card form-error" role="alert">The probe did not answer: {probe.error ?? 'no overview'}</p>
		{:else}
			<section class="gauges" aria-label="The machine">
				<Stat
					label="Processor"
					value={host.load[0].toFixed(2)}
					unit="load, {plural(host.cpus, 'core')}"
					gauge={Math.min(1, percent(host.load[0], host.cpus))}
					gaugeLabel="Load of the processor"
					note="5 min {host.load[1].toFixed(2)} · 15 min {host.load[2].toFixed(2)} · up {duration(host.uptime_seconds)}"
				/>
				{#if host.memory}
					<Stat
						label="Memory"
						value={gb(memoryUsed)}
						unit="of {gb(memoryTotal)} GB"
						gauge={percent(memoryUsed, memoryTotal)}
						gaugeLabel="Memory in use"
						note={host.memory.swap_total > 0
							? `Swap: ${bytes(host.memory.swap_total - host.memory.swap_free)} used of ${bytes(host.memory.swap_total)}.`
							: 'No swap.'}
					/>
				{:else}
					<Stat label="Memory" value="—" note="Not read." />
				{/if}
				{#if host.disk}
					{@const usedDisk = host.disk.total - host.disk.available}
					<Stat
						label="Disk"
						value={gb(usedDisk)}
						unit="of {gb(host.disk.total)} GB"
						gauge={percent(usedDisk, host.disk.total)}
						gaugeColor={percent(usedDisk, host.disk.total) > 0.85 ? 'var(--danger)' : undefined}
						gaugeLabel="Disk in use"
						note="{bytes(host.disk.available)} free on {host.disk.path}.{reports
							? ` Performance reports: ${bytes(reports.bytes)} of their ${Math.round(reports.budget / 2 ** 30)} GiB.`
							: ''}"
					/>
				{:else}
					<Stat label="Disk" value="—" note="Not measured." />
				{/if}
				{#if machine.traffic.sent !== null}
					<Stat
						label="Sent today"
						value={bytes(machine.traffic.sent).split(' ')[0]}
						unit={bytes(machine.traffic.sent).split(' ')[1]}
						note={trafficNote}
					/>
				{:else}
					<Stat
						label="Sent today"
						value="—"
						note="The probe does not tell the network bytes yet: update it (“The machine's probe”)."
					/>
				{/if}
			</section>
		{/if}
	{:else if !error}
		<p class="muted" aria-live="polite">Loading…</p>
	{/if}

	<Panel title="What runs on its own" note="systemd timers of ops/systemd and ops/forge" flush>
		{#if servicesError}
			<p class="empty form-error" role="alert">{servicesError}</p>
		{:else if !services}
			<p class="empty" aria-live="polite">Loading…</p>
		{:else if services.timers.length === 0}
			<p class="empty">The hub tells no timer of the VPS.</p>
		{:else}
			<ul class="rows">
				{#each services.timers as timer (timer.id)}
					{@const hold = timerHold(timer)}
					<li class="row">
						<span class="dot" aria-hidden="true" style:background={TIMER_TONE[timer.state]}></span>
						<span class="name-what">
							<span class="name">{timer.id}<span class="visually-hidden">, {timer.state}</span></span>
							<span class="what">{timer.what}</span>
						</span>
						<span
							class="last"
							data-failed={timer.last_result === 'failure'}
							title={timer.last_at ? fullTime(timer.last_at) : undefined}>{lastOf(timer)}</span
						>
						<span class="next">{nextOf(timer)}</span>
						<span class="buttons">
							<ActionButton blocked={timerBlocked(timer, 'timer.run')} onclick={() => requests.run(timerRun(timer))}
								>Run now<span class="visually-hidden"> {timer.id}</span></ActionButton
							>
							<ActionButton blocked={timerBlocked(timer, hold.kind)} onclick={() => requests.run(hold)}
								>{hold.kind.endsWith('resume') ? 'Resume' : 'Pause'}<span class="visually-hidden"> {timer.id}</span></ActionButton
							>
						</span>
					</li>
				{/each}
			</ul>
		{/if}
	</Panel>

	<div class="columns">
		<div class="col">
			<Panel title="Containers" note="compose project of the hub" flush>
				{#if !overview}
					<p class="empty">The probe does not list them.</p>
				{:else if overview.docker_error}
					<p class="empty form-error" role="alert">Docker did not answer: {overview.docker_error}</p>
				{:else if services_.length === 0}
					<p class="empty">No container of the project.</p>
				{:else}
					<ul class="rows">
						{#each services_ as { container } (container.name)}
							{@const target = restartTarget(container)}
							<li class="row">
								<span
									class="dot"
									aria-hidden="true"
									style:background={container.state === 'running' ? 'var(--ok-dot)' : 'var(--warn-dot)'}
								></span>
								<span class="name grow mono-small">{container.name}</span>
								<span class="next">{container.state === 'running' ? `up ${upFor(container)}` : container.state}</span>
								<span class="buttons">
									<LinkButton
										size="sm"
										href="{resolve('/machine/logs')}?logs={encodeURIComponent(container.name)}"
										aria-label="Logs of {container.name}">Logs</LinkButton
									>
									{#if target}
										<ActionButton
											variant="destructive"
											blocked={requests.blocked('container.restart')}
											onclick={() => requests.run(restart(container.name, target))}
											>Restart…<span class="visually-hidden"> {target}</span></ActionButton
										>
									{/if}
								</span>
							</li>
						{/each}
					</ul>
				{/if}
				{#snippet footer()}<a href={resolve('/machine/containers')}>Every container, with the worlds and their memory</a
					>{/snippet}
			</Panel>
		</div>

		<div class="col">
			<Panel title="Sites" flush>
				{#snippet aside()}
					<ActionButton variant="destructive" blocked={requests.blocked('cache.purge')} onclick={() => requests.run(PURGE)}
						>Purge the Cloudflare cache…</ActionButton
					>
				{/snippet}
				{#if servicesError || !services}
					<p class="empty">{servicesError ? 'Not known.' : 'Loading…'}</p>
				{:else if services.sites.length === 0}
					<p class="empty">The hub tells no site.</p>
				{:else}
					<ul class="rows">
						{#each services.sites as site (site.id)}
							{@const checked = probeSites.get(site.url.replace(/\/$/, ''))}
							<li class="row">
								<span
									class="dot"
									aria-hidden="true"
									style:background={site.status === null ? 'var(--off-dot)' : site.status >= 200 && site.status < 400 ? 'var(--ok-dot)' : 'var(--danger-dot)'}
								></span>
								<span class="name-what grow">
									<span class="name">{SITE_NAME[site.id] ?? site.id}<span class="visually-hidden">{site.status === null ? ', not checked' : `, answered ${site.status}`}</span></span>
									<a class="what" href={site.url} target="_blank" rel="noopener noreferrer">{site.url.replace(/^https?:\/\//, '')}</a>
								</span>
								<span class="next" title={site.built_at ? fullTime(site.built_at) : undefined}
									>{builtOf(site)}{site.status !== null && site.status >= 400 ? ` · answers ${site.status}` : checked?.ms ? ` · ${checked.ms} ms` : ''}</span
								>
								{#if REBUILDS.includes(site.id)}
									<ActionButton blocked={requests.blocked('sites.rebuild')} onclick={() => requests.run(rebuild(site.id))}
										>Rebuild<span class="visually-hidden"> {site.id}</span></ActionButton
									>
								{/if}
							</li>
						{/each}
					</ul>
				{/if}
				{#snippet footer()}
					<ActionButton blocked={requests.blocked('sites.rebuild')} onclick={() => requests.run(rebuild('all'))}
						>Rebuild all three</ActionButton
					>
				{/snippet}
			</Panel>
		</div>
	</div>

	{#if machine && host?.memory}
		<Panel title="Memory, by what uses it" note="{bytes(memoryUsed)} used of {bytes(memoryTotal)}">
			<div
				class="budget"
				role="img"
				aria-label="Memory in use: {slices.map((slice) => `${slice.label} ${bytes(slice.bytes)}`).join(', ')}, {bytes(memoryTotal - memoryUsed)} free"
			>
				{#each slices as slice (slice.label)}
					<div style:flex="0 0 {(percent(slice.bytes, memoryTotal) * 100).toFixed(2)}%" style:background={slice.color}></div>
				{/each}
			</div>
			<ul class="legend">
				{#each slices as slice (slice.label)}
					<li><span class="swatch" aria-hidden="true" style:background={slice.color}></span>{slice.label} · {bytes(slice.bytes)}</li>
				{/each}
			</ul>
			<p class="muted estimate">
				{#if estimate}
					If every slot were taken ({machine.slots.official} on the official server, {plural(machine.slots.realms, 'realm')})
					it would need about {bytes(estimate.need)} of {bytes(memoryTotal)}, counting each world as much as those running
					now{#if estimate.guessed}&nbsp;(one kind runs no world: taken as the other){/if}.
					{#if estimate.need < memoryTotal * 0.8}There is room to raise the limits.{:else if estimate.need < memoryTotal}It fits, with little to spare.{:else}That is more than the machine has: keep the limits.{/if}
					A world grows with what its players explore: a guess, not a promise.
				{:else}
					No world runs now: nothing to estimate a full machine from ({machine.slots.official} slots on the official
					server, {plural(machine.slots.realms, 'realm')}).
				{/if}
			</p>
		</Panel>
	{/if}

	{#if overview && backups}
		<Panel title="Backups">
			{#if backups.error}
				<p class="form-error" role="alert">The probe cannot read {backups.dir}: {backups.error}</p>
			{:else if !lastBackup}
				<p class="muted">No dump of the database yet: is rustcraft-backup.timer installed?</p>
			{:else}
				<p class="strong">
					<Time at={lastBackup.modified} /> · {bytes(lastBackup.size)} ·
					{lastBackup.kind === 'update' ? 'before an update' : 'the database'}
				</p>
				<p class="muted">
					{plural(daily.length, 'daily dump')} kept, one a night. They hold the database only: the worlds of
					realms and of the official server are not in them.
				</p>
			{/if}
			{#snippet footer()}<span class="mono-small">{backups.dir}</span>{/snippet}
		</Panel>
	{/if}

	<LiveFeed limit={12} note="every action of Ship and Machine, as it runs" />
</div>

<style>
	.gauges {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
		gap: 12px;
	}
	.rows {
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px 12px;
		padding: 12px 16px;
		border-bottom: 1px solid var(--line-soft);
		font-size: 14px;
	}
	.dot {
		width: 10px;
		height: 10px;
		flex: none;
	}
	.name-what {
		flex: 1 1 200px;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 3px;
	}
	.grow {
		flex: 1 1 160px;
		min-width: 0;
		white-space: normal;
		overflow-wrap: anywhere;
	}
	.name {
		font-size: 15px;
		color: var(--fg-strong);
	}
	.what {
		font-size: var(--size-detail);
		color: var(--faint);
		overflow-wrap: anywhere;
	}
	a.what {
		color: var(--link);
	}
	.last {
		flex: 0 1 220px;
		min-width: 0;
		color: var(--fg-2);
		overflow-wrap: anywhere;
	}
	.last[data-failed='true'] {
		color: var(--danger);
	}
	.next {
		flex: 0 1 150px;
		color: var(--muted);
	}
	.buttons {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}
	.columns {
		display: flex;
		flex-wrap: wrap;
		gap: 16px;
		align-items: flex-start;
	}
	.col {
		flex: 1 1 440px;
		min-width: 0;
	}
	.budget {
		display: flex;
		gap: 2px;
		height: 26px;
		overflow: hidden;
		background: var(--chart-track);
	}
	.legend {
		display: flex;
		flex-wrap: wrap;
		gap: 6px 22px;
		margin: 12px 0 0;
		padding: 0;
		list-style: none;
		font-size: 13px;
		color: var(--fg-2);
	}
	.swatch {
		display: inline-block;
		width: 9px;
		height: 9px;
		margin-right: 7px;
		flex: none;
	}
	.estimate {
		margin: 10px 0 0;
		font-size: 13px;
	}
	.strong {
		font-weight: 500;
	}
</style>
