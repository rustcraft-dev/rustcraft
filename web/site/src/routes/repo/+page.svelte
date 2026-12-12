<script lang="ts">
	// The state of the repository on GitHub, read by the browser (#lib/github.ts): kept 5 minutes
	// in the tab, read again every 10 minutes while the page is shown.
	import { onMount } from 'svelte';
	import PageHead from '$ui/PageHead.svelte';
	import { ISSUES, RELEASES, REPO, SITE } from '$ui/links.ts';
	import CodeTabs from '#lib/components/CodeTabs.svelte';
	import { ago } from '#lib/codebase.ts';
	import { duration, fetchRepoState, seconds, type RepoState, type Run } from '#lib/github.ts';

	const REFRESH_MS = 10 * 60_000;
	const SHOWN = 5;

	let repo = $state<RepoState | null>(null);
	let now = $state(Date.now());

	onMount(() => {
		let alive = true;
		const refresh = async () => {
			const fresh = await fetchRepoState();
			if (alive) repo = fresh;
		};
		refresh();
		const timer = setInterval(() => {
			if (document.visibilityState === 'visible') refresh();
		}, REFRESH_MS);
		const clock = setInterval(() => (now = Date.now()), 15_000);
		// Back to a tab left in the background: read again (from the tab's cache if recent)
		const shown = () => {
			if (document.visibilityState === 'visible') refresh();
		};
		document.addEventListener('visibilitychange', shown);
		return () => {
			alive = false;
			clearInterval(timer);
			clearInterval(clock);
			document.removeEventListener('visibilitychange', shown);
		};
	});

	const since = (time: string) => ago(seconds(time, now));

	/** How a run ended, as the page shows it. */
	function look(run: Run): { tone: 'good' | 'bad' | 'busy' | 'quiet'; word: string } {
		if (run.status !== 'completed') return { tone: 'busy', word: 'running' };
		switch (run.conclusion) {
			case 'success':
				return { tone: 'good', word: 'passed' };
			case 'failure':
			case 'timed_out':
			case 'startup_failure':
				return { tone: 'bad', word: 'failed' };
			default:
				return { tone: 'quiet', word: run.conclusion ?? run.status };
		}
	}
	const took = (run: Run) =>
		run.status === 'completed'
			? `took ${duration(seconds(run.started, run.updated))}`
			: `for ${duration(seconds(run.started, now))}`;

	/** The last finished run of each workflow, for the line over the table. */
	const verdict = $derived.by(() => {
		const workflows = repo?.workflows;
		if (!workflows?.length) return null;
		const ends = workflows
			.map((w) => w.runs.find((r) => r.status === 'completed' && r.conclusion !== 'cancelled' && r.conclusion !== 'skipped'))
			.filter((r): r is Run => !!r);
		const failed = ends.filter((r) => look(r).tone === 'bad');
		const running = workflows.filter((w) => w.runs[0].status !== 'completed').length;
		return { failed, running, total: workflows.length };
	});

	const stable = $derived(repo?.releases?.find((r) => !r.prerelease) ?? null);
	const rolling = $derived(repo?.releases?.filter((r) => r.prerelease) ?? []);
	const count = (n: number, more: boolean) => (more ? `${n}+` : `${n}`);
</script>

<svelte:head>
	<link rel="canonical" href="{SITE}/repo/" />
</svelte:head>

<CodeTabs current="repo" />

<PageHead
	title="Repository"
	kicker="The repository, live"
	description="The state of rustcraft-dev/rustcraft on GitHub: the checks of main, its latest commits, the open issues and pull requests, the releases."
>
	<a class="btn" href={REPO}>Open on GitHub</a>
	<a class="btn" href="/code/">The code in numbers</a>
</PageHead>

<div class="band">
	<div class="wrap">
		{#if !repo}
			<p class="muted">Loading…</p>
		{:else}
			<p class="muted small status">
				Read from GitHub {ago((now - repo.read) / 1000)} · again every 10 minutes
			</p>
			{#if repo.limitedUntil && repo.limitedUntil > now}
				<p class="notice">
					GitHub answers 60 requests an hour to an address without an account, and yours has used
					them. It answers again at {new Date(repo.limitedUntil).toLocaleTimeString('en-GB', {
						hour: '2-digit',
						minute: '2-digit'
					})}; everything is on <a href={REPO}>GitHub</a> meanwhile.
				</p>
			{/if}

			<section class="panel card" aria-labelledby="checks">
				<div class="head">
					<h2 id="checks">Checks on main</h2>
					<a class="small" href="{REPO}/actions?query=branch%3Amain">All runs →</a>
				</div>
				{#if repo.workflows === null}
					<p class="muted">The checks could not be read.</p>
				{:else if !verdict}
					<p class="muted">No run of main yet.</p>
				{:else}
					<p class="verdict" class:bad={verdict.failed.length > 0}>
						{#if verdict.failed.length}
							{verdict.failed.length} of {verdict.total} workflows failed their last run
						{:else}
							Every workflow passed its last run
						{/if}
						{#if verdict.running}<span class="muted"> · {verdict.running} running</span>{/if}
					</p>
					<ul class="runs">
						{#each repo.workflows as w (w.path)}
							{@const last = w.runs[0]}
							{@const l = look(last)}
							<li>
								<span class="dot {l.tone}" aria-hidden="true"></span>
								<a class="name" href={last.url}>{w.name}</a>
								<span class="word {l.tone}">{l.word}</span>
								<span class="meta"
									>{took(last)} · <code>{last.sha.slice(0, 7)}</code> · {since(last.started)}</span
								>
								<span class="history" title="The latest runs, newest on the left">
									{#each w.runs.slice(0, 8) as r (r.url)}
										<a class="pip {look(r).tone}" href={r.url} title="{look(r).word}, {since(r.started)}"
											><span class="visually-hidden">{look(r).word}</span></a
										>
									{/each}
								</span>
							</li>
						{/each}
					</ul>
				{/if}
			</section>

			<div class="two">
				<section class="panel card" aria-labelledby="commits">
					<div class="head">
						<h2 id="commits">Latest commits</h2>
						<a class="small" href="{REPO}/commits/main">History →</a>
					</div>
					{#if repo.commits === null}
						<p class="muted">The commits could not be read.</p>
					{:else}
						<ul class="rows">
							{#each repo.commits as c (c.sha)}
								<li>
									<a class="mono" href={c.url}>{c.sha.slice(0, 7)}</a>
									<span class="title">{c.title}</span>
									<span class="meta">{c.author} · {since(c.time)}</span>
								</li>
							{/each}
						</ul>
					{/if}
				</section>

				<section class="panel card" aria-labelledby="releases">
					<div class="head">
						<h2 id="releases">Releases</h2>
						<a class="small" href={RELEASES}>All →</a>
					</div>
					{#if repo.releases === null}
						<p class="muted">The releases could not be read.</p>
					{:else}
						{#if stable}
							<a class="release" href={stable.url}>
								<span class="label">Latest release</span>
								<span class="value">{stable.name}</span>
								<span class="sub">{since(stable.published)} · {stable.assets} files</span>
							</a>
						{/if}
						{#if rolling.length}
							<h3>Builds of main</h3>
							<ul class="rows wide">
								{#each rolling as r (r.tag)}
									<li>
										<a class="mono" href={r.url}>{r.tag}</a>
										<span class="title">{r.name}</span>
										<span class="meta">{since(r.published)} · {r.assets} files</span>
									</li>
								{/each}
							</ul>
						{/if}
					{/if}
				</section>
			</div>

			<div class="two">
				{#each [{ id: 'issues', title: 'Open issues', all: ISSUES, key: 'issues' }, { id: 'pulls', title: 'Open pull requests', all: `${REPO}/pulls`, key: 'pulls' }] as box (box.id)}
					<section class="panel card" aria-labelledby={box.id}>
						<div class="head">
							<h2 id={box.id}>
								{box.title}
								{#if repo.open}<span class="count"
										>{count(repo.open[box.key as 'issues' | 'pulls'].length, repo.open.more)}</span
									>{/if}
							</h2>
							<a class="small" href={box.all}>All →</a>
						</div>
						{#if repo.open === null}
							<p class="muted">They could not be read.</p>
						{:else if repo.open[box.key as 'issues' | 'pulls'].length === 0}
							<p class="muted">None open.</p>
						{:else}
							<ul class="rows">
								{#each repo.open[box.key as 'issues' | 'pulls'].slice(0, SHOWN) as i (i.number)}
									<li>
										<a class="mono" href={i.url}>#{i.number}</a>
										<span class="title">{i.title}</span>
										<span class="meta"
											>{i.author} · {since(i.created)}{#each i.labels as label (label)}
												<span class="tag">{label}</span>{/each}</span
										>
									</li>
								{/each}
							</ul>
						{/if}
					</section>
				{/each}
			</div>
		{/if}
	</div>
</div>

<style>
	.status {
		margin: 0 0 16px;
	}
	h2 {
		margin: 0;
		font-size: 1.2rem;
	}
	h3 {
		margin: 16px 0 0;
		font-size: 0.95rem;
		color: var(--muted);
		font-weight: 500;
	}
	.head {
		display: flex;
		justify-content: space-between;
		align-items: baseline;
		gap: 12px;
		margin-bottom: 8px;
	}
	.count {
		margin-left: 6px;
		color: var(--gold);
		font-family: var(--display);
	}
	.muted {
		color: var(--muted);
		margin: 4px 0;
	}
	.small {
		font-size: 0.875rem;
	}
	.mono,
	code {
		font-family: var(--mono);
		font-size: 0.85em;
	}
	.card {
		margin-bottom: 16px;
		min-width: 0;
	}
	.two {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 380px), 1fr));
		gap: 0 16px;
	}
	.notice {
		padding: 12px 16px;
		margin: 0 0 16px;
		background: var(--panel);
		border: 1px solid var(--line);
		border-left: 3px solid var(--gold);
	}
	.verdict {
		margin: 0 0 8px;
		color: var(--green);
	}
	.verdict.bad {
		color: var(--red);
	}

	.runs,
	.rows {
		list-style: none;
		padding: 0;
		margin: 0;
	}
	.runs li {
		display: grid;
		grid-template-columns: 10px minmax(0, 1fr) auto;
		align-items: center;
		gap: 2px 10px;
		padding: 8px 0;
		border-bottom: 1px solid var(--line);
		font-size: 0.9rem;
	}
	.runs .name {
		text-decoration: none;
		font-weight: 500;
	}
	.runs .meta,
	.runs .history {
		grid-column: 2 / -1;
	}
	.word {
		font-size: 0.85rem;
	}
	.dot {
		width: 10px;
		height: 10px;
	}
	.history {
		display: flex;
		gap: 3px;
	}
	.pip {
		display: block;
		width: 8px;
		height: 8px;
	}
	.good {
		color: var(--green);
	}
	.bad {
		color: var(--red);
	}
	.busy {
		color: var(--gold);
	}
	.quiet {
		color: var(--muted);
	}
	.dot.good,
	.pip.good {
		background: var(--green);
	}
	.dot.bad,
	.pip.bad {
		background: var(--red);
	}
	.dot.busy,
	.pip.busy {
		background: var(--gold);
	}
	.dot.quiet,
	.pip.quiet {
		background: var(--raise-hover);
	}

	.rows li {
		display: grid;
		grid-template-columns: 4.5em minmax(0, 1fr);
		gap: 0 10px;
		padding: 6px 0;
		border-bottom: 1px solid var(--line);
		font-size: 0.875rem;
	}
	.rows.wide li {
		grid-template-columns: 9em minmax(0, 1fr);
	}
	.rows a {
		text-decoration: none;
	}
	.title {
		overflow-wrap: anywhere;
	}
	.meta {
		grid-column: 2;
		color: var(--muted);
		font-size: 0.8rem;
	}
	.meta .tag {
		margin-left: 6px;
	}

	.release {
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding: 14px 16px;
		margin-top: 4px;
		color: var(--text);
		text-decoration: none;
		background: var(--slot);
		box-shadow:
			inset 2px 2px 0 var(--bevel-lo),
			inset -2px -2px 0 var(--bevel-hi);
	}
	.release .label,
	.release .sub {
		color: var(--muted);
		font-size: 0.8rem;
	}
	.release .value {
		color: var(--gold);
		font-family: var(--display);
		font-size: 1.7rem;
		line-height: 1.2;
	}
</style>
