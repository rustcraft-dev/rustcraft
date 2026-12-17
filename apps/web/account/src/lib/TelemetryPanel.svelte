<!-- Telemetry for every game logged in to the account: the performance and the Claude reports,
     apart; each game may refuse either in its settings. -->
<script lang="ts">
	import { t } from '@rustcraft/ui/i18n/page.ts';
	import Switch from '#lib/Switch.svelte';
	import { HubError, saveClaudeReports, saveTelemetry } from '#lib/account.ts';

	let {
		on,
		claude,
		reload
	}: { on: boolean; claude: boolean; reload: () => Promise<void> } = $props();

	let saving = $state(false);
	let error = $state('');

	async function save(what: (next: boolean) => Promise<void>, next: boolean) {
		saving = true;
		error = '';
		try {
			await what(next);
			await reload();
		} catch (e) {
			error = e instanceof HubError ? e.message : String(e);
		} finally {
			saving = false;
		}
	}
</script>

<section class="panel" aria-labelledby="telemetry-title">
	<h2 class="section-title" id="telemetry-title">{t('account.telemetry.title')}</h2>
	<div class="row">
		<span id="telemetry-switch">{t('account.telemetry.switch')}</span>
		<Switch
			{on}
			labelledby="telemetry-switch"
			disabled={saving}
			onchange={(next) => save(saveTelemetry, next)}
		/>
	</div>
	<p class="muted small note">
		{t('account.telemetry.note')}
	</p>
	<div class="row">
		<span id="claude-switch">{t('account.claude.switch')}</span>
		<Switch
			on={claude}
			labelledby="claude-switch"
			disabled={saving}
			onchange={(next) => save(saveClaudeReports, next)}
		/>
	</div>
	<p class="muted small note">
		{t('account.claude.note')}
	</p>
	{#if error}<p class="error small" role="alert">{error}</p>{/if}
</section>

<style>
	.row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 16px;
		min-height: 48px;
		margin-top: 12px;
	}
	.note {
		margin: 8px 0 0;
	}
</style>
