<!--
	The game: the four ways to play, the games of the official network, and a way into the wiki,
	which details every block, creature and biome (it is their one home: this page only links).
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import Seo from '@rustcraft/ui/Seo.svelte';
	import { PLAY, REPO, SITE, STATUS, WIKI } from '@rustcraft/ui/links.ts';
	import { fetchStatus, count, type Status } from '@rustcraft/ui/status.ts';
	import { colourOf, guideOf } from '#lib/network.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const description =
		'Survival, creation, the network: it all starts from the same world. Every block, creature and biome is detailed in the wiki.';
	const listed = (words: string[]) =>
		words.length > 1 ? `${words.slice(0, -1).join(', ')} and ${words[words.length - 1]}` : (words[0] ?? '');

	// The questions people ask of the game, answered from the repository (README.md, docs/play/,
	// LICENSE.txt); shown on the page, as search engines ask of a FAQ they read
	const faq = $derived([
		{
			q: 'Is rustcraft free?',
			a: 'Yes. The game, its updates and the official server cost nothing, and nothing in it is sold for money.'
		},
		{
			q: 'Can I play with my friends?',
			a: 'Yes: open your solo world to them, play in a realm, join a server or run your own with one Docker command, or meet on the official server.'
		},
		{
			q: 'Which systems does it run on?',
			a: `${listed(data.platforms)}, and in a web browser with WebGPU at play.rustcraft.dev, which plays on servers only.`
		},
		{
			q: 'What is the official server?',
			a: `The network of rustcraft: the lobby, Le Brasier, and ${data.games.length} mini-games reached by its portals. It asks for a rustcraft account, free and made in the game; playing alone needs none.`
		},
		{
			q: 'Does it have mods?',
			a: 'Yes. Mods are written in Rust and compiled to WebAssembly, and the server loads them while it runs. Blocks, items, recipes and creatures are data files, changed without compiling.'
		},
		{
			q: 'Is it open source?',
			a: 'Yes. The code and the original assets are under the MIT licence, the textures drawn from Pixel Perfection under CC BY-SA 4.0. The source is on GitHub.'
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
				{ '@type': 'ListItem', position: 2, name: 'The game', item: `${SITE}/game/` }
			]
		}
	]);

	const ways = [
		{
			picture: 'terrain',
			title: 'Survival',
			line: 'Gather, craft, and last the night.',
			href: `${WIKI}/guides/first-day`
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

	const creatures = $derived(
		data.creatures.animals.length +
			data.creatures.hostile.length +
			data.creatures.guardians.length +
			data.creatures.villagers.length
	);
</script>

<Seo
	title="rustcraft: survival, the Abyss, space and {data.games.length} mini-games"
	description="rustcraft, a free voxel sandbox: survival and creative in generated worlds, the Abyss, space, and {data.games.length} mini-games on the official server, alone or with friends. Every block, creature and biome is in the wiki."
	image="/game/shots/multiplayer.jpg"
	imageWidth={1920}
	imageHeight={1080}
	imageAlt="Players on the official server of rustcraft"
	jsonLd={structured}
/>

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

	<section class="wsec faq" aria-labelledby="faq-title">
		<h2 id="faq-title">Questions</h2>
		<dl>
			{#each faq as { q, a } (q)}
				<div>
					<dt>{q}</dt>
					<dd>{a}</dd>
				</div>
			{/each}
		</dl>
		<p class="faint">
			More in <a href="{WIKI}/">the wiki</a>, the
			<a href="/download/">downloads</a>, <a href="{PLAY}/">the browser version</a> and
			<a href={REPO}>the repository</a>.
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
