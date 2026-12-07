<script lang="ts">
	import { onMount, type Snippet } from 'svelte';
	import Material from '#ui/components/Material.svelte';
	import type { Look } from '#ui/material.js';

	let {
		edge,
		class: className,
		children,
		...look
	}: Omit<Look, 'flat' | 'zone'> & { edge?: number; class?: string; children: Snippet } = $props();

	let width = $state(0);
	let surface = $state<Material>();
	const narrow = $derived(width > 0 && width < 560);
	const spill = $derived(look.kind === 'contour' ? 0.14 : 0.01);
	const zone = $derived(
		narrow ? 0.35 : Math.min(0.62, (width ? (edge ?? 0) / width : 0.36) + spill)
	);

	onMount(() => surface?.burst());
</script>

<section bind:clientWidth={width} class="@container relative isolate overflow-hidden">
	<Material
		bind:this={surface}
		seed={2}
		{...look}
		flat={edge === undefined ? undefined : narrow ? 'top' : 'left'}
		{zone}
	/>
	<div class={className}>{@render children()}</div>
</section>
