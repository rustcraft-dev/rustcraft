<script lang="ts">
	import { href } from '#lib/paths.ts';
	import ErrorPage from '@rustcraft/ui/ErrorPage.svelte';
	import { SITE } from '@rustcraft/ui/links.ts';
</script>

<ErrorPage origin={SITE} home={href('/')} />
