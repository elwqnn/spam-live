<script lang="ts">
	import { goto } from '$app/navigation';
	import { href } from '$host';
	import DeckForm from '#ui/components/DeckForm.svelte';
	import { m } from '$paraglide/messages.js';
	import type { Writes } from '#ui/writes.js';
	import type { editDeckData } from './data.js';

	let {
		data,
		writes
	}: { data: Awaited<ReturnType<typeof editDeckData>>; writes: Pick<Writes, 'updateDeck'> } =
		$props();
</script>

<svelte:head>
	<title>{m.edit_deck()} · {m.site_name()}</title>
</svelte:head>

{#key data.deck.id}
	<DeckForm
		title={m.edit_deck()}
		back={{ href: href(`/decks/${data.deck.id}`), label: data.deck.name }}
		cards={data.cards}
		deck={data.deck}
		details={data.details}
		keywords={data.keywords}
		save={async (deck) => {
			await writes.updateDeck(data.deck.id, deck);
			await goto(href(`/decks/${data.deck.id}`), { invalidateAll: true });
		}}
	/>
{/key}
