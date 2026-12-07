<script lang="ts">
	import { untrack, type Snippet } from 'svelte';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { ArrowRight01Icon, Cancel01Icon } from '@hugeicons/core-free-icons';
	import { page } from '$app/state';
	import { movers, percent, points, type CardMap, type Schemas } from '#ui';
	import { href } from '$host';
	import { bench, suggest, type Layout } from '#ui/bench.svelte.js';
	import { tierCards } from '#ui/tier.js';
	import type { statsData } from '#ui/views/data.js';
	import MetaMap from '#ui/views/stats/MetaMap.svelte';
	import Strength from '#ui/views/stats/Strength.svelte';
	import { m } from '$paraglide/messages.js';
	import { getLocale } from '$paraglide/runtime.js';
	import Art from './Art.svelte';
	import DayPlot from './DayPlot.svelte';
	import Hero from './Hero.svelte';
	import SheetHead from './SheetHead.svelte';
	import TierBoard from './TierBoard.svelte';

	let {
		data,
		look,
		catalog,
		exportImage,
		tabs,
		filters,
		body
	}: {
		data: Awaited<ReturnType<typeof statsData>>;
		look: Layout;
		catalog: CardMap;
		exportImage?: Snippet;
		tabs: Snippet;
		filters: Snippet;
		body: Snippet;
	} = $props();

	type Stat = Schemas['CardStats'];

	const number = new Intl.NumberFormat(getLocale());

	const meta = $derived(data.tab === 'meta' ? data.overview : null);
	const changes = $derived(movers(data.stats));
	const some = $derived(changes.rising.length + changes.falling.length > 0);
	const counts = $derived(
		meta
			? [
					[m.overview_matches(), number.format(meta.matches)] as const,
					[m.overview_players(), number.format(meta.players)] as const,
					[m.overview_decks(), number.format(meta.decks)] as const
				]
			: []
	);
	const plots = [
		['days', m.overview_chart],
		['map', m.metamap_title],
		['played', m.strength_title]
	] as const;

	const filtered = $derived(
		['version', 'minStars', 'maxRank'].some((key) => page.url.searchParams.has(key))
	);

	let all = $state(false);
	let shown = $state<string | null>(null);
	let plot = $state<(typeof plots)[number][0]>('days');

	const nameOf = (s: Stat) => catalog.get(s.card)?.name ?? s.card.slice(0, 8);
	const change = (s: Stat) => points(s.winRateChange ?? 0);
	const tone = (s: Stat) => ((s.winRateChange ?? 0) < 0 ? 'text-down' : 'text-up');

	$effect(() => {
		const top = tierCards(data.stats, 'S')[0]?.card;
		if (!top || look === 'sheet' || untrack(() => bench.picked)) return;
		untrack(() => suggest(href(`/cards/${top}`)));
	});

	$effect(() => {
		if (look !== 'editor' || !meta) return;
		untrack(() => (bench.tray = tray));
		return () => {
			bench.tray = null;
		};
	});
</script>

{#snippet mover(s: Stat)}
	<li class="flex min-w-0 flex-col">
		<Art
			id={s.card}
			card={catalog.get(s.card)}
			size="122px"
			class={look === 'editor' ? 'aspect-5/6' : 'aspect-square'}
		/>
		<div class="flex flex-1 flex-col gap-0.5 plate border-t-0 p-2 tabular-nums">
			<a
				class={[
					'wrap-break-word hover:underline',
					look === 'editor' ? 'text-xs/4' : 'text-[13px]/4.5'
				]}
				href={href(`/cards/${s.card}`)}>{nameOf(s)}</a
			>
			<p class={['mt-auto text-sm/5 font-medium', tone(s)]}>{change(s)}</p>
			<p class="text-xs/4 text-muted-foreground">
				{percent(s.winRate)}{#if look !== 'editor'}, {m.games_count({ count: s.games })}{/if}
			</p>
		</div>
	</li>
{/snippet}

{#snippet group(label: string, list: Stat[], down: boolean)}
	{#if list.length}
		<div class="flex min-w-0 flex-1 flex-col gap-2.5">
			<h3
				class={[
					'w-fit plate px-2.5 py-1 text-[13px]/4.5 font-medium',
					down ? 'text-down' : 'text-up'
				]}
			>
				{label}
			</h3>
			<ul class="grid flex-1 grid-cols-3 gap-2.5 pl-1">
				{#each list.slice(0, 3) as s (s.card)}{@render mover(s)}{/each}
			</ul>
		</div>
	{/if}
{/snippet}

{#snippet groups(up: string, down: string)}
	{#if some}
		<div class="flex min-w-0 flex-1 gap-5 @max-sm:flex-col">
			{@render group(up, changes.rising, false)}
			{@render group(down, changes.falling, true)}
		</div>
	{:else}
		<p class="m-6 w-fit plate px-3 py-2 text-sm text-muted-foreground">{m.bench_changed_none()}</p>
	{/if}
{/snippet}

{#snippet allChanges()}
	<div class="grid border-t @xl/main:grid-cols-2 @xl/main:divide-x">
		{#each [changes.rising, changes.falling] as list, at (at)}
			<ul class="min-w-0 divide-y">
				{#each list as s (s.card)}
					<li class="flex h-8 items-center gap-3 px-6 text-[13px] tabular-nums">
						<a class="min-w-0 flex-1 truncate hover:underline" href={href(`/cards/${s.card}`)}
							>{nameOf(s)}</a
						>
						<span class="text-xs text-muted-foreground">{percent(s.winRate)}</span>
						<span class={['w-20 text-right font-medium', tone(s)]}>{change(s)}</span>
					</li>
				{/each}
			</ul>
		{/each}
	</div>
{/snippet}

{#snippet toggle()}
	<button
		type="button"
		class={[
			'w-fit text-left underline-offset-4 outline-none hover:underline focus-visible:ring-2 focus-visible:ring-ring',
			look !== 'editor' && 'text-sm/5'
		]}
		aria-expanded={all}
		onclick={() => (all = !all)}>{all ? m.bench_see_less() : m.bench_see_changes()}</button
	>
{/snippet}

{#snippet disclosure(key: string, label: string)}
	<button
		type="button"
		class="flex h-12 w-full items-center gap-3 px-6 text-left text-sm font-medium outline-none hover:bg-row focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
		aria-expanded={shown === key}
		onclick={() => (shown = shown === key ? null : key)}
		><HugeiconsIcon
			icon={ArrowRight01Icon}
			aria-hidden="true"
			class={['size-4 transition-transform', shown === key && 'rotate-90'].join(' ')}
		/>{label}</button
	>
{/snippet}

{#snippet drawing(key: string, className: string)}
	{#if key === 'days'}
		{#if meta}<DayPlot days={meta.days} class={className} />{/if}
	{:else if key === 'map'}
		<MetaMap data={data.stats} {catalog} />
	{:else}
		<Strength data={data.stats} {catalog} />
	{/if}
{/snippet}

{#snippet tray()}
	<div class="flex h-7.5 flex-none border-b bg-card text-xs">
		{#each plots as [key, label] (key)}
			<button
				type="button"
				class="border-r px-3 text-muted-foreground outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset aria-pressed:bg-background aria-pressed:text-foreground"
				aria-pressed={plot === key}
				onclick={() => (plot = key)}>{label()}</button
			>
		{/each}
		<button
			type="button"
			class="ml-auto flex w-8 items-center justify-center text-muted-foreground outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
			aria-label={m.bench_close()}
			onclick={() => (bench.low = false)}
			><HugeiconsIcon icon={Cancel01Icon} aria-hidden="true" class="size-3" /></button
		>
	</div>
	<div class="min-h-0 flex-1 overflow-y-auto">{@render drawing(plot, 'h-full px-3 py-2.5')}</div>
{/snippet}

{#snippet toolbar(className: string)}
	<div class={['flex flex-wrap items-center gap-x-4 gap-y-2', className]}>
		{@render tabs()}
		<div class="ml-auto">{@render filters()}</div>
	</div>
{/snippet}

{#snippet heading(className: string)}
	<h1 class={['font-heading text-[32px]/9 font-normal tracking-[-0.02em]', className]}>
		{m.stats_title()}
	</h1>
{/snippet}

{#if look === 'sheet'}
	<SheetHead kind="contour" seed={2} class="w-122">
		{@render heading('')}
		<p class="text-sm/5 text-muted-foreground">{m.stats_intro()}</p>
	</SheetHead>
	{@render toolbar('min-h-14 px-6 py-3')}
	{#if meta}
		<div>
			<Hero
				kind="dither"
				seed={45}
				weight={1.2}
				edge={204}
				class="flex min-h-69 gap-6 px-6 py-5 @max-2xl:flex-col"
			>
				<div class="flex w-43 flex-none flex-col">
					<h2 class="font-heading text-[22px]/7 tracking-[-0.015em]">{m.bench_changed()}</h2>
					<p class="text-xs/4 text-muted-foreground">{m.bench_changed_text()}</p>
					{#if some}<div class="pt-2">{@render toggle()}</div>{/if}
					<dl class="mt-auto divide-y pt-4 text-[13px]/4.5 tabular-nums">
						{#each counts as [label, value] (label)}
							<div class="flex gap-3 py-1.5">
								<dt class="flex-1 text-muted-foreground">{label}</dt>
								<dd class="font-medium">{value}</dd>
							</div>
						{/each}
					</dl>
				</div>
				{@render groups(m.bench_rising(), m.bench_falling())}
			</Hero>
			{#if all}{@render allChanges()}{/if}
			<div class="band border-t" aria-hidden="true"></div>
		</div>
		<div class="flex min-h-19 flex-wrap items-center gap-4 px-6 py-3">
			<div class="min-w-0 flex-1">
				<h2 class="font-heading text-[22px]/7 tracking-[-0.015em]">{m.tiers_title()}</h2>
				<p class="text-[13px]/4.5 text-muted-foreground">{m.tiers_text()}</p>
			</div>
			{#if data.stats.length}{@render exportImage?.()}{/if}
		</div>
		<section id="tiers" aria-label={m.tiers_title()}>
			<TierBoard data={data.stats} {catalog} size="lg" />
		</section>
		{#each plots as [key, label] (key)}
			<div>
				{@render disclosure(key, label())}
				{#if shown === key}
					<div class="border-t">{@render drawing(key, 'h-44 px-6 py-4')}</div>
				{/if}
			</div>
		{/each}
	{:else}
		{@render body()}
	{/if}
{:else}
	<div class="divide-y">
		<div class="flex min-h-11 items-center px-3 py-1.5">
			<h1 class="sr-only">{m.stats_title()}</h1>
			{@render tabs()}
		</div>
		<div class="flex min-h-11 flex-wrap items-center gap-x-4 gap-y-2 px-4 py-1.5">
			{@render filters()}
			{#if filtered}
				<p class="ml-auto flex gap-3 text-xs/4 text-muted-foreground tabular-nums">
					{#each counts.filter((_, i) => i !== 1) as [label, value] (label)}
						<span>{value} {label.toLocaleLowerCase(getLocale())}</span>
					{/each}
				</p>
			{/if}
		</div>
		{#if meta}
			<Hero kind="contour" class="flex min-h-64 p-4">
				{@render groups(m.bench_rising(), m.bench_falling())}
			</Hero>
			{#if some}
				<section>
					<div class="flex items-center px-3 py-1.5">{@render toggle()}</div>
					{#if all}{@render allChanges()}{/if}
				</section>
			{/if}
			<section id="tiers">
				<div class="dense-head h-auto min-h-7 flex-wrap gap-y-1">
					<h2 class="flex-1">{m.tiers_title()}</h2>
					<span title={m.tiers_text()}>{m.bench_adjusted()}</span>
					{#if data.stats.length}{@render exportImage?.()}{/if}
				</div>
				<TierBoard data={data.stats} {catalog} size="sm" />
			</section>
		{:else}
			{@render body()}
		{/if}
	</div>
{/if}
