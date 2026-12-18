<script lang="ts">
	import { href } from '#lib/paths.ts';
	import { t } from '@rustcraft/ui/i18n/page.ts';
	import Words from '#lib/components/Words.svelte';
	import { tx } from '#lib/i18n.ts';
	import Page from '#lib/components/Page.svelte';
	import Slot from '#lib/components/Slot.svelte';
	import { ref } from '#lib/refs.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	// Each group's title and its line (`wiki.creatures.group.<group>`, `wiki.creatures.intro.<group>`)
	const title = (g: string) => tx(`wiki.creatures.group.${g}`, undefined, g);
	const intro = (g: string) => tx(`wiki.creatures.intro.${g}`, undefined, '');
</script>

<Page title={t('wiki.creatures.title')} description={t('wiki.creatures.description')} kicker={t('wiki.creatures.kicker')}>
	{#each data.groups as g (g)}
		<h2>{title(g)}</h2>
		<p>{intro(g)}</p>
		<div class="wide">
			<table>
				<thead>
					<tr>
						<th>{t('wiki.item.creature')}</th>
						<th class="n">{t('wiki.creature.health')}</th>
						{#if g === 'Hostile' || g === 'Boss'}<th class="n">{t('wiki.item.damage')}</th><th class="n">{t('wiki.creatures.xp')}</th>{/if}
						<th>{t('wiki.creatures.about')}</th>
					</tr>
				</thead>
				<tbody>
					{#each data.list.filter((m) => m.group === g) as m (m.id)}
						<tr>
							<td>
								<a class="who" href={href(ref(`mob:${m.id}`)?.href ?? '#')}>
									<Slot id="mob:{m.id}" link={false} />
									<span>{ref(`mob:${m.id}`)?.name}</span>
								</a>
							</td>
							<td class="n">{m.health}</td>
							{#if g === 'Hostile' || g === 'Boss'}<td class="n">{m.damage ?? '–'}</td><td class="n">{m.xp}</td>{/if}
							<td>{m.summary}</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	{/each}
	<p>
		<Words text={t('wiki.creatures.depths')}
			>{#snippet depths()}<a href={href('/guides/depths')}>{t('wiki.item.the_depths')}</a>{/snippet}</Words
		>
	</p>
</Page>

<style>
	.who {
		display: flex;
		align-items: center;
		gap: 10px;
		color: var(--fg);
		text-decoration: none;
		white-space: nowrap;
	}
	.who:hover {
		color: var(--rust);
	}
	td {
		padding-block: 4px;
	}
	.who :global(.slot) {
		width: 60px;
		height: 60px;
	}
	.who :global(.icon) {
		width: 52px;
		height: 52px;
	}
</style>
