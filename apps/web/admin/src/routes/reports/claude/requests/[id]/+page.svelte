<!-- A request made to /claude, whole: how it ended and its signals, its facts, what happened (the
     chronology of the black box), why the body stopped for a request that played the player, the
     pictures before and after, the context Claude was given, the tools it called. Its bench case
     or arena trial is copied to replay it; its text opens for an agent. -->
<script lang="ts">
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { messageOf } from '#lib/api/client.ts';
	import Time from '#lib/components/Time.svelte';
	import {
		claudeApi,
		dollars,
		elapsed,
		hotLine,
		imageHref,
		kindLabel,
		lineText,
		outcomeOf,
		requestTextHref,
		signalLabel,
		type ClaudeRequestPage
	} from '#lib/claude.ts';
	import { waitText } from '#lib/format.ts';
	import { Button, Facts, LinkButton, PageHeader, Panel, Pill, Table, type Fact } from '#lib/ui/index.ts';

	const id = $derived(Number(page.params.id));
	let request = $state<ClaudeRequestPage | null>(null);
	let error = $state<string | null>(null);
	let copied = $state<string | null>(null);
	let showContext = $state(false);

	$effect(() => {
		const asked = id;
		request = null;
		copied = null;
		claudeApi.request(asked).then(
			(result) => {
				if (asked !== id) return;
				request = result;
				error = null;
			},
			(failure) => {
				if (asked === id) error = messageOf(failure);
			}
		);
	});

	const isPlay = $derived(request?.kind === 'play');
	const outcome = $derived(outcomeOf(request?.outcome ?? ''));
	const facts = $derived.by((): Fact[] => {
		if (!request) return [];
		const session = request.session;
		return [
			{ label: 'Time', value: waitText(request.duration_ms / 1000) },
			{ label: 'Cost', value: dollars(request.cost_usd) },
			{ label: 'Turns of Claude', value: String(request.turns) },
			{ label: 'Model', value: request.model || '—' },
			{ label: 'Build', value: `${session.build_version} ${request.build_commit.slice(0, 9)}` },
			{ label: 'World', value: session.seed ? `seed ${session.seed}` : '—' },
			{ label: 'Mode', value: [session.mode, session.difficulty].filter(Boolean).join(', ') || '—' },
			{ label: 'From', value: request.origin },
			{ label: 'Sent', value: session.consent === 'on' ? 'turned on in the game' : 'as the account says' }
		];
	});
	const tools = $derived(Object.entries(request?.tools ?? {}));
	/** What the copy button gives: the arena trial of a body played, else the bench case. */
	const replay = $derived(isPlay && request?.trial ? { label: 'Copy as arena trial', text: request.trial } : { label: 'Copy as bench case', text: request?.case ?? '' });

	async function copy() {
		try {
			await navigator.clipboard.writeText(replay.text);
		} catch {
			// shown below anyway, to copy by hand
		}
		copied = replay.text;
	}
</script>

<svelte:head>
	<title>Request #{id} · Claude · rustcraft hub admin</title>
</svelte:head>

<div class="page">
	<div>
		<LinkButton href={resolve('/reports/claude/requests')} size="sm">← Requests</LinkButton>
	</div>
	{#if error}
		<p class="form-error" role="alert">{error}</p>
	{:else if !request}
		<p class="empty" aria-live="polite">Loading…</p>
	{:else}
		<PageHeader
			eyebrow="Reports · Claude · request #{request.id}"
			mode="claude"
			title="« {request.message} »"
			subtitle="{request.player ?? 'An account deleted'} · {kindLabel(request.kind)}{request.follows !== null
				? ` · follows request ${request.follows} of its session`
				: ''}"
		>
			{#snippet actions()}
				<Button onclick={copy}>{replay.label}</Button>
				<LinkButton href={requestTextHref(request!.id)} external title="This request in plain text, for an agent"
					>Digest for an agent</LinkButton
				>
			{/snippet}
			<div class="pills">
				<Pill tone={outcome.tone}>{outcome.label}</Pill>
				{#each request.signals as signal (signal)}<Pill tone="warn" dot={false}>{signalLabel(signal)}</Pill>{/each}
				<span class="faint small"><Time at={request.started_at} /></span>
			</div>
		</PageHeader>

		{#if copied !== null}
			<Panel title="Copied" level={3}>
				<p class="faint small">Read its checks before keeping it: they are proposed, not proven.</p>
				<pre class="code">{copied}</pre>
			</Panel>
		{/if}

		<Facts facts={facts} label="The request" />

		<div class="cols">
			<Panel title="What happened">
				{#if request.timeline.length === 0}
					<p class="empty">The game sent no chronology for this request.</p>
				{:else}
					<ol class="timeline">
						{#each request.timeline as line, index (index)}
							<li class:hot={hotLine(line)}>
								<span class="t">{elapsed(Number(line.t_ms ?? 0))}</span>
								<span class="src" data-src={line.src}>{line.src ?? ''}</span>
								<span class="text">{lineText(line)}</span>
							</li>
						{/each}
					</ol>
					{#if request.timeline_cut}<p class="faint small">Cut here: the whole is in the text for an agent.</p>{/if}
				{/if}
			</Panel>

			<div class="side">
				{#if request.incidents.length > 0}
					<Panel title={isPlay ? 'Why the body stopped' : 'Incidents'}>
						{#each request.incidents as incident, index (index)}
							<div class="incident">
								<div><b>{incident.type ?? 'incident'}</b>: {incident.goal ?? '—'}, {incident.reason ?? '—'}</div>
								{#if incident.summary}<p>{incident.summary}</p>{/if}
							</div>
						{/each}
						<p class="faint small">From the black box of the game: the values it wrote, not a guess.</p>
					</Panel>
				{/if}

				{#if request.images.length > 0}
					<Panel title="Before and after">
						<div class="pics">
							{#each request.images as kind (kind)}
								<figure>
									<img src={imageHref(request.id, kind)} alt="The world {kind} the request, drawn by the server" loading="lazy" />
									<figcaption>{kind} · drawn by the server</figcaption>
								</figure>
							{/each}
						</div>
					</Panel>
				{/if}

				<Panel title="Context Claude had">
					<p class="faint small">
						The message, the context of the game{request.prompt ? `, system prompt ${request.prompt}` : ''}.
					</p>
					<Button size="sm" onclick={() => (showContext = !showContext)} aria-expanded={showContext}
						>{showContext ? 'Hide' : 'Show'}</Button
					>
					{#if showContext}<pre class="code">{request.context || '(none sent)'}</pre>{/if}
				</Panel>
			</div>
		</div>

		{#if tools.length > 0}
			<Panel title="Its tools" flush>
				<Table label="Its tools" minWidth={560}>
					<thead>
						<tr>
							<th scope="col">Tool</th>
							<th scope="col" class="num">Calls</th>
							<th scope="col" class="num">Failed</th>
							<th scope="col">Why</th>
						</tr>
					</thead>
					<tbody>
						{#each tools as [name, figures] (name)}
							<tr>
								<td class="mono-small">{name}</td>
								<td class="num">{figures.calls}</td>
								<td class="num">{figures.failed}</td>
								<td>{Object.entries(figures.why ?? {}).map(([why, count]) => `${why || 'no reason'} ×${count}`).join(', ') || '—'}</td>
							</tr>
						{/each}
					</tbody>
				</Table>
			</Panel>
		{/if}
	{/if}
</div>

<style>
	.pills {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px;
		margin-top: 8px;
	}
	.cols {
		display: grid;
		grid-template-columns: minmax(0, 1.5fr) minmax(0, 1fr);
		gap: 12px;
		align-items: start;
	}
	@media (max-width: 1000px) {
		.cols {
			grid-template-columns: minmax(0, 1fr);
		}
	}
	.side {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}
	.timeline {
		list-style: none;
		margin: 0;
		padding: 0;
		max-height: 640px;
		overflow: auto;
	}
	.timeline li {
		display: grid;
		grid-template-columns: 64px 64px minmax(0, 1fr);
		gap: 8px;
		padding: 4px 0;
		border-bottom: 1px solid var(--line-soft);
		font-size: 0.875rem;
	}
	.timeline li.hot {
		background: color-mix(in oklab, var(--accent) 12%, transparent);
	}
	.timeline .t {
		color: var(--faint);
		font-variant-numeric: tabular-nums;
	}
	.timeline .src {
		color: var(--mode-claude);
	}
	.timeline .text {
		overflow-wrap: anywhere;
	}
	.incident p {
		margin: 4px 0 8px;
	}
	.pics {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 10px;
	}
	.pics figure {
		margin: 0;
		border: 2px solid var(--line);
	}
	.pics img {
		display: block;
		width: 100%;
		height: auto;
		image-rendering: pixelated;
	}
	.pics figcaption {
		font-size: 0.75rem;
		padding: 6px 8px;
	}
	.code {
		margin: 8px 0 0;
		padding: 10px 12px;
		border: 2px solid var(--line-soft);
		background: var(--bg);
		overflow-x: auto;
		white-space: pre-wrap;
		font: 0.78rem/1.5 ui-monospace, Menlo, monospace;
	}
</style>
