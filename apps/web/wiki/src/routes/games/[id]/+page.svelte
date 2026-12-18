<!-- A mini-game of the official server: its manifest at the side, its page written in
     docs/play/games/<id>.md. -->
<script lang="ts">
	import { REPO } from '@rustcraft/ui/links.ts';
	import { DEFAULT_LANG } from '@rustcraft/ui/i18n/index.ts';
	import { lang, t } from '@rustcraft/ui/i18n/page.ts';
	import { href } from '#lib/paths.ts';
	import Words from '#lib/components/Words.svelte';
	import Page from '#lib/components/Page.svelte';
	import Infobox from '#lib/components/Infobox.svelte';
	import ItemLink from '#lib/components/ItemLink.svelte';
	import Markdown from '#lib/components/Markdown.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const page = $derived(data.page!);
	// The pages of docs/play are written in English only
	const english = $derived(lang() === DEFAULT_LANG ? undefined : 'en');
	const line = $derived(/^[A-Z][a-z]/.test(data.summary) ? data.summary[0].toLowerCase() + data.summary.slice(1) : data.summary);
</script>

<Page
	title={data.name}
	seo={t(data.lobby ? 'wiki.game.seo_lobby' : 'wiki.game.seo', { name: data.name })}
	description={t(data.lobby ? 'wiki.game.description_lobby' : 'wiki.game.description', { name: data.name, line })}
	kicker={data.summary}
	image={data.lobby ? undefined : `/og/games/${data.id}.png`}
	imageAlt={t('wiki.game.image_alt', { name: data.name })}
	crumbs={[{ name: t('wiki.nav.games'), path: '/games' }]}
>
	<nav class="crumb" aria-label={t('wiki.game.breadcrumb')}>
		<a href={href('/')}>{t('wiki.page.crumb_root')}</a> › <a href={href('/games')}>{t('wiki.nav.games')}</a> › {data.name}
	</nav>
	<Infobox title={data.name}>
		<dt>{data.lobby ? t('wiki.game.place') : t('wiki.game.minigame')}</dt>
		<dd>{t('wiki.game.official')}</dd>
		{#if data.players}<dt>{t('wiki.games.players_head')}</dt><dd>{data.players}</dd>{/if}
		{#if data.other && data.other !== data.name}<dt
				>{t(lang() === DEFAULT_LANG ? 'wiki.creature.in_french' : 'wiki.creature.in_english')}</dt
			><dd>{data.other}</dd>{/if}
		{#if !data.lobby}<dt>{t('wiki.game.join')}</dt><dd><code>/play {data.id}</code></dd>{/if}
		<dt>{t('wiki.game.pack')}</dt>
		<dd><a href="{REPO}/tree/main/games/{data.id}"><code>games/{data.id}</code></a></dd>
	</Infobox>

	{#if english}
		<p class="untranslated">{t('wiki.page.untranslated')}</p>
		<div lang={english}><Markdown html={page.html} /></div>
	{:else}
		<Markdown html={page.html} />
	{/if}

	{#if data.creatures.length}
		<h2>{t('wiki.game.creatures')}</h2>
		<ul>
			{#each data.creatures as id (id)}<li><ItemLink id="mob:{id}" /></li>{/each}
		</ul>
	{/if}

	<nav class="pager" aria-label={t('wiki.game.others')}>
		<a href={href(data.previous.href)}>‹ {data.previous.name}</a>
		<a href={href('/games')}>{t('wiki.nav.title.games')}</a>
		<a href={href(data.next.href)}>{data.next.name} ›</a>
	</nav>
	<p class="source">
		<Words text={t('wiki.game.source')}
			>{#snippet file()}<a href="{REPO}/blob/main/{page.path}"><code>{page.path}</code></a>{/snippet}{#snippet pack()}<code
					>games/{data.id}/pack.toml</code
				>{/snippet}</Words
		>
	</p>
</Page>

<style>
	.crumb {
		color: var(--muted);
		font-size: 13px;
		margin: -6px 0 16px;
	}
	.pager {
		display: flex;
		justify-content: space-between;
		gap: 12px;
		flex-wrap: wrap;
		margin-top: 36px;
		padding-top: 14px;
		border-top: 1px solid var(--line);
	}
	.untranslated {
		color: var(--muted);
		font-size: 0.9rem;
	}
	.source {
		color: var(--muted);
		font-size: 0.9rem;
	}
</style>
