<!-- The news: the versions of the changelog and the posts of the devlog, in one list by date. -->
<script lang="ts">
	import PageHead from '$ui/PageHead.svelte';
	import { longDate } from '#lib/dates.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
</script>

<svelte:head>
	<link rel="alternate" type="application/atom+xml" title="Rustcraft devlog" href="/devlog.xml" />
	<link rel="alternate" type="application/atom+xml" title="Rustcraft changelog" href="/changelog.xml" />
</svelte:head>

<PageHead
	title="News"
	kicker="Versions and posts"
	description="Each version of the game and each post of the devlog, the newest first."
>
	<a class="btn" href="/changelog/">Changelog</a>
	<a class="btn" href="/devlog/">Devlog</a>
</PageHead>

<section class="band">
	<div class="wrap">
		{#if data.entries.length === 0}
			<p class="empty">Nothing yet.</p>
		{:else}
			<ol class="entries">
				{#each data.entries as entry (entry.href)}
					<li>
						<a class="entry" href={entry.href}>
							<div class="meta">
								<time datetime={entry.date}>{longDate(entry.date)}</time>
								<span class="tag" class:teal={entry.kind === 'release'} class:gold={entry.kind === 'post'}
									>{entry.kind === 'release' ? 'Version' : 'Devlog'}</span
								>
								{#if entry.draft}<span class="tag gold">Draft</span>{/if}
							</div>
							<h2>{entry.title}</h2>
							{#if entry.kind === 'release'}
								<!-- eslint-disable-next-line svelte/no-at-html-tags: the release notes of the repository -->
								{#if entry.summary}<div class="summary">{@html entry.summary}</div>{/if}
								<p class="more">
									{entry.count}
									{entry.count === 1 ? 'change' : 'changes'} in the changelog
								</p>
							{:else}
								{#if entry.summary}<p class="summary">{entry.summary}</p>{/if}
								<p class="more">Read the post</p>
							{/if}
						</a>
					</li>
				{/each}
			</ol>
		{/if}
	</div>
</section>

<style>
	.empty {
		color: var(--muted);
	}
	.entries {
		display: grid;
		gap: 12px;
		max-width: 820px;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.entry {
		display: grid;
		gap: 6px;
		padding: 18px 22px;
		background: var(--panel);
		border: 1px solid var(--line);
		color: var(--text);
		text-decoration: none;
	}
	.entry:hover {
		border-color: var(--bevel-hi);
	}
	.entry:hover h2 {
		color: var(--gold);
	}
	.meta {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 10px;
	}
	time {
		color: var(--teal);
		font-size: 0.88rem;
	}
	h2 {
		margin: 0;
		font-size: 1.35rem;
	}
	.summary {
		margin: 0;
		max-width: 70ch;
		color: var(--muted);
	}
	.summary :global(p) {
		margin: 0 0 6px;
	}
	.more {
		margin: 4px 0 0;
		color: var(--gold);
		font-weight: 600;
		font-size: 0.92rem;
	}
</style>
