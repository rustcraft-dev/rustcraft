<!-- The games of the official server, from their manifests (games/*/pack.toml). -->
<script lang="ts">
	import { inWiki } from '#lib/paths.ts';
	import Page from '#lib/components/Page.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const lobby = $derived(data.games.find((g) => g.lobby));
	const games = $derived(data.games.filter((g) => !g.lobby));
</script>

<Page
	title="Mini-games"
	description="The {games.length} mini-games of rustcraft's official server, and The Lobby they are played from."
	kicker="The official server"
	path="/games"
>
	<p class="lede">
		The official server is a network of {games.length} mini-games, played from
		{#if lobby}<a href={inWiki(lobby.href)}>{lobby.name.en}</a>{/if}. Join it from
		<b>Multiplayer</b>, at the top of the <i>Servers</i> tab, logged in to a rustcraft account: see
		<a href={inWiki('/guides/multiplayer')}>Multiplayer</a>. Walk into the portal of a game, or type
		<code>/play &lt;game&gt;</code>.
	</p>

	<div class="wide">
		<table>
			<thead><tr><th>Game</th><th>In French</th><th>What you do</th><th class="n">Players</th></tr></thead>
			<tbody>
				{#each data.games as g (g.id)}
					<tr>
						<td><a href={inWiki(g.href)}>{g.name.en}</a></td>
						<td>{g.name.fr}</td>
						<td>{g.summary}</td>
						<td class="n">{g.players ?? (g.lobby ? 'everyone' : '')}</td>
					</tr>
				{/each}
			</tbody>
		</table>
	</div>
	<p class="src">
		The names and the lines come from each game's <code>pack.toml</code>, the players from the hub's
		catalogue (<code>hub/network.example.toml</code>), which the admins of the official server may
		change.
	</p>
</Page>

<style>
	.lede {
		max-width: 70ch;
	}
	.src {
		color: var(--muted);
		font-size: 0.9rem;
	}
</style>
