<script lang="ts">
	import { inWiki } from '#lib/paths.ts';
	import ErrorPage from '@rustcraft/ui/ErrorPage.svelte';
	import { SITE } from '@rustcraft/ui/links.ts';
</script>

<ErrorPage origin={SITE} home={inWiki('/')} />
