<!--
	The folders of the repository as blocks sized by their lines (a squarified treemap), the
	smallest gathered in one block. Each block names its folder when it has the room, and carries
	its count for the pointer and for screen readers.
-->
<script lang="ts">
	import { en, short } from '#lib/codebase.ts';

	interface Item {
		name: string;
		lines: number;
		color: string;
		/** What the folder holds, shown when the block is large enough. */
		about?: string;
	}
	interface Rect extends Item {
		x: number;
		y: number;
		w: number;
		h: number;
	}

	let { items }: { items: Item[] } = $props();

	let width = $state(0);
	let height = $state(0);

	function squarify(list: Item[], x: number, y: number, w: number, h: number, out: Rect[]) {
		if (!list.length || w <= 0 || h <= 0) return;
		if (list.length === 1) {
			out.push({ ...list[0], x, y, w, h });
			return;
		}
		const total = list.reduce((s, a) => s + a.lines, 0);
		const wide = w >= h;
		const side = wide ? h : w;
		let best = Infinity;
		let i = 1;
		for (; i <= list.length; i++) {
			const row = list.slice(0, i);
			const sum = row.reduce((s, a) => s + a.lines, 0);
			const len = (sum / total) * (wide ? w : h);
			const worst = Math.max(
				...row.map((a) => {
					const l = (a.lines / sum) * side;
					return Math.max(len / l, l / len);
				})
			);
			if (worst > best) break;
			best = worst;
		}
		i--;
		const row = list.slice(0, i);
		const sum = row.reduce((s, a) => s + a.lines, 0);
		const len = (sum / total) * (wide ? w : h);
		let o = 0;
		for (const a of row) {
			const l = (a.lines / sum) * side;
			out.push(wide ? { ...a, x, y: y + o, w: len, h: l } : { ...a, x: x + o, y, w: l, h: len });
			o += l;
		}
		if (wide) squarify(list.slice(i), x + len, y, w - len, h, out);
		else squarify(list.slice(i), x, y + len, w, h - len, out);
	}

	// Dark text on a light block, light text on a dark one
	function ink(color: string): string {
		const m = /^#([0-9a-f]{6})$/i.exec(color);
		if (!m) return 'var(--accent-fg)';
		const n = parseInt(m[1], 16);
		const lum = (0.2126 * (n >> 16) + 0.7152 * ((n >> 8) & 255) + 0.0722 * (n & 255)) / 255;
		return lum > 0.45 ? 'var(--accent-fg)' : 'var(--fg-strong)';
	}

	const rects = $derived.by(() => {
		const out: Rect[] = [];
		squarify(
			items.filter((i) => i.lines > 0),
			0,
			0,
			width,
			height,
			out
		);
		return out;
	});
</script>

<ul class="tree" bind:clientWidth={width} bind:clientHeight={height} aria-label="Folders by lines">
	{#each rects as r (r.name)}
		<li
			style:left="{r.x}px"
			style:top="{r.y}px"
			style:width="{r.w}px"
			style:height="{r.h}px"
			style:background={r.color}
			style:color={ink(r.color)}
			title="{r.name}: {en(r.lines)} lines"
		>
			{#if r.w > 70 && r.h > 40}
				<b>{r.name}</b>
				<span
					>{short(r.lines)}{#if r.about && r.w > 150 && r.h > 64}{' · '}{r.about}{/if}</span
				>
			{:else}
				<span class="visually-hidden">{r.name}: {en(r.lines)} lines</span>
			{/if}
		</li>
	{/each}
</ul>

<style>
	.tree {
		position: relative;
		list-style: none;
		margin: 0;
		padding: 0;
		height: clamp(320px, 44vw, 460px);
		border: 2px solid var(--line);
		background: var(--side);
		overflow: hidden;
	}
	li {
		position: absolute;
		border: 2px solid var(--bg);
		padding: 8px;
		overflow: hidden;
		color: var(--accent-fg);
		line-height: 1.2;
	}
	b {
		display: block;
		font-weight: 400;
		font-size: clamp(13px, 1.5vw, 18px);
	}
	span {
		font-size: 13px;
	}
</style>
