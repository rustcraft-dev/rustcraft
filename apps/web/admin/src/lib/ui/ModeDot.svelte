<!-- The square dot of a mode. Decorative: hidden from screen readers. -->
<script lang="ts">
	import { modeColor, type Mode } from './modes.ts';

	let { mode = 'plain' }: { mode?: Mode } = $props();
</script>

<span class="dot" style:background={modeColor(mode)} aria-hidden="true"></span>

<style>
	.dot {
		display: inline-block;
		flex: none;
		width: 9px;
		height: 9px;
		vertical-align: middle;
	}
</style>
