<script lang="ts">
	import { onMount } from 'svelte';
	import PageHead from '@rustcraft/ui/PageHead.svelte';
	import { PLAY, REPO, SITE, WIKI } from '@rustcraft/ui/links.ts';
	import T from '@rustcraft/ui/i18n/T.svelte';
	import { listed, localize, t } from '@rustcraft/ui/i18n/page.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	type Os = 'windows' | 'linux' | 'android' | 'mac' | 'ios' | 'other';
	type Way = 'windows' | 'linux' | 'mac' | 'android' | 'ios' | 'browser';

	// Read in the browser: the page is prerendered, so it starts with every way in its order.
	let os = $state<Os>('other');

	onMount(() => {
		const nav = navigator as Navigator & { userAgentData?: { platform?: string } };
		const ua = `${nav.userAgentData?.platform ?? ''} ${navigator.userAgent}`.toLowerCase();
		if (/android/.test(ua)) os = 'android';
		else if (/iphone|ipad|ipod/.test(ua)) os = 'ios';
		else if (/windows|win32|win64/.test(ua)) os = 'windows';
		else if (/mac ?os|macintosh/.test(ua)) os = navigator.maxTouchPoints > 1 ? 'ios' : 'mac';
		else if (/linux|x11|cros/.test(ua)) os = 'linux';
	});

	const OS_NAME: Record<Os, string> = $derived({
		windows: 'Windows',
		linux: 'Linux',
		android: 'Android',
		mac: 'macOS',
		ios: t('site.download.ios_name'),
		other: ''
	});
	// What each system is offered first
	const FIRST: Record<Os, Way> = {
		windows: 'windows',
		linux: 'linux',
		android: 'android',
		mac: 'mac',
		ios: 'browser',
		other: 'windows'
	};
	// What comes right after it: on an iPhone, the app after the browser
	const SECOND: Partial<Record<Os, Way>> = { ios: 'ios' };
	const ORDER: Way[] = ['windows', 'linux', 'mac', 'browser', 'android', 'ios'];
	const ways = $derived.by(() => {
		const head = [FIRST[os], SECOND[os]].filter((w): w is Way => !!w);
		return [...head, ...ORDER.filter((w) => !head.includes(w))];
	});
</script>

<PageHead
	kicker={t('site.download.kicker')}
	title={t('site.download.title')}
	description={t('site.download.description')}
	image="/game/shots/village.jpg"
	seo={{
		title: t('site.download.seo_title', { platforms: listed(data.platforms) }),
		image: '/game/shots/village.jpg',
		imageWidth: 1920,
		imageHeight: 1080,
		imageAlt: t('site.download.image_alt'),
		jsonLd: [
			{
				'@type': 'BreadcrumbList',
				itemListElement: [
					{ '@type': 'ListItem', position: 1, name: 'rustcraft', item: `${SITE}/` },
					{ '@type': 'ListItem', position: 2, name: t('site.download.kicker'), item: `${SITE}${localize('/download/')}` }
				]
			}
		]
	}}
>
	{#if data.release}
		<span class="tag gold"
			>{data.release.when
				? t('site.download.latest_when', { version: data.release.version, when: data.release.when })
				: t('site.download.latest', { version: data.release.version })}</span
		>
	{/if}
</PageHead>

<section class="band">
	<div class="wrap">
		{#if OS_NAME[os]}
			<p class="detected">{t('site.download.for', { os: OS_NAME[os] })}</p>
		{/if}
		<ol class="ways">
			{#each ways as way, i (way)}
				<li class="way panel" class:first={i === 0}>
					{#if way === 'windows'}
						<div class="text">
							<h2>Windows</h2>
							<p><T k="site.download.windows" /></p>
							<p class="small"><T k="site.download.windows_small" /></p>
						</div>
						<div class="act">
							{#if data.launcher.windowsSetup}
								<a class="btn big" class:primary={i === 0} href={data.launcher.windowsSetup}
									>{t('site.download.windows_button')}</a
								>
							{:else}<span class="alt">{t('site.download.unavailable')}</span>{/if}
							{#if data.launcher.windows}
								<a class="alt" href={data.launcher.windows}>{t('site.download.windows_alone')}</a>
							{/if}
						</div>
					{:else if way === 'linux'}
						<div class="text">
							<h2>Linux</h2>
							<p><T k="site.download.linux" /></p>
							<p class="small"><T k="site.download.linux_small" /></p>
						</div>
						<div class="act">
							{#if data.launcher.appImage}
								<a class="btn big" class:primary={i === 0} href={data.launcher.appImage}
									>{t('site.download.linux_button')}</a
								>
							{:else}<span class="alt">{t('site.download.unavailable')}</span>{/if}
							{#if data.launcher.linux}
								<a class="alt" href={data.launcher.linux}>{t('site.download.linux_bare')}</a>
							{/if}
						</div>
					{:else if way === 'mac'}
						<div class="text">
							<h2>macOS</h2>
							<p><T k="site.download.mac" /></p>
							<p class="small"><T k="site.download.mac_small" /></p>
						</div>
						<div class="act">
							{#if data.launcher.mac}
								<a class="btn big" class:primary={i === 0} href={data.launcher.mac}
									>{t('site.download.mac_button')}</a
								>
							{:else}<span class="alt">{t('site.download.unavailable')}</span>{/if}
						</div>
					{:else if way === 'browser'}
						<div class="text">
							<h2><T k="site.download.browser" /></h2>
							<p><T k="site.download.browser_text" /></p>
							<p class="small"><T k="site.download.browser_small" /></p>
						</div>
						<div class="act">
							<a class="btn big" class:primary={i === 0} href="{PLAY}/"
								>{t('site.gamepage.play_browser')}</a
							>
						</div>
					{:else if way === 'ios'}
						<div class="text">
							<h2><T k="site.download.ios_name" /></h2>
							<p><T k="site.download.ios" /></p>
							<ol class="steps">
								<li><T k="site.download.ios_1" /></li>
								<li><T k="site.download.ios_2" /></li>
								<li><T k="site.download.ios_3" /></li>
								<li><T k="site.download.ios_4" /></li>
							</ol>
							<p class="small"><T k="site.download.ios_small" /></p>
						</div>
						<div class="act">
							{#if data.ipa}
								<a class="btn big" class:primary={i === 0} href={data.ipa.href}>{t('site.download.ios_button')}</a>
								{#if data.ipa.nightly}<span class="alt">{t('site.download.nightly_build')}</span>{/if}
							{:else}<span class="alt">{t('site.download.unavailable')}</span>{/if}
							<a class="alt" href={localize(`${WIKI}/guides/iphone`)}>{t('site.download.full_guide')}</a>
						</div>
					{:else}
						<div class="text">
							<h2>Android</h2>
							<p><T k="site.download.android" /></p>
							<ol class="steps">
								<li><T k="site.download.android_1" /></li>
								<li><T k="site.download.android_2" /></li>
								<li><T k="site.download.android_3" /></li>
							</ol>
							<p class="small"><T k="site.download.android_small" /></p>
						</div>
						<div class="act">
							{#if data.apk}
								<a class="btn big" class:primary={i === 0} href={data.apk.href}>{t('site.download.android_button')}</a>
								{#if data.apk.nightly}<span class="alt">{t('site.download.nightly_build')}</span>{/if}
							{:else}<span class="alt">{t('site.download.unavailable')}</span>{/if}
							<a class="alt" href="{REPO}/blob/main/apps/android/README.md">{t('site.download.build_yourself')}</a>
						</div>
					{/if}
				</li>
			{/each}
		</ol>
	</div>
</section>

<section class="band alt">
	<div class="wrap other">
		<div>
			<h2 class="h"><T k="site.download.archives" /></h2>
			<p><T k="site.download.archives_text" /></p>
			<a class="btn" href={localize('/changelog/')}>{t('site.download.all_releases')}</a>
		</div>
		<div>
			<h2 class="h"><T k="site.download.nightly" /></h2>
			<p><T k="site.download.nightly_text" /></p>
			<div class="row">
				{#each [['Windows', data.nightly.windows], ['Linux', data.nightly.linux], ['macOS', data.nightly.mac], ['iPhone', data.nightly.ios], ['Android', data.nightly.android]] as [name, href] (name)}
					{#if href}<a class="btn" {href}>{name}</a>{/if}
				{/each}
			</div>
		</div>
		<div>
			<h2 class="h"><T k="site.download.source" /></h2>
			<p><T k="site.download.source_text" /></p>
			<a class="btn" href="{REPO}/blob/main/docs/tutorials/first-build.md">{t('site.download.build')}</a>
		</div>
	</div>
</section>

<section class="band faq">
	<div class="wrap">
		<h2 class="h">{t('site.game.questions')}</h2>
		<details>
			<summary><T k="site.download.q_worlds" /></summary>
			<p><T k="site.download.a_worlds" /></p>
		</details>
		<details>
			<summary><T k="site.download.q_update" /></summary>
			<p><T k="site.download.a_update" /></p>
		</details>
		<details>
			<summary><T k="site.download.q_version" /></summary>
			<p><T k="site.download.a_version" /></p>
		</details>
		<details>
			<summary><T k="site.download.q_nightly" /></summary>
			<p><T k="site.download.a_nightly" /></p>
		</details>
		<details>
			<summary><T k="site.download.q_glibc" /></summary>
			<p><T k="site.download.a_glibc" /></p>
		</details>
		<p class="more"><T k="site.download.more" /></p>
	</div>
</section>

<style>
	.detected {
		margin: 0 0 14px;
		color: var(--teal);
		font: 500 1.1rem/1.3 var(--display);
	}
	.ways {
		display: grid;
		gap: 12px;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.way {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		align-items: center;
		gap: 24px;
	}
	.way.first {
		padding-block: clamp(24px, 3vw, 36px);
		border-color: var(--gold-lo);
		box-shadow: inset 4px 0 0 var(--gold);
		background: linear-gradient(90deg, #ff6a1a14, transparent 50%), var(--panel);
	}
	.way h2 {
		margin: 0 0 8px;
		font-size: 1.6rem;
	}
	.way.first h2 {
		font-size: clamp(2rem, 4vw, 2.6rem);
	}
	.way p {
		margin: 0 0 6px;
		color: var(--fg-2);
		max-width: 70ch;
	}
	.act {
		display: grid;
		justify-items: center;
		gap: 8px;
	}
	.steps {
		margin: 4px 0 8px;
		padding-left: 1.4em;
		color: var(--fg-2);
		max-width: 70ch;
	}
	.steps li {
		margin: 0 0 4px;
	}
	.alt {
		color: var(--muted);
		font-size: 0.9rem;
	}
	.small {
		color: var(--muted) !important;
		font-size: 0.9rem;
	}
	.band :global(code) {
		padding: 1px 5px;
		background: var(--slot);
		font-size: 0.88em;
		overflow-wrap: anywhere;
	}
	.h {
		margin: 0 0 12px;
		font-size: clamp(1.6rem, 3vw, 2.1rem);
	}
	.other {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: clamp(20px, 4vw, 48px);
	}
	.other p {
		color: var(--fg-2);
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}
	.faq .wrap > * {
		max-width: 860px;
	}
	details {
		border-bottom: 1px solid var(--line);
	}
	summary {
		padding: 16px 0;
		cursor: pointer;
		font-weight: 600;
	}
	summary::marker {
		color: var(--gold);
	}
	details p {
		margin: 0 0 18px;
		color: var(--fg-2);
	}
	.more {
		margin-top: 24px;
		color: var(--muted);
	}
	@media (max-width: 760px) {
		.way {
			grid-template-columns: 1fr;
			gap: 14px;
		}
		.act .btn {
			width: 100%;
		}
		.other {
			grid-template-columns: 1fr;
		}
	}
</style>
