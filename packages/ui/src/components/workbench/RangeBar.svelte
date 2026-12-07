<script lang="ts">
	import { cn } from '#ui';
	import { wilson } from '#ui/wilson.js';

	let { games, wins, class: className }: { games: number; wins: number; class?: string } = $props();

	const range = $derived(wilson(wins, games));
	const point = $derived(wins / games);
	const tone = $derived(point > 0.52 ? 'bg-up' : point < 0.48 ? 'bg-down' : 'bg-muted-foreground');
</script>

<span aria-hidden="true" class={cn('ticks relative block h-3', !range && 'hatch', className)}>
	{#if range}
		<span
			class={['absolute top-1 h-1', tone]}
			style:left="{range.low * 100}%"
			style:width="{(range.high - range.low) * 100}%"
		></span>
		<span class="absolute top-0 h-3 w-0.5 bg-foreground" style:left="calc({point} * (100% - 2px))"
		></span>
	{/if}
</span>

<style>
	.ticks {
		--line: color-mix(in oklab, var(--foreground) 10%, transparent);
		--mid: color-mix(in oklab, var(--foreground) 30%, transparent);
	}
	.ticks:not(:global(.hatch)) {
		background:
			linear-gradient(var(--line), var(--line)) 0 50% / 100% 1px no-repeat,
			linear-gradient(var(--line), var(--line)) 0 50% / 1px 4px no-repeat,
			linear-gradient(var(--line), var(--line)) 25% 50% / 1px 4px no-repeat,
			linear-gradient(var(--mid), var(--mid)) 50% 50% / 1px 8px no-repeat,
			linear-gradient(var(--line), var(--line)) 75% 50% / 1px 4px no-repeat,
			linear-gradient(var(--line), var(--line)) 100% 50% / 1px 4px no-repeat;
	}
</style>
