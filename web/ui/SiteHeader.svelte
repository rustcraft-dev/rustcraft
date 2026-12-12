<!--
	The header of every site of rustcraft.dev. `origin` is '' on the site (rustcraft.dev) and SITE
	on every other one (the wiki, the account, the status...), so that its links lead to the site's
	pages; the links to the other sites are full addresses. `extra` takes what a site adds (the
	wiki's search). `overlay` lays it over the picture at the top of a page.
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import mark from './assets/mark.svg';
	import Icon from './Icon.svelte';
	import StatusPill from './StatusPill.svelte';
	import { ACCOUNT, NAV, STATUS, linkHref, sitePath, type NavKey } from './links.ts';

	let {
		current = '',
		origin = '',
		overlay = false,
		brand = 'Rustcraft',
		brandHref,
		extra
	}: {
		current?: NavKey;
		origin?: string;
		overlay?: boolean;
		brand?: string;
		brandHref?: string;
		extra?: Snippet;
	} = $props();

	let open = $state(false);
</script>

<svelte:window onkeydown={(event) => event.key === 'Escape' && (open = false)} />

<header class="site-header" class:overlay class:searching={!!extra}>
	<div class="inner">
		<a class="brand" href={brandHref ?? sitePath(origin, '/')}>
			<img src={mark} alt="" width="26" height="26" />
			<span>{brand}</span>
		</a>

		{#if extra}<div class="extra">{@render extra()}</div>{/if}

		<nav id="site-nav" class:open aria-label="Main">
			{#each NAV as link (link.key)}
				<a
					href={linkHref(origin, link)}
					aria-current={current === link.key ? 'page' : undefined}
					onclick={() => (open = false)}>{link.title}</a
				>
			{/each}
		</nav>

		<div class="end">
			<StatusPill href="{STATUS}/" />
			<a
				class="btn primary download"
				href={sitePath(origin, '/download/')}
				aria-current={current === 'download' ? 'page' : undefined}>Download</a
			>
			<a
				class="icon"
				href="{ACCOUNT}/"
				title="Account"
				aria-label="Account"
				aria-current={current === 'account' ? 'page' : undefined}><Icon name="user" /></a
			>
			<button
				class="toggle"
				type="button"
				aria-expanded={open}
				aria-controls="site-nav"
				aria-label="Menu"
				onclick={() => (open = !open)}><Icon name="menu" size={22} /></button
			>
		</div>
	</div>
</header>

<style>
	.site-header {
		position: sticky;
		top: 0;
		z-index: 50;
		background: rgb(11 12 16 / 0.92);
		backdrop-filter: blur(8px);
		border-bottom: 1px solid var(--line);
	}
	.site-header.overlay {
		position: absolute;
		inset: 0 0 auto;
		background: linear-gradient(rgb(8 9 12 / 0.85), rgb(8 9 12 / 0));
		border-bottom: 0;
		backdrop-filter: none;
	}
	.inner {
		display: flex;
		align-items: center;
		gap: clamp(12px, 2vw, 28px);
		max-width: calc(var(--width) + 2 * var(--gutter));
		min-height: var(--header-h);
		margin-inline: auto;
		padding: 8px var(--gutter);
	}
	.brand {
		display: inline-flex;
		align-items: center;
		gap: 10px;
		color: var(--text);
		font: 700 1.4rem/1 var(--display);
		text-decoration: none;
		flex: none;
	}
	.extra {
		flex: 1 1 260px;
		max-width: 420px;
	}
	nav {
		display: flex;
		gap: 4px;
	}
	nav a {
		padding: 8px 12px;
		color: #d9d3c5;
		text-decoration: none;
		font-size: 0.95rem;
		font-weight: 500;
	}
	nav a:hover {
		color: var(--text);
		background: rgb(255 255 255 / 0.06);
	}
	nav a[aria-current='page'] {
		color: var(--gold);
		box-shadow: inset 0 -2px 0 var(--gold);
	}
	.end {
		display: flex;
		align-items: center;
		gap: 6px;
		margin-left: auto;
	}
	.icon {
		display: grid;
		place-items: center;
		width: 40px;
		height: 40px;
		color: #d9d3c5;
	}
	.icon:hover {
		color: var(--text);
	}
	.icon[aria-current='page'] {
		color: var(--gold);
	}
	.download {
		min-height: 40px;
		padding: 8px 18px;
		margin-left: 4px;
	}
	.toggle {
		display: none;
		width: 44px;
		height: 44px;
		border: 0;
		background: transparent;
		color: var(--text);
		cursor: pointer;
	}
	/*
		The entries of NAV and the buttons fit on one line down to about 880 px, and the status
		pill takes up to about 110 px more: the menu button shows below 1040 px. A site with a
		search beside them (the wiki, dev) gives them that room below 1200 px. Measured with the
		five entries of 2026-12-12.
	*/
	@media (max-width: 1040px) {
		.toggle {
			display: grid;
			place-items: center;
		}
		nav {
			display: none;
			position: absolute;
			top: 100%;
			left: 0;
			right: 0;
			flex-direction: column;
			padding: 8px var(--gutter) 16px;
			background: var(--panel);
			border-bottom: 1px solid var(--line);
		}
		nav.open {
			display: flex;
		}
		nav a {
			padding: 12px 8px;
		}
	}
	@media (max-width: 1200px) {
		.searching .toggle {
			display: grid;
			place-items: center;
		}
		.searching nav {
			display: none;
			position: absolute;
			top: 100%;
			left: 0;
			right: 0;
			flex-direction: column;
			padding: 8px var(--gutter) 16px;
			background: var(--panel);
			border-bottom: 1px solid var(--line);
		}
		.searching nav.open {
			display: flex;
		}
		.searching nav a {
			padding: 12px 8px;
		}
	}
	@media (max-width: 960px) {
		.extra {
			display: none;
		}
	}
	@media (max-width: 560px) {
		.brand span {
			display: none;
		}
	}
</style>
