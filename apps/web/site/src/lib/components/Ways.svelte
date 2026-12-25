<!--
	The four ways to play, as cards: on the home page and on the game's, each with its own links.
-->
<script lang="ts">
	import { WIKI } from '@rustcraft/ui/links.ts';
	import { localize, t } from '@rustcraft/ui/i18n/page.ts';

	let { survival, creative, network }: { survival: string; creative: string; network: string } = $props();

	const ways = $derived([
		{ picture: 'terrain', title: t('site.home.survival'), line: t('site.home.survival_line'), href: survival },
		{ picture: 'village', title: t('site.home.creative'), line: t('site.home.creative_line'), href: creative },
		{ picture: 'multiplayer', title: t('site.home.network'), line: t('site.home.network_line'), href: network },
		{ picture: 'abyss', title: t('site.home.friends'), line: t('site.home.friends_line'), href: `${WIKI}/server/` }
	]);
</script>

<div class="g4">
	{#each ways as way (way.title)}
		<a class="card" href={localize(way.href)}>
			<div class="im" style:background-image="url(/game/shots/{way.picture}.jpg)"></div>
			<div class="ct"><b>{way.title}</b><p>{way.line}</p></div>
		</a>
	{/each}
</div>
