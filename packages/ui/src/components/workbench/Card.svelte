<script lang="ts">
	import type { Snippet } from 'svelte';
	import { formatChange, percent, percentRange, points, winRateColor } from '#ui';
	import { art, href } from '$host';
	import ArtistCredit from '#ui/components/ArtistCredit.svelte';
	import { ELEMENTS, RARITIES } from '#ui/components/CardBadge.svelte';
	import CardAvatar from '#ui/components/dashboard/CardAvatar.svelte';
	import TierBadge from '#ui/components/TierBadge.svelte';
	import ToxIcon from '#ui/components/ToxIcon.svelte';
	import TrendMenu from '#ui/components/TrendMenu.svelte';
	import VersionSelect from '#ui/components/VersionSelect.svelte';
	import Material from '#ui/components/Material.svelte';
	import { routeId } from '#ui/modal.js';
	import type { cardData } from '#ui/views/data.js';
	import { wilson } from '#ui/wilson.js';
	import { m } from '$paraglide/messages.js';
	import { getLocale } from '$paraglide/runtime.js';
	import Art from './Art.svelte';
	import Matchups from './Matchups.svelte';
	import RangeBar from './RangeBar.svelte';

	let {
		data,
		pane,
		exportImage
	}: {
		data: Awaited<ReturnType<typeof cardData>>;
		pane: boolean;
		exportImage?: Snippet;
	} = $props();

	type Row = {
		id: string;
		name: string;
		rate: number;
		winRate?: number | null;
		games: number;
		image?: boolean;
	};

	const LIMIT = 9;

	let open = $state(false);

	const card = $derived(data.card);
	const s = $derived(data.stats);
	const plain = $derived(!import.meta.env.DEV || (pane && routeId() !== '/decks/[id]'));
	const replay = $derived(data.replay);
	const catalog = $derived(new Map(data.cards.map((c) => [c.id, c])));
	const range = $derived(s && wilson(s.wins, s.games));
	const name = $derived(card.name ?? card.id);
	const number = new Intl.NumberFormat(getLocale(), { maximumFractionDigits: 0 });
	const facts = $derived(
		[
			s && [m.games(), String(s.games)],
			s && [
				m.play_rate(),
				percent(s.playRate),
				s.playRateChange == null ? '' : points(s.playRateChange)
			],
			s?.winRateChange != null && [
				m.bench_change_week(),
				points(s.winRateChange),
				'',
				['text-down', '', 'text-up'][(formatChange(s.winRateChange, getLocale())?.sign ?? 0) + 1]
			],
			replay?.damage.done != null && [m.damage_done(), number.format(replay.damage.done)],
			replay?.damage.taken != null && [m.damage_taken(), number.format(replay.damage.taken)]
		].filter((fact) => !!fact)
	);
	const talents = $derived<Row[]>(
		(replay?.talents ?? []).map((t) => ({
			...t,
			id: t.talent,
			name: t.name ?? t.talent,
			rate: t.pickRate
		}))
	);
	const tox = $derived<Row[]>(
		(replay?.tox ?? []).map((t) => ({ ...t, id: t.tox, name: t.name ?? t.tox, rate: t.buyRate }))
	);
</script>

{#snippet table(title: string, head: string, all: Row[])}
	{@const rows = open ? all : all.slice(0, LIMIT)}
	{#if rows.length}
		<section>
			<div class="dense-head">
				<h2 class="flex-1">{title}</h2>
				<span class="w-14 text-right">{head}</span>
				<span class="w-14 text-right">{m.bench_win()}</span>
				<span class="w-14 text-right">{m.games()}</span>
			</div>
			<ol class="divide-y tabular-nums">
				{#each rows as row, i (row.id)}
					<li class="flex h-6.5 items-center gap-3 px-3">
						<span class="w-3.5 text-right text-xs text-muted-foreground" aria-hidden="true"
							>{i + 1}</span
						>
						{#if row.image !== undefined}<ToxIcon
								id={row.id}
								image={row.image}
								class="size-4"
							/>{/if}
						<span class="min-w-0 flex-1 truncate">{row.name}</span>
						<span class="w-14 text-right text-xs text-muted-foreground">{percent(row.rate)}</span>
						<span class="w-14 text-right" style:color={winRateColor(row.winRate)}
							>{percent(row.winRate)}</span
						>
						<span class="w-14 text-right text-xs text-muted-foreground">{row.games}</span>
					</li>
				{/each}
			</ol>
			{#if all.length > LIMIT}
				<button
					type="button"
					class="w-full px-3 py-1 text-left text-xs text-muted-foreground outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
					aria-expanded={open}
					onclick={() => (open = !open)}>{open ? m.bench_see_less() : m.bench_see_all()}</button
				>
			{/if}
		</section>
	{/if}
{/snippet}

<div class="divide-y">
	<p class="flex h-7 items-center gap-2 px-4 text-xs/4 text-muted-foreground">
		<a class="hover:text-foreground" href={href('/cards')}>{m.nav_cards()}</a><span
			aria-hidden="true">/</span
		><span class="min-w-0 truncate text-foreground">{name}</span>
		{#if pane && data.versions[0]}<span class="ml-auto flex-none"
				>{m.version_label({ version: data.versions[0] })}</span
			>{/if}
	</p>
	{#if !pane}
		<div class="flex flex-wrap items-center gap-2 px-4 py-1.5">
			<VersionSelect versions={data.versions} />
			<TrendMenu />
			<div class="ml-auto">{@render exportImage?.()}</div>
		</div>
	{/if}
	<div class="relative isolate flex min-h-51 gap-5 overflow-hidden px-4 py-5">
		{#key card.id}
			{#if plain}
				<Material
					fixed
					kind="contour"
					palette={[card.element]}
					seed={2}
					class="opacity-60 grayscale"
				/>
			{:else}
				<Material
					fixed
					kind="halftone"
					palette={[card.element]}
					art={art(`card/${card.id}.webp`)}
					cell={4}
					seed={1}
				/>
			{/if}
		{/key}
		{#if plain}<Art id={card.id} {card} size="114px" class="w-28.5 flex-none self-start" />{/if}
		<div
			class={['crosses flex min-w-0 flex-col plate p-4 tabular-nums', plain ? 'flex-1' : 'w-75']}
		>
			<div class="flex items-start gap-2.5">
				{#if pane}
					<span class="min-w-0 flex-1 font-heading text-[22px]/7 tracking-[-0.015em] wrap-anywhere"
						>{name}</span
					>
				{:else}
					<h1
						class="min-w-0 flex-1 font-heading text-[22px]/7 font-normal tracking-[-0.015em] wrap-anywhere"
					>
						{name}
					</h1>
				{/if}
				{#if s?.tier}<TierBadge tier={s.tier} class="mt-0.5" />{/if}
			</div>
			<p class="mt-1 text-xs/4 text-muted-foreground">
				{m.bench_card_line({
					element: ELEMENTS[card.element]?.() ?? card.element,
					rarity: (RARITIES[card.rarity]?.() ?? card.rarity).toLocaleLowerCase(getLocale()),
					hp: card.hp,
					income: card.goldIncome
				})}
			</p>
			<p class="mt-auto flex items-end gap-3 pt-4">
				<span
					class="flex-1 font-heading text-[32px]/9 tracking-[-0.02em]"
					style:color={winRateColor(s?.winRate)}>{percent(s?.winRate)}</span
				>
				{#if range}<span class="text-xs/4 text-muted-foreground">{percentRange(range)}</span>{/if}
			</p>
			<RangeBar games={s?.games ?? 0} wins={s?.wins ?? 0} class="mt-1" />
		</div>
	</div>
	{#if facts.length}
		<dl class="flex flex-wrap overflow-hidden tabular-nums">
			{#each facts as [label, value, note, tone] (label)}
				<div class="-mr-px -mb-px grid min-w-0 flex-auto gap-0.5 border-r border-b px-3 py-2.5">
					<dt class="max-w-24 truncate text-xs/4 text-muted-foreground" title={label}>{label}</dt>
					<dd class={['flex items-baseline gap-2 font-medium', tone]}>
						<span class="whitespace-nowrap">{value}</span>{#if note}<span
								class="truncate text-xs font-normal text-muted-foreground">{note}</span
							>{/if}
					</dd>
				</div>
			{/each}
		</dl>
	{/if}
	<div class="flex min-h-9 flex-wrap items-center gap-x-4 gap-y-1 px-3 py-2 text-xs/4">
		<span class="flex-1 text-muted-foreground">{m.resistances()}</span>
		{#each Object.entries(card.resistances) as [element, value] (element)}
			<span class="flex items-center gap-1 tabular-nums"
				><img
					src={art(`ui/element_${element}.webp`)}
					alt={ELEMENTS[element]?.() ?? element}
					decoding="async"
					class="size-4.5"
				/>{percent(value / 100)}</span
			>
		{/each}
	</div>
	{@render table(m.talents(), m.bench_pick(), talents)}
	{@render table(m.tox(), m.bench_buy(), tox)}
	<section>
		<div class="dense-head">
			<h2 class="flex-1">{m.decks_with_card()}</h2>
			<span class="w-14 text-right">{m.bench_win()}</span>
			<span class="w-14 text-right">{m.games()}</span>
		</div>
		{#if data.decks.length}
			<ol class="divide-y tabular-nums">
				{#each data.decks as deck, i (deck.id)}
					<li class="flex h-7.5 items-center gap-3 px-3">
						<span class="w-3.5 text-right text-xs text-muted-foreground" aria-hidden="true"
							>{i + 1}</span
						>
						<span class="flex flex-none gap-1">
							{#each deck.cards as id (id)}<CardAvatar
									{id}
									card={catalog.get(id)}
									class="size-4.5 border"
								/>{/each}
						</span>
						<a class="min-w-0 flex-1 truncate hover:underline" href={href(`/decks/${deck.id}`)}
							>{deck.name}</a
						>
						<span class="w-14 text-right" style:color={winRateColor(deck.winRate)}
							>{percent(deck.winRate)}</span
						>
						<span class="w-14 text-right text-xs text-muted-foreground">{deck.games}</span>
					</li>
				{/each}
			</ol>
			<a
				class="block px-3 py-1.5 text-xs text-muted-foreground hover:text-foreground"
				href={href(`/decks?card=${card.id}`)}>{m.decks_with_card_all()}</a
			>
		{:else}
			<p class="px-3 py-1.5 text-muted-foreground">{m.no_decks()}</p>
		{/if}
	</section>
	{#if card.artist}
		<div class="px-3 py-1.5 [&_p]:text-xs"><ArtistCredit artist={card.artist} /></div>
	{/if}
	{#each [[m.strong_against(), data.matchups.strong], [m.weak_against(), data.matchups.weak]] as const as [title, rows] (title)}
		<section class="@container">
			<Matchups {title} {rows} {catalog} dense head="dense-head" />
		</section>
	{/each}
</div>
