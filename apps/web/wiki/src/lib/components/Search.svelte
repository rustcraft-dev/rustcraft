<!-- The search box: it fetches the index of the page's language on first use (`/search.json` in
     English, `/<code>/search.json` in another), then matches as you type. "/" focuses it, the
     arrows choose, Enter opens. -->
<script lang="ts">
	import { href, inWiki } from '#lib/paths.ts';
	import { goto } from '$app/navigation';
	import { DEFAULT_LANG } from '@rustcraft/ui/i18n/index.ts';
	import { lang, t } from '@rustcraft/ui/i18n/page.ts';

	// The prefix of its ids: the layout draws one in the header and one over the article on
	// narrow screens.
	// `hotkey`: whether / focuses it, when it is shown. `placeholder` and `big`: the box of the
	// home page.
	let {
		id = 'search',
		hotkey = true,
		placeholder,
		big = false
	}: { id?: string; hotkey?: boolean; placeholder?: string; big?: boolean } = $props();
	// The index read, and its language: a page in another language reads its own

	type Entry = { t: string; f?: string; h: string; k: string; i?: string; sub?: boolean; p?: boolean };
	let index = $state<Entry[] | null>(null);
	let indexLang = '';
	let query = $state('');
	let results = $state<Entry[]>([]);
	let active = $state(0);
	let open = $state(false);
	let input: HTMLInputElement;

	async function load() {
		const own = lang();
		if (!index || indexLang !== own) {
			index = await (await fetch(inWiki(own === DEFAULT_LANG ? '/search.json' : `/${own}/search.json`))).json();
			indexLang = own;
		}
		run();
	}

	const fold = (s: string) =>
		s
			.normalize('NFD')
			.replace(/[̀-ͯ]/g, '')
			.toLowerCase();

	function score(e: Entry, q: string): number {
		let best = 0;
		for (const name of [e.t, e.f]) {
			if (!name) continue;
			const n = fold(name);
			if (n === q) best = Math.max(best, 100);
			else if (n.startsWith(q)) best = Math.max(best, 80 - n.length / 10);
			else if (n.split(/\s+/).some((w) => w.startsWith(q))) best = Math.max(best, 60 - n.length / 10);
			else if (n.includes(q)) best = Math.max(best, 40 - n.length / 10);
		}
		// The pages of the side bar first among equals: they are what a question usually wants. A section of a
		// document after every whole page.
		return best && (e.p ? best + 5 : e.sub ? best - 10 : best);
	}

	function run() {
		const q = fold(query.trim());
		if (!index || !q) {
			results = [];
			return;
		}
		results = index
			.map((e) => [score(e, q), e] as const)
			.filter(([s]) => s > 0)
			.sort((a, b) => b[0] - a[0])
			.slice(0, 10)
			.map(([, e]) => e);
		active = 0;
	}

	function choose(e: Entry | undefined) {
		if (!e) return;
		query = '';
		results = [];
		open = false;
		input.blur();
		goto(href(e.h));
	}

	function keydown(ev: KeyboardEvent) {
		if (ev.key === 'ArrowDown') {
			active = Math.min(active + 1, results.length - 1);
			ev.preventDefault();
		} else if (ev.key === 'ArrowUp') {
			active = Math.max(active - 1, 0);
			ev.preventDefault();
		} else if (ev.key === 'Enter') {
			choose(results[active]);
		} else if (ev.key === 'Escape') {
			query = '';
			results = [];
			input.blur();
		}
	}

	function global(ev: KeyboardEvent) {
		const target = ev.target as HTMLElement;
		// Only a box that is shown: the side bar's is hidden on a narrow screen
		if (!hotkey || input.offsetParent === null) return;
		if (ev.key === '/' && !['INPUT', 'TEXTAREA'].includes(target.tagName)) {
			ev.preventDefault();
			input.focus();
		}
	}
</script>

<svelte:window onkeydown={global} />

<div class="box" class:big role="combobox" aria-expanded={open && results.length > 0} aria-haspopup="listbox" aria-controls="{id}-results" aria-owns="{id}-results">
	<input
		bind:this={input}
		bind:value={query}
		oninput={run}
		onfocus={() => {
			open = true;
			load();
		}}
		onblur={() => setTimeout(() => (open = false), 150)}
		onkeydown={keydown}
		type="search"
		placeholder={placeholder ?? t('wiki.search.placeholder')}
		aria-label={t('wiki.search.label')}
		aria-autocomplete="list"
		aria-activedescendant={results.length ? `${id}-result-${active}` : undefined}
		autocomplete="off"
		spellcheck="false"
	/>
	{#if open && query.trim()}
		<ul id="{id}-results" role="listbox">
			{#each results as e, i (i)}
				<li id="{id}-result-{i}" role="option" aria-selected={i === active}>
					<a
						href={href(e.h)}
						onmousedown={(ev) => {
							ev.preventDefault();
							choose(e);
						}}
						onmouseenter={() => (active = i)}
					>
						{#if e.i}<span class="ic" style:background-image="url({inWiki(e.i)})"></span>{:else}<span class="ic"></span>{/if}
						<span class="t">{e.t}</span>
						<span class="k">{e.k}</span>
					</a>
				</li>
			{:else}
				<li class="none">{index ? t('wiki.search.nothing', { query: query.trim() }) : t('wiki.search.loading')}</li>
			{/each}
		</ul>
	{/if}
</div>

<style>
	.box {
		position: relative;
	}
	.big input {
		min-height: 48px;
		font-size: 16px;
		padding: 8px 14px;
	}
	input {
		width: 100%;
		box-sizing: border-box;
		font: 14px var(--font-text);
		min-height: 34px;
		color: var(--fg);
		/* A text field of Braise: sunken, its border cyan under the focus */
		background: var(--side);
		border: 2px solid var(--line);
		border-radius: 0;
		box-shadow: inset 0 2px #0006;
		padding: 4px 10px;
	}
	input::placeholder {
		color: var(--faint);
	}
	input:focus {
		border-color: var(--focus);
		outline: 0;
	}
	ul {
		position: absolute;
		left: 0;
		right: 0;
		top: calc(100% + 4px);
		margin: 0;
		padding: 4px;
		list-style: none;
		background: var(--surface);
		border: 2px solid var(--line);
		box-shadow: 0 8px 24px #0009;
		z-index: 20;
	}
	li a {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 5px 8px;
		color: var(--fg);
		text-decoration: none;
	}
	li[aria-selected='true'] a {
		background: var(--surface-2);
		color: var(--fg-strong);
	}
	.ic {
		width: 24px;
		height: 24px;
		flex: none;
		background-size: contain;
		background-position: center;
		background-repeat: no-repeat;
		image-rendering: pixelated;
	}
	.t {
		flex: 1;
	}
	.k {
		font-size: 0.8rem;
		color: var(--muted);
	}
	.none {
		padding: 8px;
		color: var(--muted);
	}
</style>
