<script lang="ts">
	import type { Snippet } from 'svelte';
	import Material from '#ui/components/Material.svelte';
	import type { Look } from '#ui/material.js';
	import { cn } from '#ui/utils.js';

	let {
		action,
		class: className,
		children,
		...look
	}: Look & { action?: Snippet; class?: string; children: Snippet } = $props();
</script>

<div class="flex min-h-26 max-sm:flex-wrap">
	<div
		class={cn(
			'flex min-w-0 flex-none flex-col justify-center gap-1 px-6 py-4 max-sm:w-full sm:max-w-[75%]',
			className
		)}
	>
		{@render children()}
	</div>
	<div
		class="relative isolate flex min-h-16 min-w-0 flex-1 items-center justify-end overflow-hidden pr-6"
	>
		<Material fixed {...look} flat="left" zone={-0.1} class="opacity-60 grayscale" />
		{@render action?.()}
	</div>
</div>
