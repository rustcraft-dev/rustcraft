<script lang="ts">
	import { fromWiki, href } from '#lib/paths.ts';
	import { withoutLang } from '@rustcraft/ui/i18n/index.ts';
	import { t } from '@rustcraft/ui/i18n/page.ts';
	import Words from '#lib/components/Words.svelte';
	import '@rustcraft/ui/tokens.css';
	import SiteHeader from '@rustcraft/ui/SiteHeader.svelte';
	import SiteFooter from '@rustcraft/ui/SiteFooter.svelte';
	import { REPO, SITE } from '@rustcraft/ui/links.ts';
	import favicon from '#lib/assets/favicon.svg';
	import Search from '#lib/components/Search.svelte';
	import { page } from '$app/state';
	import { afterNavigate } from '$app/navigation';
	import type { LayoutProps } from './$types';

	let { children, data }: LayoutProps = $props();
	let menuOpen = $state(false);
	afterNavigate(() => (menuOpen = false));

	// The open page's address from the root of the wiki, without its language, as the links of NAV
	// are written
	const here = $derived(fromWiki(withoutLang('wiki', page.url.pathname, '/wiki')));
	// The home page has its own search in its hero, which takes the / key
	const home = $derived(here === '/' || here === '');
	const current = (path: string) =>
		here === path || (path !== '/' && here.startsWith(path.replace(/\/$/, '') + '/'));

	// Under a section (src/routes/[section=section]): its documents, and the headings of the open one
	type Group = { title: string; links: { title: string; href: string }[] };
	const openSection = $derived(page.data.section as { key: string } | undefined);
	const docNav = $derived((page.data.nav as Group[] | undefined) ?? []);
	const headings = $derived(
		(page.data.doc as { headings: { id: string; text: string }[] } | undefined)?.headings ?? []
	);
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
	<meta name="theme-color" content="#100d0b" />
</svelte:head>

<a class="skip" href="#content">{t('wiki.layout.skip')}</a>

<SiteHeader origin={SITE} current="wiki" />

<!-- On narrow screens the header hides its search: the menu of the wiki and the search come here -->
<div class="bar">
	<button
		class="btn menu"
		aria-expanded={menuOpen}
		aria-controls="sidebar"
		onclick={() => (menuOpen = !menuOpen)}>{t('wiki.layout.contents')}</button
	>
	<div class="search"><Search id="search-narrow" hotkey={!home} /></div>
</div>

<div class="frame">
	<nav id="sidebar" class:open={menuOpen} aria-label={t('wiki.layout.sidebar')}>
		<div class="search"><Search id="search" hotkey={!home} /></div>
		{#each data.wikiNav as section (section.title)}
			<h2>{section.title}</h2>
			<ul>
				{#each section.links as link (link.href)}
					<li>
						<a
							href={href(link.href)}
							aria-current={here === link.href || (current(link.href) && !openSection)
								? 'page'
								: undefined}>{link.title}</a
						>
						{#if openSection && link.href === `/${openSection.key}/`}
							{#each docNav as group (group.title)}
								<h3>{group.title}</h3>
								<ul class="docs">
									{#each group.links as doc (doc.href)}
										<li>
											<a href={href(doc.href)} aria-current={here === doc.href ? 'page' : undefined}
												>{doc.title}</a
											>
											{#if here === doc.href && headings.length > 1}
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
						{/if}
					</li>
				{/each}
			</ul>
		{/each}
	</nav>

	<main id="content">
		{@render children()}
	</main>
</div>

<p class="note">
	<Words text={t('wiki.layout.note')}>{#snippet repo()}<a href={REPO}>rustcraft</a>{/snippet}</Words>
</p>
<SiteFooter origin={SITE} />

<style>
	/*
	 * The names the wiki's pages used, mapped to the game's look of apps/web/ui/tokens.css (which
	 * already aliases --fg, --surface, --rust, --rust-deep, --good and --bad): a slot is the
	 * game's, a dark face between its dark and its light bevel.
	 */
	:global(:root) {
		--slot-hover: var(--surface-2);
		--slot-deep: var(--line);
		--slot-lit: var(--line);
		/* The wiki's highlights: the light of the ember, not the orange of the action */
		--rust: var(--accent-hi);
		--rust-deep: var(--accent-edge);
	}
	:global(h1, h2, h3) {
		line-height: 1.15;
	}
	:global(code) {
		font-family: var(--mono);
		font-size: 0.9em;
		background: var(--side);
		padding: 0.05em 0.3em;
		border: 1px solid var(--line);
	}

	.skip {
		position: absolute;
		left: -9999px;
	}
	.skip:focus {
		left: 12px;
		top: 12px;
		z-index: 60;
		background: var(--bg);
		padding: 8px 12px;
	}

	.bar {
		display: none;
	}

	/* The launcher's side bar for the contents, the article beside it */
	.frame {
		display: grid;
		grid-template-columns: 240px minmax(0, 1fr);
		min-height: calc(100vh - var(--header-h));
	}
	nav {
		position: sticky;
		top: var(--header-h);
		align-self: start;
		max-height: calc(100vh - var(--header-h));
		min-height: calc(100vh - var(--header-h));
		overflow-y: auto;
		padding: 16px 12px 40px;
		background: var(--side);
		border-right: 1px solid var(--line-soft);
		scrollbar-width: thin;
		scrollbar-color: var(--line) var(--side);
	}
	nav .search {
		margin-bottom: 10px;
	}
	nav h2 {
		margin: 0;
		padding: 12px 6px 4px;
		color: var(--muted);
		font: 12px var(--font-display);
		letter-spacing: 0.06em;
		text-transform: uppercase;
	}
	nav ul {
		list-style: none;
		margin: 0;
		padding: 0;
	}
	nav a {
		position: relative;
		display: flex;
		align-items: center;
		min-height: 30px;
		padding: 0 12px 0 14px;
		color: var(--fg-2);
		font-size: 13.5px;
		text-decoration: none;
	}
	nav a:hover {
		color: var(--fg-strong);
		background: #2c221d99;
	}
	nav a[aria-current='page'] {
		color: var(--fg-strong);
		background: var(--surface-2);
		font-weight: 500;
	}
	nav a[aria-current='page']::before {
		content: '';
		position: absolute;
		left: 0;
		top: 0;
		bottom: 0;
		width: 3px;
		background: var(--accent);
	}
	/* The documents of the open section, under its entry */
	nav h3 {
		margin: 8px 0 2px 14px;
		color: var(--faint);
		font: 500 12px var(--font-text);
	}
	.docs {
		margin-left: 10px;
	}
	.toc {
		margin: 2px 0 6px;
	}
	.toc a {
		min-height: 26px;
		padding-left: 24px;
		color: var(--muted);
		font-size: 13px;
	}
	main {
		padding: 28px clamp(16px, 3vw, 40px) 64px;
		min-width: 0;
	}

	.note {
		margin: 0;
		padding: 16px max(5vw, 16px);
		color: var(--faint);
		font-size: 13px;
		border-top: 1px solid var(--line-soft);
	}

	@media (max-width: 960px) {
		.bar {
			display: flex;
			gap: 10px;
			align-items: center;
			padding: 12px 16px;
			background: var(--side);
			border-bottom: 1px solid var(--line-soft);
		}
		.bar .search {
			flex: 1;
			min-width: 0;
		}
		.menu {
			flex: none;
			min-height: 40px;
			padding: 8px 14px;
		}
		.frame {
			grid-template-columns: minmax(0, 1fr);
			gap: 0;
		}
		nav {
			display: none;
		}
		nav.open {
			display: block;
			position: static;
			max-height: none;
			min-height: 0;
			padding-bottom: 20px;
			border-right: 0;
			border-bottom: 1px solid var(--line-soft);
		}
		nav .search {
			display: none;
		}
	}
</style>
