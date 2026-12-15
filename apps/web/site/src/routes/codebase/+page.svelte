<script lang="ts">
	// The state of the codebase, read from /codebase.json (#lib/codebase.ts) and again each minute
	// while the page is shown: the file is written again every 2 minutes. A JSON written by an
	// older script (no weeks, no inventory) still shows every section it has the numbers for.
	import { onMount } from 'svelte';
	import { DISCORD, REPO, SITE, WIKI } from '@rustcraft/ui/links.ts';
	import CiPill from '#lib/components/CiPill.svelte';
	import CodeTabs from '#lib/components/CodeTabs.svelte';
	import GrowthChart from '#lib/components/code/GrowthChart.svelte';
	import Ranking from '#lib/components/code/Ranking.svelte';
	import Treemap from '#lib/components/code/Treemap.svelte';
	import WeeksChart from '#lib/components/code/WeeksChart.svelte';
	import { ago, en, fetchCodebase, short, type Codebase, type Inventory, type Window } from '#lib/codebase.ts';

	const REFRESH_MS = 60_000;
	/** The day the size of the code is compared with: the start of the current push. */
	const BASE_DAY = '2026-10-01';
	const BASE_NAME = '1 October';
	const BASE_MONTH = 'October';

	let data = $state<Codebase | null>(null);
	let failed = $state(false);
	let now = $state(Date.now());
	let log = $state(false);

	onMount(() => {
		let alive = true;
		const refresh = async () => {
			const fresh = await fetchCodebase();
			if (!alive) return;
			if (fresh) data = fresh;
			failed = !fresh && !data;
		};
		refresh();
		const timer = setInterval(() => {
			now = Date.now();
			if (document.visibilityState === 'visible') refresh();
		}, REFRESH_MS);
		const clock = setInterval(() => (now = Date.now()), 15_000);
		// Back to a tab left in the background: read it again at once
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

	const MON = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
	const dname = (date: string) => {
		const d = new Date(`${date}T12:00:00Z`);
		return `${d.getUTCDate()} ${MON[d.getUTCMonth()]} ${d.getUTCFullYear()}`;
	};
	const WORDS = ['', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine', 'ten',
		'eleven', 'twelve', 'thirteen', 'fourteen', 'fifteen', 'sixteen', 'seventeen', 'eighteen', 'nineteen'];
	const TENS = ['', '', 'twenty', 'thirty', 'forty', 'fifty', 'sixty', 'seventy', 'eighty', 'ninety'];
	/** `Eighty-one` for 81; digits from 100. */
	const words = (n: number) => {
		const w = n < 20 ? WORDS[n] : n < 100 ? TENS[Math.floor(n / 10)] + (n % 10 ? `-${WORDS[n % 10]}` : '') : en(n);
		return w.charAt(0).toUpperCase() + w.slice(1);
	};
	const net = (w: Window) => w.added - w.removed;
	const signed = (n: number) => `${n >= 0 ? '+' : '−'}${en(Math.abs(n))}`;

	const updated = $derived(data ? (now - Date.parse(data.generated_at)) / 1000 : 0);
	const daily = $derived(data?.daily ?? []);
	const base = $derived(daily.find((d) => d.date === BASE_DAY && d.lines > 0) ?? null);
	const times = $derived(data && base ? Math.round(data.totals.lines / base.lines) : null);
	const restart = $derived(daily.find((d) => d.date >= BASE_DAY && d.commits > 0)?.date ?? null);
	const million = $derived(restart ? (daily.find((d) => d.date >= restart && d.lines >= 1e6)?.date ?? null) : null);
	// The curve starts on the base day: where the work started from, then its pace
	const recent = $derived(daily.filter((d) => d.date >= BASE_DAY));
	const commitsBefore = $derived(daily.slice(0, daily.length - recent.length).reduce((n, d) => n + d.commits, 0));
	const daysBetween = (a: string, b: string) => Math.round((Date.parse(b) - Date.parse(a)) / 86_400_000);

	// How fast it moves
	const windows = $derived(
		data
			? ([
					['Last 24 hours', data.windows['24h'], 1],
					['Last 7 days', data.windows['7d'], 7],
					['Last 30 days', data.windows['30d'], 30]
				] as const)
			: []
	);
	const pace = $derived(data ? net(data.windows['30d']) / 30 : 0);
	const streak = $derived.by(() => {
		let n = 0;
		for (let i = daily.length - 1; i >= 0; i--) {
			// today without a commit yet does not end the run
			if (daily[i].commits > 0) n++;
			else if (i < daily.length - 1) break;
		}
		return n;
	});
	// The day the code (comments and blanks left out) grew the most, and by how much
	const bestCode = $derived.by(() => {
		let best: { date: string; gained: number } | null = null;
		for (let i = 1; i < daily.length; i++) {
			const gained = daily[i].code - daily[i - 1].code;
			if (!best || gained > best.gained) best = { date: daily[i].date, gained };
		}
		return best;
	});
	const bestDay = $derived(daily.length ? daily.reduce((a, b) => (b.commits > a.commits ? b : a)) : null);
	const bestAdded = $derived(daily.length ? daily.reduce((a, b) => (b.added > a.added ? b : a)) : null);
	const pulse = $derived.by(() => {
		if (!data) return [];
		const week = data.windows['7d'].commits;
		const out: [string, string][] = [];
		if (week) out.push([`1 every ${Math.max(1, Math.round((7 * 24 * 60) / week))} min`, 'a commit, day and night, this week']);
		out.push([`${pace >= 0 ? '+' : '−'}${short(Math.abs(pace))} a day`, 'net lines over the last 30 days']);
		if (streak > 1) out.push([`${streak} days`, 'in a row with at least one commit']);
		if (bestCode && bestCode.gained > 0)
			out.push([`+${en(bestCode.gained)} lines of code`, `the record for one day, ${dname(bestCode.date)}`]);
		return out;
	});

	// The map of the code
	const COLORS = ['#ff6a1a', '#ff8a45', '#ffa36a', '#ffb27a', '#e3593f', '#c8500f', '#b48cff', '#7fe6ff', '#9af0a4', '#d8ccbd', '#8a6c55', '#5a4636'];
	const MORE_COLORS = ['#ffd27a', '#6be27a', '#e7b4ff', '#ff9a86', '#c4f5ff'];
	const ABOUT: Record<string, string> = {
		client: 'the game you run (Bevy)',
		server: 'worlds, rules, network',
		shared: 'game logic, worldgen',
		games: 'the mini-games of the network',
		hub: 'accounts, friends, admin',
		assets: 'content, lang, shaders',
		crates: 'protocol, audio, mods API',
		tools: 'generators, dev scripts',
		web: 'site, wiki, account',
		docs: 'how-tos, reference',
		launcher: 'the launcher (egui)',
		apps: 'site, wiki, launcher'
	};
	const tree = $derived.by(() => {
		if (!data) return [];
		const total = data.totals.lines;
		const big = data.areas.filter((a) => a.lines >= total * 0.015);
		const rest = data.areas.filter((a) => a.lines < total * 0.015).reduce((s, a) => s + a.lines, 0);
		const items: { name: string; lines: number; color: string; about?: string }[] = big.map((a, i) => ({ name: a.name, lines: a.lines, color: COLORS[i % (COLORS.length - 1)], about: ABOUT[a.name] }));
		if (rest) items.push({ name: 'everything else', lines: rest, color: COLORS[COLORS.length - 1] });
		return items;
	});
	// The weeks since the first one with a commit, among those the JSON carries
	const weeks = $derived.by(() => {
		const all = data?.weeks ?? [];
		const first = all.findIndex((w) => w.commits > 0);
		return first < 0 ? [] : all.slice(first);
	});
	const weekSeries = $derived.by(() => {
		const sum: Record<string, number> = {};
		for (const w of weeks) for (const [n, v] of Object.entries(w.areas)) sum[n] = (sum[n] ?? 0) + Math.abs(v);
		const top = Object.entries(sum)
			.sort((a, b) => b[1] - a[1])
			.slice(0, 10)
			.map(([n]) => n);
		const color = (n: string) => tree.find((t) => t.name === n)?.color;
		// Folders no longer in the tree (moved away) take colours the map does not use
		const spare = [...COLORS, ...MORE_COLORS].filter((c) => !tree.some((t) => t.color === c));
		let k = 0;
		return [
			...top.map((name) => ({ name, color: color(name) ?? spare[k++ % Math.max(1, spare.length)] ?? COLORS[0] })),
			{ name: 'other', color: COLORS[COLORS.length - 1], label: 'other folders' }
		];
	});
	const langs = $derived((data?.languages ?? []).slice(0, 10));
	const langColor = (kind: string) => (kind === 'code' ? 'var(--accent)' : kind === 'docs' ? 'var(--link)' : 'var(--mode)');

	// What a million lines hold: in the order of the page, the most telling ones lit
	const INVENTORY: [keyof Inventory, string, boolean?][] = [
		['tests', 'tests (#[test])', true],
		['e2e_files', 'end-to-end test files'],
		['rust_functions', 'Rust functions'],
		['rust_types', 'structs and enums'],
		['cargo_packages', 'Cargo packages', true],
		['dependencies', 'third-party crates in the lock files'],
		['network_games', 'mini-games of the network', true],
		['content_packs', 'content packs'],
		['wit_functions', 'functions in the mods API (WIT)'],
		['textures', 'textures (PNG)'],
		['sounds', 'sounds'],
		['codex_guides', 'Codex guides'],
		['game_languages', 'languages of the game'],
		['sql_migrations', 'SQL migrations'],
		['protocol_changes', 'protocol changes'],
		['ci_workflows', 'CI workflows'],
		['docs_pages', 'pages of docs'],
		['changelog_waiting', 'changelog entries waiting'],
		['releases', 'versions released', true]
	];
	const inventory = $derived(
		data?.inventory
			? INVENTORY.filter(([key]) => data?.inventory?.[key] !== undefined).map(([key, label, hot]) => ({
					value: data?.inventory?.[key] ?? 0,
					label,
					hot
				}))
			: []
	);

	// Commits
	const kinds = $derived(Object.entries(data?.kinds_30d ?? {}).filter(([k]) => k !== 'other'));
	const kindColor = (k: string) => (k === 'feat' ? 'var(--accent)' : k === 'fix' ? 'var(--link)' : 'var(--line-hover)');
	const people = $derived((data?.authors ?? []).filter((a) => a.commits > 1 && !/\bbot\b|\[bot\]/i.test(a.name)));
	const commitKind = (title: string) => /^([a-z]+)(\([^)]*\))?!?:/.exec(title)?.[1] ?? '';
	const commitText = (title: string) => title.replace(/^[a-z]+(\([^)]*\))?!?:\s*/, '');

	const CONTRIBUTE = [
		{ title: 'Build it', text: 'Install Rust, clone the repository and run the game from the sources.', href: `${WIKI}/contribute/first-build/` },
		{ title: 'Architecture', text: 'How the crates fit together, a server tick, a client frame, what must stay true.', href: `${WIKI}/reference/architecture/` },
		{ title: 'Mods', text: 'New behaviour as a Rust crate compiled to WebAssembly, loaded by the server.', href: `${WIKI}/mods/` },
		{ title: 'Contributing', text: 'The checks, the tests, the commit messages and the branches.', href: `${WIKI}/contribute/contributing/` }
	];
</script>

<svelte:head>
	<link rel="canonical" href="{SITE}/codebase/" />
</svelte:head>

<CodeTabs
	current="code"
	title="Codebase"
	description="The repository in numbers, as it is on main, read again every two minutes."
>
	{#snippet state()}<CiPill />{/snippet}
	<a class="btn sm" href={REPO}>The code on GitHub ↗</a>
	<a class="btn sm" href="#contribute">Contribute</a>
</CodeTabs>

{#if data}
	<section class="hero">
		<div class="wrap">
			<div class="top">
				<a class="pill live" href={`${data.repository}/commit/${data.head.sha}`}>
					<i class="dot" aria-hidden="true"></i>
					<span>Live from main at <code>{data.head.sha.slice(0, 9)}</code> · updated {ago(updated)}</span>
				</a>
				<div class="scale" role="group" aria-label="Scale of the chart">
					<button type="button" class="btn sm" aria-pressed={!log} onclick={() => (log = false)}>Linear</button>
					<button type="button" class="btn sm" aria-pressed={log} onclick={() => (log = true)}>Log</button>
				</div>
			</div>
			<h2>
				<span class="n">{en(data.totals.lines)}</span> lines.{#if times && times >= 2}<br />{words(times)} times more than in {BASE_MONTH}.{/if}
			</h2>
			{#if base && restart}
				<p class="lede">
					Work started again on {dname(restart)}, from a {en(base.lines)}-line prototype{#if million},
						and {daysBetween(restart, million)} days later it crossed a million lines{/if}. Today: {en(data.totals.files)} files and
					{en(data.totals.commits)} commits.
				</p>
			{/if}
			<GrowthChart daily={recent} {log} {commitsBefore} />
		</div>
		<div class="wrap counters">
			<div><b>{en(data.totals.lines)}</b><span>lines</span></div>
			<div><b>{en(data.totals.code)}</b><span>lines of code</span></div>
			<div><b>{en(data.totals.files)}</b><span>files</span></div>
			<div><b>{en(data.totals.commits)}</b><span>commits</span></div>
			<div><b>{en(data.totals.contributors)}</b><span>contributors</span></div>
			{#if times}<div><b>×{times}</b><span>since {BASE_NAME}</span></div>{/if}
		</div>
	</section>

	<section class="band">
		<div class="wrap">
			<div class="head">
				<h2>How fast it moves</h2>
				<p class="sub">Counted on <code>main</code>, merges left out, at the time each commit reached the branch.</p>
			</div>
			<div class="speed">
				{#each windows as [label, w, days] (label)}
					<div class="sp">
						<h3>{label}</h3>
						<div class="big">{en(w.commits)} <small>commits</small></div>
						<dl>
							<dt>Lines written</dt><dd class="add">+{en(w.added)}</dd>
							<dt>Lines deleted</dt><dd class="rem">−{en(w.removed)}</dd>
							<dt>Net</dt><dd>{signed(net(w))}</dd>
							{#if w.commits}
								<dt>A commit every</dt><dd>{en(Math.max(1, (days * 24 * 60) / w.commits))} min</dd>
							{/if}
						</dl>
					</div>
				{/each}
			</div>
			<ul class="pulse">
				{#each pulse as [b, s] (s)}
					<li><b>{b}</b><span>{s}</span></li>
				{/each}
			</ul>
		</div>
	</section>

	<section class="band alt">
		<div class="wrap">
			<Ranking lines={data.totals.lines} {pace} />
		</div>
	</section>

	<section class="band">
		<div class="wrap">
			<div class="head">
				<h2>The map of the code</h2>
				<p class="sub">Each block is a folder of the repository, sized by its lines.</p>
			</div>
			<Treemap items={tree} />
			<div class="grid2">
				{#if weeks.length}
					<div class="panel">
						<h3>Where the lines went, week by week</h3>
						<p class="cap">Net lines per folder: its size at the end of each week against the week before.</p>
						<WeeksChart {weeks} series={weekSeries} />
					</div>
				{/if}
				<div class="panel">
					<h3>Languages</h3>
					{#if langs.length}
						<p class="cap">
							{langs[0].name} is {Math.round((langs[0].lines / data.totals.lines) * 100)}% of every line; {data.languages.length} languages
							in all.
						</p>
					{/if}
					<ul class="bars">
						{#each langs as l (l.name)}
							<li>
								<span class="l">{l.name}</span>
								<span class="t"><i style:width="{Math.max(1, (l.lines / langs[0].lines) * 100)}%" style:background={langColor(l.kind)}></i></span>
								<span class="v" title="{en(l.lines)} lines in {en(l.files)} files">{short(l.lines)}</span>
							</li>
						{/each}
					</ul>
					<p class="key"><i style:background="var(--accent)"></i>code <i style:background="var(--mode)"></i>data <i style:background="var(--link)"></i>docs</p>
				</div>
			</div>
		</div>
	</section>

	{#if inventory.length}
		<section class="band alt">
			<div class="wrap">
				<div class="head">
					<h2>What a million lines hold</h2>
					<p class="sub">Counted in the tree of <code>main</code> by the same script, every 2 minutes.</p>
				</div>
				<ul class="inv">
					{#each inventory as item (item.label)}
						<li class:hot={item.hot}><b>{en(item.value)}</b><span>{item.label}</span></li>
					{/each}
				</ul>
			</div>
		</section>
	{/if}

	<section class="band">
		<div class="wrap grid2">
			<div class="panel">
				<h3>What the commits do, last 30 days</h3>
				<p class="cap">From the Conventional Commit type of each title.</p>
				<ul class="bars">
					{#each kinds as [k, n] (k)}
						<li>
							<span class="l mono">{k}</span>
							<span class="t"><i style:width="{Math.max(1, (n / kinds[0][1]) * 100)}%" style:background={kindColor(k)}></i></span>
							<span class="v">{en(n)}</span>
						</li>
					{/each}
				</ul>
			</div>
			<div class="panel">
				<h3>Records</h3>
				<p class="cap">Over the whole history.</p>
				<ul class="records">
					{#if bestDay}<li><b>{en(bestDay.commits)} commits</b><span>in one day, {dname(bestDay.date)}</span></li>{/if}
					{#if bestAdded}<li><b>+{en(bestAdded.added)} lines</b><span>written in one day, {dname(bestAdded.date)}</span></li>{/if}
					{#if data.biggest_file?.path}
						<li><b>{en(data.biggest_file.lines)} lines</b><span>the biggest file, <code>{data.biggest_file.path}</code></span></li>
					{/if}
					{#if data.inventory?.rust_functions}
						<li>
							<b>{en(data.inventory.rust_functions)} functions</b><span
								>and {en(data.inventory.rust_types ?? 0)} structs and enums</span
							>
						</li>
					{/if}
				</ul>
			</div>
		</div>
	</section>

	<section class="band alt">
		<div class="wrap">
			<div class="head row">
				<div>
					<h2>Latest commits</h2>
					<p class="sub">Straight from main; each one opens on GitHub.</p>
				</div>
				<a class="btn sm" href={REPO}>The repository ↗</a>
			</div>
			<ul class="feed">
				{#each data.recent.slice(0, 12) as c (c.sha)}
					{@const k = commitKind(c.title)}
					<li>
						<a href={`${data.repository}/commit/${c.sha}`}>
							<span class="k {k}">{k || c.sha.slice(0, 7)}</span>
							<span class="tt">{commitText(c.title)}</span>
							<span class="m"
								><span class="add">+{en(c.added)}</span> <span class="rem">−{en(c.removed)}</span> · {c.author} · {ago(
									now / 1000 - c.time
								)}</span
							>
						</a>
					</li>
				{/each}
			</ul>
			<div class="panel people">
				<h3>People</h3>
				<p class="cap">{data.totals.contributors} people have committed; {data.windows['30d'].authors} in the last 30 days.</p>
				<ul class="bars">
					{#each people as a (a.name)}
						<li>
							<span class="l">{a.name}</span>
							<span class="t"><i style:width="{Math.max(1, (a.commits / people[0].commits) * 100)}%" style:background={a.commits_30d ? 'var(--accent)' : 'var(--line-hover)'}></i></span>
							<span class="v" title="{en(a.commits_30d)} in the last 30 days">{en(a.commits)}</span>
						</li>
					{/each}
				</ul>
			</div>
			<p class="foot">
				Lines of text files in a known language (code, data such as RON and TOML, and Markdown); lock files and
				files over 1 MB are left out. Days are in {data.timezone} time. Counted by
				<code>tools/dev/codebase_stats.py</code> on a mirror of the repository.
			</p>
		</div>
	</section>
{:else}
	<section class="band">
		<div class="wrap">
			<p class="muted">{failed ? 'The numbers are not available right now.' : 'Loading…'}</p>
		</div>
	</section>
{/if}

<section class="band" id="contribute">
	<div class="wrap">
		<h2>Working on the code</h2>
		<p class="lead">
			Everything in the repository is open, in English, and checked by the same tests on every machine. Start with an
			issue, or ask on the <a href={DISCORD}>Discord</a>.
		</p>
		<ul class="contribute">
			{#each CONTRIBUTE as item (item.title)}
				<li>
					<a class="go" href={item.href}><strong>{item.title}</strong><span>{item.text}</span></a>
				</li>
			{/each}
		</ul>
	</div>
</section>

<style>
	code,
	.mono {
		font-family: var(--mono);
		font-size: 0.88em;
	}
	.muted {
		color: var(--muted);
	}

	/* The hero: the number, the story, the curve, the counters */
	.hero {
		padding: clamp(24px, 4vw, 44px) var(--gutter) 0;
		background: linear-gradient(180deg, var(--bg), #1b1410);
		border-top: 1px solid var(--line-soft);
		border-bottom: 2px solid var(--line-soft);
	}
	.top {
		display: flex;
		flex-wrap: wrap;
		gap: 10px 20px;
		align-items: center;
		justify-content: space-between;
	}
	.pill {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		padding: 3px 10px;
		border: 2px solid var(--line);
		background: var(--side);
		color: var(--fg-2);
		font-size: 13px;
		text-decoration: none;
		max-width: 100%;
	}
	.pill:hover {
		border-color: var(--line-hover);
	}
	.dot {
		width: 8px;
		height: 8px;
		background: var(--ok-dot);
		display: inline-block;
		animation: blink 1.6s steps(2) infinite;
	}
	@keyframes blink {
		50% {
			opacity: 0.25;
		}
	}
	@media (prefers-reduced-motion: reduce) {
		.dot {
			animation: none;
		}
	}
	.scale {
		display: flex;
		gap: 6px;
	}
	.hero h2 {
		font-size: clamp(30px, 5.4vw, 58px);
		margin: 16px 0 0;
		line-height: 1.1;
		letter-spacing: 0.5px;
	}
	.hero h2 .n {
		color: var(--accent);
	}
	.lede {
		color: var(--fg-2);
		font-size: 17px;
		max-width: 62ch;
		margin: 12px 0 0;
	}
	.counters {
		display: grid;
		grid-template-columns: repeat(6, minmax(0, 1fr));
		border-top: 2px solid var(--line-soft);
		margin-top: 8px;
	}
	.counters > div {
		padding: 18px 16px 20px;
		border-right: 2px solid var(--line-soft);
	}
	.counters > div:last-child {
		border-right: 0;
	}
	.counters b {
		display: block;
		font-weight: 400;
		font-size: clamp(22px, 2.4vw, 30px);
		color: var(--fg-strong);
		line-height: 1.1;
	}
	.counters span {
		color: var(--muted);
		font-size: 13px;
	}
	@media (max-width: 1000px) {
		.counters {
			grid-template-columns: repeat(3, minmax(0, 1fr));
		}
		.counters > div:nth-child(3n) {
			border-right: 0;
		}
		.counters > div:nth-child(-n + 3) {
			border-bottom: 2px solid var(--line-soft);
		}
	}
	@media (max-width: 560px) {
		.counters {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
		.counters > div {
			border-right: 2px solid var(--line-soft);
			border-bottom: 2px solid var(--line-soft);
			padding: 14px 12px;
		}
		.counters > div:nth-child(2n) {
			border-right: 0;
		}
		.counters > div:nth-last-child(-n + 2) {
			border-bottom: 0;
		}
	}

	/* The heads of the bands */
	.head {
		margin-bottom: 22px;
	}
	.head.row {
		display: flex;
		flex-wrap: wrap;
		justify-content: space-between;
		align-items: end;
		gap: 12px;
	}
	.head h2 {
		margin: 0;
		font-size: clamp(22px, 2.6vw, 30px);
	}
	.sub {
		color: var(--muted);
		margin: 6px 0 0;
		max-width: 72ch;
	}

	/* How fast it moves */
	.speed {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 16px;
	}
	@media (max-width: 860px) {
		.speed {
			grid-template-columns: minmax(0, 1fr);
		}
	}
	.sp {
		background: var(--surface);
		border: 2px solid var(--line);
		box-shadow:
			inset 0 2px var(--bevel-hi),
			inset 0 -3px var(--bevel-lo);
		padding: 18px;
	}
	.sp h3 {
		margin: 0;
		font-weight: 400;
		color: var(--muted);
		font-size: 14px;
	}
	.big {
		font-size: clamp(30px, 3.6vw, 42px);
		color: var(--fg-strong);
		line-height: 1.1;
		margin-top: 6px;
	}
	.big small {
		font-size: 15px;
		color: var(--muted);
	}
	dl {
		display: grid;
		grid-template-columns: auto auto;
		justify-content: space-between;
		gap: 4px 12px;
		margin: 14px 0 0;
		font-size: 14px;
	}
	dt {
		color: var(--muted);
	}
	dd {
		margin: 0;
		text-align: right;
	}
	.add {
		color: var(--ok);
	}
	.rem {
		color: var(--danger);
	}
	.pulse {
		margin: 22px 0 0;
		padding: 0;
		list-style: none;
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
		gap: 16px;
	}
	.pulse li {
		border-left: 4px solid var(--accent);
		padding: 4px 0 4px 14px;
	}
	.pulse b {
		display: block;
		font-weight: 400;
		color: var(--fg-strong);
		font-size: 22px;
	}
	.pulse span {
		color: var(--muted);
		font-size: 14px;
	}

	/* Panels side by side */
	.grid2 {
		display: grid;
		grid-template-columns: minmax(0, 1.35fr) minmax(0, 1fr);
		gap: 18px;
		margin-top: 18px;
	}
	.wrap.grid2 {
		margin-top: 0;
	}
	.grid2 > :only-child {
		grid-column: 1 / -1;
	}
	@media (max-width: 900px) {
		.grid2 {
			grid-template-columns: minmax(0, 1fr);
		}
	}
	.panel {
		min-width: 0;
		border-color: var(--line-soft);
	}
	.panel h3 {
		margin: 0 0 4px;
		font-weight: 400;
		font-size: 18px;
		color: var(--fg-strong);
	}
	.cap {
		color: var(--muted);
		font-size: 13px;
		margin: 0 0 14px;
	}
	.bars {
		display: grid;
		gap: 9px;
		list-style: none;
		margin: 0;
		padding: 0;
	}
	.bars li {
		display: grid;
		grid-template-columns: 110px minmax(0, 1fr) 70px;
		gap: 10px;
		align-items: center;
		font-size: 14px;
	}
	.bars .t {
		height: 16px;
		background: var(--side);
		border: 2px solid var(--line-soft);
	}
	.bars .t i {
		display: block;
		height: 100%;
	}
	.bars .v {
		text-align: right;
		color: var(--fg-2);
	}
	.bars .l {
		color: var(--fg-2);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.key {
		display: flex;
		gap: 4px 6px;
		align-items: center;
		flex-wrap: wrap;
		color: var(--muted);
		font-size: 13px;
		margin: 12px 0 0;
	}
	.key i {
		width: 12px;
		height: 12px;
		display: inline-block;
		margin-left: 6px;
	}
	.key i:first-child {
		margin-left: 0;
	}

	/* The inventory, as slots */
	.inv {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(176px, 1fr));
		gap: 12px;
		list-style: none;
		margin: 0;
		padding: 0;
	}
	.inv li {
		background: var(--side);
		border: 2px solid var(--line);
		box-shadow: inset 0 3px var(--bevel-lo);
		padding: 14px;
	}
	.inv b {
		display: block;
		font-weight: 400;
		font-size: 26px;
		color: var(--fg-strong);
		line-height: 1.1;
	}
	.inv span {
		color: var(--muted);
		font-size: 13px;
	}
	.inv li.hot {
		border-color: var(--accent-edge);
	}
	.inv li.hot b {
		color: var(--accent);
	}
	@media (max-width: 420px) {
		.inv {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
		.inv b {
			font-size: 22px;
		}
	}

	.records {
		display: grid;
		gap: 14px;
		list-style: none;
		margin: 0;
		padding: 0;
	}
	.records b {
		display: block;
		font-weight: 400;
		font-size: 22px;
		color: var(--fg-strong);
	}
	.records span {
		color: var(--muted);
		font-size: 14px;
		overflow-wrap: anywhere;
	}

	/* The latest commits */
	.feed {
		list-style: none;
		margin: 0;
		padding: 0;
		border: 2px solid var(--line-soft);
	}
	.feed li + li {
		border-top: 2px solid var(--line-soft);
	}
	.feed a {
		display: grid;
		grid-template-columns: 76px minmax(0, 1fr) auto;
		gap: 12px;
		padding: 10px 14px;
		color: var(--fg);
		align-items: baseline;
		text-decoration: none;
	}
	.feed a:hover {
		background: var(--surface);
	}
	.k {
		font-size: 13px;
		padding: 1px 6px;
		background: var(--surface-2);
		color: var(--fg-2);
		justify-self: start;
	}
	.k.feat {
		background: var(--warn-bg);
		color: var(--warn);
	}
	.k.fix {
		background: var(--focus-bg);
		color: var(--link);
	}
	.m {
		color: var(--muted);
		font-size: 13px;
		white-space: nowrap;
	}
	.tt {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	@media (max-width: 700px) {
		.feed a {
			grid-template-columns: minmax(0, 1fr);
			gap: 4px;
		}
		.tt {
			white-space: normal;
		}
		.m {
			white-space: normal;
		}
	}
	.people {
		margin-top: 18px;
	}
	.foot {
		color: var(--faint);
		font-size: 13px;
		margin: 18px 0 0;
	}

	/* Contribute */
	#contribute h2 {
		margin: 0 0 12px;
	}
	.contribute {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 250px), 1fr));
		gap: 12px;
		margin: 24px 0 0;
		padding: 0;
		list-style: none;
	}
	.go {
		display: flex;
		flex-direction: column;
		gap: 6px;
		height: 100%;
		padding: 12px 14px;
		color: var(--fg);
		text-decoration: none;
		background: var(--surface);
		border: 2px solid var(--line);
		transition:
			border-color 0.12s,
			transform 0.12s;
	}
	.go:hover {
		border-color: var(--line-hover);
		transform: translateY(-1px);
	}
	.go strong {
		color: var(--fg-strong);
		font: 400 16px var(--font-display);
	}
	.go span {
		color: var(--muted);
		font-size: 13px;
	}
</style>
