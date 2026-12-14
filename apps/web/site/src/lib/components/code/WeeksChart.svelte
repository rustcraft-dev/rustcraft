<!--
	The net lines each folder gained in each week, as stacked bars: gains above the axis, losses
	(a folder moved or cut down) below it.
-->
<script lang="ts">
	import { en, short, type Week } from '#lib/codebase.ts';

	let {
		weeks,
		series
	}: {
		weeks: Week[];
		/** The folders drawn on their own, with their colours; `other` gathers the rest. */
		series: { name: string; color: string; label?: string }[];
	} = $props();

	const MON = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
	const day = (iso: string) => {
		const d = new Date(`${iso}T12:00:00Z`);
		return `${d.getUTCDate()} ${MON[d.getUTCMonth()]}`;
	};

	let width = $state(0);
	const height = 260;
	const pl = 48;
	const pb = 24;

	const OTHER = 'other';
	const named = $derived(new Set(series.map((s) => s.name)));
	// Each week's value for each series, the rest summed into `other`
	const values = $derived(
		weeks.map((w) => {
			const v: Record<string, number> = {};
			for (const [name, n] of Object.entries(w.areas)) {
				const key = named.has(name) ? name : OTHER;
				v[key] = (v[key] ?? 0) + n;
			}
			return v;
		})
	);
	const up = $derived(Math.max(1, ...values.map((v) => Object.values(v).reduce((s, n) => s + Math.max(0, n), 0))));
	const down = $derived(Math.max(0, ...values.map((v) => Object.values(v).reduce((s, n) => s - Math.min(0, n), 0))));
	const plot = height - pb - 6;
	const scale = $derived(plot / (up + down));
	const zero = $derived(6 + up * scale);
	const bw = $derived((width - pl) / Math.max(1, weeks.length));
	const every = $derived(Math.max(1, Math.ceil(60 / Math.max(1, bw))));

	const bars = $derived(
		values.map((v, i) => {
			let above = zero;
			let below = zero;
			const out: { y: number; h: number; color: string; title: string }[] = [];
			for (const s of series) {
				const n = v[s.name] ?? 0;
				if (!n) continue;
				const h = Math.abs(n) * scale;
				const title = `Week of ${day(weeks[i].week)}: ${s.label ?? s.name} ${n > 0 ? '+' : '−'}${en(Math.abs(n))}`;
				if (n > 0) {
					above -= h;
					out.push({ y: above, h, color: s.color, title });
				} else {
					out.push({ y: below, h, color: s.color, title });
					below += h;
				}
			}
			return out;
		})
	);
	const label = $derived(
		`Net lines by folder, week by week, from the week of ${weeks.length ? day(weeks[0].week) : ''}: ` +
			weeks.map((w) => `${day(w.week)} ${w.net >= 0 ? '+' : '−'}${short(Math.abs(w.net))}`).join(', ')
	);
</script>

<div bind:clientWidth={width}>
	{#if width && weeks.length}
		<svg {width} {height} viewBox="0 0 {width} {height}" role="img" aria-label={label}>
			{#each [up, up / 2, 0, -down] as v, i (i)}
				{#if v !== 0 || i === 2}
					<line x1={pl} x2={width} y1={zero - v * scale} y2={zero - v * scale} class="grid" />
					<text x={pl - 6} y={zero - v * scale + 4} text-anchor="end" class="axis"
						>{v < 0 ? '−' : ''}{short(Math.abs(v))}</text
					>
				{/if}
			{/each}
			{#each bars as stack, i (weeks[i].week)}
				{#each stack as b, j (j)}
					<rect x={pl + i * bw + 2} y={b.y} width={Math.max(2, bw - 4)} height={Math.max(0.5, b.h)} fill={b.color}
						><title>{b.title}</title></rect
					>
				{/each}
				{#if i % every === 0}
					<text x={Math.min(width - 26, pl + i * bw + bw / 2)} y={height - 6} text-anchor="middle" class="axis">{day(weeks[i].week)}</text>
				{/if}
			{/each}
		</svg>
	{/if}
	<ul class="legend" aria-label="Folders">
		{#each series as s (s.name)}
			<li><i style:background={s.color}></i>{s.label ?? s.name}</li>
		{/each}
	</ul>
</div>

<style>
	svg {
		display: block;
	}
	.grid {
		stroke: var(--line-soft);
		stroke-width: 2;
	}
	.axis {
		fill: var(--faint);
		font-size: 12px;
	}
	.legend {
		display: flex;
		flex-wrap: wrap;
		gap: 4px 12px;
		list-style: none;
		margin: 10px 0 0;
		padding: 0;
		color: var(--muted);
		font-size: 13px;
	}
	.legend li {
		display: inline-flex;
		align-items: center;
		gap: 5px;
	}
	.legend i {
		width: 12px;
		height: 12px;
		display: inline-block;
	}
</style>
