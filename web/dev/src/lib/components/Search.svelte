<!-- The search box: it fetches the index on first use, then matches the titles of the documents
     and of their sections as you type. "/" focuses it, the arrows choose, Enter opens. -->
<script lang="ts">
	import { goto } from '$app/navigation';

	// The prefix of its ids: the layout draws one in the header and one under it on narrow screens.
	let { id = 'search' }: { id?: string } = $props();

	type Entry = { t: string; h: string; k: string; sub?: boolean };
	let index = $state<Entry[] | null>(null);
	let query = $state('');
	let results = $state<Entry[]>([]);
	let active = $state(0);
	let open = $state(false);
	let input: HTMLInputElement;

	async function load() {
		index ??= await (await fetch('/search.json')).json();
		run();
	}

	const fold = (s: string) =>
		s
			.normalize('NFD')
			.replace(/[̀-ͯ]/g, '')
			.toLowerCase();

	function score(e: Entry, q: string): number {
		const n = fold(e.t);
		let best = 0;
		if (n === q) best = 100;
		else if (n.startsWith(q)) best = 80 - n.length / 10;
		else if (n.split(/\s+/).some((w) => w.startsWith(q))) best = 60 - n.length / 10;
		else if (n.includes(q)) best = 40 - n.length / 10;
		// A whole document before one of its sections, among equals
		return best && (e.sub ? best : best + 5);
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
		goto(e.h);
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
		if (ev.key === '/' && !['INPUT', 'TEXTAREA'].includes(target.tagName)) {
			ev.preventDefault();
			input.focus();
		}
	}
</script>

<svelte:window onkeydown={global} />

<div
	class="box"
	role="combobox"
	aria-expanded={open && results.length > 0}
	aria-haspopup="listbox"
	aria-controls="{id}-results"
	aria-owns="{id}-results"
>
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
		placeholder="Search the documentation  /"
		aria-label="Search the documentation"
		aria-autocomplete="list"
		aria-activedescendant={results.length ? `${id}-result-${active}` : undefined}
		autocomplete="off"
		spellcheck="false"
	/>
	{#if open && query.trim()}
		<ul id="{id}-results" role="listbox">
			{#each results as e, i (e.h)}
				<li id="{id}-result-{i}" role="option" aria-selected={i === active}>
					<a
						href={e.h}
						onmousedown={(ev) => {
							ev.preventDefault();
							choose(e);
						}}
						onmouseenter={() => (active = i)}
					>
						<span class="t">{e.t}</span>
						<span class="k">{e.k}</span>
					</a>
				</li>
			{:else}
				<li class="none">{index ? `Nothing is called "${query.trim()}".` : 'Loading…'}</li>
			{/each}
		</ul>
	{/if}
</div>

<style>
	.box {
		position: relative;
	}
	input {
		width: 100%;
		box-sizing: border-box;
		font: inherit;
		font-size: 0.98rem;
		min-height: 40px;
		color: var(--text);
		/* A text field of the game: a sunken slot */
		background: var(--slot);
		border: 0;
		border-radius: 0;
		box-shadow:
			inset 2px 2px 0 var(--bevel-lo),
			inset -2px -2px 0 var(--bevel-hi);
		padding: 7px 12px;
	}
	input::placeholder {
		color: var(--muted);
	}
	input:focus {
		outline: 2px solid var(--gold);
		outline-offset: 0;
	}
	ul {
		position: absolute;
		left: 0;
		right: 0;
		top: calc(100% + 4px);
		margin: 0;
		padding: 4px;
		list-style: none;
		background: var(--panel);
		border: 1px solid var(--bevel-hi);
		box-shadow: 6px 6px 0 rgb(0 0 0 / 0.45);
		z-index: 20;
	}
	li a {
		display: flex;
		align-items: baseline;
		gap: 10px;
		padding: 6px 8px;
		color: var(--text);
		text-decoration: none;
	}
	li[aria-selected='true'] a {
		background: var(--raise);
		color: var(--gold);
	}
	.t {
		flex: 1;
		min-width: 0;
	}
	.k {
		flex: none;
		max-width: 45%;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 0.8rem;
		color: var(--muted);
	}
	.none {
		padding: 8px;
		color: var(--muted);
	}
</style>
