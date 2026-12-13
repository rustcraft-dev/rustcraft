<!-- Telemetry for every game logged in to the account; each game may refuse it in its settings. -->
<script lang="ts">
	import Switch from '#lib/Switch.svelte';
	import { HubError, saveTelemetry } from '#lib/account.ts';

	let { on, reload }: { on: boolean; reload: () => Promise<void> } = $props();

	let saving = $state(false);
	let error = $state('');

	async function set(next: boolean) {
		saving = true;
		error = '';
		try {
			await saveTelemetry(next);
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
		<Switch {on} labelledby="telemetry-switch" disabled={saving} onchange={set} />
	</div>
	<p class="muted small note">
		Every game logged in to this account then sends its crashes, with their log, and its performance
		to the Rustcraft hub, linked to your account. They hold your hardware, your settings and what
		the game was doing; never your password, nor the names of your folders. You can still turn it
		off in one game: Settings, Video, "Performance and crash data".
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
