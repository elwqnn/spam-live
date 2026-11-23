<script lang="ts">
	import { onMount } from 'svelte';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { PinIcon } from '@hugeicons/core-free-icons';
	import type { Schemas } from '#ui';
	import { Button } from '#ui/components/ui/button/index.js';
	import { isPinned, restore, togglePinned } from '#ui/workspace.svelte.js';
	import { m } from '$paraglide/messages.js';

	let { deck }: { deck: Schemas['DeckDetail'] } = $props();

	const pinned = $derived(isPinned(deck.id));

	onMount(restore);
</script>

<Button
	variant={pinned ? 'secondary' : 'outline'}
	size="sm"
	aria-pressed={pinned}
	onclick={() => togglePinned(deck)}
	><HugeiconsIcon icon={PinIcon} aria-hidden="true" />{m.deck_pin()}</Button
>
