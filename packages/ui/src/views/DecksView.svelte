<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { percent, winRateColor, type Schemas } from '#ui';
	import { art, href, queryHref } from '$host';
	import { ELEMENTS } from '#ui/components/CardBadge.svelte';
	import CardAvatar from '#ui/components/dashboard/CardAvatar.svelte';
	import DeckComments from '#ui/components/DeckComments.svelte';
	import DeckVotes from '#ui/components/DeckVotes.svelte';
	import FilterBar from '#ui/components/FilterBar.svelte';
	import FilterMenu from '#ui/components/FilterMenu.svelte';
	import Time from '#ui/components/Time.svelte';
	import { Badge } from '#ui/components/ui/badge/index.js';
	import { Button, buttonVariants } from '#ui/components/ui/button/index.js';
	import { Input } from '#ui/components/ui/input/index.js';
	import RangeBar from '#ui/components/workbench/RangeBar.svelte';
	import SheetHead from '#ui/components/workbench/SheetHead.svelte';
	import Table, { type Column, type Sort } from '#ui/components/workbench/Table.svelte';
	import { bench, docked, layout } from '#ui/bench.svelte.js';
	import type { Filter } from '#ui/filter.js';
	import { starsPerGame } from '#ui/stars.js';
	import { m } from '$paraglide/messages.js';
	import { getLocale } from '$paraglide/runtime.js';
	import type { Writes } from '#ui/writes.js';
	import type { deckData, decksData, Me } from './data.js';

	type Deck = Schemas['DeckItem'];

	let {
		data,
		writes
	}: {
		data: Awaited<ReturnType<typeof decksData>> & { me: Me | null };
		writes: Pick<Writes, 'vote'>;
	} = $props();

	const look = $derived(layout());
	const dense = $derived(look === 'editor');
	const catalog = $derived(new Map(data.cards.map((c) => [c.id, c])));
	const picked = $derived(
		docked() && bench.picked?.kind === 'deck'
			? String((bench.picked.data as Awaited<ReturnType<typeof deckData>>).deck.id)
			: null
	);
	const reset = { offset: null, before: null };
	const kept = $derived(
		[...page.url.searchParams].filter(([key]) => !['q', 'offset', 'before'].includes(key))
	);
	const elements = (deck: Deck) => [
		...new Set(deck.cards.flatMap((id) => catalog.get(id)?.element ?? []))
	];

	function search(e: SubmitEvent & { currentTarget: HTMLFormElement }) {
		e.preventDefault();
		const q = String(new FormData(e.currentTarget).get('q') ?? '').trim();
		goto(queryHref(page.url, { ...reset, q: [...q].length >= 2 ? q : null }), { reset: false });
	}
	const link = (active: boolean) =>
		buttonVariants({ variant: active ? 'secondary' : 'ghost', size: 'sm' });
	const sorted = (next: Sort) =>
		queryHref(page.url, { ...reset, sort: next.id === 'votes' ? null : next.id });

	const filters: Filter[] = $derived([
		{
			id: 'card',
			label: m.card(),
			default: 'all',
			options: [
				{ value: 'all', label: m.all_cards() },
				...data.cards
					.map((c) => ({ value: c.id, label: c.name ?? c.id }))
					.sort((a, b) => a.label.localeCompare(b.label, getLocale()))
			]
		}
	]);
	const sorts: Filter = $derived({
		id: 'sort',
		label: m.sort(),
		default: 'votes',
		options: [
			{ value: 'votes', label: m.sort_votes() },
			{ value: 'recent', label: m.sort_recent() },
			{ value: 'winrate', label: m.win_rate() },
			{ value: 'stars', label: m.stars_per_game() }
		]
	});

	const columns: Column<Deck>[] = $derived([
		{ id: 'name', label: m.admin_deck(), cell: name, main: true },
		{ id: 'element', label: m.filter_element(), cell: element, class: '@max-3xl/main:hidden' },
		{ id: 'cards', label: m.nav_cards(), cell: faces, class: '@max-md/main:hidden' },
		{ id: 'winrate', label: m.win_rate(), cell: winRate, sort: 'desc', end: true },
		{ id: 'games', label: m.games(), cell: games, end: true, class: '@max-xl/main:hidden' },
		{
			id: 'stars',
			label: m.stars_per_game(),
			cell: stars,
			sort: 'desc',
			end: true,
			class: '@max-2xl/main:hidden'
		},
		{ id: 'votes', label: m.votes(), cell: votes, sort: 'desc', class: '@max-sm/main:hidden' },
		{ id: 'comments', label: m.comments(), cell: comments, class: '@max-4xl/main:hidden' },
		{
			id: 'recent',
			label: m.added(),
			cell: added,
			sort: 'desc',
			end: true,
			class: '@max-4xl/main:hidden'
		}
	]);
</script>

<svelte:head>
	<title>{m.decks_title()} · {m.site_name()}</title>
</svelte:head>

{#snippet element(deck: Deck)}
	<span class="flex w-max gap-1">
		{#each elements(deck) as el (el)}
			{#if Object.hasOwn(ELEMENTS, el)}
				<img
					src={art(`ui/element_${el}.webp`)}
					alt={ELEMENTS[el]()}
					title={ELEMENTS[el]()}
					decoding="async"
					class="size-4.5"
				/>
			{/if}
		{/each}
	</span>
{/snippet}

{#snippet name(deck: Deck)}
	<span class="grid min-w-0">
		<span class="flex min-w-0 items-center gap-2">
			<span class="truncate" title={deck.name}>{deck.name}</span>
			{#if deck.status === 'draft'}<Badge variant="secondary">{m.draft()}</Badge>{/if}
		</span>
		{#if !dense}<span class="truncate text-xs/4 text-muted-foreground" data-private
				>{m.by_author({ name: deck.authorName })}</span
			>{/if}
	</span>
{/snippet}

{#snippet faces(deck: Deck)}
	<span class="flex w-max gap-1">
		{#each deck.cards as id (id)}
			<CardAvatar
				{id}
				card={catalog.get(id)}
				class={[dense ? 'size-4.5' : 'size-7', 'flex-none border'].join(' ')}
			/>
		{/each}
	</span>
{/snippet}

{#snippet winRate(deck: Deck)}
	<span class="flex items-center justify-end gap-3">
		<span style:color={winRateColor(deck.winRate)}>{percent(deck.winRate)}</span>
		<RangeBar games={deck.games} wins={deck.wins} class="w-20 flex-none @max-lg/main:hidden" />
	</span>
{/snippet}

{#snippet games(deck: Deck)}
	<span class="text-muted-foreground">{deck.games}</span>
{/snippet}

{#snippet stars(deck: Deck)}
	<span title={m.games_count({ count: deck.starsGames })}>{starsPerGame(deck.starsPerGame)}</span>
{/snippet}

{#snippet votes(deck: Deck)}
	<DeckVotes {deck} vote={writes.vote} />
{/snippet}

{#snippet comments(deck: Deck)}
	<DeckComments {deck} />
{/snippet}

{#snippet added(deck: Deck)}
	<span class="whitespace-nowrap text-muted-foreground"
		><Time iso={deck.publishedAt ?? deck.createdAt} /></span
	>
{/snippet}

{#snippet toolbar(className: string)}
	<div class={['flex flex-wrap items-center gap-2', className]}>
		{#if data.me}
			<nav class="flex gap-1">
				<a
					class={link(!data.mine)}
					aria-current={data.mine ? undefined : 'page'}
					href={queryHref(page.url, { ...reset, tab: null })}>{m.all_decks()}</a
				>
				<a
					class={link(data.mine)}
					aria-current={data.mine ? 'page' : undefined}
					href={queryHref(page.url, { ...reset, tab: 'mine' })}>{m.my_decks()}</a
				>
			</nav>
		{/if}
		<form
			method="GET"
			role="search"
			class={['w-full sm:w-56', dense && 'sm:w-44']}
			onsubmit={search}
		>
			{#each kept as [key, value], i (i)}<input type="hidden" name={key} {value} />{/each}
			<Input
				type="search"
				name="q"
				maxlength={64}
				class="h-8"
				placeholder={m.search()}
				aria-label={m.search()}
				value={page.url.searchParams.get('q') ?? ''}
			/>
		</form>
		<FilterBar {filters} {reset} />
		<div class="ml-auto flex flex-wrap items-center gap-2">
			<FilterMenu filter={sorts} {reset} />
			{#if dense}<Button size="sm" href={href('/decks/new')}>{m.new_deck()}</Button>{/if}
		</div>
	</div>
{/snippet}

{#snippet table()}
	<Table
		rows={data.decks}
		{columns}
		key={(d) => String(d.id)}
		href={(d) => href(`/decks/${d.id}`)}
		label={m.decks_title()}
		empty={m.no_decks()}
		sort={{ id: data.sort, desc: true }}
		{sorted}
		selected={picked}
		{dense}
	/>
{/snippet}

{#snippet pages(className: string)}
	{#if data.prev || data.next}
		<nav class={['flex justify-between gap-2', className]} aria-label={m.pages()}>
			{#if data.prev}
				<a class={link(false)} href={queryHref(page.url, data.prev)}
					>{data.sort === 'recent' ? m.first_page() : m.previous_page()}</a
				>
			{:else}
				<span></span>
			{/if}
			{#if data.next}
				<a class={link(false)} href={queryHref(page.url, data.next)}>{m.next_page()}</a>
			{/if}
		</nav>
	{/if}
{/snippet}

{#if look === 'sheet'}
	<SheetHead kind="contour" seed={5} class="w-122">
		<h1 class="font-heading text-[32px]/9 font-normal tracking-[-0.02em]">{m.decks_title()}</h1>
		<p class="text-sm/5 text-muted-foreground">{m.decks_intro()}</p>
		{#snippet action()}
			<Button href={href('/decks/new')}>{m.new_deck()}</Button>
		{/snippet}
	</SheetHead>
	{@render toolbar('min-h-14 px-6 py-3')}
	<div>{@render table()}</div>
	{@render pages('px-6 py-3')}
{:else}
	<div class="divide-y">
		<h1 class="sr-only">{m.decks_title()}</h1>
		{@render toolbar('min-h-11 px-3 py-1.5')}
		{@render table()}
		{@render pages('px-3 py-1.5')}
	</div>
{/if}
