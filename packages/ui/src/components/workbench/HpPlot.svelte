<script lang="ts">
	import type { Schemas } from '#ui';
	import Material from '#ui/components/Material.svelte';
	import { sparkPath } from '#ui/views/stats/spark.js';
	import { m } from '$paraglide/messages.js';

	let {
		match,
		title = m.hp_curve(),
		axis = true,
		class: className
	}: { match: Schemas['MyMatch']; title?: string; axis?: boolean; class?: string } = $props();

	const hp = $derived(match.hp);
	const top = $derived(Math.max(1, ...hp.flatMap((p) => [p.mine, p.opponent])));
	const series = [
		['opponent', 'text-down', m.hp_opponent],
		['mine', 'text-up', m.hp_mine]
	] as const;
	const line = (key: 'mine' | 'opponent') =>
		sparkPath(
			hp.map((p) => p[key]),
			[0, top],
			100,
			100
		);
	const ticks = $derived(
		hp.length ? [...new Set([hp[0], hp[Math.floor(hp.length / 2)], hp[hp.length - 1]])] : []
	);
</script>

<figure class={['flex flex-col gap-2', className]}>
	<figcaption class="flex items-center gap-3 text-xs/4">
		<span class="min-w-0 flex-1 truncate text-muted-foreground">{title}</span>
		{#each series.toReversed() as [key, tone, label] (key)}
			<span class={tone}>{label()}<span class="sr-only"> {hp.at(-1)?.[key]}</span></span>
		{/each}
	</figcaption>
	<div
		class="relative isolate min-h-20 flex-1 overflow-hidden border-b border-l border-foreground/30"
	>
		<Material
			fixed
			kind="blueprint"
			palette={match.result === 'draw' ? 'brand' : match.result}
			seed={11}
			levels={0}
			class="size-[calc(100%+0.75rem)] opacity-70"
		/>
		{#if hp.length}
			<svg
				viewBox="0 0 100 100"
				preserveAspectRatio="none"
				class="absolute inset-0 size-full"
				aria-hidden="true"
			>
				{#each series as [key, tone] (key)}
					<path
						d={line(key)}
						fill="none"
						class={tone}
						stroke="currentColor"
						stroke-width="1.5"
						stroke-linejoin="round"
						vector-effect="non-scaling-stroke"
					/>
				{/each}
			</svg>
		{:else}
			<p class="absolute inset-0 grid place-items-center text-xs text-muted-foreground">
				<span class="bg-background px-1">{m.replay_list_none()}</span>
			</p>
		{/if}
	</div>
	{#if axis && ticks.length}
		<p class="flex justify-between text-xs/4 text-muted-foreground tabular-nums" aria-hidden="true">
			{#each ticks as p (p.turn)}<span>{m.bench_turn({ n: p.turn })}</span>{/each}
		</p>
	{/if}
</figure>
