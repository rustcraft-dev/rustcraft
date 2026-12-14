<!-- The state of the official server, read from the hub each minute; nothing while unknown. -->
<script lang="ts">
	import { onMount } from 'svelte';
	import { STATUS } from './links.ts';
	import { fetchStatus, type Status } from './status.ts';

	let { href = `${STATUS}/`, onstatus }: { href?: string; onstatus?: (s: Status) => void } =
		$props();

	// The hub caches its status for 30 s; reading it again each minute is plenty.
	const REFRESH_MS = 60_000;
	let status = $state<Status | null>(null);

	onMount(() => {
		let alive = true;
		const refresh = async () => {
			const fresh = await fetchStatus();
			// A later failure keeps what was shown rather than removing it under the reader.
			if (alive && fresh) {
				status = fresh;
				onstatus?.(fresh);
			}
		};
		refresh();
		const timer = setInterval(() => {
			if (document.visibilityState === 'visible') refresh();
		}, REFRESH_MS);
		return () => {
			alive = false;
			clearInterval(timer);
		};
	});

	const label = $derived(
		!status
			? ''
			: status.network.lobby === 'open'
				? `${status.network.players} online`
				: status.network.lobby === 'asleep'
					? 'Asleep'
					: 'Starting'
	);
</script>

<span class="slot-pill" aria-live="polite">
	{#if status}
		<a class="pill" {href} title="The official server">
			<span class="dot {status.network.lobby}" aria-hidden="true"></span>
			<span>{label}</span>
		</a>
	{/if}
</span>

<style>
	.slot-pill {
		display: inline-flex;
		min-width: 0;
	}
	/* A frame with a square dot, as in the launcher */
	.pill {
		display: inline-flex;
		align-items: center;
		gap: 7px;
		padding: 3px 9px;
		border: 2px solid var(--line);
		background: var(--bg);
		color: var(--fg-2);
		font: 13px var(--font-text);
		text-decoration: none;
		white-space: nowrap;
	}
	.pill:hover {
		border-color: var(--line-hover);
		color: var(--fg-strong);
	}
	.dot {
		width: 7px;
		height: 7px;
		background: var(--faint);
	}
	.dot.open {
		background: var(--ok-dot);
	}
	.dot.starting {
		background: var(--warn-dot);
	}
</style>
