<script lang="ts">
	import { material } from '#ui/material.js';
	import { cn } from '#ui/utils.js';

	let {
		class: className,
		line = 1,
		speed = 1,
		gray = false
	}: { class?: string; line?: number; speed?: number; gray?: boolean } = $props();
</script>

<canvas
	aria-hidden="true"
	class={cn(
		'pointer-events-none absolute inset-0 -z-10 size-full opacity-30 motion-safe:transition-opacity motion-safe:duration-300 [:hover>&]:opacity-35',
		className
	)}
	{@attach material(() => ({ kind: 'lines', weight: line, speed, gray }))}
></canvas>
