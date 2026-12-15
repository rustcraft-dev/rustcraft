<!-- Ship › Forge: dl.rustcraft.dev, what the launcher installs. The two channels with their
     actions (promote a nightly, withdraw a release, start a nightly), every release, the space
     they take and forge-gc, and which launchers players run. GET /v1/admin/forge; the launchers
     come from GET /v1/admin/ship, and the page shows without them. -->
<script lang="ts">
	import { onMount } from 'svelte';
	import { Button, Chip, PageHeader, Panel, Table, type Tone } from '#lib/ui/index.ts';
	import { messageOf } from '#lib/api/index.ts';
	import { short } from '#lib/api/releases.ts';
	import { bytes } from '#lib/api/machine.ts';
	import { forgeApi, type ForgeChannel, type ForgePage, type ForgeRelease } from '#lib/api/forge.ts';
	import { shipApi, type ShipPlayers } from '#lib/api/ship.ts';
	import ActionButton from '#lib/components/ActionButton.svelte';
	import LiveFeed from '#lib/components/LiveFeed.svelte';
	import { fullTime, sinceNow, when } from '#lib/format.ts';
	import { onTopics } from '#lib/live.svelte.ts';
	import { useCommands } from '#lib/palette.svelte.ts';
	import { requests, useRequests, type ActionAsk } from '#lib/requests.svelte.ts';

	let data = $state<ForgePage | null>(null);
	let players = $state<ShipPlayers | null>(null);
	let loading = $state(false);
	let error = $state<string | null>(null);

	let latest = 0;
	async function load() {
		const ticket = ++latest;
		loading = true;
		const [forge, ship] = await Promise.allSettled([forgeApi.forge(), shipApi.ship()]);
		if (ticket !== latest) return;
		if (forge.status === 'fulfilled') {
			data = forge.value;
			error = null;
		} else {
			error = messageOf(forge.reason);
		}
		players = ship.status === 'fulfilled' ? ship.value.players : null;
		loading = false;
	}
	onMount(load);
	onTopics(['actions', 'update'], load);
	useRequests();

	const stable = $derived(data?.channels.find((channel) => channel.name === 'stable') ?? null);
	const nightly = $derived(data?.channels.find((channel) => channel.name === 'nightly') ?? null);

	// The actions, with the words their dialogs say
	function promote(version: string): ActionAsk {
		return {
			kind: 'forge.promote',
			target: version,
			title: `Promote ${version} to stable?`,
			description: `The CI signs ${version} and publishes it as the stable channel: every launcher on stable installs it at its next start, and new players get it.`,
			confirmLabel: 'Promote'
		};
	}
	function withdraw(version: string, channel: string): ActionAsk {
		return {
			kind: 'forge.withdraw',
			target: version,
			title: `Withdraw ${version}?`,
			description: `The CI takes ${version} out of the ${channel} channel, which goes back to the release before it. Launchers stop offering it; those that installed it keep it until the channel moves.`,
			confirmLabel: 'Withdraw'
		};
	}
	const NIGHTLY: ActionAsk = {
		kind: 'nightly.start',
		title: 'Start a nightly?',
		description: 'GitHub builds a nightly of main for every platform and publishes it to the Forge.',
		confirmLabel: 'Start a nightly'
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

	const promoteBlocked = $derived(
		!nightly ? 'No nightly is published to promote.' : requests.blocked('forge.promote')
	);

	useCommands('forge', () => [
		...(nightly
			? [{ id: 'forge:promote', label: `Promote ${nightly.version} to stable`, group: 'Forge', keywords: ['promote', 'stable', 'release'], run: () => requests.run(promote(nightly.version)) }]
			: []),
		{ id: 'forge:gc-preview', label: 'Preview forge-gc', group: 'Forge', keywords: ['gc', 'dry run', 'clean'], run: () => requests.run(GC_PREVIEW) }
	]);

	// The table of releases
	let filter = $state<'all' | 'stable' | 'nightly'>('all');
	const rows = $derived((data?.releases ?? []).filter((release) => filter === 'all' || release.channel === filter));

	const STATE_TONE: Record<string, Tone> = { current: 'ok', kept: 'off', withdrawn: 'danger', expiring: 'warn' };
	function stateWord(release: ForgeRelease): string {
		if (release.state === 'expiring' && release.expires_at) return `expires ${sinceNow(release.expires_at)}`;
		return release.state;
	}

	/** The action of a row: promote a nightly, withdraw what is published. */
	function rowAction(release: ForgeRelease): { label: string; ask: ActionAsk } | null {
		if (release.state === 'withdrawn') return null;
		if (release.channel === 'nightly' && release.state === 'current')
			return { label: 'Promote…', ask: promote(release.version) };
		return { label: 'Withdraw…', ask: withdraw(release.version, release.channel) };
	}

	function channelDetail(channel: ForgeChannel): string {
		return `Published ${when(channel.published_at)} · kept ${channel.keeps}`;
	}

	// Storage
	const storage = $derived(data?.storage ?? null);
	const split = $derived.by(() => {
		if (!storage) return null;
		const known = storage.stable_bytes + storage.nightly_bytes;
		if (known === 0) return { stable: 0, nightly: 0 };
		return { stable: storage.stable_bytes / known, nightly: storage.nightly_bytes / known };
	});
</script>

<svelte:head>
	<title>Forge · Rustcraft hub admin</title>
</svelte:head>

<div class="page">
	<PageHeader
		eyebrow="Ship"
		mode="ship"
		title="Forge"
		subtitle="{data?.url.replace(/^https?:\/\//, '') ?? 'dl.rustcraft.dev'}: what the launcher installs. Channels, releases, and the files behind them."
	>
		{#snippet actions()}
			<Button onclick={load} disabled={loading} title="The hub checks each channel's signature as it reads it"
				>Verify signatures</Button
			>
			<ActionButton blocked={requests.blocked('forge.gc')} onclick={() => requests.run(GC_PREVIEW)}>Preview forge-gc</ActionButton>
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

	{#if data}
		<section class="channels" aria-label="Channels">
			{#if data.channels.length === 0}
				<Panel title="No channel yet">
					<p class="muted">
						Nothing is published to the Forge yet: the next nightly is its first publication. The launcher
						reads its releases from GitHub until then.
					</p>
					<div class="buttons">
						<ActionButton blocked={requests.blocked('nightly.start')} onclick={() => requests.run(NIGHTLY)}>Start a nightly</ActionButton>
					</div>
				</Panel>
			{/if}
			{#each data.channels as channel (channel.name)}
				<section class="channel card" data-channel={channel.name} aria-labelledby="channel-{channel.name}">
					<header>
						<h2 id="channel-{channel.name}"><span class="dot" aria-hidden="true"></span>{channel.name}</h2>
						<span class="signed" data-signed={channel.signed}>{channel.signed ? 'signed · ed25519' : 'signature does not check'}</span>
					</header>
					<div class="channel-body">
						<span class="version">{channel.version}</span>
						<span class="muted">{channelDetail(channel)}</span>
						<ul class="platforms" aria-label="Platforms">
							{#each channel.platforms as platform (platform)}<li>{platform}</li>{/each}
						</ul>
						<div class="buttons">
							{#if channel.name === 'stable'}
								<ActionButton
									variant="solid"
									blocked={promoteBlocked}
									onclick={() => nightly && requests.run(promote(nightly.version))}>Promote a nightly…</ActionButton
								>
							{:else}
								<ActionButton blocked={requests.blocked('nightly.start')} onclick={() => requests.run(NIGHTLY)}>Start a nightly</ActionButton>
							{/if}
							<ActionButton
								variant="destructive"
								blocked={requests.blocked('forge.withdraw')}
								onclick={() => requests.run(withdraw(channel.version, channel.name))}
								>{channel.name === 'stable' ? `Withdraw ${channel.version}…` : 'Withdraw this nightly…'}</ActionButton
							>
						</div>
					</div>
				</section>
			{/each}
		</section>

		<Panel title="Releases" count={data.releases.length} flush>
			{#snippet aside()}
				<div class="filters" role="group" aria-label="Channel">
					{#each [['all', 'All'], ['stable', 'Stable'], ['nightly', 'Nightly']] as const as [id, label] (id)}
						<Chip color="var(--mode-ship)" pressed={filter === id} onclick={() => (filter = id)}>{label}</Chip>
					{/each}
				</div>
			{/snippet}
			{#if rows.length === 0}
				<p class="empty">{data.releases.length === 0 ? 'No release on the Forge yet.' : 'No release of this channel.'}</p>
			{:else}
				<Table label="Releases" minWidth={880}>
					<thead>
						<tr>
							<th scope="col">Version</th>
							<th scope="col">Channel</th>
							<th scope="col">Commit</th>
							<th scope="col">Published</th>
							<th scope="col" class="num">Size</th>
							<th scope="col" class="num">New bytes</th>
							<th scope="col">State</th>
							<th scope="col"><span class="visually-hidden">Actions</span></th>
						</tr>
					</thead>
					<tbody>
						{#each rows as release (release.version)}
							{@const action = rowAction(release)}
							<tr>
								<th scope="row" class="strong">{release.version}</th>
								<td data-channel={release.channel} class="channel-name">{release.channel}</td>
								<td class="sha">{short(release.sha)}</td>
								<td class="nowrap" title={fullTime(release.published_at)}>{when(release.published_at)}</td>
								<td class="num nowrap">{bytes(release.bytes)}</td>
								<td class="num nowrap">{bytes(release.new_bytes)}</td>
								<td class="nowrap" data-tone={STATE_TONE[release.state] ?? 'off'}>{stateWord(release)}</td>
								<td class="actions">
									{#if action}
										<ActionButton
											variant={action.ask.kind === 'forge.withdraw' ? 'destructive' : 'plain'}
											blocked={requests.blocked(action.ask.kind)}
											onclick={() => requests.run(action.ask)}>{action.label}</ActionButton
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
				<Panel title="Storage" note={storage ? `${bytes(storage.disk_free)} free on the VPS` : undefined}>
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
							{bytes(storage.bytes)} in {storage.blobs} files. Each file is stored once, by its SHA-256, compressed by
							zstd. A nightly adds only the files that changed since the one before: the column “New bytes” of the
							table.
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
				<Panel title="Who installs what" note="launchers seen today" flush>
					{#if !players || players.launchers.length === 0}
						<p class="empty">No launcher seen.</p>
					{:else}
						<ul class="launchers">
							{#each players.launchers as launcher (launcher.version)}
								<li><span>{launcher.version}</span><span class="fg-2">{launcher.count} {launcher.count === 1 ? 'player' : 'players'}</span></li>
							{/each}
						</ul>
					{/if}
					{#snippet footer()}Cloudflare keeps /v1/blobs/* for a year; manifests are never cached.{/snippet}
				</Panel>
			</div>
		</div>

		<LiveFeed kinds={['forge.', 'nightly.']} note="the actions of the Forge, as they run" />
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
		grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
		gap: 16px;
	}
	.channel {
		--channel: var(--ok-dot);
		box-shadow: inset 0 4px 0 var(--channel);
	}
	.channel[data-channel='nightly'] {
		--channel: var(--mode);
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
	.buttons {
		display: flex;
		flex-wrap: wrap;
		gap: 10px;
		padding-top: 4px;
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
		color: var(--mode);
	}
	.sha {
		color: var(--link);
		font-family: var(--mono);
	}
	.strong {
		color: var(--fg-strong);
		font-weight: normal;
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
		background: var(--mode);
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
	.launchers {
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.launchers li {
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
