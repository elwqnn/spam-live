<script lang="ts">
	import { STEAM_STORE, cn, type Schemas } from '#ui';
	import { sparkPath } from '#ui/views/stats/spark.js';
	import { m } from '$paraglide/messages.js';
	import { getLocale } from '$paraglide/runtime.js';

	let {
		steam,
		online,
		class: className
	}: { steam: Schemas['SteamPlayers'] | null; online?: number; class?: string } = $props();

	const count = (n: number) => new Intl.NumberFormat(getLocale()).format(n);
	const hours = $derived(steam?.hourly.map((h) => h.max ?? null) ?? []);
	const trend = $derived(
		hours.some((v) => v != null)
			? sparkPath(hours, [0, 1.25 * Math.max(1, ...hours.filter((v) => v != null))], 100, 32)
			: ''
	);
	const area = $derived(
		trend.replace(
			/M([\d.]+) ([\d.]+)((?:L[\d.]+ [\d.]+)*)(?:h0)?/g,
			(_, x, y, rest) => `M${x} 32L${x} ${y}${rest}V32Z`
		)
	);
</script>

<section
	aria-labelledby="players-title"
	class={cn('relative isolate flex flex-col gap-3 p-(--gutter)', className)}
>
	<div class="flex items-baseline justify-between gap-3">
		<h2 id="players-title" class="eyebrow text-muted-foreground">
			{m.dashboard_players_title()}
		</h2>
		<a
			class="text-xs text-muted-foreground underline underline-offset-4 transition-colors hover:text-foreground"
			href={STEAM_STORE}
			target="_blank"
			rel="external noopener">{m.steam_data()}</a
		>
	</div>
	<dl class="grid grid-cols-2 gap-4">
		<div class="flex flex-col-reverse gap-1">
			<dt class="text-sm text-muted-foreground">{m.dashboard_players_steam()}</dt>
			<dd class="font-heading text-4xl/none tabular-nums">
				{#if steam?.current}
					{count(steam.current.players)}
				{:else}
					<span class="font-sans text-sm text-muted-foreground">{m.dashboard_players_none()}</span>
				{/if}
			</dd>
		</div>
		{#if online != null}
			<div class="appear flex flex-col-reverse gap-1">
				<dt class="text-sm text-muted-foreground">{m.dashboard_players_site()}</dt>
				<dd class="font-heading text-4xl/none tabular-nums">{count(online)}</dd>
			</div>
		{/if}
	</dl>
	{#if trend}
		<svg
			viewBox="0 0 100 32"
			preserveAspectRatio="none"
			class="pointer-events-none absolute inset-0 -z-10 size-full"
			aria-hidden="true"
		>
			<path d={area} class="fill-foreground/[0.03]" />
			<path
				d={trend}
				fill="none"
				class="stroke-foreground/10"
				stroke-width="1.5"
				stroke-linecap="round"
				stroke-linejoin="round"
				vector-effect="non-scaling-stroke"
			/>
		</svg>
	{/if}
</section>

<style>
	.appear {
		animation: appear 150ms cubic-bezier(0.2, 0, 0, 1);
	}

	@keyframes appear {
		from {
			opacity: 0;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.appear {
			animation: none;
		}
	}
</style>
