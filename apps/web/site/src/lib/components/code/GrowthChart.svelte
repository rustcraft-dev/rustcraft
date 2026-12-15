<!--
	The lines of the repository at the end of each day it is given (the page gives it from a month
	before the restart of the work), on a linear or a log scale, with the restart shaded and the day
	under the pointer.
-->
<script lang="ts">
	import { en, short, type Day } from '#lib/codebase.ts';

	let {
		daily,
		log = false,
		restart = null,
		commitsBefore = 0
	}: {
		daily: Day[];
		log?: boolean;
		/** The day the work started again, shaded to the end. */
		restart?: string | null;
		/** The commits made before the first day given, so that the count under the pointer is the total so far. */
		commitsBefore?: number;
	} = $props();

	const MON = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
	const time = (date: string) => Date.parse(`${date}T12:00:00Z`);
	const dname = (date: string) => {
		const d = new Date(`${date}T12:00:00Z`);
		return `${d.getUTCDate()} ${MON[d.getUTCMonth()]} ${d.getUTCFullYear()}`;
	};

	let width = $state(0);
	let hover = $state<number | null>(null);
	const height = 330;
	const pad = { l: 52, r: 14, t: 14, b: 28 };

	const t0 = $derived(daily.length ? time(daily[0].date) : 0);
	const t1 = $derived(daily.length ? time(daily[daily.length - 1].date) : 1);
	const top = $derived(Math.max(1000, ...daily.map((d) => d.lines)) * 1.05);
	const X = (t: number) => pad.l + ((t - t0) / Math.max(1, t1 - t0)) * Math.max(0, width - pad.l - pad.r);
	const Y = (v: number) => {
		const h = height - pad.t - pad.b;
		if (log) return pad.t + (1 - Math.log10(Math.max(v, 100) / 100) / Math.log10(top / 100)) * h;
		return pad.t + (1 - v / top) * h;
	};

	const line = $derived.by(() => {
		if (!width || !daily.length) return '';
		const step = Math.max(1, Math.floor(daily.length / Math.max(200, width)));
		return daily
			.filter((_, i) => i % step === 0 || i === daily.length - 1)
			.map((d, i) => `${i ? 'L' : 'M'}${X(time(d.date)).toFixed(1)},${Y(d.lines).toFixed(1)}`)
			.join('');
	});
	const ticks = $derived.by(() => {
		// About a dozen lines: each 1, 2 and 5 of a power of ten on a log scale
		if (log) {
			const out = [];
			for (let v = 1000; v < top; v *= 10) for (const m of [1, 2, 5]) if (v * m < top) out.push(v * m);
			return out;
		}
		const raw = top / 12;
		const step = 10 ** Math.floor(Math.log10(raw));
		const nice = [1, 2, 2.5, 5, 10].map((m) => m * step).find((s) => s >= raw) ?? raw;
		const out = [];
		for (let v = 0; v < top; v += nice) out.push(v);
		return out;
	});
	// A label on the first of each month (each January over more than a year of days)
	const years = $derived.by(() => {
		if (!daily.length) return [] as { t: number; text: string }[];
		const out: { t: number; text: string }[] = [];
		const a = new Date(t0);
		const months = t1 - t0 < 400 * 86_400_000;
		for (let y = a.getUTCFullYear(), m = a.getUTCMonth() + 1; Date.UTC(y, m, 1) <= t1; m++) {
			if (m === 12) {
				y++;
				m = 0;
			}
			if (months || m === 0) {
				out.push({ t: Date.UTC(y, m, 1), text: months && m ? MON[m] : String(y) });
			}
		}
		return out;
	});
	const last = $derived(daily[daily.length - 1]);
	const label = $derived(
		last
			? `The lines of the repository from ${dname(daily[0].date)} (${en(daily[0].lines)}) to ${dname(last.date)} (${en(last.lines)})${restart ? `; the work started again on ${dname(restart)}` : ''}.`
			: 'The lines of the repository over time.'
	);

	function move(e: PointerEvent) {
		const box = (e.currentTarget as SVGElement).getBoundingClientRect();
		const x = e.clientX - box.left;
		const t = t0 + ((x - pad.l) / Math.max(1, width - pad.l - pad.r)) * (t1 - t0);
		hover = Math.max(0, Math.min(daily.length - 1, Math.round((t - t0) / 86_400_000)));
	}
	const hd = $derived(hover === null ? null : daily[hover]);
	// The commits up to the end of each day, all of them since the first
	const commitsSoFar = $derived.by(() => {
		let n = commitsBefore;
		return daily.map((d) => (n += d.commits));
	});
</script>

<div class="chart" bind:clientWidth={width}>
	{#if width && daily.length}
		<svg
			{width}
			{height}
			viewBox="0 0 {width} {height}"
			role="img"
			aria-label={label}
			onpointermove={move}
			onpointerleave={() => (hover = null)}
		>
			<defs>
				<linearGradient id="growth-fill" x1="0" y1="0" x2="0" y2="1">
					<stop offset="0" stop-color="var(--accent)" stop-opacity=".55" />
					<stop offset="1" stop-color="var(--accent)" stop-opacity="0" />
				</linearGradient>
			</defs>
			{#each ticks as v (v)}
				<line x1={pad.l} x2={width - pad.r} y1={Y(v)} y2={Y(v)} class="grid" />
				<text x={pad.l - 8} y={Y(v) + 4} text-anchor="end" class="axis">{short(v)}</text>
			{/each}
			{#each years as y (y.t)}
				<text x={X(y.t)} y={height - 6} text-anchor="middle" class="axis">{y.text}</text>
			{/each}
			{#if restart}
				{@const xr = X(time(restart))}
				<rect x={xr} y={pad.t} width={Math.max(0, X(t1) - xr)} height={height - pad.t - pad.b} class="restart" />
				{#if width > 560}
					<text x={xr - 8} y={pad.t + 18} text-anchor="end" class="mark">work restarts →</text>
				{/if}
			{/if}
			<path d="{line}L{X(t1)},{height - pad.b}L{pad.l},{height - pad.b}Z" fill="url(#growth-fill)" />
			<path d={line} class="curve" />
			{#if last}
				<rect x={X(t1) - 5} y={Y(last.lines) - 5} width="10" height="10" class="end" />
			{/if}
			{#if hd}
				<line x1={X(time(hd.date))} x2={X(time(hd.date))} y1={pad.t} y2={height - pad.b} class="cross" />
			{/if}
		</svg>
		{#if hd}
			<div
				class="tip"
				style:left="{Math.max(90, Math.min(width - 90, X(time(hd.date))))}px"
				style:top="{Y(hd.lines)}px"
			>
				{dname(hd.date)} · {en(hd.lines)} lines · {en(commitsSoFar[hover ?? 0])} commits
			</div>
		{/if}
	{/if}
</div>

<style>
	.chart {
		position: relative;
		margin-top: 26px;
		min-height: 330px;
	}
	svg {
		display: block;
		overflow: visible;
		touch-action: pan-y;
	}
	.grid {
		stroke: var(--line-soft);
		stroke-width: 2;
	}
	.axis {
		fill: var(--faint);
		font-size: 12px;
	}
	.restart {
		fill: var(--accent);
		opacity: 0.07;
	}
	.mark {
		fill: var(--warn);
		font-size: 13px;
	}
	.curve {
		fill: none;
		stroke: var(--accent);
		stroke-width: 3;
	}
	.end {
		fill: var(--fg-strong);
	}
	.cross {
		stroke: var(--line-hover);
		stroke-width: 2;
	}
	.tip {
		position: absolute;
		pointer-events: none;
		background: var(--side);
		border: 2px solid var(--line-hover);
		padding: 6px 10px;
		font-size: 13px;
		white-space: nowrap;
		transform: translate(-50%, -115%);
	}
</style>
