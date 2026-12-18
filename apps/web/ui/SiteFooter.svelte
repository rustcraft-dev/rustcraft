<!--
	The footer of every site of rustcraft.dev: the mark and the title, then the map of the sites,
	and the languages of the site when it has more than English (i18n/), each a link to the same
	page in it. `origin` is '' on the site (rustcraft.dev) and SITE on every other one, as in the
	header.
-->
<script lang="ts">
	import mark from './assets/mark.svg';
	import title from './assets/title.png';
	import { page } from '$app/state';
	import { FOOTER, linkHref, sitePath } from './links.ts';
	import { LANGS, around } from './i18n/index.ts';
	import { lang, localize, siteLangs, t } from './i18n/page.ts';

	let { origin = '' }: { origin?: string } = $props();

	const langs = $derived(LANGS.filter((l) => siteLangs().includes(l.code)));
	const credits = $derived(around(t('ui.footer.credits'), 'pack'));
	// the languages a person translated; the others say where to correct them
	const HUMAN: string[] = ['en', 'fr', 'pt'];
</script>

<footer class="site-footer">
	<div class="inner">
		<div class="about">
			<a class="brand" href={localize(sitePath(origin, '/'))} aria-label={t('ui.header.home')}>
				<img src={mark} alt="" width="28" height="28" />
				<img class="pixel" src={title} alt="rustcraft" width="152" height="25" />
			</a>
			<p>{t('ui.footer.about')}</p>
			<p class="credits">
				{credits[0]}<a href="https://github.com/NovaWostra/Pixel-Perfection-Chorus-Eddit"
					>Pixel Perfection</a
				>{credits[1]}
			</p>
		</div>
		{#each FOOTER as column (column.title)}
			<div class="col">
				<h2>{t(column.title)}</h2>
				{#each column.links as link (link.title)}
					<a href={localize(linkHref(origin, link))}>{t(link.title)}</a>
				{/each}
			</div>
		{/each}
	</div>
	{#if langs.length > 1}
		<nav class="langs" aria-label={t('ui.footer.languages')}>
			{#each langs as other (other.code)}
				<a
					href={localize(page.url.pathname, other.code)}
					hreflang={other.tag}
					lang={other.tag}
					aria-current={other.code === lang() ? 'true' : undefined}>{other.name}</a
				>
			{/each}
		</nav>
		{#if !HUMAN.includes(lang())}
			<p class="machine">{t('ui.footer.machine')}</p>
		{/if}
	{/if}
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
	.langs {
		display: flex;
		flex-wrap: wrap;
		gap: 4px 16px;
		padding: 0 max(5vw, 16px) 24px;
	}
	.machine {
		margin: -16px 0 0;
		padding: 0 max(5vw, 16px) 24px;
		color: var(--faint);
	}
	.langs a {
		color: var(--faint);
		text-decoration: none;
	}
	.langs a:hover,
	.langs a[aria-current] {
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
