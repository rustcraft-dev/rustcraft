<!--
	A text of the dictionaries (index.ts) in the language of the page, its `code` and its
	[links](address) drawn as such; the links to a page of rustcraft.dev stay in the language.
-->
<script lang="ts">
	import { markup, type Key, type Params } from './index.ts';
	import { localize, t } from './page.ts';

	let { k, params }: { k: Key; params?: Params } = $props();
	const pieces = $derived(markup(t(k, params)));
</script>

{#each pieces as piece, i (i)}{#if piece.code}<code>{piece.text}</code>{:else if piece.href}<a
			href={localize(piece.href)}>{piece.text}</a
		>{:else}{piece.text}{/if}{/each}
