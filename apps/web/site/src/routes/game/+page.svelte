<!--
	The game: the four ways to play, the games of the official network, and a way into the wiki,
	which details every block, creature and biome (it is their one home: this page only links).
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import { STATUS, WIKI } from '@rustcraft/ui/links.ts';
	import { fetchStatus, count, type Status } from '@rustcraft/ui/status.ts';
	import { colourOf, guideOf } from '#lib/network.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const description =
		'Survival, creation, the network: it all starts from the same world. Every block, creature and biome is detailed in the wiki.';

	const ways = [
		{
			picture: 'terrain',
			title: 'Survival',
			line: 'Gather, craft, and last the night.',
			href: `${WIKI}/guides/`
		},
		{
			picture: 'village',
			title: 'Creative',
			line: 'Every block, and no danger.',
			href: `${WIKI}/items/`
		},
		{
			picture: 'multiplayer',
			title: 'Official network',
			line: 'The lobby and its games, with an account.',
			href: '#games'
		},
		{
			picture: 'abyss',
			title: 'With your friends',
			line: 'Open your world, or a realm.',
			href: `${WIKI}/server/`
		}
	];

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

	const featured = $derived(status?.season?.featured.id ?? '');
	const creatures = $derived(
		data.creatures.animals.length +
			data.creatures.hostile.length +
			data.creatures.guardians.length +
			data.creatures.villagers.length
	);
</script>

<svelte:head>
	<title>The game – Rustcraft</title>
	<meta name="description" content={description} />
	<meta property="og:title" content="The game – Rustcraft" />
	<meta property="og:description" content={description} />
	<meta property="og:site_name" content="Rustcraft" />
</svelte:head>

<main>
	<header class="intro">
		<h1>The game</h1>
		<p class="lead">{description}</p>
	</header>

	<section class="wsec first" aria-label="Four ways to play">
		<div class="g4">
			{#each ways as way (way.title)}
				<a class="card" href={way.href}>
					<div class="im" style:background-image="url(/game/shots/{way.picture}.jpg)"></div>
					<div class="ct"><b>{way.title}</b><p>{way.line}</p></div>
				</a>
			{/each}
		</div>
	</section>

	<section id="games" class="wsec" aria-labelledby="games-title">
		<div class="head">
			<h2 id="games-title">The games of the official network</h2>
			{#if status}
				<a class="spill" href="{STATUS}/">{count(status.network.games, 'game', 'games')} under way</a>
			{/if}
		</div>
		<div class="games">
			{#each data.games as game, i (game.id)}
				<a class="card game" href={guideOf(game.id) ?? `/game/${game.id}/`}>
					<span class="name">
						<i style:background={colourOf(game.id, i)} aria-hidden="true"></i>
						<b>{game.name}</b>
						{#if featured === game.id}<span class="pill warn">Game of the week</span>{/if}
					</span>
					<span class="sub">{game.summary}</span>
					{#if game.players}<span class="faint">{game.players}</span>{/if}
				</a>
			{/each}
		</div>
	</section>

	<section class="wsec alt detail">
		<div>
			<h2>The world in detail</h2>
			<p>
				{data.biomes.length} biomes and {creatures} creatures, with every item and recipe, in the wiki.
			</p>
		</div>
		<a class="btn" href={WIKI}>Open the wiki</a>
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
	.name .pill {
		margin-left: auto;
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
	@media (max-width: 900px) {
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
