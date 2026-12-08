<script lang="ts">
	import { getContext, type Snippet } from 'svelte';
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
	const card = $derived(data.card);
</script>

<svelte:head>
	{#if !pane}
		<title>{card.name ?? card.id} · {m.site_name()}</title>
		{#if card.description}<meta name="description" content={card.description} />{/if}
	{/if}
</svelte:head>

<Bench {data} look={layout()} {pane} vote={writes.vote} {exportImage} />
