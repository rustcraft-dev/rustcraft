<!-- A page written in the Markdown of the repository, rendered at the build (#lib/server/docs.ts):
     the player guide and the documents of the sections. -->
<script lang="ts">
	let { html }: { html: string } = $props();
</script>

<!-- The Markdown of the repository: no visitor's text reaches it. -->
<!-- eslint-disable-next-line svelte/no-at-html-tags -->
<div class="doc">{@html html}</div>

<style>
	.doc :global(h2) {
		margin: 40px 0 12px;
		scroll-margin-top: calc(var(--header-h) + 12px);
	}
	.doc :global(h3) {
		margin: 28px 0 8px;
		scroll-margin-top: calc(var(--header-h) + 12px);
	}
	.doc :global(h4) {
		margin: 20px 0 6px;
		scroll-margin-top: calc(var(--header-h) + 12px);
	}
	.doc :global(p),
	.doc :global(ul),
	.doc :global(ol),
	.doc :global(blockquote) {
		max-width: 78ch;
	}
	.doc :global(li + li) {
		margin-top: 4px;
	}
	.doc :global(.wide) {
		margin: 12px 0 20px;
	}
	.doc :global(table) {
		margin: 0;
		font-size: 0.94rem;
	}
	.doc :global(th),
	.doc :global(td) {
		padding: 6px 10px;
		vertical-align: top;
	}
	.doc :global(pre) {
		background: var(--panel);
		border: 1px solid var(--line);
		padding: 10px 12px;
		overflow-x: auto;
		font-size: 0.9rem;
		line-height: 1.45;
	}
	.doc :global(pre code) {
		background: none;
		border: none;
		padding: 0;
	}
	.doc :global(blockquote) {
		margin: 12px 0;
		padding: 4px 16px;
		border-left: 3px solid var(--focus);
		background: var(--surface);
	}
	.doc :global(img) {
		max-width: 100%;
		height: auto;
	}
	.doc :global(hr) {
		border: 0;
		border-top: 1px solid var(--line);
		margin: 28px 0;
	}
</style>
