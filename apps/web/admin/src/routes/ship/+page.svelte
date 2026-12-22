<!-- Ship › Pipeline: from a commit on main to what players run. One row of six steps (main,
     Check, the nightly, the releases of the Forge, the VPS, the players), each with its one action; Check by
     part; what needs the admin; and the last commits through the chain. GET /v1/admin/ship, whose
     blocks may each be null or stale: every step then says so, and the page still shows. -->
<script lang="ts">
	import { onMount } from 'svelte';
	import { resolve } from '$app/paths';
	import { toast } from '@ui-sdk/svelte/toast';
	import { Button, LinkButton, PageHeader, Panel, Pill, Table, Tag, toneDot, type Tone } from '#lib/ui/index.ts';
	import { messageOf } from '#lib/api/index.ts';
	import { sameCommit, short } from '#lib/api/releases.ts';
	import { bytes, duration } from '#lib/api/machine.ts';
	import {
		shipApi,
		type JobState,
		type Need,
		type ShipCommit,
		type ShipPage
	} from '#lib/api/ship.ts';
	import type { ActionKind } from '#lib/api/requests.ts';
	import { forgeApi, type BuildRun } from '#lib/api/forge.ts';
	import { runTitle, versionLabel } from '#lib/releases.ts';
	import ActionButton from '#lib/components/ActionButton.svelte';
	import LiveFeed from '#lib/components/LiveFeed.svelte';
	import { askDeploy } from '#lib/deploy.ts';
	import { fullTime, plural, sinceNow, when } from '#lib/format.ts';
	import { adminHref, isExternal } from '#lib/links.ts';
	import { onTopics } from '#lib/live.svelte.ts';
	import { requests, useRequests, type ActionAsk } from '#lib/requests.svelte.ts';

	let data = $state<ShipPage | null>(null);
	/** The build of a release, from GET /forge: the page shows without it. */
	let releaseRun = $state<BuildRun | null>(null);
	let loading = $state(false);
	let error = $state<string | null>(null);

	let latest = 0;
	async function load() {
		const ticket = ++latest;
		loading = true;
		try {
			const [next, forge] = await Promise.all([shipApi.ship(), forgeApi.forge().catch(() => null)]);
			if (ticket !== latest) return;
			data = next;
			releaseRun = forge?.runs?.release ?? null;
			error = null;
		} catch (failure) {
			if (ticket === latest) error = messageOf(failure);
		} finally {
			if (ticket === latest) loading = false;
		}
	}
	onMount(load);
	onTopics(['update', 'pulse', 'actions'], load);
	useRequests();

	type StepId = 'main' | 'check' | 'nightly' | 'forge' | 'vps' | 'players';
	let picked = $state<StepId>('check');

	/** The one action of a step: an action of the hub, a deployment, or a link. */
	type StepAction =
		| { type: 'request'; ask: ActionAsk; label: string; blocked: string | null }
		| { type: 'link'; href: string; label: string; external?: boolean };

	interface Step {
		id: StepId;
		step: string;
		name: string;
		value: string;
		state: string;
		tone: Tone;
		/** The block kept its last state: GitHub or the Forge did not answer this time. */
		stale: boolean;
		lines: { k: string; v: string }[];
		why: string;
		action: StepAction | null;
		how: string;
	}

	const RUN_WORD: Record<string, string> = {
		running: 'running',
		success: 'passed',
		failure: 'failed',
		cancelled: 'cancelled',
		skipped: 'not in this plan'
	};
	function runTone(state: JobState | undefined): Tone {
		if (state === 'success') return 'ok';
		if (state === 'running') return 'info';
		if (state === 'failure') return 'danger';
		if (state === 'cancelled') return 'warn';
		return 'off';
	}
	function runWord(state: JobState | undefined): string {
		return state ? (RUN_WORD[state] ?? state) : 'unknown';
	}

	function blockedOf(kind: ActionKind, own: string | null = null): string | null {
		return own ?? requests.blocked(kind);
	}

	const steps = $derived.by((): Step[] => {
		const d = data;
		const main = d?.main ?? null;
		const check = d?.check ?? null;
		const nightly = d?.nightly ?? null;
		const forge = d?.forge ?? null;
		const vps = d?.vps ?? null;
		const players = d?.players ?? null;
		const unknown = (why: string) => ({ value: '—', state: 'unknown', tone: 'off' as Tone, stale: false, lines: [{ k: 'Not known', v: why }] });

		const jobs = check?.parts.flatMap((part) => part.jobs).filter((job) => job.state !== 'skipped') ?? [];
		const passed = jobs.filter((job) => job.state === 'success').length;
		const named = (state: JobState) =>
			jobs.filter((job) => job.state === state).map((job) => job.name).join(', ') || 'none';
		const checkRunning = check?.state === 'running';

		const autoupdatePaused = vps?.autoupdate?.paused ?? false;
		const last = vps?.autoupdate?.last ?? null;
		const tracking = vps?.autoupdate?.tracking ?? null;
		const follows =
			tracking?.track === 'stable'
				? `follows the stable${tracking.version ? ` ${versionLabel(tracking.version)}` : ''}`
				: 'on deploy-ok of Check';
		const gamesTotal = players?.protocols.reduce((sum, protocol) => sum + protocol.games, 0) ?? 0;
		const gamesCurrent = players?.protocols.find((protocol) => protocol.id === vps?.protocol)?.games ?? 0;
		const olderProtocols = players?.protocols.filter((protocol) => protocol.id !== vps?.protocol) ?? [];

		const stable = forge?.channels.find((channel) => channel.name === 'stable');
		const night = forge?.channels.find((channel) => channel.name === 'nightly');

		return [
			{
				id: 'main',
				step: '1 · Main',
				name: 'main',
				...(main
					? {
							value: short(main.sha),
							state: main.pushed_at === null ? 'pushed' : `pushed ${when(main.pushed_at)}`,
							tone: 'ok' as Tone,
							stale: !!main.stale,
							lines: [
								{ k: 'Head', v: `${short(main.sha)} ${main.message}` },
								{ k: 'Pushed by', v: `${main.author ?? 'someone'}${main.pushed_at === null ? '' : `, ${sinceNow(main.pushed_at)}`}` },
								{ k: 'Ahead of the VPS', v: main.ahead_of_vps === null ? 'not known: the VPS runs a commit GitHub does not compare' : main.ahead_of_vps === 0 ? 'nothing: the VPS runs main' : plural(main.ahead_of_vps, 'commit') }
							]
						}
					: unknown('GitHub did not answer.')),
				why: 'Main is the one source. Nothing to do here but see what is new.',
				action: main?.compare_url && (main.ahead_of_vps ?? 0) > 0 ? { type: 'link', href: main.compare_url, label: 'Compare with the VPS', external: true } : null,
				how: main && vps ? `Opens the diff of ${short(vps.commit)}…${short(main.sha)} on GitHub.` : 'Opens the diff on GitHub.'
			},
			{
				id: 'check',
				step: '2 · Check',
				name: 'Check',
				...(check
					? {
							value: `${passed} / ${jobs.length} jobs`,
							state: checkRunning ? (check.started_at === null ? 'waiting' : `running · ${duration(Date.now() / 1000 - check.started_at)}`) : runWord(check.state),
							tone: runTone(check.state),
							stale: !!check.stale,
							lines: [
								{ k: 'Run', v: `#${check.run_id} on ${short(check.sha)}${check.started_at === null ? ', not started' : `, started ${sinceNow(check.started_at)}`}` },
								{ k: 'Green so far', v: named('success') },
								{ k: checkRunning ? 'Still running' : 'Failed', v: named(checkRunning ? 'running' : 'failure') },
								{ k: 'Verdicts', v: `ok: ${runWord(check.verdicts.ok)} · deploy-ok: ${runWord(check.verdicts.deploy_ok)}` }
							]
						}
					: unknown('GitHub did not answer.')),
				why: 'The verdict deploy-ok of this run lets the VPS take the commit by itself.',
				action: check
					? {
							type: 'request',
							label: 'Rerun the failed jobs',
							ask: { kind: 'check.rerun', target: String(check.run_id), title: 'Rerun the failed jobs of Check?', description: `GitHub runs again the jobs that failed in run #${check.run_id}.`, confirmLabel: 'Rerun the failed jobs' },
							blocked: blockedOf('check.rerun', checkRunning ? 'The run is still going.' : check.state === 'success' ? 'Nothing failed to rerun.' : null)
						}
					: null,
				how: 'GitHub API, actions: write. Greyed while the run is going.'
			},
			{
				id: 'nightly',
				step: '3 · Nightly',
				name: 'Nightly',
				...(nightly
					? {
							value: versionLabel(nightly.version),
							state: nightly.run?.state === 'running' ? 'building a new one' : nightly.built_at === null ? 'built' : `built ${when(nightly.built_at)}`,
							tone: nightly.run ? runTone(nightly.run.state) : 'ok',
							stale: !!nightly.stale,
							lines: [
								{ k: 'Commit', v: short(nightly.sha) },
								{ k: 'Built', v: nightly.built_at === null ? 'not known' : `${fullTime(nightly.built_at)}, ${sinceNow(nightly.built_at)}` },
								{ k: 'Run', v: nightly.run ? runWord(nightly.run.state) : 'none now' },
								{ k: 'Next', v: 'after the next green Check on main' }
							]
						}
					: unknown('GitHub did not answer, or no nightly was built.')),
				why: 'A nightly starts on its own once Check passed. Start one now to ship a fix tonight.',
				action: {
					type: 'request',
					label: 'Start a nightly',
					ask: NIGHTLY,
					blocked: blockedOf('nightly.start', nightly?.run?.state === 'running' ? 'A nightly is already building.' : null)
				},
				how: 'workflow_dispatch of nightly.yml.'
			},
			{
				id: 'forge',
				step: '4 · Releases',
				name: 'Releases',
				...(forge
					? {
							value: releaseRun?.state === 'running'
								? runTitle(releaseRun.title)
								: stable?.version
									? `stable ${versionLabel(stable.version)}`
									: forge.url.replace(/^https?:\/\//, ''),
							state: releaseRun?.state === 'running'
								? 'building'
								: releaseRun?.state === 'failure'
									? 'release failed'
									: !forge.reachable
										? 'unreachable'
										: forge.channels.length === 0
											? 'no channel yet'
											: 'signed',
							tone: (releaseRun?.state === 'running'
								? 'info'
								: releaseRun?.state === 'failure' || !forge.reachable
									? 'danger'
									: forge.channels.length === 0
										? 'off'
										: 'ok') as Tone,
							stale: !!forge.stale,
							lines: [
								{ k: 'Channels', v: `stable: ${stable?.version ? versionLabel(stable.version) : 'none'} · nightly: ${night?.version ? versionLabel(night.version) : 'none'}` },
								{ k: 'Last release build', v: releaseRun ? `${runTitle(releaseRun.title)}: ${runWord(releaseRun.state)}` : 'none read' },
								{ k: 'Releases', v: String(forge.releases) },
								{ k: 'Blobs', v: forge.blobs === null ? 'not known without the machine’s snapshot' : `${forge.blobs} · ${bytes(forge.bytes)} on disk` }
							]
						}
					: unknown('The Forge did not answer.')),
				why: 'The launcher reads the channels here. Make a stable release from a nightly, or withdraw a bad one.',
				action: { type: 'link', href: resolve('/ship/releases'), label: 'Open Releases' },
				how: 'New release dispatches release.yml; the CI builds, signs and publishes to the Forge.'
			},
			{
				id: 'vps',
				step: '5 · VPS',
				name: 'Official server',
				...(vps
					? {
							value: short(vps.commit),
							state: vps.busy ? 'deploying' : autoupdatePaused ? 'auto-update paused' : 'auto-update on',
							tone: (vps.busy ? 'info' : autoupdatePaused ? 'warn' : 'ok') as Tone,
							stale: !!vps.stale,
							lines: [
								{ k: 'Hub', v: `${short(vps.commit)} · protocol ${vps.protocol} · up ${duration(Date.now() / 1000 - vps.up_since)}` },
								{ k: 'Auto-update', v: autoupdatePaused ? `paused (${follows})` : follows },
								{
									k: 'Last verdict',
									v: last
										? `${last.verdict}${last.sha ? ` ${short(last.sha)}` : ''}${last.reason ? `: ${last.reason}` : ''}, ${sinceNow(last.at)}`
										: vps.autoupdate
											? 'none yet'
											: 'not known: the hub has no update folder'
								}
							]
						}
					: unknown('The hub could not read the updater.')),
				why:
					tracking?.track === 'stable'
						? 'Deploys each new stable release by itself, never main. Pause it, or deploy the stable by hand.'
						: 'Deploys by itself on a green deploy-ok. Pause it before a risky push, or deploy a commit by hand.',
				action: vps
					? {
							type: 'request',
							label: autoupdatePaused ? 'Resume auto-update' : 'Pause auto-update',
							ask: autoupdatePaused ? RESUME : PAUSE,
							blocked: blockedOf(autoupdatePaused ? 'autoupdate.resume' : 'autoupdate.pause')
						}
					: null,
				how: 'Writes a request for the VPS; its root service acts.'
			},
			{
				id: 'players',
				step: '6 · Players',
				name: 'Players',
				...(players
					? {
							value: `${players.online} online`,
							state: gamesTotal === 0 ? 'no game today' : `${Math.round((gamesCurrent / gamesTotal) * 100)} % on protocol ${vps?.protocol ?? '?'}`,
							tone: (gamesTotal === 0 ? 'off' : olderProtocols.length > 0 ? 'warn' : 'ok') as Tone,
							stale: !!players.stale,
							lines: [
								{ k: 'Games seen today', v: `${plural(players.sessions_today, 'session')}, ${plural(players.players_today, 'player')}` },
								{ k: 'On an older protocol', v: olderProtocols.length === 0 ? 'none' : olderProtocols.map((p) => `${plural(p.games, 'game')} on ${p.id}`).join(', ') },
								{ k: 'Launchers', v: players.launchers.map((l) => `${l.version} (${l.count})`).join(', ') || 'none seen' },
								{ k: 'Crashes since the deploy', v: players.crashes_since_deploy === 0 ? 'none' : String(players.crashes_since_deploy) }
							]
						}
					: unknown('The telemetry did not answer.')),
				why: 'Who runs what. A deploy that breaks players shows here first.',
				action: { type: 'link', href: resolve('/reports/performance'), label: 'Open Performance' },
				how: 'From the telemetry of the games.'
			}
		];
	});

	const selected = $derived(steps.find((step) => step.id === picked) ?? steps[0]);

	const NIGHTLY: ActionAsk = {
		kind: 'nightly.start',
		title: 'Start a nightly?',
		description: 'GitHub builds a nightly of main for every platform and publishes it.',
		confirmLabel: 'Start a nightly'
	};
	const PAUSE: ActionAsk = {
		kind: 'autoupdate.pause',
		title: 'Pause the auto-update?',
		description: 'The VPS stops deploying the new versions by itself until it is resumed.',
		confirmLabel: 'Pause auto-update'
	};
	const RESUME: ActionAsk = {
		kind: 'autoupdate.resume',
		title: 'Resume the auto-update?',
		description: 'The VPS deploys the new versions by itself again.',
		confirmLabel: 'Resume auto-update'
	};

	// The header's actions
	const checkAsk = $derived<ActionAsk | null>(
		data?.check
			? { kind: 'check.rerun', target: String(data.check.run_id), title: 'Rerun Check?', description: `GitHub runs again the failed jobs of run #${data.check.run_id}.`, confirmLabel: 'Run Check' }
			: null
	);
	const checkBlocked = $derived(
		!data?.check
			? 'GitHub did not tell the last run.'
			: data.check.state === 'running'
				? 'The run is still going.'
				: data.check.state === 'success'
					? 'Check passed: nothing to rerun.'
					: requests.blocked('check.rerun')
	);
	const deployBlocked = $derived(
		!data?.vps ? 'The hub could not read the updater.' : data.vps.busy ? 'A deployment is under way.' : !data.main ? 'GitHub did not tell main.' : null
	);

	async function deploy() {
		if (deployBlocked) {
			toast.error('Not now', { description: deployBlocked });
			return;
		}
		const tracking = data?.vps?.autoupdate?.tracking;
		const stable =
			tracking?.track === 'stable' && tracking.version && tracking.commit
				? { version: tracking.version, commit: tracking.commit }
				: null;
		const ok = await askDeploy(
			stable
				? { stable, upToDate: !!data?.vps && sameCommit(data.vps.commit, stable.commit) }
				: {
						behind: data?.main?.ahead_of_vps,
						upToDate: data?.main?.ahead_of_vps === 0,
						commit: short(data?.main?.sha)
					}
		);
		if (ok) {
			toast.success(stable ? `Deploying ${versionLabel(stable.version)}.` : 'Deploying main.', {
				description: 'Its steps show on Deploys.'
			});
			await load();
		}
	}


	// Check by part
	const parts = $derived(data?.check?.parts ?? []);

	// Needs you
	const NEED_TONE: Record<string, Tone> = { blocked: 'danger', release: 'danger', first_time: 'warn', paused: 'warn', disk: 'danger', dependabot: 'off' };
	const NEED_LINK: Record<string, string> = {
		blocked: 'See what blocks it',
		first_time: 'Open Releases',
		release: 'Open Releases',
		dependabot: 'Review on GitHub',
		paused: 'Open Services',
		disk: 'Open Services'
	};
	function needLabel(need: Need): string {
		return need.kind.replaceAll('_', ' ');
	}

	// The last commits
	interface Cell {
		label: string;
		text: string;
		tone: Tone;
	}
	function cells(commit: ShipCommit): Cell[] {
		const onVps = !!data?.vps && data.vps.commit.startsWith(commit.sha.slice(0, 7));
		return [
			{ label: 'Main', text: 'pushed', tone: 'ok' },
			{ label: 'Check', text: commit.check ? runWord(commit.check) : '·', tone: runTone(commit.check) },
			{ label: 'Nightly', text: commit.nightly ? 'built' : '·', tone: commit.nightly ? 'ok' : 'off' },
			{ label: 'Forge', text: commit.forge ? 'published' : '·', tone: commit.forge ? 'ok' : 'off' },
			{
				label: 'VPS',
				text: commit.vps === 'deployed' ? 'deployed' : commit.vps === 'rolled_back' ? 'rolled back' : '·',
				tone: commit.vps === 'deployed' ? 'ok' : commit.vps === 'rolled_back' ? 'danger' : 'off'
			},
			{ label: 'Players', text: onVps ? 'playing' : '·', tone: onVps ? 'ok' : 'off' }
		];
	}

	const anyStale = $derived(steps.some((step) => step.stale));
</script>

<svelte:head>
	<title>Pipeline · rustcraft hub admin</title>
</svelte:head>

<div class="page">
	<PageHeader
		eyebrow="Ship"
		mode="ship"
		title="Pipeline"
		subtitle="From a commit on main to what players run. One row, six steps, one action each."
	>
		{#snippet actions()}
			<Button onclick={load} disabled={loading}>Refresh</Button>
			<ActionButton blocked={checkBlocked} onclick={() => checkAsk && requests.run(checkAsk)}>Run Check</ActionButton>
			<ActionButton blocked={requests.blocked('nightly.start')} onclick={() => requests.run(NIGHTLY)}>Start a nightly</ActionButton>
			<ActionButton variant="solid" blocked={deployBlocked} onclick={deploy}
				>Deploy {data?.main ? short(data.main.sha) : 'main'}</ActionButton
			>
		{/snippet}
	</PageHeader>

	{#if error}
		<p class="card form-error" role="alert">{error}</p>
	{/if}
	{#if anyStale}
		<p class="card stale-note" role="status">
			Some steps show their last known state: GitHub or the Forge did not answer this time.
		</p>
	{/if}

	{#if data}
		<section class="chain" aria-label="The chain">
			{#each steps as step (step.id)}
				<button
					type="button"
					class="stage"
					aria-pressed={step.id === picked}
					style:--tone={toneDot(step.tone)}
					onclick={() => (picked = step.id)}
				>
					<span class="stage-top">
						<span class="stage-step">{step.step}</span>
						<span class="dot" aria-hidden="true"></span>
					</span>
					<span class="stage-name">{step.name}</span>
					<span class="stage-value">{step.value}</span>
					<span class="stage-pill"><Pill tone={step.tone}>{step.state}</Pill></span>
					{#if step.stale}<span class="stage-stale">last known</span>{/if}
				</button>
			{/each}
		</section>

		<Panel title="{selected.name} · {selected.value}" label="The selected step">
			{#snippet aside()}<Pill tone={selected.tone}>{selected.state}</Pill>{/snippet}
			<div class="detail">
				<dl class="lines">
					{#each selected.lines as line (line.k)}
						<div class="line">
							<dt>{line.k}</dt>
							<dd>{line.v}</dd>
						</div>
					{/each}
				</dl>
				<div class="its-action">
					<span class="eyebrow">Its action</span>
					<p>{selected.why}</p>
					{#if selected.action?.type === 'request'}
						{@const action = selected.action}
						<div>
							<ActionButton variant="solid" blocked={action.blocked} onclick={() => requests.run(action.ask)}
								>{action.label}</ActionButton
							>
						</div>
					{:else if selected.action?.type === 'link'}
						<div>
							<LinkButton variant="primary" href={selected.action.href} external={selected.action.external}
								>{selected.action.label}</LinkButton
							>
						</div>
					{/if}
					<span class="how">{selected.how}</span>
				</div>
			</div>
		</Panel>

		<div class="columns">
			<div class="wide">
				<Panel
					title={data.check ? `Check on ${short(data.check.sha)}, by part` : 'Check, by part'}
					note={data.check ? `run #${data.check.run_id}` : undefined}
				>
					{#if parts.length === 0}
						<p class="muted">GitHub did not tell the jobs of the last run.</p>
					{:else}
						<ul class="parts">
							{#each parts as part (part.id)}
								<li class="part" data-state={part.state} style:--tone={toneDot(runTone(part.state))}>
									<span class="part-top"><span class="part-name">{part.label}</span><span class="dot" aria-hidden="true"></span></span>
									<span class="part-jobs">{part.jobs.map((job) => job.name).join(' · ')}</span>
									<span class="part-state">{runWord(part.state)}</span>
								</li>
							{/each}
						</ul>
						{#if data.check}
							<div class="verdicts">
								<span class="verdict">verdict <b data-tone={runTone(data.check.verdicts.ok)}>ok · {runWord(data.check.verdicts.ok)}</b></span>
								<span class="verdict"
									>verdict <b data-tone={runTone(data.check.verdicts.deploy_ok)}>deploy-ok · {runWord(data.check.verdicts.deploy_ok)}</b
									>, which the VPS deploys on</span
								>
							</div>
						{/if}
					{/if}
					{#snippet footer()}{#if data?.check}<a href={data.check.url} target="_blank" rel="noopener noreferrer">The run on GitHub ↗</a>{/if}{/snippet}
				</Panel>
			</div>

			<div class="narrow">
				<Panel title="Needs you" count={data.needs_you.length} flush>
					{#if data.needs_you.length === 0}
						<p class="empty">Nothing waits for you.</p>
					{:else}
						<ul class="needs">
							{#each data.needs_you as need, index (index)}
								<li>
									<Tag tone={NEED_TONE[need.kind] ?? 'off'}>{needLabel(need)}</Tag>
									<p>{need.text}</p>
									<a
										href={adminHref(need.href)}
										target={isExternal(need.href) ? '_blank' : undefined}
										rel={isExternal(need.href) ? 'noopener noreferrer' : undefined}
										>{NEED_LINK[need.kind] ?? 'Open'}{isExternal(need.href) ? ' ↗' : ''}</a
									>
								</li>
							{/each}
						</ul>
					{/if}
				</Panel>
			</div>
		</div>

		<Panel title="The last commits through the chain" note="where each one stopped" flush>
			{#if data.commits.length === 0}
				<p class="empty">GitHub did not tell the commits of main.</p>
			{:else}
				<Table label="The last commits" minWidth={900}>
					<thead>
						<tr>
							<th scope="col">Commit</th>
							<th scope="col">Main</th>
							<th scope="col">Check</th>
							<th scope="col">Nightly</th>
							<th scope="col">Forge</th>
							<th scope="col">VPS</th>
							<th scope="col">Players</th>
						</tr>
					</thead>
					<tbody>
						{#each data.commits as commit (commit.sha)}
							<tr>
								<th scope="row" class="commit">
									<span class="sha">{short(commit.sha)}</span>
									{commit.message}
									{#if commit.pushed_at !== null}
										<span class="faint small" title={fullTime(commit.pushed_at)}>{when(commit.pushed_at)}</span>
									{/if}
								</th>
								{#each cells(commit) as cell (cell.label)}
									<td class="cell nowrap" data-tone={cell.tone}>{cell.text}</td>
								{/each}
							</tr>
						{/each}
					</tbody>
				</Table>
			{/if}
		</Panel>

		<LiveFeed kinds={['check.', 'nightly.', 'autoupdate.']} note="the actions of this page, as they run" />
	{:else if !error}
		<p class="muted" aria-live="polite">Loading…</p>
	{/if}
</div>

<style>
	.stale-note {
		color: var(--warn);
		border-style: dashed;
	}
	/* one row of six, else two rows of three, else three of two: never a step alone */
	.chain {
		display: grid;
		grid-template-columns: repeat(6, minmax(0, 1fr));
		gap: 10px;
	}
	@media (max-width: 1320px) {
		.chain {
			grid-template-columns: repeat(3, minmax(0, 1fr));
		}
	}
	@media (max-width: 640px) {
		.chain {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}
	.stage {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 8px;
		min-height: 132px;
		min-width: 0;
		padding: 14px;
		text-align: left;
		font: inherit;
		color: var(--fg);
		background: var(--surface);
		border: 2px solid var(--line);
		box-shadow: inset 0 -4px 0 var(--tone);
		cursor: pointer;
	}
	.stage:hover {
		border-color: var(--line-hover);
	}
	.stage[aria-pressed='true'] {
		background: var(--surface-2);
		border-color: var(--line-hover);
	}
	.stage:focus-visible {
		outline: 2px solid var(--focus);
		outline-offset: 2px;
	}
	.stage-top,
	.part-top {
		display: flex;
		justify-content: space-between;
		align-items: center;
		width: 100%;
	}
	.stage-step,
	.eyebrow {
		font-size: var(--size-detail);
		letter-spacing: 0.08em;
		text-transform: uppercase;
		color: var(--faint);
	}
	.dot {
		width: 10px;
		height: 10px;
		flex: none;
		background: var(--tone);
	}
	.stage-name {
		font-size: 19px;
		color: var(--fg-strong);
	}
	.stage-value {
		font-size: 14px;
		color: var(--fg-2);
		overflow-wrap: anywhere;
	}
	/* a long state wraps inside its card at the width of a phone */
	.stage-pill {
		max-width: 100%;
	}
	.stage-pill :global(.pill) {
		white-space: normal;
	}
	.stage-stale {
		font-size: var(--size-detail);
		color: var(--warn);
	}
	.detail {
		display: flex;
		flex-wrap: wrap;
		gap: 24px;
	}
	.lines {
		flex: 1 1 420px;
		min-width: 0;
		margin: 0;
		display: flex;
		flex-direction: column;
	}
	.line {
		display: flex;
		flex-wrap: wrap;
		justify-content: space-between;
		gap: 4px 16px;
		padding: 8px 0;
		border-bottom: 1px solid var(--line-soft);
	}
	.line dt {
		color: var(--muted);
	}
	.line dd {
		margin: 0;
		min-width: 0;
		text-align: right;
		overflow-wrap: anywhere;
	}
	.its-action {
		flex: 0 1 300px;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 10px;
		padding: 14px;
		background: var(--bg);
		border: 2px solid var(--line-soft);
	}
	.its-action p {
		margin: 0;
		color: var(--fg-2);
		line-height: 1.5;
	}
	.how {
		font-size: var(--size-detail);
		color: var(--faint);
	}
	.columns {
		display: flex;
		flex-wrap: wrap;
		gap: 16px;
		align-items: flex-start;
	}
	.wide {
		flex: 2 1 520px;
		min-width: 0;
	}
	.narrow {
		flex: 1 1 300px;
		min-width: 0;
	}
	.parts {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(130px, 1fr));
		gap: 8px;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.part {
		display: flex;
		flex-direction: column;
		gap: 6px;
		min-width: 0;
		padding: 10px 12px;
		background: var(--bg);
		border: 2px solid var(--line-soft);
	}
	.part[data-state='failure'] {
		border-color: var(--danger-line);
	}
	.part-name {
		color: var(--fg-strong);
	}
	.part-jobs {
		font-size: var(--size-detail);
		color: var(--faint);
		overflow-wrap: anywhere;
	}
	.part-state {
		font-size: var(--size-detail);
		color: var(--fg-2);
	}
	.verdicts {
		display: flex;
		flex-wrap: wrap;
		gap: 10px;
		margin-top: 14px;
	}
	.verdict {
		padding: 6px 10px;
		font-size: 14px;
		background: var(--bg);
		border: 2px solid var(--line-soft);
	}
	.verdict b,
	.cell {
		font-weight: normal;
	}
	[data-tone='ok'] {
		color: var(--ok);
	}
	[data-tone='info'] {
		color: var(--info);
	}
	[data-tone='warn'] {
		color: var(--warn);
	}
	[data-tone='danger'] {
		color: var(--danger);
	}
	[data-tone='off'] {
		color: var(--muted);
	}
	.needs {
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.needs li {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 6px;
		padding: 12px 16px;
		border-bottom: 1px solid var(--line-soft);
	}
	.needs p {
		margin: 0;
		line-height: 1.4;
	}
	.commit {
		font-weight: normal;
		color: var(--fg-strong);
	}
	.sha {
		color: var(--link);
		font-family: var(--mono);
	}
	.small {
		font-size: var(--size-detail);
	}
</style>
