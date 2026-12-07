<script lang="ts">
	import type { Snippet } from 'svelte';
	import { page } from '$app/state';
	import { queryHref, type PageData } from '$host';
	import FilterMenu from '#ui/components/FilterMenu.svelte';
	import VersionSelect from '#ui/components/VersionSelect.svelte';
	import Bench from '#ui/components/workbench/Stats.svelte';
	import type { Filter } from '#ui/filter.js';
	import { layout } from '#ui/bench.svelte.js';
	import { RANK_TOPS, STAR_BRACKETS, starLabel } from '#ui/stars.js';
	import { buttonVariants } from '#ui/components/ui/button/index.js';
	import { m } from '$paraglide/messages.js';
	import Counters from './stats/Counters.svelte';
	import Duos from './stats/Duos.svelte';
	import History from './stats/History.svelte';
	import Pace from './stats/Pace.svelte';
	import Tox from './stats/Tox.svelte';
	import type { statsData } from './data.js';

	let {
		data,
		exportImage
	}: { data: Awaited<ReturnType<typeof statsData>>; exportImage?: Snippet } = $props();

	const catalog = $derived(new Map(data.cards.map((c) => [c.id, c])));
	const tabs = [
		['meta', m.stats_tab_meta],
		['counters', m.stats_tab_counters],
		['duos', m.stats_tab_duos],
		['tox', m.stats_tab_tox],
		['length', m.stats_tab_length],
		['trends', m.stats_tab_trends]
	] as const;
	const stars: Filter = $derived({
		id: 'minStars',
		label: m.stars_filter(),
		default: 'all',
		options: [
			{ value: 'all', label: m.stars_all() },
			...STAR_BRACKETS.map((b) => ({
				value: String(b),
				label: starLabel(b, (page.data as PageData).names?.ranks)
			}))
		]
	});
	const tops: Filter = $derived({
		id: 'maxRank',
		label: m.rank_filter(),
		default: 'all',
		options: [
			{ value: 'all', label: m.rank_all() },
			...RANK_TOPS.map((top) => ({ value: String(top), label: m.rank_top({ top }) }))
		]
	});
	const label = $derived(tabs.find(([key]) => key === data.tab)?.[1]() ?? '');
	const link = (active: boolean) =>
		buttonVariants({ variant: active ? 'secondary' : 'ghost', size: 'sm' });
</script>

<svelte:head>
	<title>{label} · {m.stats_title()} · {m.site_name()}</title>
</svelte:head>

{#snippet nav()}
	<nav aria-label={m.stats_tabs()} class="flex flex-wrap gap-1">
		{#each tabs as [key, name] (key)}
			<a
				class={link(data.tab === key)}
				aria-current={data.tab === key ? 'page' : undefined}
				href={queryHref(page.url, { tab: key === 'meta' ? null : key })}>{name()}</a
			>
		{/each}
	</nav>
{/snippet}

{#snippet filters()}
	{#if data.tab === 'trends'}
		<span class="text-sm text-muted-foreground">{m.all_versions()}</span>
	{:else}
		<div role="group" aria-label={m.filters()} class="flex flex-wrap items-center gap-2">
			<VersionSelect versions={data.versions} />
			<FilterMenu filter={stars} selected={data.minStars?.toString() ?? null} />
			<FilterMenu filter={tops} selected={data.maxRank?.toString() ?? null} />
		</div>
	{/if}
{/snippet}

{#snippet body()}
	{#if data.tab === 'counters'}
		<Counters data={data.counters} against={data.against} cards={data.cards} {catalog} />
	{:else if data.tab === 'duos'}
		<Duos data={data.duos} stats={data.stats} {catalog} />
	{:else if data.tab === 'tox' && data.tox}
		<Tox data={data.tox} />
	{:else if data.tab === 'length' && data.pace}
		<Pace data={data.pace} {catalog} />
	{:else if data.tab === 'trends' && data.history}
		<History data={data.history} />
	{/if}
{/snippet}

<Bench {data} look={layout()} {catalog} {exportImage} tabs={nav} {filters} {body} />
