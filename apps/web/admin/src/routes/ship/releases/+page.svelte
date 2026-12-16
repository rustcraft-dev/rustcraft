<!-- Ship › Releases: dl.rustcraft.dev, what the launcher installs. The two channels (stable and
     nightly) with their actions: a new release made from a nightly, a withdrawal and its
     restore, the nightly started, taken back, paused or resumed; the build under way; every
     release; the space they take and forge-gc; who plays what; the actions of the page as they
     run. GET /v1/admin/forge (/ship/forge redirects here). -->
<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { Button, Chip, LinkButton, PageHeader, Panel, Pill, Table, type Tone } from '#lib/ui/index.ts';
	import { messageOf } from '#lib/api/index.ts';
	import { short } from '#lib/api/releases.ts';
	import { bytes } from '#lib/api/machine.ts';
	import { forgeApi, type BuildRun, type ForgeChannel, type ForgePage, type ForgeRelease } from '#lib/api/forge.ts';
	import ActionButton from '#lib/components/ActionButton.svelte';
	import LiveFeed from '#lib/components/LiveFeed.svelte';
	import ReleaseDialog from '#lib/components/ReleaseDialog.svelte';
	import RunProgress from '#lib/components/RunProgress.svelte';
	import { releaseKey } from '#lib/forge.ts';
	import { fullTime, sinceNow, when } from '#lib/format.ts';
	import { onTopics } from '#lib/live.svelte.ts';
	import { PLATFORMS, runTitle, versionLabel } from '#lib/releases.ts';
	import { requests, useRequests, type ActionAsk } from '#lib/requests.svelte.ts';

	let data = $state<ForgePage | null>(null);
	let loading = $state(false);
	let error = $state<string | null>(null);
	let now = $state(Date.now() / 1000);

	let latest = 0;
	async function load() {
		const ticket = ++latest;
		loading = true;
		try {
			const next = await forgeApi.forge();
			if (ticket !== latest) return;
			data = next;
			error = null;
		} catch (failure) {
			if (ticket === latest) error = messageOf(failure);
		} finally {
			if (ticket === latest) loading = false;
		}
	}
	onMount(() => {
		load();
		// a build's durations move on; GitHub is read again while one runs
		const timer = setInterval(() => {
			now = Date.now() / 1000;
			if (building) load();
		}, 30_000);
		return () => clearInterval(timer);
	});
	onTopics(['actions', 'update'], load);
	useRequests();

	const stable = $derived(data?.channels.find((channel) => channel.name === 'stable') ?? null);
	const nightly = $derived(data?.channels.find((channel) => channel.name === 'nightly') ?? null);
	const nightlies = $derived(
		(data?.releases ?? []).filter((release) => release.channel === 'nightly' && release.state !== 'withdrawn')
	);
	/** The release a channel installs. */
	function first(channel: ForgeChannel | null): ForgeRelease | null {
		if (!channel?.version) return null;
		return data?.releases.find((release) => release.channel === channel.name && release.version === channel.version) ?? null;
	}
	function gamesOn(release: ForgeRelease | null): number | null {
		if (!release?.protocol || !data?.protocols) return null;
		return data.protocols.find((protocol) => protocol.id === release.protocol?.id)?.games ?? 0;
	}

	// The build under way, or the last one that ended badly, until dismissed
	const DISMISSED = 'admin-releases-dismissed';
	let dismissed = $state<number[]>([]);
	onMount(() => {
		try {
			dismissed = JSON.parse(localStorage.getItem(DISMISSED) ?? '[]');
		} catch {
			dismissed = [];
		}
	});
	function dismiss(run: BuildRun) {
		dismissed = [...dismissed.slice(-20), run.id];
		try {
			localStorage.setItem(DISMISSED, JSON.stringify(dismissed));
		} catch {
			// kept for this visit only
		}
	}
	const runs = $derived([data?.runs?.release, data?.runs?.nightly].filter((run): run is BuildRun => !!run));
	const building = $derived(runs.some((run) => run.state === 'running'));
	const shownRuns = $derived(
		runs.filter(
			(run) =>
				run.state === 'running' ||
				// a release that ended, a nightly that failed: until dismissed, for a day
				((run.workflow === 'release' || run.state === 'failure') &&
					!dismissed.includes(run.id) &&
					now - (run.updated_at ?? 0) < 86_400)
		)
	);
	const releaseRunning = $derived(data?.runs?.release?.state === 'running');

	// The actions, with the words their dialogs say
	function withdraw(release: ForgeRelease): ActionAsk {
		const label = versionLabel(release.version);
		return {
			kind: 'forge.withdraw',
			target: release.version,
			title: `Withdraw ${label}?`,
			description: `The CI writes the ${release.channel} channel again without ${label}. Launchers stop offering it; those that installed it keep it. Restore puts it back.`,
			confirmLabel: 'Withdraw'
		};
	}
	function restore(release: ForgeRelease): ActionAsk {
		const label = versionLabel(release.version);
		return {
			kind: 'forge.restore',
			target: release.version,
			title: `Restore ${label}?`,
			description: `The CI lists ${label} in the ${release.channel} channel again, in its place by date.`,
			confirmLabel: 'Restore',
			destructive: false
		};
	}
	function backBefore(release: ForgeRelease): ActionAsk {
		return {
			...withdraw(release),
			title: 'Back to the nightly before?',
			description: `The CI withdraws ${versionLabel(release.version)} from the nightly channel: the one before becomes the newest. To stay there until a fix is on main, pause the nightly too.`,
			confirmLabel: 'Go back'
		};
	}
	function cancel(run: BuildRun): ActionAsk {
		return {
			kind: 'release.cancel',
			target: String(run.id),
			title: 'Cancel the build?',
			description:
				run.workflow === 'release'
					? 'GitHub stops the run. What it published stays; a version already tagged keeps its tag, so the next try takes the next number.'
					: 'GitHub stops the nightly. Nothing is published unless it already was.',
			confirmLabel: 'Cancel the build'
		};
	}
	function rerun(run: BuildRun): ActionAsk {
		return {
			kind: 'release.rerun',
			target: String(run.id),
			title: 'Rerun the failed jobs?',
			description: `GitHub runs again the jobs of ${runTitle(run.title)} that failed, and those after them.`,
			confirmLabel: 'Rerun the failed jobs'
		};
	}
	const NIGHTLY: ActionAsk = {
		kind: 'nightly.start',
		title: 'Start a nightly?',
		description: 'GitHub builds a nightly of main for every platform and publishes it to the nightly channel.',
		confirmLabel: 'Start a nightly'
	};
	const paused = $derived(data?.nightly?.paused ?? null);
	const PAUSE: ActionAsk = {
		kind: 'nightly.pause',
		title: 'Pause the nightly?',
		description: 'GitHub disables nightly.yml: no nightly is built, by the clock or by Check, until it is resumed.',
		confirmLabel: 'Pause the nightly'
	};
	const RESUME: ActionAsk = {
		kind: 'nightly.resume',
		title: 'Resume the nightly?',
		description: 'GitHub enables nightly.yml again: the next green Check of main builds one.',
		confirmLabel: 'Resume the nightly'
	};
	const GC_PREVIEW: ActionAsk = {
		kind: 'forge.gc',
		target: 'dry-run',
		title: 'Preview forge-gc?',
		description: 'forge-gc lists what no channel keeps, without removing anything.',
		confirmLabel: 'Preview forge-gc'
	};
	const GC_RUN: ActionAsk = {
		kind: 'forge.gc',
		target: 'run',
		title: 'Run forge-gc?',
		description: 'forge-gc removes the releases and the files that no channel keeps any more. They cannot be restored.',
		confirmLabel: 'Run forge-gc'
	};

	// New release
	let releasing = $state(false);
	const releaseBlocked = $derived(
		releaseRunning
			? 'A release is building: one at a time.'
			: !data?.next
				? 'GitHub did not tell the versions released: the hub cannot propose a number.'
				: nightlies.length === 0
					? 'No nightly in its channel to make a release from.'
					: requests.blocked('release.start')
	);
	// ?new=1 (the palette's New release) opens the window once the page knows enough
	$effect(() => {
		if (data?.next && page.url.searchParams.get('new') === '1' && !releasing && !releaseBlocked) {
			releasing = true;
			const url = new URL(page.url.href);
			url.searchParams.delete('new');
			goto(url.pathname + url.search, { replaceState: true });
		}
	});

	// The table
	type Filter = 'all' | 'stable' | 'nightly' | 'withdrawn';
	let filter = $state<Filter>('all');
	const rows = $derived(
		(data?.releases ?? []).filter((release) =>
			filter === 'all' ? true : filter === 'withdrawn' ? release.state === 'withdrawn' : release.channel === filter
		)
	);
	const STATE_TONE: Record<string, Tone> = { current: 'ok', kept: 'off', withdrawn: 'danger', expiring: 'warn' };
	function stateWord(release: ForgeRelease): string {
		if (release.state === 'expiring' && release.expires_at) return `expires ${sinceNow(release.expires_at)}`;
		return release.state;
	}
	function versionHref(release: ForgeRelease): string {
		return `${resolve('/ship/releases/[version]', { version: release.version })}?channel=${release.channel}`;
	}
	function runTone(run: BuildRun): Tone {
		return run.state === 'running' ? 'info' : run.state === 'success' ? 'ok' : run.state === 'failure' ? 'danger' : 'warn';
	}
	function runWord(run: BuildRun): string {
		if (run.state === 'running') return run.started_at ? `running · since ${when(run.started_at)}` : 'waiting for a runner';
		if (run.state === 'success') return run.workflow === 'release' ? 'published' : 'done';
		if (run.state === 'failure') {
			const failed = run.jobs.filter((job) => job.state === 'failure').map((job) => job.name);
			return failed.length ? `failed: ${failed.join(', ')}` : 'failed';
		}
		return run.state ?? 'ended';
	}

	const storage = $derived(data?.storage ?? null);
	const split = $derived.by(() => {
		if (!storage) return null;
		const known = storage.stable_bytes + storage.nightly_bytes;
		if (known === 0) return { stable: 0, nightly: 0 };
		return { stable: storage.stable_bytes / known, nightly: storage.nightly_bytes / known };
	});
	const protocolOf = $derived.by(() => {
		// the newest release of each protocol, to name it
		const named = new Map<number, string>();
		for (const release of data?.releases ?? [])
			if (release.protocol && !named.has(release.protocol.id)) named.set(release.protocol.id, versionLabel(release.version));
		return named;
	});
</script>

<svelte:head>
	<title>Releases · rustcraft hub admin</title>
</svelte:head>

<div class="page">
	<PageHeader
		eyebrow="Ship"
		mode="ship"
		title="Releases"
		subtitle="{data?.url.replace(/^https?:\/\//, '') ?? 'dl.rustcraft.dev'}: what the launcher installs. Make a stable release from a nightly, follow its build, withdraw or restore a version, drive the nightly."
	>
		{#snippet actions()}
			<Button onclick={load} disabled={loading} title="The hub checks each channel's signature as it reads it"
				>Verify signatures</Button
			>
		{/snippet}
	</PageHeader>

	{#if error}
		<p class="card form-error" role="alert">{error}</p>
	{/if}
	{#if data && (!data.reachable || data.stale)}
		<p class="card stale-note" role="status">
			{data.reachable
				? 'The Forge did not answer this time: what follows is its last known state.'
				: `The hub cannot reach ${data.url}.`}
		</p>
	{/if}
	{#if data && data.reachable && (data.next === null || data.runs === null)}
		<p class="card stale-note" role="status">
			GitHub did not answer: the builds, the next number and the notes are unknown, and New release waits for it.
		</p>
	{/if}

	{#if data}
		<section class="channels" aria-label="Channels">
			{#each [stable ?? { name: 'stable' }, nightly ?? { name: 'nightly' }] as channel (channel.name)}
				{@const known = 'version' in channel ? (channel as ForgeChannel) : null}
				{@const release = first(known)}
				{@const games = gamesOn(release)}
				<section class="channel card" data-channel={channel.name} aria-labelledby="channel-{channel.name}">
					<header>
						<h2 id="channel-{channel.name}"><span class="dot" aria-hidden="true"></span>{channel.name}</h2>
						{#if known}
							<span class="signed" data-signed={known.signed}>{known.signed ? 'signed · ed25519' : 'signature does not check'}</span>
						{/if}
					</header>
					<div class="channel-body">
						{#if known?.version}
							<a class="version" href={release ? versionHref(release) : undefined}>{versionLabel(known.version)}</a>
							<span class="muted"
								>{known.published_at === null ? 'Published' : `Published ${when(known.published_at)}`} · kept {known.keeps}{release?.protocol
									? ` · protocol ${release.protocol.id}`
									: ''}{games !== null ? ` · ${games} ${games === 1 ? 'game' : 'games'} in 30 days` : ''}</span
							>
							<ul class="platforms" aria-label="Platforms">
								{#each PLATFORMS as platform (platform)}
									{@const has = known.platforms.includes(platform)}
									<li data-missing={!has || undefined}>{platform}{has ? '' : ' missing'}</li>
								{/each}
							</ul>
						{:else}
							<span class="muted">Nothing in this channel.</span>
						{/if}
						<div class="buttons">
							{#if channel.name === 'stable'}
								<ActionButton variant="solid" blocked={releaseBlocked} onclick={() => (releasing = true)}>New release…</ActionButton>
								{#if release}
									<ActionButton variant="destructive" blocked={requests.blocked('forge.withdraw')} onclick={() => requests.run(withdraw(release))}
										>Withdraw {versionLabel(release.version)}…</ActionButton
									>
								{/if}
							{:else}
								<ActionButton
									blocked={data.runs?.nightly?.state === 'running' ? 'A nightly is building.' : requests.blocked('nightly.start')}
									onclick={() => requests.run(NIGHTLY)}>Start a nightly</ActionButton
								>
								{#if release && nightlies.length > 1}
									<ActionButton variant="destructive" blocked={requests.blocked('forge.withdraw')} onclick={() => requests.run(backBefore(release))}
										>Back to the one before…</ActionButton
									>
								{/if}
								{#if paused !== null}
									<ActionButton
										blocked={requests.blocked(paused ? 'nightly.resume' : 'nightly.pause')}
										onclick={() => requests.run(paused ? RESUME : PAUSE)}>{paused ? 'Resume the nightly' : 'Pause the nightly'}</ActionButton
									>
								{/if}
							{/if}
						</div>
						{#if channel.name === 'nightly'}
							{#if paused}
								<p class="muted line" data-tone="warn">Paused: no nightly is built until it is resumed.</p>
							{:else if data.nightly?.idle}
								{@const idle = data.nightly.idle}
								<p class="muted line">
									The last run{idle.at ? `, ${when(idle.at)},` : ''} built nothing: {idle.reason ?? 'its plan gave no reason'}.
									<a href={idle.url} target="_blank" rel="noreferrer">The run ↗</a>
								</p>
							{/if}
						{/if}
					</div>
				</section>
			{/each}
		</section>

		{#each shownRuns as run (run.id)}
			<Panel title={runTitle(run.title)} label="The build of {runTitle(run.title)}">
				{#snippet aside()}
					<div class="buttons tight">
						<Pill tone={runTone(run)}>{runWord(run)}</Pill>
						<LinkButton href={run.url} external>The run on GitHub</LinkButton>
						{#if run.state === 'running'}
							<ActionButton variant="destructive" blocked={requests.blocked('release.cancel')} onclick={() => requests.run(cancel(run))}
								>Cancel…</ActionButton
							>
						{:else}
							{#if run.state === 'failure'}
								<ActionButton blocked={requests.blocked('release.rerun')} onclick={() => requests.run(rerun(run))}
									>Re-run failed jobs</ActionButton
								>
							{/if}
							<Button onclick={() => dismiss(run)}>Dismiss</Button>
						{/if}
					</div>
				{/snippet}
				<RunProgress jobs={run.jobs} {now} />
				<p class="muted note">
					{run.workflow === 'release'
						? 'At its end the stable channel lists it, the server image :latest moves to it, and the hub rebuilds the site.'
						: 'At its end the nightly channel lists it.'} Commit {short(run.sha)}.
				</p>
			</Panel>
		{/each}

		<Panel title="Releases" count={data.releases.length} flush>
			{#snippet aside()}
				<div class="filters" role="group" aria-label="Show">
					{#each [['all', 'All'], ['stable', 'Stable'], ['nightly', 'Nightly'], ['withdrawn', 'Withdrawn']] as const as [id, label] (id)}
						<Chip color="var(--mode-ship)" pressed={filter === id} onclick={() => (filter = id)}>{label}</Chip>
					{/each}
				</div>
			{/snippet}
			{#if rows.length === 0}
				<p class="empty">{data.releases.length === 0 ? 'No release on the Forge yet.' : 'No release here.'}</p>
			{:else}
				<Table label="Releases" minWidth={960}>
					<thead>
						<tr>
							<th scope="col">Version</th>
							<th scope="col">Channel</th>
							<th scope="col">Commit</th>
							<th scope="col">Published</th>
							<th scope="col" class="num">Size</th>
							<th scope="col" class="num">New bytes</th>
							<th scope="col">Platforms</th>
							<th scope="col">State</th>
							<th scope="col"><span class="visually-hidden">Actions</span></th>
						</tr>
					</thead>
					<tbody>
						{#each rows as release (releaseKey(release))}
							<tr>
								<th scope="row" class="strong"><a href={versionHref(release)}>{versionLabel(release.version)}</a></th>
								<td data-channel={release.channel} class="channel-name">{release.channel}</td>
								<td class="sha">{short(release.sha)}</td>
								<td class="nowrap" title={fullTime(release.published_at)}>{when(release.published_at)}</td>
								<td class="num nowrap">{bytes(release.bytes)}</td>
								<td class="num nowrap">{bytes(release.new_bytes)}</td>
								<td class="nowrap">{release.platforms.length} of {PLATFORMS.length}</td>
								<td class="nowrap" data-tone={STATE_TONE[release.state] ?? 'off'}>{stateWord(release)}</td>
								<td class="actions">
									{#if release.state === 'withdrawn'}
										<ActionButton blocked={requests.blocked('forge.restore')} onclick={() => requests.run(restore(release))}>Restore…</ActionButton>
									{:else}
										<ActionButton variant="destructive" blocked={requests.blocked('forge.withdraw')} onclick={() => requests.run(withdraw(release))}
											>Withdraw…</ActionButton
										>
									{/if}
								</td>
							</tr>
						{/each}
					</tbody>
				</Table>
			{/if}
		</Panel>

		<div class="columns">
			<div class="wide">
				<Panel title="Storage" note={storage?.disk_free != null ? `${bytes(storage.disk_free)} free on the VPS` : undefined}>
					{#if !storage || !split}
						<p class="muted">The machine's probe did not tell the size of the Forge.</p>
					{:else}
						<div
							class="bar"
							role="img"
							aria-label="Of {bytes(storage.bytes)}: stable {bytes(storage.stable_bytes)}, nightlies {bytes(storage.nightly_bytes)}"
						>
							<div class="seg stable" style:flex-basis="{(split.stable * 100).toFixed(1)}%"></div>
							<div class="seg nightly" style:flex-basis="{(split.nightly * 100).toFixed(1)}%"></div>
						</div>
						<dl class="figures">
							<div><dt>Stable</dt><dd>{bytes(storage.stable_bytes)}</dd></div>
							<div><dt>Nightlies ({nightly?.keeps ?? '14 days'})</dt><dd>{bytes(storage.nightly_bytes)}</dd></div>
							<div><dt>Freed by forge-gc</dt><dd>{bytes(data.gc?.last_freed)}</dd></div>
						</dl>
						<p class="muted note">
							{bytes(storage.bytes)} in {storage.blobs} files, each stored once by its SHA-256. A release adds only the files
							that changed since the one before: the column “New bytes”.
						</p>
					{/if}
					<p class="muted note">
						forge-gc: {data.gc?.last_run_at ? `last run ${sinceNow(data.gc.last_run_at)}` : 'never run'}{data.gc?.next_at
							? `, next ${sinceNow(data.gc.next_at)}`
							: ''}.
					</p>
					<div class="buttons">
						<ActionButton blocked={requests.blocked('forge.gc')} onclick={() => requests.run(GC_PREVIEW)}>Preview forge-gc</ActionButton>
						<ActionButton variant="destructive" blocked={requests.blocked('forge.gc')} onclick={() => requests.run(GC_RUN)}
							>Run forge-gc…</ActionButton
						>
					</div>
				</Panel>
			</div>
			<div class="narrow">
				<Panel title="Who plays what" note="games seen in 30 days" flush>
					{#if !data.protocols || data.protocols.length === 0}
						<p class="empty">No game seen.</p>
					{:else}
						<ul class="protocols">
							{#each data.protocols as protocol (protocol.id)}
								<li>
									<span>protocol {protocol.id}{protocolOf.has(protocol.id) ? ` · ${protocolOf.get(protocol.id)}` : ''}</span>
									<span class="fg-2">{protocol.games} {protocol.games === 1 ? 'game' : 'games'}</span>
								</li>
							{/each}
						</ul>
					{/if}
					{#snippet footer()}From the hub's sessions. Cloudflare keeps /v1/blobs/* for a year; manifests are never cached.{/snippet}
				</Panel>
			</div>
		</div>

		<LiveFeed kinds={['forge.', 'nightly.', 'release.', 'sites.']} note="the actions of this page, as they run" />

		{#if data.next}
			<ReleaseDialog bind:open={releasing} {nightlies} releases={data.releases} next={data.next} blocked={releaseBlocked} ondone={load} />
		{/if}
	{:else if !error}
		<p class="muted" aria-live="polite">Loading…</p>
	{/if}
</div>

<style>
	.stale-note {
		color: var(--warn);
		border-style: dashed;
	}
	.channels {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 320px), 1fr));
		gap: 16px;
	}
	.channel {
		--channel: var(--ok-dot);
		box-shadow: inset 0 4px 0 var(--channel);
	}
	.channel[data-channel='nightly'] {
		--channel: var(--mode-realms);
	}
	.channel header {
		display: flex;
		flex-wrap: wrap;
		justify-content: space-between;
		align-items: center;
		gap: 6px 12px;
	}
	.channel h2 {
		display: flex;
		align-items: center;
		gap: 10px;
		margin: 0;
		font-size: 17px;
		font-weight: normal;
	}
	.dot {
		width: 10px;
		height: 10px;
		background: var(--channel);
	}
	.signed {
		font-size: 13px;
		color: var(--faint);
	}
	.signed[data-signed='false'] {
		color: var(--danger);
	}
	.channel-body {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}
	.version {
		font-size: 28px;
		color: var(--fg-strong);
		overflow-wrap: anywhere;
	}
	.platforms {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.platforms li {
		padding: 2px 8px;
		font-size: var(--size-detail);
		color: var(--fg-2);
		background: var(--bg);
		border: 2px solid var(--line-soft);
	}
	.platforms li[data-missing] {
		color: var(--warn);
		border-color: var(--warn-line);
		border-style: dashed;
	}
	.buttons {
		display: flex;
		flex-wrap: wrap;
		gap: 10px;
		padding-top: 4px;
	}
	.buttons.tight {
		align-items: center;
		padding-top: 0;
	}
	.line {
		margin: 0;
		line-height: 1.5;
	}
	.filters {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}
	.channel-name {
		color: var(--ok);
	}
	.channel-name[data-channel='nightly'] {
		color: var(--mode-realms);
	}
	.sha {
		color: var(--link);
		font-family: var(--mono);
	}
	.strong {
		color: var(--fg-strong);
		font-weight: normal;
	}
	.strong a {
		color: inherit;
	}
	[data-tone='ok'] {
		color: var(--ok);
	}
	[data-tone='warn'] {
		color: var(--warn);
	}
	[data-tone='danger'] {
		color: var(--danger);
	}
	[data-tone='off'] {
		color: var(--fg-2);
	}
	.columns {
		display: flex;
		flex-wrap: wrap;
		gap: 16px;
		align-items: flex-start;
	}
	.wide {
		flex: 1 1 440px;
		min-width: 0;
	}
	.narrow {
		flex: 1 1 320px;
		min-width: 0;
	}
	.bar {
		display: flex;
		height: 22px;
		background: var(--bg);
		border: 2px solid var(--line-soft);
	}
	.seg {
		flex-grow: 0;
		flex-shrink: 0;
	}
	.seg.stable {
		background: var(--accent);
	}
	.seg.nightly {
		background: var(--mode-realms);
	}
	.figures {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(110px, 1fr));
		gap: 10px;
		margin: 14px 0 0;
	}
	.figures dt {
		font-size: var(--size-detail);
		letter-spacing: 0.08em;
		text-transform: uppercase;
		color: var(--faint);
	}
	.figures dd {
		margin: 4px 0 0;
		font-size: 20px;
	}
	.note {
		margin: 12px 0 0;
		line-height: 1.5;
	}
	.protocols {
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.protocols li {
		display: flex;
		justify-content: space-between;
		gap: 12px;
		padding: 12px 16px;
		border-bottom: 1px solid var(--line-soft);
	}
	.fg-2 {
		color: var(--fg-2);
	}
</style>
