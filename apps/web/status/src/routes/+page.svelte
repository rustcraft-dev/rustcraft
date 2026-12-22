<script lang="ts">
	import { onMount } from 'svelte';
	import PageHead from '@rustcraft/ui/PageHead.svelte';
	import { REPO, SITE } from '@rustcraft/ui/links.ts';
	import { STATUS_URL, parseStatus, type Status } from '@rustcraft/ui/status.ts';
	import { tagOf } from '@rustcraft/ui/i18n/index.ts';
	import { lang, t } from '@rustcraft/ui/i18n/page.ts';

	// The hub caches its status for 30 s; reading it again each minute is plenty.
	const REFRESH_MS = 60_000;
	const TIMEOUT_MS = 6000;

	interface Version {
		commit: string;
		protocol: number | null;
	}

	let status = $state<Status | null>(null);
	let version = $state<Version | null>(null);
	/** When the hub last answered, and when it was last asked. */
	let answered = $state<Date | null>(null);
	let asked = $state<Date | null>(null);
	let failed = $state(false);
	let busy = $state(false);

	/** The version the hub tells beside the status, which `parseStatus` leaves out. */
	function versionOf(value: unknown): Version | null {
		if (typeof value !== 'object' || value === null) return null;
		const v = (value as { version?: { commit?: unknown; protocol?: { id?: unknown } } }).version;
		if (!v || typeof v.commit !== 'string') return null;
		return { commit: v.commit, protocol: typeof v.protocol?.id === 'number' ? v.protocol.id : null };
	}

	async function refresh() {
		busy = true;
		const abort = new AbortController();
		const timer = setTimeout(() => abort.abort(), TIMEOUT_MS);
		try {
			const response = await fetch(STATUS_URL, { signal: abort.signal, credentials: 'omit' });
			const body: unknown = response.ok ? await response.json() : null;
			const parsed = parseStatus(body);
			if (!parsed) throw new Error('no status');
			status = parsed;
			version = versionOf(body);
			answered = new Date();
			failed = false;
		} catch {
			failed = true;
		} finally {
			clearTimeout(timer);
			asked = new Date();
			busy = false;
		}
	}

	onMount(() => {
		refresh();
		const timer = setInterval(() => {
			if (document.visibilityState === 'visible') refresh();
		}, REFRESH_MS);
		return () => clearInterval(timer);
	});

	const time = (d: Date | null) =>
		d ? d.toLocaleTimeString(tagOf(lang()), { hour: '2-digit', minute: '2-digit', second: '2-digit' }) : '';

	const phase = $derived(
		failed && !status
			? 'down'
			: failed
				? 'stale'
				: !status
					? 'loading'
					: status.network.lobby
	);
	const headline = $derived(
		{
			loading: t('status.loading'),
			down: t('status.down'),
			stale: t('status.stale'),
			open: t('status.open'),
			starting: t('status.starting'),
			asleep: t('status.asleep')
		}[phase]
	);
	const detail = $derived(
		{
			loading: '',
			down: t('status.down_detail'),
			stale: t('status.stale_detail', { time: time(answered) }),
			open: t('status.open_detail'),
			starting: t('status.starting_detail'),
			asleep: t('status.asleep_detail')
		}[phase]
	);
</script>

<PageHead
	title={t('status.title')}
	description={t('status.description')}
	seo={{ image: '/og.jpg' }}
/>

<section class="band">
	<div class="wrap">
		<div class="banner {phase}" role="status" aria-live="polite">
			<span class="light" aria-hidden="true"></span>
			<div>
				<h2>{headline}</h2>
				{#if detail}<p>{detail}</p>{/if}
			</div>
			<button class="btn" type="button" onclick={refresh} disabled={busy}>
				{busy ? t('status.checking') : t('status.check')}
			</button>
		</div>

		<dl class="grid" class:dim={phase === 'stale'}>
			<div class="slotted">
				<dt>{t('status.lobby')}</dt>
				<dd>
					{#if status}
						{{
							open: t('status.lobby_open'),
							starting: t('status.lobby_starting'),
							asleep: t('status.lobby_asleep')
						}[status.network.lobby]}
					{:else}–{/if}
				</dd>
			</div>
			<div class="slotted">
				<dt>{t('status.players')}</dt>
				<dd>{status ? status.network.players : '–'}</dd>
			</div>
			<div class="slotted">
				<dt>{t('status.games')}</dt>
				<dd>{status ? status.network.games : '–'}</dd>
			</div>
			<div class="slotted wide">
				<dt>{t('status.version')}</dt>
				<dd>
					{#if version}
						{#if version.protocol !== null}{t('status.protocol', { id: version.protocol })}{/if}
						{#if /^[0-9a-f]{7,40}$/.test(version.commit)}
							<small
								>{t('status.commit')} <a href="{REPO}/commit/{version.commit}">{version.commit.slice(0, 9)}</a></small
							>
						{/if}
					{:else}–{/if}
				</dd>
			</div>
		</dl>

		<p class="checked">
			{#if asked}
				{answered && failed
					? t('status.asked_answered', { time: time(asked), answered: time(answered) })
					: t('status.asked', { time: time(asked) })}
			{/if}
			{t('status.counts')}
		</p>
	</div>
</section>

<style>
	.banner {
		display: grid;
		grid-template-columns: auto minmax(0, 1fr) auto;
		align-items: center;
		gap: 20px;
		padding: clamp(20px, 3vw, 32px);
		background: var(--surface);
		border: 2px solid var(--line);
		box-shadow: inset 3px 0 0 var(--faint);
	}
	.banner h2 {
		margin: 0;
		font-size: clamp(1.4rem, 3vw, 1.9rem);
	}
	.banner p {
		margin: 6px 0 0;
		color: var(--fg-2);
	}
	/* The state's square dot, as the pills draw it */
	.light {
		width: 16px;
		height: 16px;
		background: var(--faint);
	}
	.open {
		box-shadow: inset 3px 0 0 var(--ok-dot);
	}
	.open .light {
		background: var(--ok-dot);
	}
	.starting,
	.asleep {
		box-shadow: inset 3px 0 0 var(--warn-dot);
	}
	.starting .light {
		background: var(--warn-dot);
	}
	.asleep .light {
		background: var(--warn);
	}
	.down,
	.stale {
		box-shadow: inset 3px 0 0 var(--danger-dot);
	}
	.down .light,
	.stale .light {
		background: var(--danger-dot);
	}
	.loading .light {
		animation: blink 1s steps(2) infinite;
	}
	@keyframes blink {
		50% {
			opacity: 0.3;
		}
	}

	.grid {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 12px;
		margin: 20px 0 0;
	}
	.grid.dim {
		opacity: 0.6;
	}
	/* The launcher's figures: the darkest ground, a 2 px frame */
	.slotted {
		padding: 12px 14px;
		background: var(--side);
		border: 2px solid var(--line);
	}
	.wide {
		grid-column: 1 / -1;
	}
	dt {
		color: var(--muted);
		font-size: 12px;
	}
	dd {
		display: grid;
		gap: 2px;
		margin: 6px 0 0;
		font: 600 24px / 1.1 var(--font-display);
		color: var(--accent-hi);
	}
	dd small {
		color: var(--muted);
		font: 13px/1.4 var(--font-text);
	}
	dd a {
		color: var(--link);
		text-decoration: none;
	}
	dd a:hover {
		text-decoration: underline;
	}
	.checked {
		margin-top: 18px;
		color: var(--faint);
		font-size: 13px;
	}
	@media (max-width: 860px) {
		.grid {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}
	@media (max-width: 560px) {
		.banner {
			grid-template-columns: auto minmax(0, 1fr);
		}
		.banner .btn {
			grid-column: 1 / -1;
		}
		.wide {
			grid-column: 1 / -1;
		}
	}
</style>
