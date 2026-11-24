<script lang="ts">
	import { percentRange } from '#ui';
	import { wilson } from '#ui/wilson.js';
	import { m } from '$paraglide/messages.js';
	import Tooltip from './Tooltip.svelte';

	let { games, wins, rate }: { games: number; wins?: number; rate?: number | null } = $props();

	const range = $derived(wilson(wins ?? Math.round((rate ?? 0) * games), games));
</script>

{#if range}<Tooltip content={m.win_range_tip()}
		>{#snippet children(tip)}<span
				class="text-xs whitespace-nowrap text-muted-foreground tabular-nums"
				{...tip}><span class="sr-only">{m.win_range()}</span> {percentRange(range)}</span
			>{/snippet}</Tooltip
	>{/if}
