<!-- The window New release: a stable release made from a nightly already played. It asks for
     the nightly (the newest by default), the number (the next minor, major or patch), the
     summary, shows the notes that go with it (the fragments of changelog.d/) and what to know
     (protocol, world format, platforms), refuses what the hub would refuse (a patch that changes
     the protocol, a number released already), and asks for the version typed to confirm. -->
<script lang="ts">
	import { untrack } from 'svelte';
	import { Button } from '@ui-sdk/svelte/button';
	import {
		Dialog,
		DialogBackdrop,
		DialogClose,
		DialogContent,
		DialogDescription,
		DialogTitle
	} from '@ui-sdk/svelte/dialog';
	import { toast } from '@ui-sdk/svelte/toast';
	import { messageOf } from '#lib/api/client.ts';
	import type { ForgeRelease, Fragment, NextRelease } from '#lib/api/forge.ts';
	import { short } from '#lib/api/releases.ts';
	import { when } from '#lib/format.ts';
	import { requests } from '#lib/requests.svelte.ts';
	import { allowed, releaseChecks, releaseWord, versionLabel } from '#lib/releases.ts';

	interface Props {
		open: boolean;
		/** The nightlies a release may be made from, newest first. */
		nightlies: ForgeRelease[];
		/** Every release of the Forge: the stable one before is among them. */
		releases: ForgeRelease[];
		next: NextRelease;
		/** Why no release can start now (one is building, GitHub is closed), or null. */
		blocked: string | null;
		ondone?: () => unknown;
	}

	let { open = $bindable(), nightlies, releases, next, blocked, ondone }: Props = $props();

	let from = $state('');
	let version = $state('');
	let summary = $state('');
	let typed = $state('');
	let showNotes = $state(false);
	let error = $state<string | null>(null);
	let busy = $state(false);

	// Each opening starts afresh, on the newest nightly and the next minor version; a new read
	// of the page while it is open changes nothing typed.
	$effect(() => {
		if (!open) return;
		untrack(() => {
			from = nightlies[0]?.version ?? '';
			version = next.minor;
			summary = '';
			typed = '';
			showNotes = false;
			error = null;
		});
	});

	const nightly = $derived(nightlies.find((release) => release.version === from) ?? nightlies[0] ?? null);
	const released = $derived([
		...next.released,
		...releases.filter((release) => release.channel === 'stable' && !release.version.includes('-')).map((release) => release.version)
	]);
	const checks = $derived(nightly ? releaseChecks(version, nightly, releases, released) : []);
	const word = $derived(releaseWord(version));
	const ready = $derived(
		!!nightly && !blocked && allowed(checks) && summary.trim().length > 0 && typed.trim() === word && !busy
	);

	const KINDS: [Fragment['kind'], string][] = [
		['feature', 'New'],
		['fix', 'Fixed'],
		['balance', 'Balance'],
		['perf', 'Faster'],
		['mods', 'Mods']
	];
	const fragments = $derived(next.fragments ?? []);
	const groups = $derived(
		[
			...KINDS.map(([kind, title]) => ({ title, items: fragments.filter((fragment) => fragment.kind === kind) })),
			{
				title: 'Other',
				items: fragments.filter((fragment) => !KINDS.some(([kind]) => kind === fragment.kind))
			}
		].filter((group) => group.items.length > 0)
	);

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		if (!ready || !nightly) return;
		error = null;
		busy = true;
		try {
			await requests.send(
				{
					kind: 'release.start',
					target: version,
					params: { nightly: nightly.version, summary: summary.trim() },
					title: `Release ${word}`,
					description: '',
					confirmLabel: `Build and publish ${word}`
				},
				typed.trim()
			);
			toast.success(`GitHub starts release.yml for ${word}.`, {
				description: 'Its jobs show on this page. At its end, the stable channel lists it and the site is rebuilt.'
			});
			open = false;
			await ondone?.();
		} catch (failure) {
			error = messageOf(failure);
		} finally {
			busy = false;
		}
	}
</script>

<Dialog bind:open>
	<DialogBackdrop />
	<DialogContent class="release-dialog">
		<div class="stack-tight">
			<DialogTitle>New release</DialogTitle>
			<DialogDescription>
				A stable release from a nightly you played: the same code, with its number and its notes. The CI builds every
				platform and publishes it straight to the stable channel.
			</DialogDescription>
		</div>
		<form class="stack" onsubmit={submit}>
			{#if nightlies.length === 0}
				<p class="form-error" role="alert">No nightly in its channel: start one, then make the release from it.</p>
			{:else}
				<fieldset class="choice">
					<legend>From the nightly</legend>
					{#each nightlies as candidate (candidate.version)}
						<button type="button" aria-pressed={candidate.version === nightly?.version} onclick={() => (from = candidate.version)}>
							{versionLabel(candidate.version)}
							<small
								>{short(candidate.sha)} · built {when(candidate.published_at)}{candidate.protocol
									? ` · protocol ${candidate.protocol.id}`
									: ''}</small
							>
						</button>
					{/each}
				</fieldset>
			{/if}

			<fieldset class="choice">
				<legend>Version</legend>
				{#each [[next.minor, 'minor'], ...(next.major ? [[next.major, 'major']] : []), ...(next.patch ? [[next.patch, 'patch']] : [])] as [number, kind] (number)}
					<button
						type="button"
						aria-pressed={version === number}
						onclick={() => {
							version = number;
							typed = '';
						}}
					>
						{versionLabel(number)}<small>{kind} · tag {versionLabel(number)}</small>
					</button>
				{/each}
			</fieldset>

			<div class="stack-tight">
				<label for="release-summary">Summary · the first lines of the version's page</label>
				<textarea
					id="release-summary"
					bind:value={summary}
					rows="3"
					maxlength="600"
					placeholder="One or two sentences on what the version is about."
				></textarea>
			</div>

			<div class="stack-tight">
				<div class="notes-head">
					<span class="label"
						>Notes · {next.fragments === null
							? 'GitHub did not tell the fragments of changelog.d/'
							: `${fragments.length} ${fragments.length === 1 ? 'fragment' : 'fragments'} of changelog.d/`}</span
					>
					{#if fragments.length > 0}
						<Button type="button" onclick={() => (showNotes = !showNotes)}>{showNotes ? 'Hide' : 'Preview the page'}</Button>
					{/if}
				</div>
				{#if showNotes}
					<div class="notes">
						<h4>rustcraft {versionLabel(version)}</h4>
						<p>{summary.trim() || '(the summary goes here)'}</p>
						{#each groups as group (group.title)}
							<h4>{group.title}</h4>
							<ul>
								{#each group.items as fragment (fragment.file)}<li>{fragment.text}</li>{/each}
							</ul>
						{/each}
					</div>
				{:else if groups.length > 0}
					<span class="muted">{groups.map((group) => `${group.title} ${group.items.length}`).join(' · ')}</span>
				{/if}
			</div>

			{#if checks.length > 0}
				<ul class="checks" aria-label="What to know">
					{#each checks as check (check.text)}
						<li data-level={check.level}>{check.level === 'ok' ? '✓' : check.level === 'warn' ? '!' : '✗'} {check.text}</li>
					{/each}
				</ul>
			{/if}

			<div class="stack-tight">
				<label for="release-confirm">Type the version, <code>{word}</code>, to confirm</label>
				<input id="release-confirm" type="text" bind:value={typed} autocomplete="off" spellcheck="false" />
			</div>

			{#if blocked}<p class="form-error" role="alert">{blocked}</p>{/if}
			{#if error}<p class="form-error" role="alert">{error}</p>{/if}

			<div class="dialog-actions">
				<DialogClose>Cancel</DialogClose>
				<Button type="submit" data-variant="solid" disabled={!ready || undefined}>Build and publish {word}</Button>
			</div>
		</form>
	</DialogContent>
</Dialog>

<style>
	:global([data-slot='dialog-content'].release-dialog) {
		width: min(42rem, calc(100% - 2rem));
		max-height: calc(100dvh - 2rem);
		overflow-y: auto;
	}
	fieldset {
		margin: 0;
		padding: 0;
		border: 0;
		min-width: 0;
	}
	legend,
	label,
	.label {
		margin-bottom: 6px;
		padding: 0;
		font-size: var(--size-detail);
		color: var(--muted);
	}
	.choice {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}
	.choice button {
		min-height: 44px;
		padding: 8px 12px;
		text-align: left;
		color: var(--fg);
		font: inherit;
		background: var(--bg);
		border: 2px solid var(--line);
		cursor: pointer;
	}
	.choice button[aria-pressed='true'] {
		color: var(--fg-strong);
		border-color: var(--accent);
		background: var(--mode-ship-bg);
	}
	.choice small {
		display: block;
		font-size: 11px;
		color: var(--muted);
	}
	textarea,
	input {
		width: 100%;
		padding: 8px 10px;
		font: inherit;
		font-size: 16px;
		color: var(--fg);
		background: var(--inset);
		border: 2px solid var(--line-strong);
		border-radius: 0;
	}
	textarea {
		resize: vertical;
	}
	.notes-head {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
		align-items: center;
		justify-content: space-between;
	}
	.notes {
		max-height: 260px;
		overflow-y: auto;
		padding: 12px 14px;
		font-size: 13px;
		color: var(--fg-2);
		background: var(--bg);
		border: 2px solid var(--line-soft);
	}
	.notes h4 {
		margin: 10px 0 4px;
		font-weight: normal;
		font-size: 14px;
		color: var(--fg-strong);
	}
	.notes h4:first-child {
		margin-top: 0;
	}
	.notes p {
		margin: 0 0 8px;
	}
	.notes ul {
		margin: 0;
		padding-left: 18px;
	}
	.checks {
		display: grid;
		gap: 4px;
		margin: 0;
		padding: 0;
		list-style: none;
		font-size: 13px;
	}
	[data-level='ok'] {
		color: var(--ok);
	}
	[data-level='warn'] {
		color: var(--warn);
	}
	[data-level='refuse'] {
		color: var(--danger);
	}
</style>
