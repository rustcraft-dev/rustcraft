<!--
	The footer of every site of rustcraft.dev: the mark and the title, then the map of the sites.
	`origin` is '' on the site (rustcraft.dev) and SITE on every other one, as in the header.
-->
<script lang="ts">
	import mark from './assets/mark.svg';
	import title from './assets/title.png';
	import { FOOTER, linkHref, sitePath } from './links.ts';

	let { origin = '' }: { origin?: string } = $props();
</script>

<footer class="site-footer">
	<div class="inner">
		<div class="about">
			<a class="brand" href={sitePath(origin, '/')} aria-label="Rustcraft, home">
				<img src={mark} alt="" width="28" height="28" />
				<img class="pixel" src={title} alt="Rustcraft" width="152" height="25" />
			</a>
			<p>A free game, under the MIT licence. The pictures come from the game.</p>
			<p class="credits">
				Textures from the <a href="https://github.com/NovaWostra/Pixel-Perfection-Chorus-Eddit"
					>Pixel Perfection</a
				> pack by XSSheep and Nova_Wostra. Not affiliated with Mojang or Microsoft.
			</p>
		</div>
		{#each FOOTER as column (column.title)}
			<div class="col">
				<h2>{column.title}</h2>
				{#each column.links as link (link.title)}
					<a href={linkHref(origin, link)}>{link.title}</a>
				{/each}
			</div>
		{/each}
	</div>
</footer>

<style>
	.site-footer {
		background: var(--side);
		border-top: 1px solid var(--line-soft);
		font-size: 13px;
	}
	.inner {
		display: grid;
		grid-template-columns: minmax(0, 1.4fr) repeat(4, minmax(0, 1fr));
		gap: 24px;
		padding: 28px max(5vw, 16px);
	}
	.brand {
		display: inline-flex;
		align-items: center;
		gap: 10px;
	}
	.about p {
		margin: 10px 0 0;
		color: var(--faint);
		max-width: 40ch;
	}
	.credits a {
		color: var(--muted);
	}
	h2 {
		margin: 0 0 8px;
		font: 14px var(--font-display);
		color: var(--fg-strong);
	}
	.col a {
		display: block;
		color: var(--fg-2);
		text-decoration: none;
		line-height: 1.9;
	}
	.col a:hover {
		color: var(--fg-strong);
	}
	@media (max-width: 900px) {
		.inner {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
		.about {
			grid-column: 1 / -1;
		}
	}
</style>
