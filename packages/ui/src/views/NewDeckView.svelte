<script lang="ts">
	import { goto } from '$app/navigation';
	import { href } from '$host';
	import DeckForm from '#ui/components/DeckForm.svelte';
	import { m } from '$paraglide/messages.js';
	import type { Writes } from '#ui/writes.js';
	import type { newDeckData } from './data.js';

	let {
		data,
		writes
	}: { data: Awaited<ReturnType<typeof newDeckData>>; writes: Pick<Writes, 'createDeck'> } =
		$props();
</script>

<svelte:head>
	<title>{m.new_deck()} · {m.site_name()}</title>
</svelte:head>

<DeckForm
	title={m.new_deck()}
	text={m.new_deck_text()}
	back={{ href: href('/decks'), label: m.all_decks() }}
	cards={data.cards}
	keywords={data.keywords}
	save={async (deck) => {
		const id = await writes.createDeck(deck);
		await goto(href(`/decks/${id}`), { invalidateAll: true });
	}}
/>
