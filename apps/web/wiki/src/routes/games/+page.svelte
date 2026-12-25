<!-- The games of the official server, from their manifests (games/*/pack.toml). -->
<script lang="ts">
	import { DEFAULT_LANG } from '@rustcraft/ui/i18n/index.ts';
	import { lang, t } from '@rustcraft/ui/i18n/page.ts';
	import { href } from '#lib/paths.ts';
	import Words from '#lib/components/Words.svelte';
	import Page from '#lib/components/Page.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const lobby = $derived(data.games.find((g) => g.lobby));
	const games = $derived(data.games.filter((g) => !g.lobby));
</script>

<Page
	title={t('wiki.games.title')}
	description={t('wiki.games.description', { n: games.length })}
	kicker={t('wiki.games.kicker')}
>
	<p class="lede">
		<Words text={t('wiki.games.lede', { n: games.length })}
			>{#snippet lobby_()}{#if lobby}<a href={href(lobby.href)}>{lobby.name}</a>{/if}{/snippet}{#snippet multiplayer()}<b
					>{t('wiki.games.multiplayer')}</b
				>{/snippet}{#snippet servers()}<i>{t('wiki.games.servers')}</i>{/snippet}{#snippet guide()}<a
					href={href('/guides/multiplayer')}>{t('wiki.games.multiplayer_guide')}</a
				>{/snippet}{#snippet play()}<code>/play &lt;{t('wiki.games.game_arg')}&gt;</code>{/snippet}</Words
		>
	</p>

	<div class="wide">
		<table>
			<thead
				><tr
					><th>{t('wiki.games.game')}</th><th
						>{t(lang() === DEFAULT_LANG ? 'wiki.creature.in_french' : 'wiki.creature.in_english')}</th
					><th>{t('wiki.games.what')}</th><th class="n">{t('wiki.games.players_head')}</th></tr
				></thead
			>
			<tbody>
				{#each data.games as g (g.id)}
					<tr>
						<td><a href={href(g.href)}>{g.name}</a></td>
						<td>{g.other}</td>
						<td>{g.summary}</td>
						<td class="n">{g.players ?? (g.lobby ? t('wiki.games.everyone') : '')}</td>
					</tr>
				{/each}
			</tbody>
		</table>
	</div>
	<p class="src">
		<Words text={t('wiki.games.source')}
			>{#snippet pack()}<code>pack.toml</code>{/snippet}{#snippet network()}<code>apps/hub/network.example.toml</code>{/snippet}</Words
		>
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
