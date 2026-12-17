<!-- Telemetry for every game logged in to the account: the performance and the Claude reports,
     apart; each game may refuse either in its settings. -->
<script lang="ts">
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
	<h2 class="section-title" id="telemetry-title">Telemetry</h2>
	<div class="row">
		<span id="telemetry-switch">Send crash and performance reports</span>
		<Switch
			{on}
			labelledby="telemetry-switch"
			disabled={saving}
			onchange={(next) => save(saveTelemetry, next)}
		/>
	</div>
	<p class="muted small note">
		Every game logged in to this account then sends its crashes, with their log, and its performance
		to the rustcraft hub, linked to your account. They hold your hardware, your settings and what
		the game was doing; never your password, nor the names of your folders. You can still turn it
		off in one game: Settings, Data, "Performance and crash data".
	</p>
	<div class="row">
		<span id="claude-switch">Send Claude reports</span>
		<Switch
			on={claude}
			labelledby="claude-switch"
			disabled={saving}
			onchange={(next) => save(saveClaudeReports, next)}
		/>
	</div>
	<p class="muted small note">
		Every game logged in to this account then sends the story of each request made to /claude:
		what you write to Claude and what it answers, what it did, what it changed in the world and what
		it cost, to help improve it. Never the chat between players, your friends' messages, nor your
		key. Kept 30 days. You can still turn it off in one game: Settings, Data, "Claude reports".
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
