<!-- The game's switch: a sunken track, a raised knob, gold when on. -->
<script lang="ts">
	let {
		on,
		labelledby,
		disabled = false,
		onchange
	}: {
		on: boolean;
		labelledby: string;
		disabled?: boolean;
		onchange: (on: boolean) => void;
	} = $props();
</script>

<button
	type="button"
	role="switch"
	class="switch"
	aria-checked={on}
	aria-labelledby={labelledby}
	{disabled}
	onclick={() => onchange(!on)}
>
	<span class="knob"></span>
</button>

<style>
	.switch {
		flex: none;
		position: relative;
		width: 52px;
		height: 28px;
		padding: 0;
		border: 0;
		background: var(--slot);
		box-shadow:
			inset 2px 2px 0 var(--bevel-lo),
			inset -2px -2px 0 var(--bevel-hi);
		cursor: pointer;
	}
	.switch[aria-checked='true'] {
		background: var(--gold-lo);
	}
	.knob {
		position: absolute;
		top: 4px;
		left: 4px;
		width: 20px;
		height: 20px;
		background: var(--raise-hover);
		box-shadow:
			inset 2px 2px 0 var(--bevel-hi),
			inset -2px -2px 0 var(--bevel-lo);
		transition: transform 0.12s;
	}
	.switch[aria-checked='true'] .knob {
		transform: translateX(24px);
		background: var(--gold);
		box-shadow:
			inset 2px 2px 0 var(--gold-hi),
			inset -2px -2px 0 var(--gold-lo);
	}
	.switch:disabled {
		opacity: 0.6;
		cursor: default;
	}
</style>
