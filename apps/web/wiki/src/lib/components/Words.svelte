<!--
	A text of the dictionaries with things of the page in it: each `{name}` of `text` is drawn by
	the snippet of that name (a link to an item, a code), the rest as words. The values of a text
	that are only words are filled before, by `t(key, params)`.
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { pieces } from '@rustcraft/ui/i18n/index.ts';

	let { text, ...parts }: { text: string; [name: string]: Snippet | string } = $props();
	const shown = $derived(pieces(text));
	const part = (name: string) => parts[name] as Snippet | undefined;
</script>

{#each shown as piece, i (i)}{#if 'name' in piece}{@const snippet = part(piece.name)}{#if snippet}{@render snippet()}{:else}{`{${piece.name}}`}{/if}{:else}{piece.text}{/if}{/each}
