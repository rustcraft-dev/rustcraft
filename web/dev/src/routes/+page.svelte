<!-- The home page: where each kind of work is documented. -->
<script lang="ts">
	import { REPO } from '$ui/links.ts';
	import Head from '#lib/components/Head.svelte';
	import { CODE, SECTIONS } from '#lib/sections.ts';

	const ROWS = [
		...SECTIONS.map((s) => ({ title: s.title, text: s.text, href: `/${s.key}/` })),
		{ title: CODE.title, text: CODE.text, href: '/code/' }
	];
</script>

<Head
	description="The documentation of Rustcraft for people who write mods, run servers or work on the code."
	path="/"
/>

<section class="band">
	<div class="wrap">
		<h1>Rustcraft Dev</h1>
		<p class="lead">
			The documentation for writing mods, running a server and working on the code. The same pages
			are in the <a href={REPO}>repository</a>.
		</p>
		<ul class="rows">
			{#each ROWS as row (row.href)}
				<li>
					<a href={row.href}>{row.title}</a>
					<span>{row.text}</span>
				</li>
			{/each}
		</ul>
	</div>
</section>

<style>
	h1 {
		margin: 0 0 12px;
		font-size: clamp(2.2rem, 5vw, 3.4rem);
	}
	.rows {
		list-style: none;
		margin: 32px 0 0;
		padding: 0;
		border-top: 1px solid var(--line);
	}
	.rows li {
		display: grid;
		grid-template-columns: 220px minmax(0, 1fr);
		gap: 16px;
		align-items: baseline;
		padding: 14px 0;
		border-bottom: 1px solid var(--line);
	}
	.rows a {
		font: 700 1.25rem/1.2 var(--display);
		text-decoration: none;
	}
	.rows span {
		color: var(--muted);
	}
	@media (max-width: 640px) {
		.rows li {
			grid-template-columns: minmax(0, 1fr);
			gap: 4px;
		}
	}
</style>
