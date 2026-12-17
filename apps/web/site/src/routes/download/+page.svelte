<script lang="ts">
	import { onMount } from 'svelte';
	import PageHead from '@rustcraft/ui/PageHead.svelte';
	import { PLAY, REPO, SITE, WIKI } from '@rustcraft/ui/links.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const listed = (words: string[]) =>
		words.length > 1 ? `${words.slice(0, -1).join(', ')} and ${words[words.length - 1]}` : (words[0] ?? '');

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

	const OS_NAME: Record<Os, string> = {
		windows: 'Windows',
		linux: 'Linux',
		android: 'Android',
		mac: 'macOS',
		ios: 'iPhone and iPad',
		other: ''
	};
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
	kicker="Download"
	title="Get rustcraft"
	description="The launcher for Windows, Linux and macOS installs the game and keeps it up to date. The browser needs nothing installed, Android has an APK, and iPhones and iPads have an app you sign yourself."
	image="/game/shots/village.jpg"
	seo={{
		title: `Download rustcraft for ${listed(data.platforms)}, free`,
		image: '/game/shots/village.jpg',
		imageWidth: 1920,
		imageHeight: 1080,
		imageAlt: 'A village of rustcraft',
		jsonLd: [
			{
				'@type': 'BreadcrumbList',
				itemListElement: [
					{ '@type': 'ListItem', position: 1, name: 'rustcraft', item: `${SITE}/` },
					{ '@type': 'ListItem', position: 2, name: 'Download', item: `${SITE}/download/` }
				]
			}
		]
	}}
>
	{#if data.release}
		<span class="tag gold">Latest version {data.release.version}{data.release.when ? `, ${data.release.when}` : ''}</span>
	{/if}
</PageHead>

<section class="band">
	<div class="wrap">
		{#if OS_NAME[os]}
			<p class="detected">For {OS_NAME[os]}</p>
		{/if}
		<ol class="ways">
			{#each ways as way, i (way)}
				<li class="way panel" class:first={i === 0}>
					{#if way === 'windows'}
						<div class="text">
							<h2>Windows</h2>
							<p>
								The rustcraft launcher installs the stable releases and the nightlies, keeps several
								versions side by side, checks each download and updates itself.
							</p>
							<p class="small">
								64-bit Windows. It installs for your account alone, without administrator rights.
								The installer is not signed yet: if Windows warns about it, choose More info, then
								Run anyway.
							</p>
						</div>
						<div class="act">
							{#if data.launcher.windowsSetup}
								<a class="btn big" class:primary={i === 0} href={data.launcher.windowsSetup}
									>Download the installer</a
								>
							{:else}<span class="alt">not available right now: try again in a few minutes</span>{/if}
							{#if data.launcher.windows}
								<a class="alt" href={data.launcher.windows}>or the launcher alone</a>
							{/if}
						</div>
					{:else if way === 'linux'}
						<div class="text">
							<h2>Linux</h2>
							<p>
								The rustcraft launcher installs the game and keeps it up to date, an AppImage that
								updates itself. Make it executable first:
								<code>chmod +x rustcraft-launcher-linux-x86_64.AppImage</code>.
							</p>
							<p class="small">
								x86-64, glibc 2.39 or newer (Ubuntu 24.04, Debian 13, Fedora 40 and later), and a GPU
								driver with Vulkan.
							</p>
						</div>
						<div class="act">
							{#if data.launcher.appImage}
								<a class="btn big" class:primary={i === 0} href={data.launcher.appImage}
									>Download the AppImage</a
								>
							{:else}<span class="alt">not available right now: try again in a few minutes</span>{/if}
							{#if data.launcher.linux}
								<a class="alt" href={data.launcher.linux}>or the bare binary</a>
							{/if}
						</div>
					{:else if way === 'mac'}
						<div class="text">
							<h2>macOS</h2>
							<p>
								The rustcraft launcher installs the game and keeps it up to date. Open the disk image
								and drag the launcher into Applications.
							</p>
							<p class="small">
								macOS 11 or later on Apple silicon. The first time, macOS refuses to open it: System
								Settings → Privacy &amp; Security → Open Anyway.
							</p>
						</div>
						<div class="act">
							{#if data.launcher.mac}
								<a class="btn big" class:primary={i === 0} href={data.launcher.mac}
									>Download the disk image</a
								>
							{:else}<span class="alt">not available right now: try again in a few minutes</span>{/if}
						</div>
					{:else if way === 'browser'}
						<div class="text">
							<h2>In the browser</h2>
							<p>
								Nothing to install: the official network, realms and friends' worlds, with your
								rustcraft account. Singleplayer stays in the desktop game.
							</p>
							<p class="small">
								A browser with WebGPU: Chrome or Edge on a computer, Firefox on Windows, Safari 26 on
								a Mac, an iPhone or an iPad (Share, then Add to Home Screen).
							</p>
						</div>
						<div class="act">
							<a class="btn big" class:primary={i === 0} href="{PLAY}/"
								>Play in the browser</a
							>
						</div>
					{:else if way === 'ios'}
						<div class="text">
							<h2>iPhone and iPad</h2>
							<p>
								The whole game, solo worlds included, with touch controls. It is not in the App Store:
								you sign the app with your own Apple ID, from a computer.
							</p>
							<ol class="steps">
								<li>
									On a computer (Linux, Windows or macOS), install
									<a href="https://github.com/claration/Impactor">Impactor</a> and sign in with your
									Apple ID.
								</li>
								<li>Plug the phone in, trust the computer, and install the <code>.ipa</code> with it.</li>
								<li>
									On the phone: Settings → Privacy &amp; Security → Developer Mode, then General → VPN
									&amp; Device Management → trust your Apple ID.
								</li>
								<li>The signature lasts 7 days: install it again before then. Your worlds stay.</li>
							</ol>
							<p class="small">
								iOS 15 or later. SideStore renews the signature from the phone itself; Sideloadly and
								AltStore work too. New, and little tested yet.
							</p>
						</div>
						<div class="act">
							{#if data.ipa}
								<a class="btn big" class:primary={i === 0} href={data.ipa.href}>Download the .ipa</a>
								{#if data.ipa.nightly}<span class="alt">the nightly build</span>{/if}
							{:else}<span class="alt">not available right now: try again in a few minutes</span>{/if}
							<a class="alt" href="{WIKI}/guides/iphone">the full guide</a>
						</div>
					{:else}
						<div class="text">
							<h2>Android</h2>
							<p>
								The whole game on phones and tablets: solo worlds, the Abyss and the official network,
								with touch controls. It is not on the Play Store: download the APK and install it.
							</p>
							<ol class="steps">
								<li>On the phone, download the APK.</li>
								<li>
									Open it. Android asks to allow the browser to install apps: allow it, then install.
								</li>
								<li>
									A newer APK installs over the old one, and your worlds stay.
								</li>
							</ol>
							<p class="small">Android 10 or later, with Vulkan. New, and little tested yet.</p>
						</div>
						<div class="act">
							{#if data.apk}
								<a class="btn big" class:primary={i === 0} href={data.apk.href}>Download the APK</a>
								{#if data.apk.nightly}<span class="alt">the nightly build</span>{/if}
							{:else}<span class="alt">not available right now: try again in a few minutes</span>{/if}
							<a class="alt" href="{REPO}/blob/main/apps/android/README.md">build it yourself</a>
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
			<h2 class="h">Archives</h2>
			<p>
				Every release as an archive for Windows, Linux and macOS, on dl.rustcraft.dev, where the
				launcher takes them, each one checked by its SHA-256. Extract it and run
				<code>bin/rustcraft</code> (<code>bin\rustcraft.exe</code> on Windows); keep
				<code>data</code> beside <code>bin</code>. On macOS, open it once with Open Anyway, as the
				launcher.
			</p>
			<a class="btn" href="/changelog/">All releases</a>
		</div>
		<div>
			<h2 class="h">The nightly</h2>
			<p>
				The game as it is being made, built again each night something changed and its tests
				passed. It has the next version's changes early, and its bugs. It plays on the test
				server, test.rustcraft.dev, whose worlds may be wiped at any time.
			</p>
			<div class="row">
				{#each [['Windows', data.nightly.windows], ['Linux', data.nightly.linux], ['macOS', data.nightly.mac], ['iPhone', data.nightly.ios], ['Android', data.nightly.android]] as [name, href] (name)}
					{#if href}<a class="btn" {href}>{name}</a>{/if}
				{/each}
			</div>
		</div>
		<div>
			<h2 class="h">From source</h2>
			<p>
				Rust, <code>just</code> and a few system libraries. The guide lists them for Windows, Arch,
				Debian and Fedora.
			</p>
			<a class="btn" href="{REPO}/blob/main/docs/tutorials/first-build.md">Build the game</a>
		</div>
	</div>
</section>

<section class="band faq">
	<div class="wrap">
		<h2 class="h">Questions</h2>
		<details>
			<summary>Where are my worlds kept?</summary>
			<p>
				In the game folder, not beside the game: <code>~/.local/share/rustcraft</code> on Linux,
				<code>%APPDATA%\rustcraft</code> on Windows,
				<code>~/Library/Application Support/rustcraft</code> on macOS. Updating or reinstalling the game keeps them.
			</p>
		</details>
		<details>
			<summary>How do I update?</summary>
			<p>
				The launcher keeps the game and itself up to date. With an archive, extract the new one over
				the old folder or beside it: the worlds and settings stay in the game folder.
			</p>
		</details>
		<details>
			<summary>Can I play with a friend on another version?</summary>
			<p>
				No: the players and the server need the same version. The launcher can install the version
				the official server speaks, and the browser game always does.
			</p>
		</details>
		<details>
			<summary>Is the nightly safe for my worlds?</summary>
			<p>
				It uses the same game folder as the stable game, and an older version may not open a world
				played in a newer one. Copy the worlds you care for first; the launcher offers to back them
				up.
			</p>
		</details>
		<details>
			<summary>On Linux the game stops at once with an error about GLIBC.</summary>
			<p>
				Your system is older than the game needs: glibc 2.39 or newer. <code>ldd --version</code>
				prints yours. Play in the browser meanwhile.
			</p>
		</details>
		<p class="more">More in the wiki: <a href="{WIKI}/guides/install">Install the game</a>.</p>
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
	code {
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
