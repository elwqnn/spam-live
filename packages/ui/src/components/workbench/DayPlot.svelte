<script lang="ts">
	import type { Schemas } from '#ui';
	import Material from '#ui/components/Material.svelte';
	import { m } from '$paraglide/messages.js';
	import { getLocale } from '$paraglide/runtime.js';

	let { days, class: className }: { days: Schemas['Overview']['days']; class?: string } = $props();

	const number = new Intl.NumberFormat(getLocale());
	const day = new Intl.DateTimeFormat(getLocale(), {
		day: 'numeric',
		month: 'short',
		timeZone: 'UTC'
	});
	const at = (value: string) => day.format(new Date(value));
	const top = $derived(Math.max(1, ...days.map((d) => d.matches)));
	const labels = $derived(
		days.length ? [0, 1, 2, 3, 4].map((i) => days[Math.round((i * (days.length - 1)) / 4)]) : []
	);
</script>

<figure
	class={[
		'grid grid-cols-[auto_minmax(0,1fr)] grid-rows-[minmax(0,1fr)_auto] gap-x-3 gap-y-1 text-xs/4 tabular-nums',
		className
	]}
	role="img"
	aria-label={m.overview_chart_label()}
>
	<div class="flex flex-col justify-between text-right text-muted-foreground" aria-hidden="true">
		<span>{number.format(top)}</span><span>0</span>
	</div>
	<div
		class="relative isolate flex min-h-20 items-end gap-0.5 overflow-hidden border-b border-l border-foreground/30 px-px"
	>
		<Material
			fixed
			kind="blueprint"
			seed={11}
			levels={0}
			class="size-[calc(100%+0.75rem)] opacity-70"
		/>
		{#each days as d (d.day)}
			<span
				class="min-h-px flex-1 bg-moss transition-colors hover:bg-up"
				style:height="{(d.matches / top) * 96}%"
				title="{at(d.day)}: {m.overview_day({ count: d.matches })}"
			></span>
		{/each}
	</div>
	<p class="col-start-2 flex justify-between text-muted-foreground" aria-hidden="true">
		{#each labels as d (d.day)}<span>{at(d.day)}</span>{/each}
	</p>
</figure>
