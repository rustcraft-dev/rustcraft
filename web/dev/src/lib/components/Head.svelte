<!-- The <title> and description of a page of the site. -->
<script lang="ts">
	let { title, description, path }: { title?: string; description: string; path: string } =
		$props();

	const full = $derived(title ? `${title} – Rustcraft Dev` : 'Rustcraft Dev');
</script>

<svelte:head>
	<title>{full}</title>
	<meta name="description" content={description} />
	<link rel="canonical" href="https://dev.rustcraft.dev{path}" />
	<meta property="og:title" content={full} />
	<meta property="og:description" content={description} />
	<meta property="og:site_name" content="Rustcraft Dev" />
</svelte:head>
