<!-- The friend settings, the game's (friends.settings.*): who may send requests, appearing offline. -->
<script lang="ts">
	import { t } from '@rustcraft/ui/i18n/page.ts';
	import Switch from '#lib/Switch.svelte';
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
	<h2 class="section-title" id="settings-title">{t('account.settings.title')}</h2>
	<ul>
		{#each [['accept_requests', t('account.settings.accept')], ['appear_offline', t('account.settings.offline')]] as const as [key, label] (key)}
			<li>
				<span id="setting-{key}">{label}</span>
				<Switch
					on={settings[key]}
					labelledby="setting-{key}"
					disabled={saving}
					onchange={(on) => set({ [key]: on })}
				/>
			</li>
		{/each}
	</ul>
	<p class="muted small note">
		{t('account.settings.note')}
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
	.note {
		margin: 8px 0 0;
	}
</style>
