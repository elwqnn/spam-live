<script lang="ts">
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { Cancel01Icon } from '@hugeicons/core-free-icons';
	import { page } from '$app/state';
	import { formatChange, percent, percentRange, points, winRateColor, type Card } from '#ui';
	import { href } from '$host';
	import { ELEMENTS, RARITIES } from '#ui/components/CardBadge.svelte';
	import CardAvatar from '#ui/components/dashboard/CardAvatar.svelte';
	import Material from '#ui/components/Material.svelte';
	import Time from '#ui/components/Time.svelte';
	import TierBadge from '#ui/components/TierBadge.svelte';
	import ToxIcon from '#ui/components/ToxIcon.svelte';
	import { Button } from '#ui/components/ui/button/index.js';
	import { bench } from '#ui/bench.svelte.js';
	import { wilson } from '#ui/wilson.js';
	import type { cardData, dashboardData, deckData } from '#ui/views/data.js';
	import { minutes, RESULTS } from '#ui/results.js';
	import { m } from '$paraglide/messages.js';
	import { getLocale } from '$paraglide/runtime.js';
	import Art from './Art.svelte';
	import HpPlot from './HpPlot.svelte';
	import RangeBar from './RangeBar.svelte';

	let { cards, class: className }: { cards: Card[]; class?: string } = $props();

	type CardPage = Awaited<ReturnType<typeof cardData>>;
	type DeckPage = Awaited<ReturnType<typeof deckData>>;
	type Home = Partial<Awaited<ReturnType<typeof dashboardData>>>;

	let texture = $state<Material>();

	const catalog = $derived(new Map(cards.map((c) => [c.id, c])));
	const data = $derived(page.data as Home);
	const picked = $derived(bench.picked);
	const card = $derived(picked?.kind === 'card' ? (picked.data as CardPage) : null);
	const deck = $derived(picked?.kind === 'deck' ? (picked.data as DeckPage) : null);
	const newest = $derived(
		data.matches && (data.first === false ? bench.last : (data.matches[0] ?? bench.last))
	);
	const match = $derived(
		picked ? null : (data.matches?.find((x) => x.gameUid === bench.match) ?? newest)
	);
	const key = (ids: string[]) => [...ids].sort().join();
	const mine = $derived(
		match && data.top?.find((t) => key(t.cards) === key(match.myCards))?.deck?.name
	);

	$effect(() => {
		if (match?.gameUid) texture?.burst();
	});

	const changeColor = (value?: number | null) => {
		const sign = formatChange(value, getLocale())?.sign;
		return sign ? (sign < 0 ? 'var(--down)' : 'var(--up)') : undefined;
	};
	const change = (value?: number | null) => (value == null ? null : points(value));
</script>

{#snippet row(label: string, value: string, note?: string | null, color?: string)}
	<div class="flex items-center gap-3 border-b py-1.5 text-[13px]/4.5 last:border-b-0">
		<dt class="min-w-0 flex-1 truncate text-muted-foreground">{label}</dt>
		<dd class="flex items-baseline gap-3 font-medium" style:color>
			{value}{#if note}<span class="text-xs font-normal text-muted-foreground">{note}</span>{/if}
		</dd>
	</div>
{/snippet}

{#snippet verdict(label: string, s: { games: number; wins: number; winRate?: number | null })}
	{@const range = wilson(s.wins, s.games)}
	<div class="grid gap-2 border-b p-4">
		<p class="eyebrow text-muted-foreground">{label}</p>
		<p class="flex items-end gap-3">
			<span
				class="flex-1 font-heading text-[26px]/[30px] tracking-[-0.01em]"
				style:color={winRateColor(s.winRate)}>{percent(s.winRate)}</span
			>
			{#if range}<span class="text-xs text-muted-foreground">{percentRange(range)}</span>{/if}
		</p>
		<RangeBar games={s.games} wins={s.wins} />
	</div>
{/snippet}

{#snippet choices(
	title: string,
	head: string,
	rows: { id: string; name: string; rate: number; winRate?: number | null; tox?: boolean }[]
)}
	{#if rows.length}
		<div class="grid gap-1 border-t px-4 py-3">
			<div class="flex gap-2 text-xs/4 text-muted-foreground">
				<h3 class="flex-1 eyebrow">{title}</h3>
				<span class="w-10 text-right">{head}</span><span class="w-12 text-right"
					>{m.bench_win()}</span
				>
			</div>
			<ul>
				{#each rows as r (r.id)}
					<li class="flex h-6.5 items-center gap-2 text-[13px]">
						{#if r.tox !== undefined}<ToxIcon id={r.id} image={r.tox} class="size-4" />{/if}
						<span class="min-w-0 flex-1 truncate">{r.name}</span>
						<span class="w-10 text-right text-xs text-muted-foreground"
							>{percent(Math.round(r.rate * 100) / 100)}</span
						>
						<span class="w-12 text-right font-medium" style:color={winRateColor(r.winRate)}
							>{percent(r.winRate == null ? null : Math.round(r.winRate * 100) / 100)}</span
						>
					</li>
				{/each}
			</ul>
		</div>
	{/if}
{/snippet}

{#snippet hand(title: string, ids: string[], name?: string | null)}
	<div class="border-b px-4 pt-3 pb-1">
		<div class="flex gap-3">
			<h3 class="flex-1 eyebrow text-muted-foreground">{title}</h3>
			{#if name}<span class="truncate text-xs/4 text-muted-foreground" data-private>{name}</span
				>{/if}
		</div>
		<ul>
			{#each ids as id (id)}
				{@const c = catalog.get(id)}
				<li class="flex h-9 items-center gap-3 border-b text-[13px] last:border-b-0">
					<CardAvatar {id} card={c} class="size-6 border" />
					{#if c}
						<a class="min-w-0 flex-1 truncate hover:underline" href={href(`/cards/${id}`)}
							>{c.name ?? id}</a
						>
						<span class="text-xs text-muted-foreground">{ELEMENTS[c.element]?.() ?? c.element}</span
						>
					{:else}
						<span class="min-w-0 flex-1 truncate text-muted-foreground">{m.unknown_card()}</span>
					{/if}
				</li>
			{/each}
		</ul>
	</div>
{/snippet}

{#snippet fill()}
	<div class="-mt-px min-h-4 flex-1 border-t hatch" aria-hidden="true"></div>
{/snippet}

{#snippet action(to: string, label: string)}
	<div class="sticky bottom-0 border-t bg-background px-4 py-3">
		<Button variant="outline" href={to} class="w-full" data-go>{label}</Button>
	</div>
{/snippet}

<aside
	aria-label={m.bench_inspector()}
	data-bench-pane
	class={[
		'fixed top-(--head) right-0 bottom-(--foot) z-20 flex w-78 flex-col border-l bg-background [--gutter:1rem]',
		className
	]}
>
	<div class="list-head flex-none pr-0">
		<h2 class="min-w-0 flex-1 truncate">
			{bench.tool
				? bench.tool.title
				: card
					? m.card()
					: deck
						? m.admin_deck()
						: match === newest
							? m.sidebar_last_match()
							: m.bench_match()}
		</h2>
		{#if !bench.tool}<button
				type="button"
				class="flex h-full w-9 items-center justify-center outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
				aria-label={m.bench_close()}
				title={m.bench_close()}
				onclick={() => (bench.side = false)}
				><HugeiconsIcon icon={Cancel01Icon} aria-hidden="true" class="size-3.5" /></button
			>{/if}
	</div>
	<div class="flex min-h-0 flex-1 flex-col overflow-y-auto tabular-nums">
		{#if bench.tool}
			{@render bench.tool.body()}
		{:else if card}
			{@const c = card.card}
			<div class="relative isolate h-53 flex-none overflow-hidden border-b px-6 py-5">
				{#key c.id}
					<Material kind="contour" palette={[c.element]} seed={2} flat="left" zone={0.1} />
				{/key}
				<Art id={c.id} card={c} size="120px" class="w-30" />
			</div>
			<div class="grid gap-2 border-b p-4">
				<p class="flex items-center gap-2.5">
					<span class="min-w-0 flex-1 font-heading text-[22px]/7 tracking-[-0.015em] wrap-anywhere"
						>{c.name ?? c.id}</span
					>
					{#if card.stats?.tier}<TierBadge tier={card.stats.tier} />{/if}
				</p>
				<p class="text-xs/4 text-muted-foreground">
					{m.bench_card_line({
						element: ELEMENTS[c.element]?.() ?? c.element,
						rarity: (RARITIES[c.rarity]?.() ?? c.rarity).toLocaleLowerCase(getLocale()),
						hp: c.hp,
						income: c.goldIncome
					})}
				</p>
			</div>
			{#if card.stats}
				{@render verdict(m.bench_rate_in({ version: card.versions[0] ?? '' }), card.stats)}
				<dl class="px-4 py-1">
					{@render row(m.games(), String(card.stats.games))}
					{@render row(
						m.play_rate(),
						percent(card.stats.playRate),
						change(card.stats.playRateChange)
					)}
					{#if change(card.stats.winRateChange)}
						{@render row(
							m.bench_change_week(),
							change(card.stats.winRateChange) ?? '',
							null,
							changeColor(card.stats.winRateChange)
						)}
					{/if}
				</dl>
			{/if}
			{#if card.replay}
				{@render choices(
					m.talents(),
					m.bench_pick(),
					card.replay.talents.map((t) => ({
						id: t.talent,
						name: t.name ?? t.talent,
						rate: t.pickRate,
						winRate: t.winRate
					}))
				)}
				{@render choices(
					m.bench_best_tox(),
					m.bench_buy(),
					card.replay.tox.slice(0, 2).map((t) => ({
						id: t.tox,
						name: t.name ?? t.tox,
						rate: t.buyRate,
						winRate: t.winRate,
						tox: t.image
					}))
				)}
			{/if}
			{@render fill()}
			{@render action(href(`/cards/${c.id}`), m.bench_open_card_page())}
		{:else if deck}
			{@const d = deck.deck}
			{@const s = d.stats.current}
			<div
				class="relative isolate flex h-40 flex-none items-center gap-2 overflow-hidden border-b px-6"
			>
				{#key d.id}
					<Material kind="contour" palette={deck.cards.flatMap((c) => c?.element ?? [])} seed={2} />
				{/key}
				{#each d.cards as id, i (id)}
					<Art {id} card={deck.cards[i] ?? undefined} size="60px" class="min-w-0 flex-1" />
				{/each}
			</div>
			<div class="grid gap-2 border-b p-4">
				<p class="font-heading text-[22px]/7 tracking-[-0.015em] wrap-anywhere">{d.name}</p>
				<p class="truncate text-xs/4 text-muted-foreground">
					<span data-private>{m.by_author({ name: d.authorName })}</span>, {m.version_label({
						version: d.appVersion
					})}
				</p>
			</div>
			{@render verdict(m.bench_rate_in({ version: d.stats.version }), s)}
			<dl class="px-4 py-1">
				{@render row(m.games(), String(s.games), m.wins_count({ count: s.wins }))}
				{#if s.behindGames}
					{@render row(
						m.behind_win_rate(),
						percent(s.behindWinRate),
						m.games_count({ count: s.behindGames })
					)}
				{/if}
				{@render row(m.upvotes(), String(d.upvotes))}
			</dl>
			<ul class="border-t px-4 py-2">
				{#each d.cards as id, i (id)}
					{@const c = deck.cards[i]}
					<li class="flex h-9 items-center gap-3 border-b text-[13px] last:border-b-0">
						<CardAvatar {id} card={catalog.get(id)} class="size-6 border" />
						<a class="min-w-0 flex-1 truncate hover:underline" href={href(`/cards/${id}`)}
							>{c?.name ?? id}</a
						>
						<span class="text-xs text-muted-foreground"
							>{c?.talents[d.talents[i]]?.name ?? m.talent_n({ n: d.talents[i] + 1 })}</span
						>
					</li>
				{/each}
			</ul>
			{@render fill()}
			{@render action(href(`/decks/${d.id}`), m.bench_open_deck_page())}
		{:else if match}
			{@const result = RESULTS[match.result]}
			<div class="relative isolate h-33 flex-none overflow-hidden border-b p-4">
				{#key match.gameUid}
					<Material
						bind:this={texture}
						kind="contour"
						palette={match.result === 'draw' ? 'brand' : match.result}
						seed={2}
						flat="left"
						zone={0.35}
					/>
				{/key}
				<p class={['font-heading text-[32px]/9 tracking-[-0.02em]', result.tone]}>
					{result.label()}
				</p>
				<p class="mt-1 text-xs/4 text-muted-foreground">
					{m.pace_turns_n({ count: match.turnCount })}, {minutes(match.durationMs)},
					<Time iso={match.startUtc} relative />
				</p>
			</div>
			{#if match.hp.length}<HpPlot {match} class="h-59 flex-none border-b p-4" />{/if}
			{@render hand(m.overlay_deck(), match.myCards, mine)}
			{@render hand(m.hp_opponent(), match.opponentCards)}
			{@render fill()}
			{@render action(href('/settings'), m.bench_all_matches())}
		{/if}
	</div>
</aside>
