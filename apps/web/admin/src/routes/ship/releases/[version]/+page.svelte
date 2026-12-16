<!-- Ship › Releases › a version: what it is (commit, protocol, world format, launcher), the
     archive of each platform on the Forge, what changed since the one before in its channel,
     its notes, and Withdraw or Restore. `?channel=` picks the channel of a version in both. -->
<script lang="ts">
	import { onMount } from 'svelte';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { LinkButton, PageHeader, Panel, Pill, Table, type Tone } from '#lib/ui/index.ts';
	import { messageOf } from '#lib/api/index.ts';
	import { short } from '#lib/api/releases.ts';
	import { bytes } from '#lib/api/machine.ts';
	import { forgeApi, type ForgePage, type ForgeRelease } from '#lib/api/forge.ts';
	import ActionButton from '#lib/components/ActionButton.svelte';
	import { noteBlocks, pickRelease, releaseBefore } from '#lib/forge.ts';
	import { fullTime, sinceNow, when } from '#lib/format.ts';
	import { onTopics } from '#lib/live.svelte.ts';
	import { PLATFORMS, sameProtocol, versionLabel } from '#lib/releases.ts';
	import { requests, useRequests, type ActionAsk } from '#lib/requests.svelte.ts';

	let data = $state<ForgePage | null>(null);
	let error = $state<string | null>(null);

	async function load() {
		try {
			data = await forgeApi.forge();
			error = null;
		} catch (failure) {
			error = messageOf(failure);
		}
	}
	onMount(load);
	onTopics(['actions', 'update'], load);
	useRequests();

	const version = $derived(page.params.version ?? '');
	const release = $derived(data ? pickRelease(data.releases, version, page.url.searchParams.get('channel')) : null);
	const before = $derived(data && release ? releaseBefore(data.releases, release) : null);
	const label = $derived(versionLabel(version));
	const blocks = $derived(release?.notes ? noteBlocks(release.notes) : []);

	const TONE: Record<string, Tone> = { current: 'ok', kept: 'off', withdrawn: 'danger', expiring: 'warn' };

	function ask(target: ForgeRelease): ActionAsk {
		return target.state === 'withdrawn'
			? {
					kind: 'forge.restore',
					target: target.version,
					title: `Restore ${label}?`,
					description: `The CI lists ${label} in the ${target.channel} channel again, in its place by date.`,
					confirmLabel: 'Restore',
					destructive: false
				}
			: {
					kind: 'forge.withdraw',
					target: target.version,
					title: `Withdraw ${label}?`,
					description: `The CI writes the ${target.channel} channel again without ${label}. Launchers stop offering it; those that installed it keep it. Restore puts it back.`,
					confirmLabel: 'Withdraw'
				};
	}

	function systemOf(key: string): string {
		return key.split('-')[0];
	}
	const compareUrl = $derived(
		release && before ? `https://github.com/rustcraft-dev/rustcraft/compare/${before.sha}...${release.sha}` : null
	);
	const protocolLine = $derived.by(() => {
		if (!release?.protocol) return 'Its protocol is not known.';
		if (!before?.protocol) return `Protocol ${release.protocol.id}.`;
		return sameProtocol(release.protocol, before.protocol)
			? `Protocol ${release.protocol.id}, as ${versionLabel(before.version)}: their games and servers play together.`
			: `Protocol ${before.protocol.id} → ${release.protocol.id}: games of ${versionLabel(before.version)} cannot join its servers.`;
	});
	const worldLine = $derived.by(() => {
		if (release?.world_format == null) return null;
		if (before?.world_format == null || before.world_format === release.world_format)
			return `World format ${release.world_format}.`;
		return `World format ${before.world_format} → ${release.world_format}: worlds it opens do not open in ${versionLabel(before.version)} again.`;
	});
</script>

<svelte:head>
	<title>{label} · Releases · rustcraft hub admin</title>
</svelte:head>

<div class="page">
	<div><LinkButton href={resolve('/ship/releases')} size="sm">← Releases</LinkButton></div>

	{#if error}
		<p class="card form-error" role="alert">{error}</p>
	{/if}

	{#if data && !release}
		<PageHeader eyebrow="Ship › Releases" mode="ship" title={label} subtitle="The Forge lists no such release." />
	{:else if release}
		<PageHeader
			eyebrow="Ship › Releases"
			mode="ship"
			title={label}
			subtitle="Commit {short(release.sha)} · published {when(release.published_at)}{release.protocol
				? ` · protocol ${release.protocol.id}`
				: ''}{release.world_format !== null ? ` · world format ${release.world_format}` : ''}{release.launcher
				? ` · launcher ${versionLabel(release.launcher)}`
				: ''} · {release.state === 'withdrawn'
				? 'withdrawn'
				: release.channel === 'stable'
					? 'kept forever'
					: release.expires_at
						? `leaves its channel ${sinceNow(release.expires_at)}`
						: 'kept 14 days'}"
		>
			{#snippet actions()}
				<Pill tone={TONE[release.state] ?? 'off'} size="lg">{release.channel} · {release.state}</Pill>
				<ActionButton
					variant={release.state === 'withdrawn' ? 'plain' : 'destructive'}
					blocked={requests.blocked(release.state === 'withdrawn' ? 'forge.restore' : 'forge.withdraw')}
					onclick={() => requests.run(ask(release))}>{release.state === 'withdrawn' ? 'Restore…' : 'Withdraw…'}</ActionButton
				>
			{/snippet}
		</PageHeader>

		<div class="columns">
			<div class="wide">
				<Panel title="Downloads" note="files of the Forge, checked by their SHA-256" flush>
					<Table label="Downloads" minWidth={520}>
						<tbody>
							{#each PLATFORMS as platform (platform)}
								{@const files = release.downloads.filter((download) => systemOf(download.platform) === platform)}
								{#if files.length === 0}
									<tr><th scope="row">{platform}</th><td class="muted">not built</td><td></td></tr>
								{:else}
									{#each files as file (file.platform)}
										<tr>
											<th scope="row">{platform}</th>
											<td>{#if file.url}<a class="file" href={file.url}>{file.name}</a>{:else}<span class="file">{file.name}</span>{/if}</td>
											<td class="num nowrap">{bytes(file.size)}</td>
										</tr>
									{/each}
								{/if}
							{/each}
							<tr>
								<th scope="row">launcher</th>
								<td colspan="2" class="muted">{release.launcher ? versionLabel(release.launcher) : 'none built with it'}</td>
							</tr>
						</tbody>
					</Table>
				</Panel>
			</div>
			<div class="narrow">
				<Panel title="Since the one before">
					<p class="line">
						{before ? `${versionLabel(before.version)}, ${when(before.published_at)} (${short(before.sha)})` : `The first of its channel the Forge lists.`}
					</p>
					<p class="muted line">{protocolLine}</p>
					{#if worldLine}<p class="muted line">{worldLine}</p>{/if}
					{#if compareUrl}<p class="line"><a href={compareUrl} target="_blank" rel="noreferrer">Compare on GitHub ↗</a></p>{/if}
					<p class="muted line" title={fullTime(release.published_at)}>Built {fullTime(release.published_at)}.</p>
				</Panel>
			</div>
		</div>

		<Panel title="Notes" note="what players read in the launcher and the game">
			{#if blocks.length === 0}
				<p class="muted">No notes in its manifest.</p>
			{:else}
				<div class="notes">
					{#each blocks as block, index (index)}
						{#if block.kind === 'heading'}<h3>{block.text}</h3>
						{:else if block.kind === 'list'}<ul>{#each block.items as item, at (at)}<li>{item}</li>{/each}</ul>
						{:else}<p>{block.text}</p>{/if}
					{/each}
				</div>
			{/if}
		</Panel>
	{:else if !error}
		<p class="muted" aria-live="polite">Loading…</p>
	{/if}
</div>

<style>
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
	.file {
		font-family: var(--mono);
		overflow-wrap: anywhere;
	}
	.line {
		margin: 0 0 8px;
		line-height: 1.5;
	}
	.notes {
		font-size: 14px;
		color: var(--fg-2);
		line-height: 1.5;
	}
	.notes h3 {
		margin: 14px 0 4px;
		font-weight: normal;
		font-size: 15px;
		color: var(--fg-strong);
	}
	.notes h3:first-child {
		margin-top: 0;
	}
	.notes ul {
		margin: 0;
		padding-left: 18px;
	}
	.notes li {
		margin: 3px 0;
	}
	.notes p {
		margin: 0 0 8px;
	}
</style>
