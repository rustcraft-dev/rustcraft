<!-- The worlds the account keeps in the cloud: each to download or delete, and the room used. -->
<script lang="ts">
	import { t } from '@rustcraft/ui/i18n/page.ts';
	import {
		deleteWorld,
		downloadWorld,
		formatDate,
		formatSize,
		HubError,
		type CloudList,
		type CloudWorld
	} from '#lib/account.ts';

	let { cloud, reload }: { cloud: CloudList; reload: () => Promise<void> } = $props();

	let error = $state('');
	let acting = $state<string | null>(null);

	const used = $derived(
		Math.min(1, cloud.limits.used_bytes / Math.max(1, cloud.limits.max_total_bytes))
	);

	/** Its size, when it went up, from where, and whether a backup is kept. */
	function about(world: CloudWorld): string {
		return [
			formatSize(world.size),
			formatDate(world.uploaded_at),
			world.device,
			world.backup ? t('account.cloud.backup_kept') : null
		]
			.filter(Boolean)
			.join(' · ');
	}

	async function run(world: CloudWorld, action: () => Promise<void>) {
		acting = world.id;
		error = '';
		try {
			await action();
		} catch (e) {
			error = e instanceof HubError ? e.message : String(e);
		} finally {
			acting = null;
		}
	}

	function remove(world: CloudWorld) {
		if (!confirm(t('account.cloud.confirm_delete', { name: world.name }))) return;
		run(world, async () => {
			await deleteWorld(world.id);
			await reload();
		});
	}
</script>

<section class="panel cloud" aria-labelledby="cloud-title">
	<header class="head">
		<h2 class="section-title" id="cloud-title">{t('account.cloud')}</h2>
		<span class="muted small"
			>{t('account.cloud.of', { n: cloud.worlds.length, max: cloud.limits.max_worlds })}</span
		>
	</header>

	{#if cloud.worlds.length === 0}
		<p class="muted none">
			{cloud.can_upload ? t('account.cloud.none') : t('account.cloud.admins')}
		</p>
	{:else}
		<ul>
			{#each cloud.worlds as world (world.id)}
				<li>
					<div class="about">
						<strong>{world.name}</strong>
						<span class="muted small">{about(world)}</span>
					</div>
					<div class="buttons">
						<button class="btn small" type="button" disabled={acting === world.id} onclick={() => run(world, () => downloadWorld(world))}>{t('account.cloud.download')}</button>
						<button class="btn small danger" type="button" disabled={acting === world.id} onclick={() => remove(world)}>{t('account.cloud.delete')}</button>
					</div>
				</li>
			{/each}
		</ul>
	{/if}
	{#if error}<p class="error small" role="alert">{error}</p>{/if}

	<div class="usage">
		<div class="bar slot" role="meter" aria-label={t('account.cloud.room')} aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.round(used * 100)}>
			<span style:width="{used * 100}%"></span>
		</div>
		<p class="muted small">
			{t('account.cloud.used', {
				used: formatSize(cloud.limits.used_bytes),
				max: formatSize(cloud.limits.max_total_bytes)
			})}
		</p>
	</div>
</section>

<style>
	.head {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 12px;
	}
	.none {
		margin: 14px 0 0;
	}
	ul {
		list-style: none;
		margin: 14px 0 0;
		padding: 0;
		display: grid;
		gap: 4px;
	}
	li {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 8px 12px;
		padding: 10px 12px 10px 14px;
		background: var(--raise);
		box-shadow:
			inset 2px 2px 0 var(--bevel-hi),
			inset -2px -2px 0 var(--bevel-lo);
	}
	.about {
		display: flex;
		flex-direction: column;
		min-width: 0;
		overflow-wrap: anywhere;
	}
	.buttons {
		display: flex;
		gap: 6px;
	}
	.usage {
		margin-top: 16px;
	}
	.bar {
		display: block;
		height: 14px;
		padding: 3px;
		place-items: initial;
	}
	.bar span {
		display: block;
		height: 100%;
		background: var(--teal);
	}
	.usage p {
		margin: 6px 0 0;
	}
</style>
