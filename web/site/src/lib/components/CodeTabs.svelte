<!--
	The small menu over the two pages about the code: the codebase in numbers (`/code/`) and the
	state of the repository on GitHub (`/repo/`).
-->
<script lang="ts">
	let { current }: { current: 'code' | 'repo' } = $props();

	const TABS = [
		{ key: 'code', title: 'Code', href: '/code/' },
		{ key: 'repo', title: 'Repository', href: '/repo/' }
	] as const;
</script>

<nav class="tabs" aria-label="The code">
	<div class="inner">
		{#each TABS as tab, i (tab.key)}
			{#if i > 0}<span class="dot" aria-hidden="true">·</span>{/if}
			<a href={tab.href} aria-current={current === tab.key ? 'page' : undefined}>{tab.title}</a>
		{/each}
	</div>
</nav>

<style>
	.tabs {
		background: var(--panel);
		border-bottom: 1px solid var(--line);
	}
	.inner {
		display: flex;
		align-items: center;
		gap: 4px;
		max-width: calc(var(--width) + 2 * var(--gutter));
		margin-inline: auto;
		padding: 6px var(--gutter);
	}
	a {
		padding: 8px 12px;
		color: #d9d3c5;
		text-decoration: none;
		font-size: 0.95rem;
		font-weight: 500;
	}
	a:hover {
		color: var(--text);
		background: rgb(255 255 255 / 0.06);
	}
	a[aria-current='page'] {
		color: var(--gold);
		box-shadow: inset 0 -2px 0 var(--gold);
	}
	.dot {
		color: var(--muted);
	}
</style>
