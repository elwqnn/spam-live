<script lang="ts">
	import { getContext, type Snippet } from 'svelte';
	import CardDetail from '#ui/components/CardDetail.svelte';
	import Bench from '#ui/components/workbench/Card.svelte';
	import { layout } from '#ui/bench.svelte.js';
	import { m } from '$paraglide/messages.js';
	import type { Writes } from '#ui/writes.js';
	import type { cardData } from './data.js';

	let {
		data,
		writes,
		exportImage
	}: {
		data: Awaited<ReturnType<typeof cardData>>;
		writes: Pick<Writes, 'vote'>;
		exportImage?: Snippet;
	} = $props();

	const pane = !!getContext('pane');
	const look = $derived(layout());
	const card = $derived(data.card);
	const catalog = $derived(new Map(data.cards.map((c) => [c.id, c])));
</script>

<svelte:head>
	{#if !pane}
		<title>{card.name ?? card.id} · {m.site_name()}</title>
		{#if card.description}<meta name="description" content={card.description} />{/if}
	{/if}
</svelte:head>

{#snippet top()}
	<Bench {data} {pane} {exportImage} />
{/snippet}

<CardDetail
	{card}
	stats={data.stats}
	versions={data.versions}
	decks={data.decks}
	matchups={data.matchups}
	replay={data.replay}
	{catalog}
	keywords={data.keywords}
	vote={writes.vote}
	top={look === 'editor' ? top : undefined}
	{exportImage}
/>
