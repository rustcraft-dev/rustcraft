<!--
	The game: the four ways to play, the games of the official network, and a way into the wiki,
	which details every block, creature and biome (it is their one home: this page only links).
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import Seo from '@rustcraft/ui/Seo.svelte';
	import { PLAY, REPO, SITE, STATUS, WIKI } from '@rustcraft/ui/links.ts';
	import { fetchStatus, type Status } from '@rustcraft/ui/status.ts';
	import { colourOf, guideOf } from '#lib/network.ts';
	import { pieces } from '@rustcraft/ui/i18n/index.ts';
	import { listed, localize, t, tn } from '@rustcraft/ui/i18n/page.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const description = $derived(t('site.game.description'));

	// The questions people ask of the game, answered from the repository (README.md, docs/play/,
	// LICENSE.txt); shown on the page, as search engines ask of a FAQ they read
	const faq = $derived([
		{
			q: t('site.game.q_free'),
			a: t('site.game.a_free')
		},
		{
			q: t('site.game.q_friends'),
			a: t('site.game.a_friends')
		},
		{
			q: t('site.game.q_systems'),
			a: t('site.game.a_systems', { platforms: listed(data.platforms) })
		},
		{
			q: t('site.game.q_official'),
			a: t('site.game.a_official', { games: data.games.length })
		},
		{
			q: t('site.game.q_mods'),
			a: t('site.game.a_mods')
		},
		{
			q: t('site.game.q_open'),
			a: t('site.game.a_open')
		}
	]);
	const structured = $derived([
		{
			'@type': 'FAQPage',
			mainEntity: faq.map(({ q, a }) => ({
				'@type': 'Question',
				name: q,
				acceptedAnswer: { '@type': 'Answer', text: a }
			}))
		},
		{
			'@type': 'BreadcrumbList',
			itemListElement: [
				{ '@type': 'ListItem', position: 1, name: 'rustcraft', item: `${SITE}/` },
				{ '@type': 'ListItem', position: 2, name: t('site.game.heading'), item: `${SITE}${localize('/game/')}` }
			]
		}
	]);

	const ways = $derived([
		{
			picture: 'terrain',
			title: t('site.home.survival'),
			line: t('site.home.survival_line'),
			href: `${WIKI}/guides/first-day`
		},
		{
			picture: 'village',
			title: t('site.home.creative'),
			line: t('site.home.creative_line'),
			href: `${WIKI}/items/`
		},
		{
			picture: 'multiplayer',
			title: t('site.home.network'),
			line: t('site.home.network_line'),
			href: '#games'
		},
		{
			picture: 'abyss',
			title: t('site.home.friends'),
			line: t('site.home.friends_line'),
			href: `${WIKI}/server/`
		}
	]);

	// The official network, live: read each minute while the page is shown
	let status = $state<Status | null>(null);
	onMount(() => {
		let alive = true;
		const refresh = async () => {
			const fresh = await fetchStatus();
			if (alive && fresh) status = fresh;
		};
		refresh();
		const timer = setInterval(() => {
			if (document.visibilityState === 'visible') refresh();
		}, 60_000);
		return () => {
			alive = false;
			clearInterval(timer);
		};
	});

	const creatures = $derived(
		data.creatures.animals.length +
			data.creatures.hostile.length +
			data.creatures.guardians.length +
			data.creatures.villagers.length
	);
</script>

<Seo
	title={t('site.game.title', { games: data.games.length })}
	description={t('site.game.seo_description', { games: data.games.length })}
	image="/game/shots/multiplayer.jpg"
	imageWidth={1920}
	imageHeight={1080}
	imageAlt={t('site.game.image_alt')}
	jsonLd={structured}
/>

<main>
	<header class="intro">
		<h1>{t('site.game.heading')}</h1>
		<p class="lead">{description}</p>
	</header>

	<section class="wsec first" aria-label={t('site.home.ways')}>
		<div class="g4">
			{#each ways as way (way.title)}
				<a class="card" href={localize(way.href)}>
					<div class="im" style:background-image="url(/game/shots/{way.picture}.jpg)"></div>
					<div class="ct"><b>{way.title}</b><p>{way.line}</p></div>
				</a>
			{/each}
		</div>
	</section>

	<section id="games" class="wsec" aria-labelledby="games-title">
		<div class="head">
			<h2 id="games-title">{t('site.game.games')}</h2>
			{#if status}
				<a class="spill" href={localize(`${STATUS}/`)}>{tn('site.game.under_way', status.network.games)}</a>
			{/if}
		</div>
		<div class="games">
			{#each data.games as game, i (game.id)}
				<a class="card game" href={localize(guideOf(game.id) ?? `/game/${game.id}/`)}>
					<span class="name">
						<i style:background={colourOf(game.id, i)} aria-hidden="true"></i>
						<b>{game.name}</b>
					</span>
					<span class="sub">{game.summary}</span>
					{#if game.players}<span class="faint">{game.players}</span>{/if}
				</a>
			{/each}
		</div>
	</section>

	<section class="wsec alt detail">
		<div>
			<h2>{t('site.game.detail')}</h2>
			<p>{t('site.game.detail_line', { biomes: data.biomes.length, creatures })}</p>
		</div>
		<a class="btn" href={localize(WIKI)}>{t('site.game.open_wiki')}</a>
	</section>

	<section class="wsec faq" aria-labelledby="faq-title">
		<h2 id="faq-title">{t('site.game.questions')}</h2>
		<dl>
			{#each faq as { q, a } (q)}
				<div>
					<dt>{q}</dt>
					<dd>{a}</dd>
				</div>
			{/each}
		</dl>
		<p class="faint">
			{#each pieces(t('site.game.more')) as piece, i (i)}{#if 'text' in piece}{piece.text}{:else if piece.name === 'wiki'}<a
						href={localize(`${WIKI}/`)}>{t('site.game.more_wiki')}</a
					>{:else if piece.name === 'downloads'}<a href={localize('/download/')}
						>{t('site.game.more_downloads')}</a
					>{:else if piece.name === 'browser'}<a href="{PLAY}/">{t('site.game.more_browser')}</a
					>{:else if piece.name === 'repo'}<a href={REPO}>{t('site.game.more_repo')}</a>{/if}{/each}
		</p>
	</section>
</main>

<style>
	.intro {
		padding: 40px max(5vw, 16px) 8px;
	}
	h1 {
		margin: 0;
		font-size: clamp(2rem, 4vw, 2.6rem);
	}
	.lead {
		margin-top: 10px;
	}
	.wsec {
		padding: 40px max(5vw, 16px);
		border-top: 1px solid var(--line-soft);
	}
	.wsec.first {
		border-top: 0;
		padding-top: 24px;
	}
	.wsec.alt {
		background: var(--side);
	}
	h2 {
		margin: 0;
		font-size: 26px;
	}
	.head {
		display: flex;
		justify-content: space-between;
		align-items: end;
		gap: 12px;
		flex-wrap: wrap;
		margin-bottom: 18px;
	}
	.spill {
		display: flex;
		align-items: center;
		gap: 7px;
		font-size: 13px;
		color: var(--fg-2);
		border: 2px solid var(--line);
		padding: 3px 9px;
		background: var(--bg);
		text-decoration: none;
	}
	.spill::before {
		content: '';
		width: 7px;
		height: 7px;
		background: var(--ok-dot);
	}
	.games {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 12px;
	}
	.game {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 12px 14px;
	}
	.name {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.name i {
		width: 12px;
		height: 12px;
		flex: none;
	}
	.sub {
		font-size: 13px;
		color: var(--fg-2);
	}
	.game .faint {
		font-size: 12px;
	}
	.detail {
		display: flex;
		align-items: center;
		gap: 24px;
		flex-wrap: wrap;
	}
	.detail > div {
		flex: 1;
	}
	.detail h2 {
		margin-bottom: 6px;
	}
	.detail p {
		margin: 0;
		color: var(--fg-2);
	}
	.faq dl {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 18px 32px;
		margin: 18px 0;
	}
	.faq dt {
		color: var(--fg-strong);
		font-weight: 600;
		margin-bottom: 4px;
	}
	.faq dd {
		margin: 0;
		color: var(--fg-2);
	}
	@media (max-width: 900px) {
		.faq dl {
			grid-template-columns: minmax(0, 1fr);
		}
		.games {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}
	@media (max-width: 560px) {
		.games {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>
