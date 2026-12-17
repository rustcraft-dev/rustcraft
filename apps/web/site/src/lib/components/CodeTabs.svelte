<!--
	The head of the two pages about the code: its title and line, then the tabs Codebase (`/codebase/`, the
	codebase in numbers) and Repository (`/repo/`, the state of the repository on GitHub), with the
	page's buttons at the end of their row.
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import Seo from '@rustcraft/ui/Seo.svelte';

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
		{ key: 'code', title: 'Codebase', href: '/codebase/' },
		{ key: 'repo', title: 'Repository', href: '/repo/' }
	] as const;
	// What search engines show of each: more than the tab's one word
	const HEADS = {
		code: { title: 'The rustcraft codebase in numbers – rustcraft', image: '/og/codebase.png', alt: 'The codebase of rustcraft' },
		repo: { title: 'The rustcraft repository: checks, commits, issues – rustcraft', image: '/og/repo.png', alt: 'The repository of rustcraft' }
	};
	const head = $derived(HEADS[current]);
</script>

<Seo title={head.title} {description} image={head.image} imageAlt={head.alt} />

<header class="code-head">
	<div class="top">
		<div>
			<h1>{title}</h1>
			<p class="lead">{description}</p>
		</div>
		{#if state}<div class="state">{@render state()}</div>{/if}
	</div>
	<div class="row">
		<nav class="tabs" aria-label="The code">
			{#each TABS as tab (tab.key)}
				<a href={tab.href} aria-current={current === tab.key ? 'page' : undefined}>{tab.title}</a>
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
