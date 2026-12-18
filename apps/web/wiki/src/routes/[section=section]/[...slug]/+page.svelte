<!-- A document of a section, written in the Markdown of the repository. -->
<script lang="ts">
	import { REPO } from '@rustcraft/ui/links.ts';
	import { t } from '@rustcraft/ui/i18n/page.ts';
	import Page from '#lib/components/Page.svelte';
	import Markdown from '#lib/components/Markdown.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const doc = $derived(data.doc);
</script>

<Page
	title={doc.title}
	description={doc.description}
	kicker="{t(data.section.title)} · {doc.group}"
	crumbs={[{ name: t(data.section.title), path: `/${data.section.key}/` }]}
>
	<Markdown html={doc.html} />
	<p class="source">
		Written in <a href="{REPO}/blob/main/{doc.path}"><code>{doc.path}</code></a> of the repository.
	</p>
</Page>

<style>
	.source {
		margin-top: 40px;
		padding-top: 14px;
		border-top: 1px solid var(--line);
		color: var(--muted);
		font-size: 0.9rem;
	}
</style>
