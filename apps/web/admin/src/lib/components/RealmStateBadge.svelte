<script lang="ts">
	import type { RealmState } from '#lib/api/index.ts';
	import { Pill, type Tone } from '#lib/ui/index.ts';

	let { state }: { state: RealmState } = $props();

	const tones: Record<RealmState, Tone> = {
		running: 'ok',
		starting: 'info',
		stopping: 'info',
		stopped: 'off',
		failed: 'danger',
		archived: 'off'
	};
</script>

<Pill tone={tones[state]}>{state.charAt(0).toUpperCase() + state.slice(1)}</Pill>
