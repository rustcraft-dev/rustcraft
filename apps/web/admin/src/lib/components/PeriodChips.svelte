<!-- The period of a page of Reports, in its head: chips that set `?days=`, 14 by default. -->
<script lang="ts">
	import { page } from '$app/state';
	import { PERIODS, daysOf } from '#lib/telemetry.ts';
	import { setQuery } from '#lib/url.ts';
	import { Chip, type Mode } from '#lib/ui/index.ts';

	interface Props {
		mode: Mode;
		/** The longest period offered, in days. */
		longest?: number;
	}

	let { mode, longest = 90 }: Props = $props();

	const days = $derived(daysOf(page.url.searchParams));
</script>

<div class="periods" role="group" aria-label="Period">
	{#each PERIODS.filter((period) => Number(period.value) <= longest) as period (period.value)}
		<Chip
			color="var(--mode-{mode})"
			pressed={String(days) === period.value}
			onclick={() => setQuery({ days: period.value === '14' ? null : period.value })}>{period.label}</Chip
		>
	{/each}
</div>

<style>
	.periods {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
		margin-top: 10px;
	}
</style>
