<!-- Claude, Overview: four figures of the period, the share that went well by kind of request, the
     signals by how often they came, each build against the one before it, and the latest requests
     with signals. -->
<script lang="ts">
	import { page } from '$app/state';
	import { messageOf } from '#lib/api/client.ts';
	import ClaudeRequests from '#lib/components/ClaudeRequests.svelte';
	import { day, plural } from '#lib/format.ts';
	import { claudeApi, dollars, kindLabel, signalLabel, type BuildFigures, type ClaudeOverview } from '#lib/claude.ts';
	import { daysOf, percent } from '#lib/telemetry.ts';
	import { Panel, Pill, Stat, Table, type Tone } from '#lib/ui/index.ts';

	const days = $derived(daysOf(page.url.searchParams));
	let overview = $state<ClaudeOverview | null>(null);
	let error = $state<string | null>(null);

	$effect(() => {
		const asked = days;
		claudeApi.overview(asked).then(
			(result) => {
				if (asked !== days) return;
				overview = result;
				error = null;
			},
			(failure) => {
				if (asked === days) error = messageOf(failure);
			}
		);
	});

	const mostSignals = $derived(Math.max(1, ...(overview?.signals ?? []).map((signal) => signal.count)));
	const topSignal = $derived(overview?.signals[0]);

	/** Below a half: red; from three quarters: green. */
	function wellColor(share: number): string {
		if (share < 0.5) return 'var(--danger)';
		if (share >= 0.75) return 'var(--ok)';
		return 'var(--mode-claude)';
	}

	function verdict(build: BuildFigures): { tone: Tone; text: string } {
		if (build.verdict === 'worse') return { tone: 'danger', text: 'Worse' };
		if (build.verdict === 'not_worse') return { tone: 'ok', text: 'Not worse' };
		return { tone: 'off', text: 'Too few to tell' };
	}
</script>

<svelte:head>
	<title>Claude · Reports · rustcraft hub admin</title>
</svelte:head>

{#if error}
	<p class="form-error" role="alert">{error}</p>
{:else if !overview}
	<p class="empty" aria-live="polite">Loading…</p>
{:else if overview.requests === 0}
	<p class="empty">
		No Claude report in this period. A game sends one at the end of each request when its player
		turned on Claude reports, on the account page or in the game's settings.
	</p>
{:else}
	<div class="stats">
		<Stat
			label="Requests"
			value={overview.requests}
			note="{plural(overview.players, 'player')} · {plural(overview.sessions, 'session')}"
		/>
		<Stat label="Went well" value={percent(overview.went_well)} note="succeeded, with no signal" />
		<Stat
			label="Cost"
			value={dollars(overview.cost_usd)}
			note="{dollars(overview.cost_usd / overview.requests)} a request"
		/>
		<Stat
			label="With signals"
			value={overview.with_signals}
			note={topSignal ? `most: ${signalLabel(topSignal.signal).toLowerCase()}` : 'none'}
		/>
	</div>

	<div class="cols">
		<Panel title="Went well, by kind of request">
			{#each overview.kinds as kind (kind.kind)}
				<div class="bar-row">
					<div class="bar-label">
						<span>{kindLabel(kind.kind)}</span>
						<span class="faint">{percent(kind.went_well)} of {kind.requests}</span>
					</div>
					<div class="track" aria-hidden="true">
						<i style:width="{kind.went_well * 100}%" style:background={wellColor(kind.went_well)}></i>
					</div>
				</div>
			{/each}
		</Panel>
		<Panel title="Signals">
			{#each overview.signals as signal (signal.signal)}
				<div class="bar-row">
					<div class="bar-label">
						<span>{signalLabel(signal.signal)}</span>
						<span class="faint">{signal.count}</span>
					</div>
					<div class="track" aria-hidden="true">
						<i style:width="{(signal.count / mostSignals) * 100}%" style:background="var(--mode-claude)"></i>
					</div>
				</div>
			{:else}
				<p class="empty">No signal in this period.</p>
			{/each}
		</Panel>
	</div>

	<Panel title="Each build" flush>
		<Table label="Each build" minWidth={640}>
			<thead>
				<tr>
					<th scope="col">Commit</th>
					<th scope="col">First seen</th>
					<th scope="col" class="num">Requests</th>
					<th scope="col" class="num">Went well</th>
					<th scope="col" class="num">Cost a request</th>
					<th scope="col">Against the one before</th>
				</tr>
			</thead>
			<tbody>
				{#each overview.builds as build (build.commit)}
					{@const said = verdict(build)}
					<tr>
						<td class="mono-small">{build.commit.slice(0, 9)}</td>
						<td class="nowrap">{day(build.first_at)}</td>
						<td class="num">{build.requests}</td>
						<td class="num">{percent(build.went_well)}</td>
						<td class="num">{dollars(build.cost_usd)}</td>
						<td><Pill tone={said.tone}>{said.text}</Pill></td>
					</tr>
				{/each}
			</tbody>
		</Table>
	</Panel>

	<Panel title="Latest requests with signals" flush>
		{#if overview.latest.length > 0}
			<ClaudeRequests requests={overview.latest} label="Latest requests with signals" />
		{:else}
			<p class="empty">None in this period.</p>
		{/if}
	</Panel>
{/if}

<style>
	.stats {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(190px, 1fr));
		gap: 12px;
	}
	.cols {
		display: grid;
		grid-template-columns: minmax(0, 1.2fr) minmax(0, 1fr);
		gap: 12px;
	}
	@media (max-width: 1000px) {
		.cols {
			grid-template-columns: minmax(0, 1fr);
		}
	}
	.bar-row {
		margin: 8px 0;
	}
	.bar-label {
		display: flex;
		justify-content: space-between;
		gap: 10px;
	}
	.track {
		height: 9px;
		background: var(--line-soft);
		margin-top: 4px;
	}
	.track i {
		display: block;
		height: 100%;
	}
</style>
