<script lang="ts">
	import { burst as push, material, update, type Look } from '#ui/material.js';
	import { inks } from '#ui/palette.js';
	import { cn } from '#ui/utils.js';

	const TO = { left: 'right', top: 'bottom', bottom: 'top' };

	let { class: className, palette = 'brand', ...look }: Look & { class?: string } = $props();

	let canvas: HTMLCanvasElement;

	const now = (): Look => ({ ...look, palette });

	export function burst() {
		push(canvas);
	}

	$effect(() => update(canvas, now()));
</script>

<canvas
	bind:this={canvas}
	aria-hidden="true"
	data-kind={look.kind}
	class={cn('pointer-events-none absolute inset-0 -z-10 size-full', className)}
	style:--deep="var(--{inks(palette)[0][0]})"
	style:--body="var(--{inks(palette)[1][0]})"
	style:--to={look.flat && TO[look.flat]}
	{@attach material(now)}
></canvas>

<style>
	[data-kind='dither'] {
		image-rendering: pixelated;
	}
	canvas:global([data-bare]) {
		background:
			url(/noise.webp) 0 0 / 180px,
			linear-gradient(
				120deg,
				color-mix(in oklab, var(--deep) 45%, transparent),
				color-mix(in oklab, var(--body) 45%, transparent)
			);
		background-blend-mode: multiply;
		mask: linear-gradient(to var(--to), transparent 30%, #000 80%);
	}
</style>
