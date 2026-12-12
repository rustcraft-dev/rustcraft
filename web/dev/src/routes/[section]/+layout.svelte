<!-- A section: its documents in a side bar, the headings of the open one under it. -->
<script lang="ts">
	import { page } from '$app/state';
	import { afterNavigate } from '$app/navigation';
	import type { LayoutProps } from './$types';

	let { data, children }: LayoutProps = $props();
	let menuOpen = $state(false);
	afterNavigate(() => (menuOpen = false));

	const here = $derived(page.url.pathname);
	const headings = $derived(
		(page.data.doc as { headings: { id: string; text: string }[] } | undefined)?.headings ?? []
	);
</script>

<div class="frame">
	<button
		class="btn menu"
		aria-expanded={menuOpen}
		aria-controls="sidebar"
		onclick={() => (menuOpen = !menuOpen)}>Contents</button
	>
	<nav id="sidebar" class:open={menuOpen} aria-label={data.section.title}>
		<a class="top" href="/{data.section.key}/" aria-current={here === `/${data.section.key}/` ? 'page' : undefined}
			>{data.section.title}</a
		>
		{#each data.nav as group (group.title)}
			<h2>{group.title}</h2>
			<ul>
				{#each group.links as link (link.href)}
					<li>
						<a href={link.href} aria-current={here === link.href ? 'page' : undefined}>{link.title}</a>
						{#if here === link.href && headings.length > 1}
							<ul class="toc">
								{#each headings as h (h.id)}
									<li><a href="#{h.id}">{h.text}</a></li>
								{/each}
							</ul>
						{/if}
					</li>
				{/each}
			</ul>
		{/each}
	</nav>

	<main>
		{@render children()}
	</main>
</div>

<style>
	.frame {
		display: grid;
		grid-template-columns: 250px minmax(0, 1fr);
		gap: 40px;
		max-width: calc(var(--width) + 2 * var(--gutter));
		margin: 0 auto;
		padding: 0 var(--gutter);
	}
	.menu {
		display: none;
	}
	nav {
		position: sticky;
		top: var(--header-h);
		align-self: start;
		max-height: calc(100vh - var(--header-h));
		overflow-y: auto;
		padding: 24px 4px 40px 0;
		font-size: 0.95rem;
		scrollbar-width: thin;
	}
	.top {
		display: block;
		margin-bottom: 8px;
		color: var(--text);
		font: 700 1.2rem/1.2 var(--display);
		text-decoration: none;
	}
	.top[aria-current='page'] {
		color: var(--gold);
	}
	nav h2 {
		margin: 20px 0 6px;
		color: var(--teal);
		font-size: 0.95rem;
		font-weight: 500;
	}
	nav ul {
		list-style: none;
		margin: 0;
		padding: 0;
	}
	nav li a {
		display: block;
		padding: 4px 10px;
		color: #d9d3c5;
		text-decoration: none;
		border-left: 2px solid var(--line);
	}
	nav li a:hover {
		color: var(--text);
		background: rgb(255 255 255 / 0.04);
		border-left-color: var(--bevel-hi);
	}
	nav li a[aria-current='page'] {
		color: var(--gold);
		background: var(--raise);
		border-left-color: var(--gold);
	}
	.toc {
		margin: 2px 0 6px;
		font-size: 0.88rem;
	}
	.toc a {
		padding: 3px 10px 3px 22px;
		color: var(--muted);
	}
	main {
		padding: 28px 0 64px;
		min-width: 0;
	}

	@media (max-width: 960px) {
		.frame {
			grid-template-columns: minmax(0, 1fr);
			gap: 0;
		}
		.menu {
			display: block;
			justify-self: start;
			margin-top: 16px;
			min-height: 40px;
			padding: 8px 14px;
		}
		nav {
			display: none;
		}
		nav.open {
			display: block;
			position: static;
			max-height: none;
			padding-bottom: 20px;
			border-bottom: 1px solid var(--line);
		}
	}
</style>
