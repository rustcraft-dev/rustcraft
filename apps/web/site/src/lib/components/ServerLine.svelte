<!--
	One line on the official server, read from the hub each minute: nothing while it is unknown, so
	that a page never shows a number it did not read.
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import { STATUS } from '@rustcraft/ui/links.ts';
	import { fetchStatus, type Status } from '@rustcraft/ui/status.ts';
	import { localize, t, tn } from '@rustcraft/ui/i18n/page.ts';

	let status = $state<Status | null>(null);

	onMount(() => {
		let alive = true;
		const refresh = async () => {
			const fresh = await fetchStatus();
			if (alive && fresh) status = fresh;
		};
		refresh();
		const timer = setInterval(() => {
			if (document.visibilityState === 'visible') refresh();
		}, 60_000);
		return () => {
			alive = false;
			clearInterval(timer);
		};
	});

	const line = $derived.by(() => {
		if (!status) return '';
		const { lobby, players, games } = status.network;
		if (lobby === 'asleep') return t('site.server.asleep');
		if (lobby === 'starting') return t('site.server.starting');
		return t('site.server.open', {
			players: tn('site.games.players', players),
			games: tn('site.server.games', games)
		});
	});
</script>

<p class="server-line" aria-live="polite">
	{#if status}
		<a href={localize(`${STATUS}/`)}
			><span class="dot {status.network.lobby}" aria-hidden="true"></span>{line}</a
		>
	{/if}
</p>

<style>
	.server-line {
		min-height: 1.6em;
		margin: 0;
		font-size: 0.92rem;
	}
	a {
		display: inline-flex;
		align-items: center;
		gap: 10px;
		color: inherit;
		text-decoration: none;
	}
	a:hover {
		color: var(--text);
		text-decoration: underline;
	}
	.dot {
		width: 9px;
		height: 9px;
		flex: none;
		background: var(--muted);
	}
	.dot.open {
		background: var(--green);
		box-shadow: 0 0 8px var(--green);
	}
	.dot.starting {
		background: var(--gold);
	}
</style>
