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

	const TONE = { good: 'ok', busy: 'warn', bad: 'danger' };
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
	<a class="pill {TONE[checks.tone]}" href={localize('/repo/')} title={t('site.ci.title')}
		>{word}</a
	>
{/if}

<style>
	.pill {
		height: 24px;
		padding: 0 10px;
		font: 500 13px var(--font-text);
		text-decoration: none;
	}
	.pill:hover {
		filter: brightness(1.15);
	}
</style>
