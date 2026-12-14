<script lang="ts">
	import { resolve } from '$app/paths';
	import ErrorPage from '$ui/ErrorPage.svelte';
	import { SITE } from '$ui/links.ts';
</script>

<ErrorPage origin={SITE} home={resolve('/')} />
