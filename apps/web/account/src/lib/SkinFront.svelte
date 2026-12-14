<!-- The front of a skin of the game, from its 64x64 layout: head, body, arms and legs. -->
<script lang="ts">
	import { asset } from '$app/paths';

	let { skin }: { skin: string } = $props();
	let canvas = $state<HTMLCanvasElement | null>(null);

	$effect(() => {
		if (!canvas) return;
		const context = canvas.getContext('2d');
		if (!context) return;
		const image = new Image();
		image.onload = () => {
			context.imageSmoothingEnabled = false;
			context.clearRect(0, 0, 16, 32);
			const parts: [number, number, number, number, number, number][] = [
				[8, 8, 8, 8, 4, 0], // head
				[40, 8, 8, 8, 4, 0], // hat
				[20, 20, 8, 12, 4, 8], // body
				[44, 20, 4, 12, 0, 8], // right arm
				[36, 52, 4, 12, 12, 8], // left arm
				[4, 20, 4, 12, 4, 20], // right leg
				[20, 52, 4, 12, 8, 20] // left leg
			];
			for (const [sx, sy, w, h, dx, dy] of parts) {
				context.drawImage(image, sx, sy, w, h, dx, dy, w, h);
			}
		};
		// one of static/skins, under the app's prefix
		image.src = asset(`skins/${skin}.png` as Parameters<typeof asset>[0]);
	});
</script>

<canvas bind:this={canvas} width="16" height="32" aria-label="Skin: {skin}"></canvas>

<style>
	canvas {
		width: 48px;
		height: 96px;
		image-rendering: pixelated;
	}
</style>
