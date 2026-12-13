<script lang="ts">
	import { onMount } from 'svelte';
	import '#lib/controls.css';
	import CloudPanel from '#lib/CloudPanel.svelte';
	import FriendsPanel from '#lib/FriendsPanel.svelte';
	import LoginCard from '#lib/LoginCard.svelte';
	import SettingsPanel from '#lib/SettingsPanel.svelte';
	import SkinFront from '#lib/SkinFront.svelte';
	import TelemetryPanel from '#lib/TelemetryPanel.svelte';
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

	// The skins of the game (`assets/graphics/skins`), copied to this site's `static/skins`.
	const SKINS = [
		'Wanderer',
		'Miner',
		'Gardener',
		'Sailor',
		'Scholar',
		'Ranger',
		'Smith',
		'Baker',
		'Guard',
		'Courier',
		'Healer',
		'Fisher'
	];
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
		} catch {
			// the cookie is gone either way once it expires
		}
		account = null;
		friends = null;
		busy = false;
	}

	function admin() {
		if (!account?.admin_url) return;
		busy = true;
		openAdmin(account.admin_url);
	}

	const ROLE_TAG: Record<string, string> = { admin: 'gold', moderator: 'teal' };
</script>

<svelte:head>
	<title>{account ? `${account.username} – Rustcraft account` : 'Your account – Rustcraft'}</title>
	<meta
		name="description"
		content="The same account as in the game: your profile, your friends and your worlds in the cloud."
	/>
</svelte:head>

<main class="wrap account" class:out={!account}>
	{#if loading}
		<p class="muted loading">Loading…</p>
	{:else if !account}
		<LoginCard done={loggedIn} unreachable={error} />
	{:else}
		{#if recoveryCode}
			<section class="panel recovery" aria-labelledby="recovery-title">
				<h2 class="section-title" id="recovery-title">Your recovery code</h2>
				<p class="muted">
					It is the only way back into your account if you forget your password. It is shown once:
					write it down.
				</p>
				<p class="code">{recoveryCode}</p>
				<button class="btn" type="button" onclick={() => (recoveryCode = '')}>I wrote it down</button>
			</section>
		{/if}

		<section class="panel profile" aria-labelledby="profile-name">
			<div class="skin slot"><SkinFront {skin} /></div>
			<div class="who">
				<p class="kicker">Rustcraft account</p>
				<h1 id="profile-name">{account.username}</h1>
				<p class="muted small meta">
					Since {formatDay(account.created_at)} · Skin: {skin}
				</p>
				{#if account.roles.length}
					<p class="roles">
						{#each account.roles as role (role)}
							<span class="tag {ROLE_TAG[role] ?? ''}">{role}</span>
						{/each}
					</p>
				{/if}
			</div>
			<dl class="stats" aria-label="On the official server">
				<div class="slot"><dt>Played</dt><dd>{account.played}</dd></div>
				<div class="slot"><dt>Won</dt><dd>{account.wins}</dd></div>
				<div class="slot"><dt>Coins</dt><dd>{account.coins}</dd></div>
			</dl>
			<div class="actions">
				{#if account.staff && account.admin_url}
					<button class="btn" type="button" disabled={busy} onclick={admin}>Admin</button>
				{/if}
				<button class="btn" type="button" onclick={leave} disabled={busy}>Log out</button>
			</div>
		</section>

		{#if error}<p class="error" role="alert">{error}</p>{/if}

		<div class="columns">
			<FriendsPanel view={friends} failed={friendsFailed} self={account.username} reload={loadFriends} />
			<div class="side">
				<CloudPanel cloud={account.cloud} reload={load} />
				{#if friends}
					<SettingsPanel settings={friends.settings} reload={loadFriends} />
				{/if}
				<TelemetryPanel on={account.telemetry} reload={load} />
			</div>
		</div>
	{/if}
</main>

<style>
	.account {
		display: grid;
		gap: 16px;
		align-content: start;
		max-width: 1120px;
		padding: clamp(20px, 4vw, 48px) var(--gutter) clamp(40px, 6vw, 72px);
		min-height: 70vh;
	}
	.account.out {
		align-content: center;
	}
	.loading {
		text-align: center;
	}
	.kicker {
		margin: 0 0 4px;
	}

	.profile {
		display: grid;
		grid-template-columns: auto 1fr auto auto;
		align-items: center;
		gap: 16px 24px;
	}
	.skin {
		width: 80px;
		height: 120px;
	}
	.who {
		min-width: 0;
	}
	.who h1 {
		margin: 0;
		font-size: clamp(1.8rem, 4vw, 2.4rem);
		overflow-wrap: anywhere;
	}
	.meta {
		margin: 6px 0 0;
	}
	.roles {
		display: flex;
		gap: 6px;
		margin: 10px 0 0;
	}
	.stats {
		display: grid;
		grid-template-columns: repeat(3, minmax(76px, 1fr));
		gap: 6px;
		margin: 0;
	}
	.stats div {
		display: flex;
		flex-direction: column-reverse;
		align-items: center;
		padding: 10px 8px;
	}
	.stats dt {
		color: var(--muted);
		font-size: 0.8rem;
	}
	.stats dd {
		margin: 0;
		color: var(--gold);
		font-family: var(--display);
		font-size: 1.35rem;
		line-height: 1.2;
	}
	.actions {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.columns {
		display: grid;
		grid-template-columns: minmax(0, 1.6fr) minmax(0, 1fr);
		gap: 16px;
		align-items: start;
	}
	.side {
		display: grid;
		gap: 16px;
	}

	.recovery {
		border-color: var(--gold-lo);
	}
	.recovery p {
		margin: 8px 0 0;
	}
	.code {
		margin: 12px 0 16px !important;
		padding: 12px 16px;
		font-family: var(--mono);
		font-size: 1.2rem;
		letter-spacing: 0.05em;
		color: var(--gold);
		background: var(--slot);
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
		.actions {
			grid-column: 1 / -1;
			flex-direction: row;
			flex-wrap: wrap;
		}
		.columns {
			grid-template-columns: minmax(0, 1fr);
		}
	}
	@media (max-width: 480px) {
		.skin {
			width: 64px;
			height: 104px;
		}
		.actions .btn {
			flex: 1;
		}
	}
</style>
