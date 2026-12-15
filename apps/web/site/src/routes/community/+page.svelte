<!--
	Where the players and the contributors meet: the Discord, the issues, and the guides of the
	wiki for mods and servers (their one home: this page only links), then the press kit.
-->
<script lang="ts">
	import mark from '@rustcraft/ui/assets/mark.svg';
	import title from '@rustcraft/ui/assets/title.png';
	import { DISCORD, ISSUES, WIKI } from '@rustcraft/ui/links.ts';

	const description =
		'Rustcraft is made in the open: talk with the players and the developers on Discord, report a problem on GitHub, and find the guides for mods and servers in the wiki.';
</script>

<svelte:head>
	<title>Community – Rustcraft</title>
	<meta name="description" content={description} />
	<meta property="og:title" content="Community – Rustcraft" />
	<meta property="og:description" content={description} />
	<meta property="og:site_name" content="Rustcraft" />
</svelte:head>

<main>
	<header class="intro">
		<h1>Community</h1>
	</header>

	<section class="wsec first" aria-label="Where to find us">
		<div class="g3">
			<div class="card">
				<div class="ct">
					<b>Discord</b>
					<p>#announcements, #play, #dev, #bugs. The developers answer there.</p>
					<a class="btn sm" href={DISCORD}>Join ↗</a>
				</div>
			</div>
			<div class="card">
				<div class="ct">
					<b>Report a problem</b>
					<p>An issue on GitHub, with the game's log and your version.</p>
					<a class="btn sm" href="{ISSUES}/new/choose">Open an issue ↗</a>
				</div>
			</div>
			<div class="card">
				<div class="ct">
					<b>Make a mod, host a server</b>
					<p>The guides are in the wiki, under Mods and Servers.</p>
					<a class="btn sm" href="{WIKI}/mods/">Read in the wiki</a>
				</div>
			</div>
		</div>
	</section>

	<section class="wsec" id="press" aria-labelledby="press-title">
		<h2 id="press-title">Press kit</h2>
		<div class="g4">
			<a class="card" href="/media/#brand">
				<div class="im brand">
					<img class="mk" src={mark} alt="" width="36" height="36" />
					<img class="pixel" src={title} alt="" width="152" height="25" />
				</div>
				<div class="ct"><b>Title and icon</b><p>The title as a PNG, the brazier as an SVG</p></div>
			</a>
			<a class="card" href="/media/#screenshots">
				<div class="im" style:background-image="url(/game/shots/abyss.jpg)"></div>
				<div class="ct"><b>Screenshots</b><p>Pictures of the game, at full size</p></div>
			</a>
			<a class="card" href="/media/#colours">
				<div class="im swatches" aria-hidden="true">
					<i style:background="var(--bg)"></i><i style:background="var(--surface-2)"></i><i
						style:background="var(--accent)"
					></i><i style:background="var(--focus)"></i>
				</div>
				<div class="ct"><b>Colours</b><p>Braise, with the values</p></div>
			</a>
			<a class="card" href="/media/#fonts">
				<div class="im type" aria-hidden="true">Aa</div>
				<div class="ct"><b>Fonts</b><p>RustCraft Regular</p></div>
			</a>
		</div>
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
	.wsec {
		padding: 40px max(5vw, 16px);
		border-top: 1px solid var(--line-soft);
	}
	.wsec.first {
		border-top: 0;
		padding-top: 24px;
	}
	h2 {
		margin: 0 0 18px;
		font-size: 26px;
	}
	.card .btn {
		margin-top: 12px;
	}
	.im.brand {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 10px;
		background: var(--bg);
	}
	.im.swatches {
		display: flex;
	}
	.im.swatches i {
		flex: 1;
	}
	.im.type {
		display: grid;
		place-items: center;
		background: var(--side);
		font: 600 34px var(--font-display);
		color: var(--fg-strong);
	}
</style>
