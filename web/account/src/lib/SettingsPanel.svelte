<!-- The friend settings, the game's (friends.settings.*): who may send requests, appearing offline. -->
<script lang="ts">
	import { HubError, saveFriendSettings, type FriendSettings } from '#lib/account.ts';

	let { settings, reload }: { settings: FriendSettings; reload: () => Promise<void> } = $props();

	let saving = $state(false);
	let error = $state('');

	async function set(change: Partial<FriendSettings>) {
		saving = true;
		error = '';
		try {
			await saveFriendSettings({ ...settings, ...change });
			await reload();
		} catch (e) {
			error = e instanceof HubError ? e.message : String(e);
		} finally {
			saving = false;
		}
	}
</script>

<section class="panel settings" aria-labelledby="settings-title">
	<h2 class="section-title" id="settings-title">Friend settings</h2>
	<ul>
		{#each [['accept_requests', 'Accept friend requests'], ['appear_offline', 'Appear offline']] as const as [key, label] (key)}
			<li>
				<span id="setting-{key}">{label}</span>
				<button
					type="button"
					role="switch"
					class="switch"
					aria-checked={settings[key]}
					aria-labelledby="setting-{key}"
					disabled={saving}
					onclick={() => set({ [key]: !settings[key] })}
				>
					<span class="knob"></span>
				</button>
			</li>
		{/each}
	</ul>
	<p class="muted small note">
		Appearing offline, you can still join your friends, but they cannot join you.
	</p>
	{#if error}<p class="error small" role="alert">{error}</p>{/if}
</section>

<style>
	ul {
		list-style: none;
		margin: 12px 0 0;
		padding: 0;
	}
	li {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 16px;
		min-height: 48px;
		border-top: 1px solid var(--line);
	}
	li:first-child {
		border-top: 0;
	}
	/* The game's switch: a sunken track, a raised knob, gold when on */
	.switch {
		flex: none;
		position: relative;
		width: 52px;
		height: 28px;
		padding: 0;
		border: 0;
		background: var(--slot);
		box-shadow:
			inset 2px 2px 0 var(--bevel-lo),
			inset -2px -2px 0 var(--bevel-hi);
		cursor: pointer;
	}
	.switch[aria-checked='true'] {
		background: var(--gold-lo);
	}
	.knob {
		position: absolute;
		top: 4px;
		left: 4px;
		width: 20px;
		height: 20px;
		background: var(--raise-hover);
		box-shadow:
			inset 2px 2px 0 var(--bevel-hi),
			inset -2px -2px 0 var(--bevel-lo);
		transition: transform 0.12s;
	}
	.switch[aria-checked='true'] .knob {
		transform: translateX(24px);
		background: var(--gold);
		box-shadow:
			inset 2px 2px 0 var(--gold-hi),
			inset -2px -2px 0 var(--gold-lo);
	}
	.switch:disabled {
		opacity: 0.6;
		cursor: default;
	}
	.note {
		margin: 8px 0 0;
	}
</style>
