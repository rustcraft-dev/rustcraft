<script lang="ts">
	import { resolve } from '$app/paths';
	import ErrorPage from '@rustcraft/ui/ErrorPage.svelte';
	import { SITE } from '@rustcraft/ui/links.ts';
</script>

<ErrorPage origin={SITE} home={resolve('/')} />
