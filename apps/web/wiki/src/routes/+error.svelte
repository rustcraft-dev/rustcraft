<script lang="ts">
	import { inWiki } from '#lib/paths.ts';
	import ErrorPage from '$ui/ErrorPage.svelte';
	import { SITE } from '$ui/links.ts';
</script>

<ErrorPage origin={SITE} home={inWiki('/')} />
