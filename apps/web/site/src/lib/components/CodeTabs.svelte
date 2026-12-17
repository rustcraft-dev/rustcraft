<!--
	The head of the two pages about the code: its title and line, then the tabs Codebase (`/codebase/`, the
	codebase in numbers) and Repository (`/repo/`, the state of the repository on GitHub), with the
	page's buttons at the end of their row.
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import Seo from '@rustcraft/ui/Seo.svelte';
	import { localize, t } from '@rustcraft/ui/i18n/page.ts';

	let {
		current,
		title,
		description,
		state,
		children
	}: {
		current: 'code' | 'repo';
		title: string;
		description: string;
		/** A pill at the end of the title's row (the checks of main). */
		state?: Snippet;
		children?: Snippet;
	} = $props();

	const TABS = [
		{ key: 'code', title: 'site.code.tab_code', href: '/codebase/' },
		{ key: 'repo', title: 'site.code.tab_repo', href: '/repo/' }
	] as const;
	// What search engines show of each: more than the tab's one word
	const HEADS = {
		code: { title: 'site.code.head_code', image: '/og/codebase.png', alt: 'site.code.alt_code' },
		repo: { title: 'site.code.head_repo', image: '/og/repo.png', alt: 'site.code.alt_repo' }
	} as const;
	const head = $derived(HEADS[current]);
</script>

<Seo title={t(head.title)} {description} image={head.image} imageAlt={t(head.alt)} />

<header class="code-head">
	<div class="top">
		<div>
			<h1>{title}</h1>
			<p class="lead">{description}</p>
		</div>
		{#if state}<div class="state">{@render state()}</div>{/if}
	</div>
	<div class="row">
		<nav class="tabs" aria-label={t('site.code.tabs')}>
			{#each TABS as tab (tab.key)}
				<a href={localize(tab.href)} aria-current={current === tab.key ? 'page' : undefined}>{t(tab.title)}</a>
			{/each}
		</nav>
		{#if children}{@render children()}{/if}
	</div>
</header>

<style>
	.code-head {
		padding: 40px max(5vw, 16px) 0;
	}
	.top {
		display: flex;
		align-items: end;
		gap: 20px;
		flex-wrap: wrap;
	}
	.top > div:first-child {
		flex: 1;
	}
	h1 {
		margin: 0;
		font-size: clamp(2rem, 4vw, 2.6rem);
	}
	.lead {
		margin: 6px 0 0;
	}
	.row {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-wrap: wrap;
		margin-top: 18px;
	}
	.tabs {
		flex: 1;
		min-width: 200px;
	}
</style>
