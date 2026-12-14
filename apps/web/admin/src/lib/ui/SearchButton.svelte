<!-- A field that opens the command palette (Ctrl K / Cmd K), as in the Map's header. The palette
     itself lives once in the layout. -->
<script lang="ts">
	import { palette } from '#lib/palette.svelte.ts';

	let { label = 'Search a player, a realm, a command', compact = false }: { label?: string; compact?: boolean } =
		$props();

	const mac = typeof navigator !== 'undefined' && /Mac|iPhone|iPad/.test(navigator.platform);
</script>

<button type="button" class="search" class:compact onclick={() => (palette.open = true)} aria-keyshortcuts="Control+K Meta+K">
	<svg aria-hidden="true" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"
		><circle cx="11" cy="11" r="7"></circle><path d="M20 20l-3.5-3.5"></path></svg
	>
	<span class="label">{label}</span>
	<kbd>{mac ? '⌘K' : 'Ctrl K'}</kbd>
</button>

<style>
	/* A sunken field of Braise: the darkest ground, a 2px line, the text font */
	.search {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 260px;
		max-width: 100%;
		height: 36px;
		padding: 0 10px;
		border: 2px solid var(--line);
		border-radius: 0;
		background: var(--side);
		box-shadow: inset 0 2px #0006;
		color: var(--faint);
		font: 0.875rem var(--body);
		cursor: pointer;
	}
	.search:hover {
		border-color: var(--line-hover);
		color: var(--fg-2);
	}
	.search svg {
		flex: none;
	}
	.label {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-align: left;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.compact {
		width: 100%;
		height: 34px;
		font-size: 0.8125rem;
	}
	kbd {
		flex: none;
		padding: 0 6px;
		border: 1px solid var(--line-strong);
		background: var(--surface-2);
		color: var(--fg-2);
		font: 0.75rem var(--display);
	}
</style>
