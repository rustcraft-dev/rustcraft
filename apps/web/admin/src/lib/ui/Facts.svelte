<!-- A strip of short facts, each a small uppercase label over a value: `Build · 86a9b7d`. -->
<script lang="ts" module>
	export interface Fact {
		label: string;
		value: string;
	}
</script>

<script lang="ts">
	let {
		facts,
		label
	}: {
		facts: Fact[];
		/** The accessible name of the strip. */
		label?: string;
	} = $props();
</script>

<section class="facts" aria-label={label}>
	{#each facts as fact (fact.label)}
		<div class="fact">
			<div class="label">{fact.label}</div>
			<div class="value">{fact.value}</div>
		</div>
	{/each}
</section>

<style>
	.facts {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 12px 32px;
		padding: 16px 20px;
		border: 2px solid var(--line);
		background: var(--surface);
		color: var(--fg);
	}
	.fact {
		display: flex;
		flex-direction: column;
		gap: 1px;
	}
	.label {
		font-size: 0.6875rem;
		letter-spacing: 0.06em;
		text-transform: uppercase;
		color: var(--muted);
	}
	.value {
		font-weight: 500;
	}
</style>
