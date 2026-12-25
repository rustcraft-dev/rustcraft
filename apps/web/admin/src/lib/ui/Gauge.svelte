<!-- A flat bar of how full something is: memory, disk, slots. -->
<script lang="ts">
	let {
		value,
		color = 'var(--chart-line)',
		label
	}: {
		/** 0 to 1. */
		value: number;
		color?: string;
		/** Said by screen readers (`Memory: 14 % used`); without it the bar is hidden from them,
		 * for when the text next to it already says the number. */
		label?: string;
	} = $props();

	const share = $derived(Math.min(Math.max(value, 0), 1));
</script>

<div
	class="track"
	role={label ? 'img' : undefined}
	aria-label={label}
	aria-hidden={label ? undefined : 'true'}
>
	<div class="fill" style:width="{share * 100}%" style:background={color}></div>
</div>

<style>
	.track {
		height: 8px;
		background: var(--chart-track);
	}
	.fill {
		min-width: 6px;
		height: 8px;
	}
</style>
