<!-- Logging in, or making an account, with the game's username and password. -->
<script lang="ts">
	import { HubError, logIn, signUp } from '#lib/account.ts';
	import { t } from '@rustcraft/ui/i18n/page.ts';

	let {
		done,
		unreachable
	}: {
		/** Called once logged in, with the recovery code of an account just made. */
		done: (recoveryCode: string) => Promise<void>;
		/** Why the hub could not be asked, if it could not. */
		unreachable: string;
	} = $props();

	let mode = $state<'login' | 'create'>('login');
	let username = $state('');
	let password = $state('');
	let confirmation = $state('');
	let error = $state('');
	let busy = $state(false);

	// The rules of the hub (`apps/hub/src/password.rs`), said before it is asked: it checks them again.
	function check(): string {
		if (mode === 'login') return '';
		if (!/^[A-Za-z0-9_]{3,20}$/.test(username.trim())) return t('account.login.bad_username');
		if ([...password].length < 10) return t('account.login.bad_password');
		if (password !== confirmation) return t('account.login.differ');
		return '';
	}

	function switchTo(next: 'login' | 'create') {
		mode = next;
		error = '';
		confirmation = '';
	}

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		error = check();
		if (error) return;
		busy = true;
		try {
			const code =
				mode === 'create'
					? await signUp(username.trim(), password)
					: (await logIn(username.trim(), password), '');
			password = '';
			confirmation = '';
			await done(code);
		} catch (e) {
			error = e instanceof HubError ? e.message : String(e);
		} finally {
			busy = false;
		}
	}
</script>

<section class="panel login" aria-labelledby="login-title">
	<p class="kicker">{t('account.kind')}</p>
	<h1 id="login-title">{mode === 'login' ? t('account.login.log_in') : t('account.login.create')}</h1>
	<p class="muted intro">
		{mode === 'login' ? t('account.login.intro_login') : t('account.login.intro_create')}
	</p>

	<div class="modes" role="tablist" aria-label={t('account.login.modes')}>
		<button type="button" role="tab" aria-selected={mode === 'login'} onclick={() => switchTo('login')}>{t('account.login.log_in')}</button>
		<button type="button" role="tab" aria-selected={mode === 'create'} onclick={() => switchTo('create')}>{t('account.login.create')}</button>
	</div>

	<form onsubmit={submit}>
		<label>
			{t('account.login.username')}
			<input class="field" bind:value={username} autocomplete="username" autocapitalize="none" spellcheck="false" required maxlength="32" />
		</label>
		<label>
			{t('account.login.password')}
			<input
				class="field"
				type="password"
				bind:value={password}
				autocomplete={mode === 'login' ? 'current-password' : 'new-password'}
				required
				maxlength="128"
			/>
		</label>
		{#if mode === 'create'}
			<label>
				{t('account.login.confirm')}
				<input class="field" type="password" bind:value={confirmation} autocomplete="new-password" required maxlength="128" />
			</label>
		{/if}
		<button class="btn primary big" type="submit" disabled={busy}>
			{#if busy}{mode === 'login' ? t('account.login.logging_in') : t('account.login.creating')}{:else}{mode ===
				'login'
					? t('account.login.log_in')
					: t('account.login.create_it')}{/if}
		</button>
	</form>
	{#if error || unreachable}<p class="error small" role="alert">{error || unreachable}</p>{/if}
	{#if mode === 'login'}
		<p class="muted small foot">{t('account.login.forgot')}</p>
	{/if}
</section>

<style>
	.login {
		width: min(100%, 440px);
		margin-inline: auto;
	}
	.kicker {
		margin: 0 0 6px;
	}
	h1 {
		margin: 0;
		font-size: 2rem;
	}
	.intro {
		margin: 8px 0 20px;
	}
	.modes {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 4px;
		padding: 4px;
		background: var(--slot);
		box-shadow:
			inset 2px 2px 0 var(--bevel-lo),
			inset -2px -2px 0 var(--bevel-hi);
	}
	.modes button {
		min-height: 38px;
		font: 600 0.9rem/1.2 var(--body);
		color: var(--muted);
		background: none;
		border: 0;
		cursor: pointer;
	}
	.modes button[aria-selected='true'] {
		color: var(--text);
		background: var(--raise);
		box-shadow:
			inset 2px 2px 0 var(--bevel-hi),
			inset -2px -2px 0 var(--bevel-lo);
	}
	form {
		display: flex;
		flex-direction: column;
		gap: 14px;
		margin-top: 20px;
	}
	label {
		display: flex;
		flex-direction: column;
		gap: 6px;
		color: var(--muted);
		font-size: 0.92rem;
	}
	form .btn {
		margin-top: 6px;
	}
	.error {
		margin: 14px 0 0;
	}
	.foot {
		margin: 16px 0 0;
	}
</style>
