<!--
	What a page of every site of rustcraft.dev says of itself to search engines and to the
	networks that preview links: its <title> and description, its canonical address, the Open
	Graph and Twitter tags with its picture, and its structured data (JSON-LD). Every page has one,
	through PageHead, the wiki's Page, or by itself; the build checks it (og/check.ts). A site with
	more languages than English (i18n/) gives the page's address in each of them (`hreflang`), the
	English one as `x-default`, and the canonical address of the page's own language.
-->
<script lang="ts">
	import { page } from '$app/state';
	import { SITE } from './links.ts';
	import { DEFAULT_LANG, LANGS, tagOf } from './i18n/index.ts';
	import { lang, localize, siteLangs } from './i18n/page.ts';

	let {
		title,
		description,
		path,
		image,
		imageAlt,
		imageWidth = 1200,
		imageHeight = 630,
		type = 'website',
		siteName = 'rustcraft',
		jsonLd = []
	}: {
		/** The whole <title>, the site's name in it. */
		title: string;
		description: string;
		/** The page's address from the root of rustcraft.dev; the address it is built at by default. */
		path?: string;
		/** The picture of its preview, from the root of rustcraft.dev or whole. */
		image?: string;
		imageAlt?: string;
		imageWidth?: number;
		imageHeight?: number;
		type?: 'website' | 'article';
		siteName?: string;
		/** Its structured data: schema.org objects, each with its @type. */
		jsonLd?: object[];
	} = $props();

	const absolute = (url: string) => (/^https?:\/\//.test(url) ? url : `${SITE}${url}`);
	const own = $derived(path && !/^https?:\/\//.test(path) ? path : page.url.pathname);
	const canonical = $derived(
		path && /^https?:\/\//.test(path) ? path : absolute(localize(own))
	);
	// The page in every language of its site, when it has more than one
	const alternates = $derived(
		siteLangs().length > 1 && !(path && /^https?:\/\//.test(path))
			? LANGS.filter((l) => siteLangs().includes(l.code)).map((l) => ({
					tag: l.tag,
					href: absolute(localize(own, l.code))
				}))
			: []
	);
	const picture = $derived(image ? absolute(image) : null);
	// The data as a <script>, its `<` escaped so that no text in it can close the tag
	const scripts = $derived(
		jsonLd.map(
			(data) =>
				`<script type="application/ld+json">${JSON.stringify({ '@context': 'https://schema.org', ...data }).replace(/</g, '\\u003c')}</` +
				'script>'
		)
	);
</script>

<svelte:head>
	<title>{title}</title>
	<meta name="description" content={description} />
	<link rel="canonical" href={canonical} />
	{#each alternates as alternate (alternate.tag)}
		<link rel="alternate" hreflang={alternate.tag} href={alternate.href} />
	{/each}
	{#if alternates.length}
		<link rel="alternate" hreflang="x-default" href={absolute(localize(own, DEFAULT_LANG))} />
		<meta property="og:locale" content={tagOf(lang()).replace('-', '_')} />
	{/if}
	<meta property="og:type" content={type} />
	<meta property="og:site_name" content={siteName} />
	<meta property="og:title" content={title} />
	<meta property="og:description" content={description} />
	<meta property="og:url" content={canonical} />
	{#if picture}
		<meta property="og:image" content={picture} />
		<meta property="og:image:width" content={String(imageWidth)} />
		<meta property="og:image:height" content={String(imageHeight)} />
		{#if imageAlt}<meta property="og:image:alt" content={imageAlt} />{/if}
		<meta name="twitter:card" content="summary_large_image" />
		<meta name="twitter:image" content={picture} />
		{#if imageAlt}<meta name="twitter:image:alt" content={imageAlt} />{/if}
	{:else}
		<meta name="twitter:card" content="summary" />
	{/if}
	<meta name="twitter:title" content={title} />
	<meta name="twitter:description" content={description} />
	<!-- eslint-disable-next-line svelte/no-at-html-tags: our own data, its < escaped -->
	{#each scripts as script, i (i)}{@html script}{/each}
</svelte:head>
