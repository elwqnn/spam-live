<script lang="ts">
	import type { Schemas } from '#ui';
	import { buttonVariants } from '#ui/components/ui/button/index.js';
	import * as Dialog from '#ui/components/ui/dialog/index.js';
	import { m } from '$paraglide/messages.js';
	import CardArt from './CardArt.svelte';

	let { card }: { card: Schemas['CardBase'] } = $props();

	const name = $derived(card.name ?? card.id);
	let open = $state(false);
	let width = $state(0);
	let closed = $state(0);
</script>

<Dialog.Root
	bind:open
	onOpenChangeComplete={(shown) => {
		if (!shown) closed++;
	}}
>
	<Dialog.Trigger
		aria-label={m.card_zoom({ name })}
		class="block w-full cursor-zoom-in rounded-xs outline-offset-4 focus-visible:outline-2"
	>
		<CardArt {card} interactive />
	</Dialog.Trigger>
	<Dialog.Content
		aria-label={name}
		overlayClass="bg-black/82"
		class="top-0 left-0 grid size-full max-h-none w-full max-w-none translate-x-0 translate-y-0 place-items-center overflow-visible border-0 bg-transparent p-0 text-foreground"
		onclick={(e) => {
			if (e.target === e.currentTarget) open = false;
		}}
	>
		<div class="grain absolute inset-0 opacity-[.01]" aria-hidden="true"></div>
		<div class="lightbox relative" bind:clientWidth={width}>
			{#key closed}
				<CardArt {card} interactive artwork tilt={Math.min(1, (340 / width) ** 2)} />
			{/key}
		</div>
		<Dialog.Close
			class={[buttonVariants({ variant: 'outline', size: 'sm' }), 'absolute top-4 right-4']}
			>{m.close()}</Dialog.Close
		>
	</Dialog.Content>
</Dialog.Root>

<style>
	.lightbox {
		--h: calc(2048 / 1432);
		width: min(
			100% - 2rem,
			(100dvh - 2rem) / var(--h),
			max(100% - 14rem, (100dvh - 7rem) / var(--h))
		);
	}
</style>
