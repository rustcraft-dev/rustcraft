<!--
	Rustcraft among known open-source projects, by lines counted with the same script: the next one
	to pass, how far it is and when it falls at the pace of the last 30 days, then the whole list
	on a log scale.
-->
<script lang="ts">
	import { en, short } from '#lib/codebase.ts';
	import ranking from '#lib/codebase-ranking.json';

	let { lines, pace }: { lines: number; /** Net lines a day. */ pace: number } = $props();

	interface Row {
		name: string;
		lines: number;
		language: string;
		/** A video game, not a tool. */
		game?: boolean;
		us?: boolean;
	}

	const MON = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
	const measured = (() => {
		const d = new Date(`${ranking.measured}T12:00:00Z`);
		return `${d.getUTCDate()} ${MON[d.getUTCMonth()]} ${d.getUTCFullYear()}`;
	})();

	const all = $derived(
		[...(ranking.projects as Row[]), { name: 'Rustcraft', lines, language: 'Rust', us: true }].sort(
			(a, b) => b.lines - a.lines
		)
	);
	const at = $derived(all.findIndex((r) => r.us));
	const next = $derived(at > 0 ? all[at - 1] : null);
	const gap = $derived(next ? next.lines - lines : 0);
	const eta = $derived(next && pace > 0 ? Math.ceil(gap / pace) : null);
	const passed = $derived(all.length - 1 - at);
	// Log bars from 10k lines to the largest
	const floor = 1e4;
	const width = (n: number) =>
		Math.max(1, (Math.log10(Math.max(n, floor) / floor) / Math.log10(all[0].lines / floor)) * 100);
	const tag = (r: Row, i: number) =>
		r.us ? '' : i < at - 1 ? `×${(r.lines / lines).toFixed(1)} our size` : i === at - 1 ? 'next' : 'passed';
</script>

<div class="head">
	<h2>Number {at + 1} of {all.length}{passed > 0 ? ', and climbing' : ''}</h2>
	<p class="sub">
		Well-known open-source projects and games whose code is public, counted with the same script as
		Rustcraft: the same languages, the same rules, on their main branch.
	</p>
</div>

{#if next}
	<div class="next">
		<div>
			<small>Next to pass</small>
			<b>{next.name}</b>
			<small>{en(gap)} lines ahead of us ({en(next.lines)} in all)</small>
		</div>
		{#if eta !== null}
			<div class="eta">
				<small>At this month's pace</small>
				<b>in {eta} day{eta === 1 ? '' : 's'}</b>
				<small>+{short(pace)} net lines a day</small>
			</div>
		{/if}
		<div
			class="meter"
			role="meter"
			aria-label="Rustcraft's size against {next.name}'s"
			aria-valuemin="0"
			aria-valuemax={next.lines}
			aria-valuenow={lines}
		>
			<i style:width="{Math.min(100, (lines / next.lines) * 100).toFixed(1)}%"></i>
		</div>
	</div>
{/if}

<ol class="rk">
	{#each all as r, i (r.name)}
		<li class:us={r.us} class:nx={i === at - 1} class:past={i > at}>
			<span class="p">#{i + 1}</span>
			<span class="n"
				>{r.name}<span>{r.game ? 'Game · ' : ''}{r.language}{#if tag(r, i)}{' · '}{tag(r, i)}{/if}</span></span
			>
			<span class="t" aria-hidden="true"><i style:width="{width(r.lines)}%"></i></span>
			<span class="v" title="{en(r.lines)} lines">{short(r.lines)}</span>
		</li>
	{/each}
</ol>
<p class="cap">
	Bars on a log scale. {passed} of these projects are behind us. The others were counted on {measured},
	on a shallow clone of each default branch, by the script that counts Rustcraft; vendored code counts
	for everyone, as it does for us.
</p>

<style>
	.head {
		margin-bottom: 22px;
	}
	h2 {
		margin: 0;
		font-size: clamp(22px, 2.6vw, 30px);
	}
	.sub {
		color: var(--muted);
		margin: 6px 0 0;
		max-width: 72ch;
	}
	.next {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		gap: 16px 28px;
		align-items: end;
		background: var(--surface);
		border: 2px solid var(--accent-edge);
		box-shadow:
			inset 0 2px var(--bevel-hi),
			inset 0 -3px var(--bevel-lo);
		padding: 20px;
		margin-bottom: 18px;
	}
	.next small {
		display: block;
		color: var(--muted);
		font-size: 14px;
	}
	.next b {
		display: block;
		font-weight: 400;
		font-size: clamp(26px, 3.4vw, 38px);
		color: var(--fg-strong);
		line-height: 1.15;
		margin-top: 4px;
	}
	.eta {
		text-align: right;
	}
	.eta b {
		color: var(--accent);
	}
	.meter {
		grid-column: 1 / -1;
		height: 18px;
		background: var(--side);
		border: 2px solid var(--line-soft);
	}
	.meter i {
		display: block;
		height: 100%;
		background: repeating-linear-gradient(90deg, var(--accent) 0 10px, var(--accent-edge) 10px 12px);
	}
	@media (max-width: 600px) {
		.next {
			grid-template-columns: minmax(0, 1fr);
		}
		.eta {
			text-align: left;
		}
	}
	.rk {
		list-style: none;
		margin: 0;
		padding: 0;
		border: 2px solid var(--line-soft);
	}
	.rk li {
		display: grid;
		grid-template-columns: 44px minmax(110px, 190px) minmax(0, 1fr) 72px;
		gap: 12px;
		align-items: center;
		padding: 9px 14px;
		border-bottom: 2px solid var(--line-soft);
		font-size: 14px;
	}
	.rk li:last-child {
		border-bottom: 0;
	}
	.p {
		color: var(--faint);
	}
	.n {
		color: var(--fg);
	}
	.n span {
		display: block;
		color: var(--faint);
		font-size: 12px;
	}
	.t {
		height: 14px;
		background: var(--bg);
	}
	.t i {
		display: block;
		height: 100%;
		background: var(--line-hover);
	}
	.v {
		text-align: right;
		color: var(--fg-2);
	}
	.rk li.us {
		background: #2a1408;
		box-shadow: inset 4px 0 var(--accent);
	}
	.rk li.us .n,
	.rk li.us .v {
		color: var(--fg-strong);
	}
	.rk li.us .t i {
		background: var(--accent);
	}
	.rk li.nx .t i {
		background: var(--warn);
	}
	.rk li.nx .p {
		color: var(--warn);
	}
	.rk li.past .n,
	.rk li.past .v {
		color: var(--muted);
	}
	.cap {
		color: var(--faint);
		font-size: 13px;
		margin: 12px 0 0;
	}
	@media (max-width: 600px) {
		.rk li {
			grid-template-columns: 34px minmax(0, 1fr) 64px;
			padding: 9px 10px;
		}
		.t {
			display: none;
		}
	}
</style>
