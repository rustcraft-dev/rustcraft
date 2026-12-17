<!--
	How main's checks stand, as a pill at the end of the title of `/codebase/`: green when every workflow
	passed its last run, orange while one runs, red when one failed. Leads to `/repo/`, which lists
	them. Nothing while GitHub has not answered.
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import { fetchMainChecks, type Checks } from '#lib/github.ts';
	import { localize, t } from '@rustcraft/ui/i18n/page.ts';

	let checks = $state<Checks | null>(null);
	onMount(() => {
		fetchMainChecks().then((found) => (checks = found));
	});

	const word = $derived(
		!checks
			? ''
			: checks.tone === 'bad'
				? t('site.ci.failed', { failed: checks.failed, total: checks.total })
				: checks.tone === 'busy'
					? t('site.ci.running')
					: t('site.ci.green')
	);
</script>

{#if checks}
	<a class="pill {checks.tone}" href={localize('/repo/')} title={t('site.ci.title')}
		><span class="dot" aria-hidden="true"></span>{word}</a
	>
{/if}

<style>
	/* The pill of the mockup: a tinted ground, a square dot, the text at 12 px */
	.pill {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 24px;
		padding: 0 10px;
		font: 500 13px var(--font-text);
		white-space: nowrap;
		text-decoration: none;
	}
	.dot {
		width: 7px;
		height: 7px;
	}
	.good {
		background: var(--ok-bg);
		color: var(--ok);
	}
	.good .dot {
		background: var(--ok-dot);
	}
	.busy {
		background: var(--warn-bg);
		color: var(--warn);
	}
	.busy .dot {
		background: var(--warn-dot);
	}
	.bad {
		background: var(--danger-bg);
		color: var(--danger);
	}
	.bad .dot {
		background: var(--danger-dot);
	}
	.pill:hover {
		filter: brightness(1.15);
	}
</style>
