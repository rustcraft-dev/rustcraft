<!-- A curve of a series of numbers, as a line with its area under it, from 0 to the highest. It
     stretches to the width it is given. One image for screen readers, named by `label`, which
     should say what the curve shows and how it goes. -->
<script lang="ts">
	let {
		values,
		label
	}: {
		values: number[];
		/** `Players online over the last 24 hours, rising in the evening`. */
		label: string;
	} = $props();

	const WIDTH = 400;
	const HEIGHT = 46;
	/** Room for the line's width at the top and the bottom. */
	const PAD = 2;

	const points = $derived.by(() => {
		if (values.length === 0) return [];
		const top = Math.max(...values);
		const step = values.length > 1 ? WIDTH / (values.length - 1) : 0;
		return values.map((value, index) => {
			const x = values.length > 1 ? index * step : WIDTH / 2;
			const y = PAD + (1 - Math.max(value, 0) / (top || 1)) * (HEIGHT - 2 * PAD);
			return `${x.toFixed(1)},${y.toFixed(1)}`;
		});
	});
	const line = $derived(points.join(' '));
	/** The line closed down to the bottom, for the area under it. */
	const polygon = $derived(
		points.length
			? `${points[0].split(',')[0]},${HEIGHT} ${line} ${points.at(-1)!.split(',')[0]},${HEIGHT}`
			: ''
	);
</script>

<svg
	role="img"
	aria-label={label}
	viewBox="0 0 {WIDTH} {HEIGHT}"
	preserveAspectRatio="none"
	style:height="{HEIGHT}px"
>
	{#if points.length}
		<polygon points={polygon} fill="var(--chart-fill)"></polygon>
		<polyline points={line} fill="none" stroke="var(--chart-line)" stroke-width="2" vector-effect="non-scaling-stroke"></polyline>
	{/if}
</svg>

<style>
	svg {
		display: block;
		width: 100%;
	}
</style>
