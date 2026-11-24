<script lang="ts">
	import PinButton from '@spam-live/ui/components/PinButton.svelte';
	import DeckView from '@spam-live/ui/views/DeckView.svelte';
	import { writes } from '#lib/host.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
</script>

<DeckView {data} {writes}>
	{#snippet exportImage()}
		<PinButton deck={data.deck} />
	{/snippet}
</DeckView>
