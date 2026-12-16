<!-- Logging in, or making an account, with the game's username and password. -->
<script lang="ts">
	import { HubError, logIn, signUp } from '#lib/account.ts';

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
		if (!/^[A-Za-z0-9_]{3,20}$/.test(username.trim())) return 'Username: 3 to 20 letters, digits or _.';
		if ([...password].length < 10) return 'Password: at least 10 characters.';
		if (password !== confirmation) return 'The passwords differ.';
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
	<p class="kicker">rustcraft account</p>
	<h1 id="login-title">{mode === 'login' ? 'Log in' : 'Create an account'}</h1>
	<p class="muted intro">
		{#if mode === 'login'}The same username and password as in the game.{:else}The same account as in
			the game: online play, friends, skin. Playing solo needs none.{/if}
	</p>

	<div class="modes" role="tablist" aria-label="Log in or create an account">
		<button type="button" role="tab" aria-selected={mode === 'login'} onclick={() => switchTo('login')}>Log in</button>
		<button type="button" role="tab" aria-selected={mode === 'create'} onclick={() => switchTo('create')}>Create an account</button>
	</div>

	<form onsubmit={submit}>
		<label>
			Username
			<input class="field" bind:value={username} autocomplete="username" autocapitalize="none" spellcheck="false" required maxlength="32" />
		</label>
		<label>
			Password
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
				Confirm the password
				<input class="field" type="password" bind:value={confirmation} autocomplete="new-password" required maxlength="128" />
			</label>
		{/if}
		<button class="btn primary big" type="submit" disabled={busy}>
			{#if busy}{mode === 'login' ? 'Logging in…' : 'Creating…'}{:else}{mode === 'login'
					? 'Log in'
					: 'Create the account'}{/if}
		</button>
	</form>
	{#if error || unreachable}<p class="error small" role="alert">{error || unreachable}</p>{/if}
	{#if mode === 'login'}
		<p class="muted small foot">Forgot the password? In the game, “Forgot password?” on the account screen sets a new one with your recovery code.</p>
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
