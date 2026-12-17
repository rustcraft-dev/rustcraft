<!--
	The home page: a picture of the game with the one action, Download, and the latest version at
	its foot; the four ways to play; the official network as it is now; where it is built.
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import Seo from '@rustcraft/ui/Seo.svelte';
	import { DISCORD, REPO, SITE, STATUS, WIKI } from '@rustcraft/ui/links.ts';
	import { fetchStatus, type Status } from '@rustcraft/ui/status.ts';
	import { big, fetchCodebase, num, type Codebase } from '#lib/codebase.ts';
	import { localize, t } from '@rustcraft/ui/i18n/page.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const description = $derived(t('site.home.description'));

	const ways = $derived([
		{
			picture: 'terrain',
			title: t('site.home.survival'),
			line: t('site.home.survival_line'),
			href: '/game/'
		},
		{
			picture: 'village',
			title: t('site.home.creative'),
			line: t('site.home.creative_line'),
			href: '/game/'
		},
		{
			picture: 'multiplayer',
			title: t('site.home.network'),
			line: t('site.home.network_line'),
			href: '/game/#games'
		},
		{
			picture: 'abyss',
			title: t('site.home.friends'),
			line: t('site.home.friends_line'),
			href: `${WIKI}/server/`
		}
	]);

	// What search engines read of the game: all of it true of the build (README.md, the Forge)
	const SHOTS = ['terrain', 'village', 'abyss', 'space', 'multiplayer'];
	const organization = {
		'@type': 'Organization',
		'@id': `${SITE}/#organization`,
		name: 'rustcraft',
		url: `${SITE}/`,
		logo: `${SITE}/game/icon.png`,
		sameAs: [REPO, DISCORD]
	};
	const structured = $derived([
		{
			'@type': ['VideoGame', 'SoftwareApplication'],
			'@id': `${SITE}/#game`,
			name: 'rustcraft',
			url: `${SITE}/`,
			description,
			applicationCategory: 'Game',
			genre: ['Sandbox', 'Survival'],
			gamePlatform: data.platforms,
			operatingSystem: data.platforms.join(', '),
			playMode: ['SinglePlayer', 'MultiPlayer'],
			downloadUrl: `${SITE}/download/`,
			screenshot: SHOTS.map((s) => `${SITE}/game/shots/${s}.jpg`),
			image: `${SITE}/og.jpg`,
			...(data.release ? { softwareVersion: data.release.version } : {}),
			license: `${REPO}/blob/main/LICENSE.txt`,
			isAccessibleForFree: true,
			offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
			author: { '@id': `${SITE}/#organization` },
			publisher: { '@id': `${SITE}/#organization` }
		},
		organization,
		{ '@type': 'WebSite', '@id': `${SITE}/#website`, name: 'rustcraft', url: `${SITE}/`, publisher: { '@id': `${SITE}/#organization` } }
	]);

	// The network and the codebase, read live by the browser; nothing is shown that was not read
	let status = $state<Status | null>(null);
	let codebase = $state<Codebase | null>(null);
	onMount(() => {
		let alive = true;
		fetchStatus().then((fresh) => {
			if (alive) status = fresh;
		});
		fetchCodebase().then((fresh) => {
			if (alive) codebase = fresh;
		});
		return () => (alive = false);
	});

	const network = $derived.by(() => {
		const n = status?.network;
		return [
			{
				value: n
					? n.lobby === 'open'
						? num(n.players)
						: n.lobby === 'asleep'
							? t('site.home.asleep')
							: t('site.home.starting')
					: '–',
				label: n?.lobby === 'asleep' ? t('site.home.wakes_up') : t('site.home.players_online')
			},
			{ value: n ? num(n.games) : '–', label: t('site.home.games_under_way') }
		];
	});
</script>

<Seo
	title={t('site.home.title')}
	{description}
	path="/"
	image="/og.jpg"
	imageAlt={t('site.home.image_alt')}
	jsonLd={structured}
/>

<main>
	<section class="hero" aria-labelledby="hero-title">
		<div class="hero-in">
			<h1 id="hero-title">{t('site.home.hero')}</h1>
			<p class="tagline">{t('site.home.tagline')}</p>
			<div class="actions">
				<a class="btn primary big" href={localize('/download/')}>{t('site.home.download')}<small>Windows, Linux, macOS</small></a>
			</div>
			<p class="faint">{t('site.home.also')}</p>
		</div>

		{#if data.release}
			<div class="latest">
				<span class="pill ok">{t('site.common.stable')}</span>
				<b>{data.release.version}</b>
				<span class="summary">{data.release.summary}</span>
				<a class="btn sm" href={localize(`/changelog/#${data.release.version}`)}
					>{t('site.common.release_notes')}</a
				>
			</div>
		{/if}
	</section>

	<section class="wsec" aria-labelledby="ways-title">
		<h2 id="ways-title">{t('site.home.ways')}</h2>
		<div class="g4">
			{#each ways as way (way.title)}
				<a class="card" href={localize(way.href)}>
					<div class="im" style:background-image="url(/game/shots/{way.picture}.jpg)"></div>
					<div class="ct"><b>{way.title}</b><p>{way.line}</p></div>
				</a>
			{/each}
		</div>
	</section>

	<section class="wsec alt" aria-labelledby="network-title">
		<div class="head">
			<h2 id="network-title">{t('site.home.network_now')}</h2>
			<a class="btn" href={localize(`${STATUS}/`)}>{t('site.home.detailed_status')}</a>
		</div>
		<div class="stats" aria-live="polite">
			{#each network as stat (stat.label)}
				<div class="stat"><b>{stat.value}</b><small>{stat.label}</small></div>
			{/each}
		</div>
	</section>

	<section class="wsec" aria-labelledby="public-title">
		<h2 id="public-title">{t('site.home.public')}</h2>
		<div class="g3">
			<a class="card" href={DISCORD}
				><div class="ct"><b>Discord</b><p>{t('site.home.discord_line')}</p></div></a
			>
			<a class="card" href={REPO}
				><div class="ct"><b>GitHub</b><p>{t('site.home.github_line')}</p></div></a
			>
			<a class="card" href={localize('/codebase/')}
				><div class="ct">
					<b>{t('site.home.codebase')}</b>
					<p>
						{#if codebase}
							{t('site.home.codebase_line', {
								lines: big(codebase.totals.lines),
								commits: num(codebase.windows['30d'].commits)
							})}
						{:else}
							{t('site.home.codebase_live')}
						{/if}
					</p>
				</div></a
			>
		</div>
	</section>
</main>

<style>
	/* The first screen: a picture of the game, darkened toward the text */
	.hero {
		position: relative;
		min-height: 520px;
		background: url(/game/shots/terrain.jpg) center / cover;
		isolation: isolate;
	}
	.hero::before {
		content: '';
		position: absolute;
		inset: 0;
		z-index: -1;
		background:
			linear-gradient(90deg, #15110ff0 0, #15110fa8 40%, #15110f00 70%),
			linear-gradient(0deg, #15110f 0, #15110f00 35%);
	}
	.hero-in {
		display: flex;
		flex-direction: column;
		gap: 18px;
		max-width: 560px;
		padding: 96px max(5vw, 16px) 120px;
	}
	h1 {
		margin: 0;
		font-size: clamp(2.4rem, 5vw, 3.25rem);
		line-height: 1.05;
	}
	.tagline {
		margin: 0;
		font-size: 18px;
		color: var(--fg);
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: 12px;
		align-items: center;
	}
	.faint {
		margin: 0;
	}
	/* The latest version, at the foot of the picture, as on Play in the launcher */
	.latest {
		position: absolute;
		left: max(5vw, 16px);
		right: max(5vw, 16px);
		bottom: 22px;
		display: flex;
		align-items: center;
		gap: 14px;
		padding: 12px 16px;
		background: #100d0be0;
		border: 2px solid var(--line);
	}
	.latest b {
		font: 600 18px var(--font-display);
		color: var(--fg-strong);
	}
	.latest .summary {
		flex: 1;
		color: var(--fg-2);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.wsec {
		padding: 40px max(5vw, 16px);
		border-top: 1px solid var(--line-soft);
	}
	.wsec.alt {
		background: var(--side);
	}
	.wsec h2 {
		margin: 0 0 18px;
		font-size: 26px;
	}
	.head {
		display: flex;
		justify-content: space-between;
		align-items: end;
		gap: 16px;
		flex-wrap: wrap;
		margin-bottom: 18px;
	}
	.head h2 {
		margin: 0;
	}
	.stats {
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		gap: 12px;
	}
	@media (max-width: 760px) {
		.stats {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
		.hero-in {
			padding: 56px 16px 24px;
		}
		.latest {
			position: static;
			flex-wrap: wrap;
			margin: 0 16px 22px;
		}
		.latest .summary {
			flex-basis: 100%;
			white-space: normal;
		}
	}
</style>
