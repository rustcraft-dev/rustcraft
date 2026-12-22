<!--
	The header of every site of rustcraft.dev: the launcher's header laid flat. The mark and the
	title, the tabs underlined in orange, then the Discord and the code on GitHub (they leave the
	site, so they are no tabs), the one orange button, Download, and the account at the end. The
	state of the network has a page of its own (/status/), linked from the footer. `origin` is '' on the site (rustcraft.dev) and SITE on every other one
	(the wiki, the account, the status...), so that its links lead to the site's pages; the links
	to the other sites are full addresses. `extra` takes what a site adds (a search).
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import mark from './assets/mark.svg';
	import title from './assets/title.png';
	import Icon from './Icon.svelte';
	import { onMount, tick } from 'svelte';
	import { FACE_CHANGED, fetchFace, type Face } from './face.ts';
	import { ACCOUNT, DISCORD, NAV, REPO, linkHref, sitePath, type NavKey } from './links.ts';
	import { localize, t } from './i18n/page.ts';

	let {
		current = '',
		origin = '',
		brandHref,
		extra
	}: {
		current?: NavKey;
		origin?: string;
		/** Kept for the sites that passed them; the header is the same everywhere. */
		overlay?: boolean;
		brand?: string;
		brandHref?: string;
		extra?: Snippet;
	} = $props();

	let open = $state(false);
	let nav = $state<HTMLElement>();
	// The links are before the button in the page: the keyboard goes to them once they show
	async function toggle() {
		open = !open;
		if (!open) return;
		await tick();
		nav?.querySelector('a')?.focus();
	}
	// The player signed in, whose head stands for the account; a frame with an icon until then.
	let face = $state<Face | null>(null);
	onMount(() => {
		const read = () => fetchFace().then((found) => (face = found));
		read();
		window.addEventListener(FACE_CHANGED, read);
		return () => window.removeEventListener(FACE_CHANGED, read);
	});
</script>

<svelte:window onkeydown={(event) => event.key === 'Escape' && (open = false)} />

<header class="site-header" class:searching={!!extra}>
	<div class="inner">
		<a class="brand" href={localize(brandHref ?? sitePath(origin, '/'))} aria-label={t('ui.header.home')}>
			<img class="mk" src={mark} alt="" width="28" height="28" />
			<img class="logo pixel" src={title} alt="rustcraft" width="152" height="25" />
		</a>

		<nav id="site-nav" bind:this={nav} class:open aria-label={t('ui.header.main')}>
			{#each NAV as link (link.key)}
				<a
					href={localize(linkHref(origin, link))}
					aria-current={current === link.key ? 'page' : undefined}
					onclick={() => (open = false)}>{t(link.title)}</a
				>
			{/each}
		</nav>

		{#if extra}<div class="extra">{@render extra()}</div>{/if}

		<div class="end">
			<a class="social discord" href={DISCORD} title={t('ui.header.discord_title')}
				><Icon name="discord" size={18} /><span>{t('ui.footer.discord')}</span></a
			>
			<a class="social github" href={REPO} title={t('ui.header.github')} aria-label={t('ui.header.github')}
				><Icon name="github" size={18} /></a
			>
			<span class="sep" aria-hidden="true"></span>
			<a
				class="btn primary download"
				href={localize(sitePath(origin, '/download/'))}
				aria-current={current === 'download' ? 'page' : undefined}>{t('ui.header.download')}</a
			>
			<a
				class="face"
				href={localize(`${ACCOUNT}/`)}
				title={face ? t('ui.header.account_of', { name: face.name }) : t('ui.footer.account')}
				aria-label={face ? t('ui.header.account_of', { name: face.name }) : t('ui.footer.account')}
				aria-current={current === 'account' ? 'page' : undefined}
				>{#if face}<span class="head" style:background-image="url({face.skin})"></span>{:else}<Icon
						name="user"
					/>{/if}</a
			>
			<button
				class="toggle"
				type="button"
				aria-expanded={open}
				aria-controls="site-nav"
				aria-label={t('ui.header.menu')}
				onclick={toggle}><Icon name="menu" size={22} /></button
			>
		</div>
	</div>
</header>

<style>
	.site-header {
		position: sticky;
		top: 0;
		z-index: 50;
		background: var(--side);
		border-bottom: 1px solid var(--line-soft);
	}
	.inner {
		display: flex;
		align-items: stretch;
		gap: clamp(16px, 2.4vw, 32px);
		height: var(--header-h);
		padding: 0 max(2.5vw, 16px);
	}
	.brand {
		display: flex;
		align-items: center;
		gap: 6px;
		flex: none;
		text-decoration: none;
	}
	.mk {
		width: 28px;
		height: 28px;
	}
	.logo {
		width: 152px;
		height: 25px;
	}
	nav {
		display: flex;
		gap: 24px;
	}
	nav a {
		display: flex;
		align-items: center;
		padding-top: 3px;
		border-bottom: 3px solid transparent;
		color: var(--fg-2);
		font: 16px var(--font-display);
		text-decoration: none;
		white-space: nowrap;
	}
	nav a:hover {
		color: var(--fg-strong);
		border-color: var(--line);
	}
	nav a[aria-current='page'] {
		color: var(--fg-strong);
		border-color: var(--accent);
	}
	.extra {
		display: flex;
		align-items: center;
		flex: 1 1 220px;
		max-width: 360px;
	}
	.end {
		display: flex;
		align-items: center;
		gap: 12px;
		margin-left: auto;
	}
	/* The player's place: their head once signed in, a frame until then */
	.face {
		display: grid;
		place-items: center;
		width: 32px;
		height: 32px;
		border: 2px solid var(--line);
		background: var(--surface-2);
		color: var(--fg-2);
	}
	/* The front of the head, from the skin's 64x64 layout (8 pixels at 8, 8): 3.5 times over */
	.head {
		width: 28px;
		height: 28px;
		background: no-repeat -28px -28px / 224px auto;
		image-rendering: pixelated;
	}
	.face:hover {
		border-color: var(--line-hover);
		color: var(--fg-strong);
	}
	.face[aria-current='page'] {
		border-color: var(--accent);
		color: var(--fg-strong);
	}
	/* The Discord, named, and the code on GitHub, an icon: framed as the account */
	.social {
		display: flex;
		align-items: center;
		gap: 8px;
		height: 32px;
		padding: 0 10px;
		border: 2px solid var(--line);
		background: var(--surface-2);
		color: var(--fg-2);
		font: 14px var(--font-display);
		text-decoration: none;
		white-space: nowrap;
	}
	.social.github {
		width: 32px;
		padding: 0;
		justify-content: center;
	}
	.social:hover {
		border-color: var(--line-hover);
		color: var(--fg-strong);
	}
	.sep {
		width: 2px;
		height: 22px;
		background: var(--line-soft);
	}
	.download[aria-current='page'] {
		transform: none;
	}
	.toggle {
		display: none;
		width: 40px;
		height: 40px;
		border: 2px solid var(--line);
		background: var(--surface-2);
		color: var(--fg);
		cursor: pointer;
	}
	/*
		The four tabs and the end of the header fit on one line down to about 1000 px; below, the
		tabs fold into a menu. A site with a search beside them folds them below 1200 px.
	*/
	@media (max-width: 1000px) {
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
			gap: 0;
			padding: 6px var(--gutter) 12px;
			background: var(--side);
			border-bottom: 1px solid var(--line-soft);
		}
		nav.open {
			display: flex;
		}
		nav a {
			padding: 10px 0;
			border-bottom: 0;
			border-left: 3px solid transparent;
			padding-left: 12px;
		}
		nav a[aria-current='page'] {
			border-left-color: var(--accent);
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
			gap: 0;
			padding: 6px var(--gutter) 12px;
			background: var(--side);
			border-bottom: 1px solid var(--line-soft);
		}
		.searching nav.open {
			display: flex;
		}
		.searching nav a {
			padding: 10px 0 10px 12px;
			border-bottom: 0;
		}
	}
	@media (max-width: 860px) {
		.extra {
			display: none;
		}
	}
	@media (max-width: 600px) {
		.logo,
		.sep {
			display: none;
		}
		.social.discord {
			width: 32px;
			padding: 0;
			justify-content: center;
		}
		.social.discord span {
			display: none;
		}
		.download {
			padding: 4px 10px;
		}
	}
</style>
