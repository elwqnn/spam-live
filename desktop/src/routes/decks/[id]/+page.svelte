<script lang="ts">
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { PinIcon } from '@hugeicons/core-free-icons';
	import { Button } from '@spam-live/ui/components/ui/button/index.js';
	import DeckView from '@spam-live/ui/views/DeckView.svelte';
	import { writes } from '#lib/host.js';
	import { isPinned, togglePinned } from '#lib/workspace.svelte.js';
	import { m } from '#lib/paraglide/messages.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const pinned = $derived(isPinned(data.deck.id));
</script>

<DeckView {data} {writes}>
	{#snippet exportImage()}
		<Button
			variant={pinned ? 'secondary' : 'outline'}
			size="sm"
			aria-pressed={pinned}
			onclick={() => togglePinned(data.deck)}
			><HugeiconsIcon icon={PinIcon} aria-hidden="true" />{m.deck_pin()}</Button
		>
	{/snippet}
</DeckView>
