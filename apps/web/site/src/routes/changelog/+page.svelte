<!--
	Every version's notes, read at build time from docs/releases/ (written by `cargo xtask
	release`), and on top the next version's, from the fragments of changelog.d/. A column of the
	versions, a filter of the areas and kinds; each version has its anchor, #0.27.
-->
<script lang="ts">
	import { lang, t, tn } from '@rustcraft/ui/i18n/page.ts';
	import { isKey } from '@rustcraft/ui/i18n/index.ts';
	import { onMount } from 'svelte';
	import { longDate } from '#lib/dates.ts';
	import Seo from '@rustcraft/ui/Seo.svelte';
	import { REPO } from '@rustcraft/ui/links.ts';
	import type { Release } from '#lib/server/releases.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const shortDate = (date: string) => longDate(date, true, lang());
	// The name of a kind of change (`New`, `Fixes`...) in the language of the page
	const kindName = (title: string) => {
		const key = `site.changelog.kinds.${title.toLowerCase()}`;
		return isKey(key) ? t(key) : title;
	};

	let area = $state('all');
	let kind = $state('all');
	let active = $state('');

	const all = $derived(data.next ? [data.next, ...data.releases] : data.releases);

	// The areas of every version, the most used first, and the kinds in their order.
	const areas = $derived.by(() => {
		const counts = new Map<string, number>();
		for (const release of all)
			for (const section of release.sections)
				for (const a of section.areas)
					if (a.title) counts.set(a.title, (counts.get(a.title) ?? 0) + a.count);
		return [...counts].sort((a, b) => a[0].localeCompare(b[0]));
	});
	const kinds = $derived.by(() => {
		const seen = new Set<string>();
		for (const release of all) for (const section of release.sections) seen.add(section.title);
		return ['New', 'Fixes', 'Balance', 'Mods', 'Performance'].filter((k) => seen.has(k));
	});

	const filtering = $derived(area !== 'all' || kind !== 'all');
	const shows = (sectionTitle: string, areaTitle: string) =>
		(kind === 'all' || sectionTitle === kind) && (area === 'all' || areaTitle === area);
	const matches = (release: Release) =>
		release.sections.reduce(
			(sum, s) => sum + s.areas.reduce((n, a) => n + (shows(s.title, a.title) ? a.count : 0), 0),
			0
		);

	onMount(() => {
		const observer = new IntersectionObserver(
			(entries) => {
				for (const entry of entries) if (entry.isIntersecting) active = entry.target.id;
			},
			{ rootMargin: '-30% 0px -60% 0px' }
		);
		for (const article of document.querySelectorAll('article.version')) observer.observe(article);
		return () => observer.disconnect();
	});

	// Keeps the current version in view in the column (the scroller on phones).
	$effect(() => {
		if (!active) return;
		const link = document.querySelector(`.versions a[data-version="${CSS.escape(active)}"]`);
		link?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
	});
</script>

{#snippet sections(release: Release)}
{#each release.sections as section (section.id)}
	{@const visible = section.areas.filter((a) => shows(section.title, a.title))}
	<section class="kind" hidden={visible.length === 0} id={section.id}>
		<h3>
			<span class="k k-{section.slug}">{kindName(section.title)}</span>
			<span class="count">{section.count}</span>
		</h3>
		{#each section.areas as a (a.id)}
			<div class="area" id={a.id} hidden={!shows(section.title, a.title)}>
				{#if a.title}
					<h4><a href="#{a.id}">{a.title}</a></h4>
				{/if}
				<!-- eslint-disable-next-line svelte/no-at-html-tags: our release notes, rendered at build -->
				<div class="notes">{@html a.html}</div>
			</div>
		{/each}
	</section>
{/each}
{/snippet}

<svelte:head>
	<link rel="alternate" type="application/atom+xml" title={t('site.changelog.feed_title')} href="/changelog.xml" />
</svelte:head>
<Seo
	title={t('site.changelog.seo_title')}
	description={t('site.changelog.description')}
	image="/og/changelog.png"
	imageAlt={t('site.changelog.image_alt')}
/>

<div class="page">
	<h1 class="visually-hidden">{t('site.common.release_notes')}</h1>
	<div class="layout">
		<nav class="versions" aria-label={t('site.changelog.versions')}>
			<h2 class="sl">{t('site.changelog.versions')}</h2>
			<ol>
				{#each all as release (release.version)}
					{@const id = release.version === 'next' ? 'next' : release.version}
					<li>
						<a
							href="#{id}"
							data-version={id}
							class:current={active === id}
							class:empty={filtering && matches(release) === 0}
						>
							<span class="v">{release.version === 'next' ? t('site.changelog.next') : release.version}</span>
							{#if release.version === 'next'}
								<span class="pill mode">{t('site.changelog.nightly')}</span>
							{:else if data.releases[0]?.version === release.version}
								<span class="pill ok">{t('site.common.stable')}</span>
							{:else}
								<span class="d">{shortDate(release.date)}</span>
							{/if}
						</a>
					</li>
				{/each}
			</ol>
			<div class="feeds">
				<a href="/changelog.xml">{t('site.changelog.atom')}</a>
				<a href="{REPO}/releases">{t('site.changelog.github')}</a>
			</div>
		</nav>

		<div class="notes-col">
			<form class="filters" onsubmit={(e) => e.preventDefault()} aria-label={t('site.changelog.filter')}>
				<label>
					<span>{t('site.changelog.area')}</span>
					<select class="field" bind:value={area}>
						<option value="all">{t('site.changelog.all_areas')}</option>
						{#each areas as [title, count] (title)}
							<option value={title}>{title} ({count})</option>
						{/each}
					</select>
				</label>
				<div class="kinds" role="group" aria-label={t('site.changelog.kind')}>
					<button type="button" class="btn sm" aria-pressed={kind === 'all'} onclick={() => (kind = 'all')}
						>{t('site.changelog.all')}</button
					>
					{#each kinds as k (k)}
						<button type="button" class="btn sm" aria-pressed={kind === k} onclick={() => (kind = k)}
							>{kindName(k)}</button
						>
					{/each}
				</div>
				{#if filtering}
					<button
						type="button"
						class="reset"
						onclick={() => {
							area = 'all';
							kind = 'all';
						}}>{t('site.changelog.clear')}</button
					>
				{/if}
			</form>
			{#if filtering && area !== 'all'}
				<p class="hint">{t('site.changelog.hint')}</p>
			{/if}

			{#each all as release (release.version)}
				{@const next = release.version === 'next'}
				{@const id = next ? 'next' : release.version}
				{@const shown = matches(release)}
				<article class="version" class:next {id} hidden={filtering && shown === 0}>
					<header>
						<div class="title">
							<h2>
								{#if next}{t('site.changelog.next_version')}{:else}<a href="#{id}">{release.version}</a>{/if}
							</h2>
							{#if next}
								<span class="pill mode">{t('site.changelog.in_dev')}</span>
							{:else if data.releases[0]?.version === release.version}
								<span class="pill ok">{t('site.common.stable')}</span>
							{/if}
						</div>
						<p class="meta">
							{#if next}
								{tn('site.changelog.pending', release.count)}
								{#if release.protocolChanged}{t('site.changelog.protocol_changed')}{/if}
							{:else}
								{#if release.date}<time datetime={release.date}>{longDate(release.date, false, lang())}</time>{/if}
								{#if release.protocol !== null}
									<span class="sep">·</span> {t('status.protocol', { id: release.protocol })}
									{#if release.protocolChanged}<span class="pill warn">{t('site.changelog.changed')}</span>{/if}
								{/if}
								<span class="sep">·</span>
								{filtering ? tn('site.changelog.shown', release.count, { shown }) : tn('site.changelog.entries', release.count)}
							{/if}
						</p>
						{#if release.protocolChanged && !next}
							<p class="warn">{t('site.changelog.warn')}</p>
						{/if}
						{#if release.summary}
							<!-- eslint-disable-next-line svelte/no-at-html-tags: our release notes, rendered at build -->
							<div class="summary">{@html release.summary}</div>
						{/if}
					</header>

					{#if next}
						<details class="pending" open={filtering || undefined}>
							<summary>{t('site.changelog.show', { n: release.count })}</summary>
							{@render sections(release)}
						</details>
					{:else}
						{@render sections(release)}
					{/if}
				</article>
			{/each}
		</div>
	</div>
</div>

<style>
	.page {
		padding: 40px max(5vw, 16px) 56px;
	}
	.layout {
		display: grid;
		grid-template-columns: 260px minmax(0, 1fr);
		gap: clamp(24px, 3.4vw, 40px);
		align-items: start;
	}

	/* The column of the versions */
	.versions {
		position: sticky;
		top: calc(var(--header-h) + 16px);
		max-height: calc(100vh - var(--header-h) - 32px);
		overflow-y: auto;
		scrollbar-width: thin;
	}
	.versions h2.sl {
		margin: 0;
		padding: 0 14px 6px;
	}
	.versions ol {
		margin: 0;
		padding: 0;
		list-style: none;
		display: flex;
		flex-direction: column;
		gap: 3px;
	}
	/* The rows of the launcher's side bar: an orange stroke marks the version in view */
	.versions a {
		position: relative;
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 8px;
		min-height: 36px;
		padding: 0 12px 0 14px;
		color: var(--fg-2);
		text-decoration: none;
	}
	.versions a:hover {
		background: #2c221d99;
		color: var(--fg-strong);
	}
	.versions a.current {
		background: var(--surface-2);
		color: var(--fg-strong);
	}
	.versions a.current::before {
		content: '';
		position: absolute;
		left: 0;
		top: 0;
		bottom: 0;
		width: 3px;
		background: var(--accent);
	}
	.feeds {
		margin-top: 8px;
		padding-top: 8px;
		border-top: 1px solid var(--line-soft);
	}
	.feeds a {
		display: block;
		padding: 6px 14px;
		color: var(--fg-2);
		font-size: 14px;
		text-decoration: none;
	}
	.feeds a:hover {
		color: var(--fg-strong);
	}
	.versions a.empty {
		opacity: 0.35;
	}
	.versions .v {
		font: 14px var(--font-text);
	}
	.versions .d {
		color: var(--muted);
		font-size: 0.78rem;
		white-space: nowrap;
	}

	/* The filters */
	.filters {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 12px 20px;
		margin-bottom: 12px;
	}
	.filters label {
		display: flex;
		align-items: center;
		gap: 10px;
		color: var(--muted);
		font-size: 0.9rem;
	}
	.kinds {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}
	.reset {
		min-height: 26px;
		padding: 2px 10px;
		font: 13px var(--font-text);
		color: var(--fg-2);
		background: none;
		border: 0;
		cursor: pointer;
	}
	.reset {
		margin-left: auto;
		background: transparent;
		box-shadow: none;
		text-decoration: underline;
	}
	.hint {
		margin: 0 0 12px;
		color: var(--muted);
		font-size: 0.88rem;
	}

	/* A version */
	.version {
		padding: 28px 0 36px;
		border-bottom: 1px solid var(--line-soft);
	}
	.version:first-of-type {
		padding-top: 4px;
	}
	.version.next {
		margin-top: 12px;
		padding: 18px 20px;
		background: var(--surface);
		border: 2px dashed var(--mode);
	}
	.pending summary {
		display: inline-flex;
		align-items: center;
		min-height: 40px;
		margin-top: 16px;
		padding: 8px 16px;
		font-weight: 600;
		font: 15px var(--font-display);
		background: var(--surface-2);
		border: 2px solid var(--line-strong);
		cursor: pointer;
		box-shadow:
			inset 0 2px var(--bevel-hi),
			inset 0 -3px var(--bevel-lo);
	}
	.pending summary:hover {
		background: var(--surface-2-hover);
	}
	.pending[open] summary {
		display: none;
	}
	.version[hidden],
	.kind[hidden],
	.area[hidden] {
		display: none;
	}
	.title {
		display: flex;
		align-items: center;
		gap: 12px;
		flex-wrap: wrap;
	}
	.version h2 {
		margin: 0;
		font-size: clamp(2rem, 4vw, 2.6rem);
	}
	.version.next h2 {
		font-size: clamp(1.4rem, 3vw, 1.8rem);
	}
	.version h2 a {
		color: var(--fg-strong);
		text-decoration: none;
	}
	.version h2 a:hover {
		color: var(--accent-hi);
	}
	.meta {
		margin: 8px 0 0;
		color: var(--faint);
		font-size: 14px;
	}
	.sep {
		margin: 0 4px;
		opacity: 0.6;
	}
	p.warn {
		margin: 6px 0 0;
		color: var(--warn);
		font-size: 0.9rem;
	}
	.summary {
		max-width: 72ch;
		margin-top: 14px;
		font-size: 1.0625rem;
		color: var(--fg-2);
	}
	.summary :global(p) {
		margin: 0 0 10px;
	}

	/* A kind and its areas */
	.kind {
		margin-top: 28px;
	}
	.kind h3 {
		display: flex;
		align-items: center;
		gap: 10px;
		margin: 0 0 6px;
		font-size: 1.4rem;
	}
	.k::before {
		content: '';
		display: inline-block;
		width: 10px;
		height: 10px;
		margin-right: 10px;
		vertical-align: 2px;
		background: var(--muted);
	}
	.k-new::before {
		background: var(--ok-dot);
	}
	.k-fixes::before {
		background: var(--focus);
	}
	.k-balance::before {
		background: var(--accent);
	}
	.k-mods::before {
		background: var(--mode);
	}
	.k-performance::before {
		background: var(--danger-dot);
	}
	.count {
		padding: 1px 8px;
		color: var(--muted);
		background: var(--surface-2);
		font: 500 12px var(--font-text);
	}
	.area {
		margin-top: 16px;
		scroll-margin-top: calc(var(--header-h) + 16px);
	}
	/* The area: a pill, as in the launcher's notes */
	h4 {
		margin: 0 0 4px;
		padding-top: 9px;
		border-top: 1px solid var(--line-soft);
	}
	h4 a {
		display: inline-flex;
		align-items: center;
		height: 20px;
		padding: 0 8px;
		background: var(--surface-2);
		color: var(--fg-2);
		font: 500 12px var(--font-text);
		text-decoration: none;
	}
	h4 a:hover {
		text-decoration: underline;
	}

	/* The Markdown of the notes */
	.notes {
		max-width: 80ch;
		font-size: 15px;
		color: var(--fg-2);
	}
	.notes :global(ul) {
		margin: 0;
		padding-left: 1.2em;
	}
	.notes :global(li) {
		margin: 6px 0;
		padding-left: 4px;
	}
	.notes :global(li::marker) {
		color: var(--line-strong);
	}
	.notes :global(li:target) {
		background: var(--focus-bg);
		outline: 1px solid var(--focus);
		outline-offset: 4px;
	}
	.notes :global(p) {
		margin: 0 0 8px;
	}
	.notes :global(code),
	.summary :global(code) {
		padding: 0.05em 0.35em;
		font-family: var(--mono);
		font-size: 0.88em;
		background: var(--slot);
		border: 1px solid var(--line);
	}
	.notes :global(pre) {
		overflow-x: auto;
		padding: 12px;
		background: var(--slot);
		border: 1px solid var(--line);
	}
	.notes :global(pre code) {
		border: 0;
		padding: 0;
	}

	@media (max-width: 860px) {
		.layout {
			grid-template-columns: minmax(0, 1fr);
			gap: 16px;
		}
		.page {
			padding-top: 0;
		}
		/* A scroller of the versions under the header */
		.versions {
			top: var(--header-h);
			z-index: 10;
			max-height: none;
			margin-inline: calc(-1 * max(5vw, 16px));
			background: var(--side);
			overflow-x: auto;
			overflow-y: hidden;
			border-inline: 0;
			border-top: 0;
		}
		.versions ol {
			display: flex;
			gap: 4px;
			width: max-content;
			padding: 6px var(--gutter);
		}
		.versions a {
			flex-direction: column;
			align-items: flex-start;
			gap: 0;
			padding: 4px 12px;
			border-left: 0;
			border-bottom: 2px solid transparent;
		}
		.versions a.current::before {
			top: auto;
			width: auto;
			right: 0;
			height: 3px;
		}
		.versions h2.sl,
		.feeds {
			display: none;
		}
		.versions .d {
			font-size: 0.72rem;
		}
		.filters label {
			flex: 1 1 100%;
		}
		select {
			flex: 1;
			min-width: 0;
		}
	}
</style>
