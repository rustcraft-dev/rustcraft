<script lang="ts">
	import { inWiki } from '#lib/paths.ts';
	import Seo from '@rustcraft/ui/Seo.svelte';
	import { PLAY, SITE, WIKI } from '@rustcraft/ui/links.ts';
	import Slot from '#lib/components/Slot.svelte';
	import Search from '#lib/components/Search.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const count = (what: string) => data.counts.find((c) => c.what === what)?.n ?? 0;
	const description = $derived(
		`The players’ wiki of rustcraft: ${count('items')} items, ${count('recipes')} recipes, ${count('creatures')} creatures and ${count('biomes')} biomes read from the game itself, guides from the first night to orbit, and the ${count('mini-games')} mini-games of the official server.`
	);
	const games = $derived(data.games.filter((g) => !g.lobby));
	const lobby = $derived(data.games.find((g) => g.lobby));
	// Where each platform is played from, and its page
	const PLATFORMS = [
		{ tag: 'Windows', line: 'The launcher, with its installer', href: '/guides/install#the-launcher' },
		{ tag: 'Linux', line: 'The launcher as an AppImage', href: '/guides/install#the-launcher' },
		{ tag: 'macOS', line: 'The launcher, Apple silicon, macOS 11 or later', href: '/guides/install#the-launcher' },
		{ tag: 'iPhone', line: 'The app from your own Apple ID, or Safari', href: '/guides/iphone' },
		{ tag: 'Android', line: 'An APK, Android 10 or later', href: '/guides/install#android' },
		{ tag: 'Browser', line: 'play.rustcraft.dev: the official server and servers, no solo', href: '/guides/iphone#in-safari' }
	];
</script>

<Seo
	title="rustcraft wiki: items, recipes, creatures, biomes and guides"
	{description}
	siteName="rustcraft wiki"
	image={inWiki('/og/wiki.png')}
	imageAlt="The rustcraft wiki"
	jsonLd={[
		{
			'@type': 'WebSite',
			'@id': `${WIKI}/#website`,
			name: 'rustcraft wiki',
			url: `${WIKI}/`,
			description,
			inLanguage: 'en',
			isPartOf: { '@type': 'WebSite', name: 'rustcraft', url: `${SITE}/` },
			about: { '@type': 'VideoGame', name: 'rustcraft', url: `${SITE}/` }
		}
	]}
/>

<section class="hero">
	<img src={inWiki('/images/world.webp')} alt="An autumn forest, a lake and a snowy mountain in rustcraft" width="1600" height="621" />
	<div class="text">
		<p class="pill"><i></i>Read from the game · latest release v{data.version}</p>
		<h1>The rustcraft wiki</h1>
		<p class="lede">
			Every block, recipe, creature and biome, read straight from the game. Guides from your first night
			to your first orbit, and every mini-game of the official server.
		</p>
		<div class="search">
			<Search
				id="search-home"
				big
				placeholder="Search {count('items')} items, {count('creatures')} creatures, {count('guides')} guides…  /"
			/>
		</div>
	</div>
</section>

<ul class="facts">
	{#each data.counts as c (c.what)}
		<li><a href={inWiki(c.href)}><b>{c.n}</b><span>{c.what}</span></a></li>
	{/each}
</ul>

<section>
	<h2>Where do you want to go?</h2>
	<ul class="paths">
		{#each data.paths as p (p.title)}
			<li class="path">
				<Slot id={p.icon} link={false} />
				<h3>{p.title}</h3>
				<p>{p.blurb}</p>
				<ul>
					{#each p.links as l (l.href)}<li><a href={inWiki(l.href)}>{l.title}</a></li>{/each}
				</ul>
			</li>
		{/each}
	</ul>
</section>

<section class="cols">
	<div class="panel">
		<h2>New in v{data.version}</h2>
		<p class="cap">The first line of each part of the <a href="{SITE}/changelog/">release notes</a>.</p>
		<ul class="rows">
			{#each data.news as n (n.part)}
				<li><span class="tag">{n.part}</span><span>{n.line}</span></li>
			{/each}
		</ul>
	</div>
	<div class="panel">
		<h2>The {games.length} mini-games</h2>
		<p class="cap">
			One page each, played from {#if lobby}<a href={inWiki(lobby.href)}>{lobby.name}</a>{/if}:
			<a href={inWiki('/games')}>all of them</a>.
		</p>
		<ul class="rows">
			{#each games as g (g.href)}
				<li><a href={inWiki(g.href)}>{g.name}</a>{#if g.fr !== g.name}<span class="fr">{g.fr}</span>{/if}</li>
			{/each}
		</ul>
	</div>
	<div class="panel">
		<h2>Play on any screen</h2>
		<p class="cap">The same account everywhere: <a href={inWiki('/guides/accounts')}>accounts</a>.</p>
		<ul class="rows">
			{#each PLATFORMS as p (p.tag)}
				<li><span class="tag">{p.tag}</span><a href={p.href.startsWith('/') ? inWiki(p.href) : p.href}>{p.line}</a></li>
			{/each}
		</ul>
		<p class="cap"><a href={PLAY}>play.rustcraft.dev</a> opens the game in a browser with WebGPU.</p>
	</div>
</section>

<style>
	.hero {
		position: relative;
		display: grid;
		align-items: end;
		min-height: 360px;
		margin: 0;
		border: 2px solid var(--line);
	}
	.hero img {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		object-fit: cover;
		image-rendering: pixelated;
	}
	.hero::after {
		content: '';
		position: absolute;
		inset: 0;
		background: linear-gradient(90deg, #15110ff7 0%, #15110fe0 42%, #15110f40 100%);
	}
	.text {
		position: relative;
		z-index: 2;
		padding: 48px 28px 28px;
		max-width: 40rem;
	}
	.pill {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		margin: 0 0 14px;
		padding: 3px 10px;
		font-size: 12px;
		color: var(--fg-2);
		background: var(--side);
		border: 2px solid var(--line);
	}
	.pill i {
		width: 8px;
		height: 8px;
		background: var(--good);
	}
	h1 {
		margin: 0 0 10px;
		font-size: clamp(2rem, 5vw, 2.8rem);
		line-height: 1.05;
	}
	.lede {
		margin: 0 0 18px;
		font-size: 16px;
		color: var(--fg);
	}
	.search {
		max-width: 34rem;
	}

	.facts {
		list-style: none;
		margin: 0 0 32px;
		padding: 0;
		display: grid;
		grid-template-columns: repeat(8, minmax(0, 1fr));
		border: 2px solid var(--line);
		border-top: 0;
		background: var(--surface);
	}
	.facts li + li {
		border-left: 1px solid var(--line-soft);
	}
	.facts a {
		display: flex;
		flex-direction: column;
		padding: 12px 14px;
		color: var(--fg);
		text-decoration: none;
	}
	.facts a:hover b {
		color: var(--rust);
	}
	.facts b {
		font: 600 22px var(--font-display);
		color: var(--fg-strong);
	}
	.facts span {
		font-size: 12px;
		color: var(--muted);
	}

	h2 {
		font-size: 1.4rem;
		margin: 0 0 14px;
	}
	.paths {
		list-style: none;
		margin: 0 0 36px;
		padding: 0;
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
		gap: 12px;
	}
	.path {
		padding: 14px;
		background: var(--surface);
		border: 2px solid var(--line);
	}
	.path h3 {
		margin: 10px 0 4px;
		font: 600 16px var(--font-display);
		color: var(--fg-strong);
	}
	.path p {
		margin: 0 0 8px;
		font-size: 13px;
		color: var(--muted);
	}
	.path ul {
		list-style: none;
		margin: 0;
		padding: 0;
		font-size: 13.5px;
	}
	.path li::before {
		content: '› ';
		color: var(--accent);
	}

	.cols {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 12px;
	}
	.panel {
		padding: 14px 16px;
		background: var(--surface);
		border: 2px solid var(--line);
	}
	.panel h2 {
		font-size: 1.1rem;
		margin: 0 0 4px;
	}
	.cap {
		margin: 0 0 10px;
		font-size: 12.5px;
		color: var(--muted);
	}
	.rows {
		list-style: none;
		margin: 0 0 8px;
		padding: 0;
		font-size: 13.5px;
	}
	.rows li {
		display: flex;
		gap: 10px;
		align-items: baseline;
		padding: 6px 0;
		border-bottom: 1px solid var(--line-soft);
	}
	.tag {
		flex: none;
		min-width: 64px;
		padding: 1px 6px;
		font-size: 11px;
		color: var(--accent-hi);
		background: var(--side);
		border: 1px solid var(--line);
	}
	.fr {
		color: var(--faint);
		font-size: 12px;
	}

	@media (max-width: 1100px) {
		.facts {
			grid-template-columns: repeat(4, minmax(0, 1fr));
		}
		.facts li:nth-child(5) {
			border-left: 0;
		}
		.facts li:nth-child(n + 5) {
			border-top: 1px solid var(--line-soft);
		}
		.cols {
			grid-template-columns: minmax(0, 1fr);
		}
	}
	@media (max-width: 560px) {
		.text {
			padding: 32px 16px 20px;
		}
		.facts {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
		.facts li:nth-child(odd) {
			border-left: 0;
		}
		.facts li:nth-child(n + 3) {
			border-top: 1px solid var(--line-soft);
		}
	}
</style>
