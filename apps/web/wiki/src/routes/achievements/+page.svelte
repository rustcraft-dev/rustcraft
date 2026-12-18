<script lang="ts">
	import Page from '#lib/components/Page.svelte';
	import Slot from '#lib/components/Slot.svelte';
	import { t } from '@rustcraft/ui/i18n/page.ts';
	import { tx } from '#lib/i18n.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	// How to earn some of them, past their goal (`wiki.achievements.how.<Id>`)
	const how = (id: string) => tx(`wiki.achievements.how.${id}`, undefined, '');
</script>

<Page
	title={t('wiki.achievements.title')}
	description={t('wiki.achievements.description', { n: data.list.length })}
	kicker={t('wiki.achievements.kicker', { n: data.list.length })}
>
	<ol class="list">
		{#each data.list as a (a.id)}
			<li>
				<Slot id={a.icon} />
				<div>
					<strong>{a.name}</strong>
					<span>{a.aim}.</span>
					{#if how(a.id)}<small>{how(a.id)}</small>{/if}
				</div>
			</li>
		{/each}
	</ol>
</Page>

<style>
	.list {
		list-style: none;
		padding: 0;
		margin: 0;
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(360px, 1fr));
		gap: 10px;
	}
	.list li {
		display: flex;
		gap: 14px;
		align-items: flex-start;
		padding: 10px 12px;
		background: var(--panel);
		border: 2px solid var(--line);
	}
	.list div {
		display: flex;
		flex-direction: column;
	}
	strong {
		font-family: var(--display);
		font-weight: 500;
		color: var(--rust);
		font-size: 1.1rem;
	}
	small {
		color: var(--muted);
		margin-top: 2px;
	}
</style>
