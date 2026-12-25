<script lang="ts">
	import { onMount } from 'svelte';
	import '#lib/controls.css';
	import CloudPanel from '#lib/CloudPanel.svelte';
	import FriendsPanel from '#lib/FriendsPanel.svelte';
	import LoginCard from '#lib/LoginCard.svelte';
	import SettingsPanel from '#lib/SettingsPanel.svelte';
	import SkinFront from '#lib/SkinFront.svelte';
	import TelemetryPanel from '#lib/TelemetryPanel.svelte';
	import { t } from '@rustcraft/ui/i18n/page.ts';
	import {
		fetchAccount,
		fetchFriends,
		formatDay,
		HubError,
		logOut,
		openAdmin,
		type AccountPage,
		type FriendsView
	} from '#lib/account.ts';
	import { SKINS } from '@rustcraft/ui/face.ts';

	/** How often the friends are read again while the page shows, as the game's panel does. */
	const FRIENDS_EVERY_MS = 20_000;

	let account = $state<AccountPage | null>(null);
	let friends = $state<FriendsView | null>(null);
	let friendsFailed = $state('');
	let loading = $state(true);
	let error = $state('');
	let recoveryCode = $state('');
	let busy = $state(false);

	const skin = $derived(account?.skin && SKINS.includes(account.skin) ? account.skin : SKINS[0]);

	function why(e: unknown): string {
		return e instanceof HubError ? e.message : String(e);
	}

	async function load() {
		try {
			account = await fetchAccount();
			error = '';
		} catch (e) {
			error = why(e);
		} finally {
			loading = false;
		}
		if (account) await loadFriends();
	}

	async function loadFriends() {
		try {
			friends = await fetchFriends();
			friendsFailed = '';
		} catch (e) {
			if (e instanceof HubError && e.status === 401) {
				account = null;
				friends = null;
				return;
			}
			friendsFailed = why(e);
		}
	}

	onMount(() => {
		load();
		const timer = setInterval(() => {
			if (account && document.visibilityState === 'visible') loadFriends();
		}, FRIENDS_EVERY_MS);
		// back from the admin, the page shows again from the browser's cache: its buttons work again
		const shown = () => (busy = false);
		window.addEventListener('pageshow', shown);
		return () => {
			clearInterval(timer);
			window.removeEventListener('pageshow', shown);
		};
	});

	async function loggedIn(code: string) {
		recoveryCode = code;
		loading = true;
		await load();
	}

	async function leave() {
		busy = true;
		try {
			await logOut();
		} catch (e) {
			// a 401 means there is no session left; after any other error it still lives on the hub
			if (!(e instanceof HubError && e.status === 401)) {
				error = why(e);
				busy = false;
				return;
			}
		}
		error = '';
		account = null;
		friends = null;
		busy = false;
	}

	function admin() {
		if (!account?.admin_url) return;
		busy = true;
		openAdmin(account.admin_url);
	}

	const ROLE_PILL: Record<string, string> = { admin: 'warn', moderator: 'mode', host: 'mode' };
	const requests = $derived(friends?.incoming.length ?? 0);
</script>

<svelte:head>
	<title>{account ? t('account.title_of', { name: account.username }) : t('account.title')}</title>
	<meta name="description" content={t('account.description')} />
</svelte:head>

{#if loading}
	<main class="out"><p class="muted">{t('account.loading')}</p></main>
{:else if !account}
	<main class="out"><LoginCard done={loggedIn} unreachable={error} /></main>
{:else}
	<div class="shell">
		<!-- The side bar of the tools (the launcher, the admin): who is signed in, then the pages -->
		<aside class="side-bar" aria-label={t('account.yours')}>
			<div class="who-row">
				<span class="face"><SkinFront {skin} /></span>
				<div><b>{account.username}</b><small>{t('account.kind')}</small></div>
			</div>
			<div class="hr"></div>
			<nav>
				<a class="nr on" href="#profile">{t('account.profile')}</a>
				<a class="nr" href="#friends">{t('account.friends')}{#if requests}<span class="badge">{requests}</span>{/if}</a>
				<a class="nr" href="#cloud">{t('account.cloud')}</a>
				<a class="nr" href="#privacy">{t('account.privacy')}</a>
			</nav>
			<div class="grow"></div>
			{#if account.staff && account.admin_url}
				<button class="nr" type="button" disabled={busy} onclick={admin}>{t('account.admin')}</button>
			{/if}
			<button class="nr out-row" type="button" onclick={leave} disabled={busy}>{t('account.sign_out')}</button>
		</aside>

		<main class="content">
			{#if recoveryCode}
				<section class="panel recovery" aria-labelledby="recovery-title">
					<h2 class="section-title" id="recovery-title">{t('account.recovery')}</h2>
					<p class="muted">{t('account.recovery_text')}</p>
					<p class="code">{recoveryCode}</p>
					<button class="btn" type="button" onclick={() => (recoveryCode = '')}>{t('account.wrote_it')}</button>
				</section>
			{/if}

			<section class="panel profile" id="profile" aria-labelledby="profile-name">
				<div class="skin"><SkinFront {skin} /></div>
				<div class="who">
					<p class="kicker">{t('account.kind')}</p>
					<h1 id="profile-name">{account.username}</h1>
					<p class="faint meta">{t('account.since', { day: formatDay(account.created_at), skin })}</p>
					{#if account.roles.length}
						<p class="roles">
							{#each account.roles as role (role)}
								<span class="pill {ROLE_PILL[role] ?? ''}">{role}</span>
							{/each}
						</p>
					{/if}
				</div>
				<dl class="stats" aria-label={t('account.official')}>
					<div class="stat"><dt>{t('account.rounds')}</dt><dd>{account.played}</dd></div>
					<div class="stat"><dt>{t('account.wins')}</dt><dd>{account.wins}</dd></div>
					<div class="stat"><dt>{t('account.coins')}</dt><dd>{account.coins}</dd></div>
				</dl>
			</section>

			{#if error}<p class="error" role="alert">{error}</p>{/if}

			<div class="columns">
				<div id="friends">
					<FriendsPanel view={friends} failed={friendsFailed} self={account.username} reload={loadFriends} />
				</div>
				<div id="cloud"><CloudPanel cloud={account.cloud} reload={load} /></div>
			</div>
			<div class="columns" id="privacy">
				{#if friends}
					<SettingsPanel settings={friends.settings} reload={loadFriends} />
				{/if}
				<TelemetryPanel on={account.telemetry} claude={account.claude_reports} reload={load} />
			</div>
		</main>
	</div>
{/if}

<style>
	.out {
		display: grid;
		place-items: center;
		min-height: 70vh;
		padding: 40px 16px;
	}
	.shell {
		display: grid;
		grid-template-columns: 220px minmax(0, 1fr);
		min-height: calc(100vh - var(--header-h));
	}
	.side-bar {
		position: sticky;
		top: var(--header-h);
		align-self: start;
		display: flex;
		flex-direction: column;
		gap: 3px;
		height: calc(100vh - var(--header-h));
		padding: 12px 10px;
		background: var(--side);
		border-right: 1px solid var(--line-soft);
	}
	.who-row {
		display: flex;
		gap: 10px;
		align-items: center;
		padding: 6px 6px 8px;
	}
	.who-row b {
		display: block;
		font: 500 14px var(--font-text);
		color: var(--fg-strong);
		overflow-wrap: anywhere;
	}
	.who-row small {
		font-size: 12px;
		color: var(--faint);
	}
	/* The player's head: the top of the skin's front */
	.face {
		width: 32px;
		height: 32px;
		flex: none;
		overflow: hidden;
		border: 2px solid var(--line);
		background: var(--surface-2);
	}
	.face :global(canvas) {
		display: block;
		/* the head is 8 of the canvas's 16 pixels across, from its 4th: 3.5 times over */
		width: 56px;
		height: auto;
		margin-left: -14px;
		image-rendering: pixelated;
	}
	.hr {
		height: 1px;
		margin: 4px 0;
		background: var(--line-soft);
	}
	nav {
		display: flex;
		flex-direction: column;
		gap: 3px;
	}
	.badge {
		margin-left: auto;
		min-width: 18px;
		padding: 0 5px;
		background: var(--accent);
		color: var(--accent-fg);
		font: 12px var(--font-display);
		text-align: center;
	}
	.grow {
		flex: 1;
	}
	.out-row {
		color: var(--danger);
	}
	.content {
		display: flex;
		flex-direction: column;
		gap: 16px;
		padding: 24px clamp(16px, 2.6vw, 32px) 40px;
		min-width: 0;
	}
	.kicker {
		margin: 0;
	}

	.profile {
		display: grid;
		grid-template-columns: auto 1fr auto;
		align-items: center;
		gap: 16px 28px;
		padding: 20px 24px;
	}
	.skin {
		padding: 10px;
		background: var(--side);
		border: 2px solid var(--line);
	}
	.skin :global(canvas) {
		display: block;
		width: 64px;
		height: 128px;
		image-rendering: pixelated;
	}
	.who {
		min-width: 0;
	}
	.who h1 {
		margin: 4px 0;
		font-size: clamp(1.8rem, 3.4vw, 2.25rem);
		overflow-wrap: anywhere;
	}
	.meta {
		margin: 0;
	}
	.roles {
		display: flex;
		gap: 6px;
		margin: 10px 0 0;
	}
	.stats {
		display: flex;
		gap: 8px;
		margin: 0;
	}
	.stats .stat {
		width: 92px;
		display: flex;
		flex-direction: column-reverse;
	}
	.stats dt {
		color: var(--muted);
		font-size: 12px;
	}
	.stats dd {
		margin: 0;
		font: 600 24px/1.1 var(--font-display);
		color: var(--accent-hi);
	}

	.columns {
		display: grid;
		grid-template-columns: minmax(0, 1.2fr) minmax(0, 1fr);
		gap: 16px;
		align-items: start;
	}
	.columns > div {
		min-width: 0;
	}
	#friends,
	#cloud,
	#privacy,
	#profile {
		scroll-margin-top: calc(var(--header-h) + 16px);
	}

	.recovery {
		border-color: var(--accent-edge);
	}
	.recovery p {
		margin: 8px 0 0;
	}
	.code {
		margin: 12px 0 16px !important;
		padding: 12px 16px;
		font-family: var(--font-mono);
		font-size: 1.2rem;
		letter-spacing: 0.05em;
		color: var(--accent-hi);
		background: var(--side);
		border: 2px solid var(--line);
		user-select: all;
		overflow-wrap: anywhere;
	}

	@media (max-width: 1000px) {
		.profile {
			grid-template-columns: auto 1fr;
		}
		.stats {
			grid-column: 1 / -1;
		}
		.columns {
			grid-template-columns: minmax(0, 1fr);
		}
	}
	@media (max-width: 760px) {
		.shell {
			grid-template-columns: minmax(0, 1fr);
		}
		.side-bar {
			position: static;
			height: auto;
			border-right: 0;
			border-bottom: 1px solid var(--line-soft);
		}
		.side-bar nav {
			flex-direction: row;
			flex-wrap: wrap;
		}
		.side-bar nav .nr {
			width: auto;
		}
		.grow {
			display: none;
		}
	}
</style>
