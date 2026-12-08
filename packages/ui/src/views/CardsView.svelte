<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { fold, percent, points, winRateColor, type Schemas } from '#ui';
	import { art, href, queryHref } from '$host';
	import { ELEMENTS, RARITIES } from '#ui/components/CardBadge.svelte';
	import FilterBar from '#ui/components/FilterBar.svelte';
	import FilterMenu from '#ui/components/FilterMenu.svelte';
	import RarityMark from '#ui/components/RarityMark.svelte';
	import TierBadge from '#ui/components/TierBadge.svelte';
	import TrendMenu from '#ui/components/TrendMenu.svelte';
	import { buttonVariants } from '#ui/components/ui/button/index.js';
	import { Input } from '#ui/components/ui/input/index.js';
	import RangeBar from '#ui/components/workbench/RangeBar.svelte';
	import SheetHead from '#ui/components/workbench/SheetHead.svelte';
	import Table, { type Column, type Sort } from '#ui/components/workbench/Table.svelte';
	import { bench, docked, layout } from '#ui/bench.svelte.js';
	import { selection, type Filter } from '#ui/filter.js';
	import { m } from '$paraglide/messages.js';
	import { getLocale } from '$paraglide/runtime.js';
	import { TIERS } from '#ui/tier.js';
	import type { cardData, cardsData } from './data.js';

	type Card = Schemas['CardBase'];

	let { data }: { data: Awaited<ReturnType<typeof cardsData>> } = $props();

	const look = $derived(layout());
	const query = $derived(page.url.searchParams);
	const q = $derived(query.get('q') ?? '');
	const elements = $derived(selection(query.get('element')));
	const rarities = $derived(selection(query.get('rarity')).map((r) => `rarity-${r}`));
	const tiers = $derived(selection(query.get('tier')));
	const first = (id: string) => (id === 'order' ? 'asc' : columns.find((c) => c.id === id)?.sort);
	const sort = $derived.by<Sort>(() => {
		const id = first(query.get('sort') ?? '') ? query.get('sort')! : 'order';
		const dir = query.get('dir');
		return { id, desc: dir ? dir === 'desc' : first(id) === 'desc' };
	});
	const stats = $derived(new Map(data.stats.map((s) => [s.card, s])));
	const picked = $derived(
		docked() && bench.picked?.kind === 'card'
			? (bench.picked.data as Awaited<ReturnType<typeof cardData>>).card.id
			: null
	);

	const rank = (list: string[], value: string) => {
		const at = list.indexOf(value);
		return at < 0 ? null : at;
	};
	const values: Record<string, (c: Card) => number | string | null> = {
		order: (c) => c.order,
		name: (c) => c.name ?? c.id,
		tier: (c) => rank(TIERS, stats.get(c.id)?.tier ?? ''),
		element: (c) => rank(Object.keys(ELEMENTS), c.element),
		rarity: (c) => rank(Object.keys(RARITIES), c.rarity),
		hp: (c) => c.hp,
		playRate: (c) => stats.get(c.id)?.playRate ?? null,
		winRate: (c) => stats.get(c.id)?.winRate ?? null,
		games: (c) => stats.get(c.id)?.games ?? null,
		trend: (c) => stats.get(c.id)?.winRateChange ?? null
	};

	const cards = $derived.by(() => {
		const needle = fold(q.trim());
		const value = values[sort.id];
		return data.cards
			.filter(
				(c) =>
					(!elements.length || elements.includes(c.element)) &&
					(!rarities.length || rarities.includes(c.rarity)) &&
					(!tiers.length || tiers.includes(stats.get(c.id)?.tier ?? '')) &&
					(!needle || fold(c.name ?? c.id).includes(needle))
			)
			.sort((a, b) => {
				const [x, y] = [value(a), value(b)];
				if (x === y) return a.order - b.order;
				if (x === null) return 1;
				if (y === null) return -1;
				const diff =
					typeof x === 'string' ? x.localeCompare(String(y), getLocale()) : x - Number(y);
				return sort.desc ? -diff : diff;
			});
	});

	const sorted = (next: Sort) =>
		queryHref(page.url, {
			sort: next.id === 'order' ? null : next.id,
			dir: next.desc === (first(next.id) === 'desc') ? null : next.desc ? 'desc' : 'asc'
		});

	const count = (key: 'element' | 'rarity', value: string) =>
		data.cards.filter((c) => c[key] === value).length;

	const filters: Filter[] = $derived([
		{
			id: 'element',
			label: m.filter_element(),
			multiple: true,
			options: Object.entries(ELEMENTS).map(([value, label]) => ({
				value,
				label: label(),
				count: count('element', value)
			}))
		},
		{
			id: 'rarity',
			label: m.filter_rarity(),
			multiple: true,
			options: Object.entries(RARITIES).map(([key, label]) => ({
				value: key.replace('rarity-', ''),
				label: label(),
				count: count('rarity', key)
			}))
		},
		{
			id: 'tier',
			label: m.filter_tier(),
			multiple: true,
			options: TIERS.map((value) => ({
				value,
				label: m.tier_label({ tier: value }),
				count: data.cards.filter((c) => stats.get(c.id)?.tier === value).length
			}))
		}
	]);

	const columns: Column<Card>[] = $derived([
		{ id: 'name', label: m.card(), cell: name, sort: 'asc', main: true },
		{ id: 'tier', label: m.filter_tier(), cell: tier, sort: 'asc', class: '@max-md/main:hidden' },
		{
			id: 'element',
			label: m.filter_element(),
			cell: element,
			sort: 'asc',
			class: '@max-3xl/main:hidden'
		},
		{
			id: 'rarity',
			label: m.filter_rarity(),
			cell: rarity,
			sort: 'asc',
			class: '@max-2xl/main:hidden'
		},
		{ id: 'hp', label: m.hp(), cell: hp, sort: 'desc', end: true, class: '@max-4xl/main:hidden' },
		{
			id: 'playRate',
			label: m.play_rate(),
			cell: playRate,
			sort: 'desc',
			end: true,
			class: '@max-4xl/main:hidden'
		},
		{ id: 'winRate', label: m.win_rate(), cell: winRate, sort: 'desc', end: true },
		{
			id: 'games',
			label: m.games(),
			cell: games,
			sort: 'desc',
			end: true,
			class: '@max-xl/main:hidden'
		},
		{ id: 'trend', label: m.trend(), cell: trend, sort: 'desc', end: true }
	]);

	const sorts: Filter = $derived({
		id: 'sort',
		label: m.sort(),
		default: 'order',
		options: [
			{ value: 'order', label: m.sort_order() },
			...columns.map((c) => ({ value: c.id, label: c.label }))
		].map((option) => ({ ...option, reset: { dir: null } }))
	});
</script>

<svelte:head>
	<title>{m.cards_title()} · {m.site_name()}</title>
</svelte:head>

{#snippet name(card: Card)}
	<img
		src={art(`avatar/${card.id}.webp`)}
		alt=""
		loading="lazy"
		decoding="async"
		class={[
			`el-${card.element} flex-none rounded-xs border-(--el) bg-(--el)`,
			look === 'editor' ? 'size-4.5 border' : 'size-7 border-2'
		]}
	/>
	<span class="min-w-0 truncate" title={card.name ?? card.id}>{card.name ?? card.id}</span>
{/snippet}

{#snippet tier(card: Card)}
	{@const t = stats.get(card.id)?.tier}
	{#if t}<TierBadge tier={t} />{/if}
{/snippet}

{#snippet element(card: Card)}
	<span class="flex items-center gap-1.5 whitespace-nowrap">
		{#if Object.hasOwn(ELEMENTS, card.element)}
			<img
				src={art(`ui/element_${card.element}.webp`)}
				alt=""
				aria-hidden="true"
				decoding="async"
				class="size-4.5"
			/>
		{/if}
		{ELEMENTS[card.element]?.() ?? card.element}
	</span>
{/snippet}

{#snippet rarity(card: Card)}
	<RarityMark rarity={card.rarity} />
{/snippet}

{#snippet hp(card: Card)}
	{card.hp}
{/snippet}

{#snippet playRate(card: Card)}
	<span class="text-muted-foreground">{percent(stats.get(card.id)?.playRate)}</span>
{/snippet}

{#snippet winRate(card: Card)}
	{@const s = stats.get(card.id)}
	<span class="flex items-center justify-end gap-3">
		<span style:color={winRateColor(s?.winRate)}>{percent(s?.winRate)}</span>
		<RangeBar
			games={s?.games ?? 0}
			wins={s?.wins ?? 0}
			class="w-20 flex-none @max-lg/main:hidden"
		/>
	</span>
{/snippet}

{#snippet games(card: Card)}
	<span class="text-muted-foreground">{stats.get(card.id)?.games ?? 0}</span>
{/snippet}

{#snippet trend(card: Card)}
	{@const change = stats.get(card.id)?.winRateChange}
	{#if change != null}
		<span class={['whitespace-nowrap', change < 0 ? 'text-down' : change > 0 && 'text-up']}
			>{points(change)}</span
		>
	{/if}
{/snippet}

{#snippet toolbar(className: string)}
	<div class={['flex flex-wrap items-center gap-2', className]}>
		<Input
			type="search"
			class={['w-full sm:w-56', look === 'editor' && 'sm:w-44']}
			placeholder={m.search()}
			aria-label={m.search()}
			value={q}
			oninput={(e) =>
				goto(queryHref(page.url, { q: e.currentTarget.value || null }), {
					replace: true,
					reset: false
				})}
		/>
		<FilterBar {filters} />
		<div class="ml-auto flex flex-wrap items-center gap-2">
			<FilterMenu filter={sorts} />
			<TrendMenu />
		</div>
	</div>
{/snippet}

{#snippet table()}
	<Table
		rows={cards}
		{columns}
		key={(c) => c.id}
		href={(c) => href(`/cards/${c.id}`)}
		label={m.cards_title()}
		empty={m.no_cards()}
		{sort}
		{sorted}
		selected={picked}
		dense={look === 'editor'}
	/>
{/snippet}

{#if look === 'sheet'}
	<SheetHead kind="contour" seed={3} class="w-122">
		<h1 class="font-heading text-[32px]/9 font-normal tracking-[-0.02em]">{m.cards_title()}</h1>
		<p class="text-sm/5 text-muted-foreground">{m.cards_intro()}</p>
		{#snippet action()}
			<a
				class={[buttonVariants({ variant: 'outline', size: 'sm' }), 'bg-background']}
				href={href('/stats#tiers')}>{m.tiers_banner_link()}</a
			>
		{/snippet}
	</SheetHead>
	{@render toolbar('min-h-14 px-6 py-3')}
	<div>{@render table()}</div>
{:else}
	<div class="divide-y">
		<h1 class="sr-only">{m.cards_title()}</h1>
		{@render toolbar('min-h-11 px-3 py-1.5')}
		{@render table()}
	</div>
{/if}
