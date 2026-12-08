<script lang="ts">
	import type { Snippet } from 'svelte';
	import { page } from '$app/state';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { ArrowLeft02Icon } from '@hugeicons/core-free-icons';
	import {
		entryName,
		formatChange,
		percent,
		percentRange,
		points,
		winRateColor,
		type Schemas
	} from '#ui';
	import { art, href, type PageData } from '$host';
	import ArtistCredit from '#ui/components/ArtistCredit.svelte';
	import CardBadge, { ELEMENTS, RARITIES } from '#ui/components/CardBadge.svelte';
	import CardAvatar from '#ui/components/dashboard/CardAvatar.svelte';
	import DeckVotes from '#ui/components/DeckVotes.svelte';
	import Description from '#ui/components/Description.svelte';
	import RarityMark from '#ui/components/RarityMark.svelte';
	import TierBadge from '#ui/components/TierBadge.svelte';
	import ToxIcon from '#ui/components/ToxIcon.svelte';
	import TrendMenu from '#ui/components/TrendMenu.svelte';
	import VersionSelect from '#ui/components/VersionSelect.svelte';
	import Material from '#ui/components/Material.svelte';
	import { Badge } from '#ui/components/ui/badge/index.js';
	import type { Layout } from '#ui/bench.svelte.js';
	import { abilityLabels } from '#ui/enums.js';
	import { routeId } from '#ui/modal.js';
	import type { cardData } from '#ui/views/data.js';
	import { wilson } from '#ui/wilson.js';
	import type { Writes } from '#ui/writes.js';
	import { m } from '$paraglide/messages.js';
	import { getLocale } from '$paraglide/runtime.js';
	import Art from './Art.svelte';
	import Hero from './Hero.svelte';
	import Matchups from './Matchups.svelte';
	import RangeBar from './RangeBar.svelte';
	import SheetHead from './SheetHead.svelte';

	let {
		data,
		look,
		pane,
		vote,
		exportImage
	}: {
		data: Awaited<ReturnType<typeof cardData>>;
		look: Layout;
		pane: boolean;
		vote: Writes['vote'];
		exportImage?: Snippet;
	} = $props();

	type Row = {
		id: string;
		name: string;
		rate: number;
		winRate?: number | null;
		games: number;
		image?: boolean;
		rarity?: string | null;
		turns?: Schemas['TurnStats'][];
	};

	const LIMIT = 9;

	let open = $state(false);

	const card = $derived(data.card);
	const s = $derived(data.stats);
	const dense = $derived(look === 'editor');
	const plain = $derived(!import.meta.env.DEV || (pane && routeId() !== '/decks/[id]'));
	const replay = $derived(data.replay);
	const catalog = $derived(new Map(data.cards.map((c) => [c.id, c])));
	const enums = $derived((page.data as PageData).names?.enums);
	const range = $derived(s && wilson(s.wins, s.games));
	const name = $derived(card.name ?? card.id);
	const line = $derived(
		m.bench_card_line({
			element: ELEMENTS[card.element]?.() ?? card.element,
			rarity: (RARITIES[card.rarity]?.() ?? card.rarity).toLocaleLowerCase(getLocale()),
			hp: card.hp,
			income: card.goldIncome
		})
	);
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
			!!replay?.games && [m.replay_games(), String(replay.games)],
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
	const head = $derived(dense ? 'dense-head' : 'list-head h-10 px-6');
	const pad = $derived(dense ? 'px-3' : 'px-6');
	const turn = (t: Schemas['TurnStats']) =>
		t.to == null ? m.turns_from({ from: t.from }) : m.turns_range({ from: t.from, to: t.to });
</script>

{#snippet table(title: string, label: string, all: Row[])}
	{@const rows = open ? all : all.slice(0, LIMIT)}
	{#if rows.length}
		<section class="@container">
			<div class={head}>
				<h2 class="flex-1">{title}</h2>
				<span class="w-14 text-right">{label}</span>
				<span class="w-14 text-right">{m.bench_win()}</span>
				<span class="w-14 text-right">{m.games()}</span>
				{#each all[0].turns ?? [] as t (t.from)}
					<span class="w-20 truncate text-right @max-xl:hidden" title="{m.buy_turns()}: {turn(t)}"
						>{turn(t)}</span
					>
				{/each}
			</div>
			<ol class="divide-y tabular-nums">
				{#each rows as row, i (row.id)}
					<li class={['flex items-center gap-3', dense ? 'h-6.5' : 'h-9', pad]}>
						<span class="w-3.5 text-right text-xs text-muted-foreground" aria-hidden="true"
							>{i + 1}</span
						>
						{#if row.image !== undefined}<ToxIcon
								id={row.id}
								image={row.image}
								class={dense ? 'size-4' : 'size-6'}
							/>{/if}
						<span class="flex min-w-0 flex-1 items-center gap-2">
							<span class="truncate" title={row.name}>{row.name}</span>
							{#if row.rarity}<RarityMark rarity={row.rarity} />{/if}
						</span>
						<span class="w-14 text-right text-xs text-muted-foreground">{percent(row.rate)}</span>
						<span class="w-14 text-right" style:color={winRateColor(row.winRate)}
							>{percent(row.winRate)}</span
						>
						<span class="w-14 text-right text-xs text-muted-foreground">{row.games}</span>
						{#each row.turns ?? [] as t (t.from)}
							<span
								class="w-20 text-right @max-xl:hidden"
								style:color={winRateColor(t.winRate)}
								title={m.games_count({ count: t.games })}
								><span class="sr-only">{turn(t)}</span> {percent(t.winRate)}</span
							>
						{/each}
					</li>
				{/each}
			</ol>
			{#if all.length > LIMIT}
				<button
					type="button"
					class={[
						'w-full py-1 text-left text-xs text-muted-foreground outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset',
						pad
					]}
					aria-expanded={open}
					onclick={() => (open = !open)}>{open ? m.bench_see_less() : m.bench_see_all()}</button
				>
			{/if}
		</section>
	{/if}
{/snippet}

{#snippet replays()}
	{@render table(m.talents(), m.bench_pick(), talents)}
	{@render table(m.tox(), m.bench_buy(), tox)}
	<p class={['text-xs/4 text-muted-foreground', dense ? 'px-3 py-1.5' : 'px-6 py-3']}>
		{replay?.games ? m.cards_replay_text() : m.replay_none()}
	</p>
{/snippet}

{#snippet decks()}
	<section>
		<div class={head}>
			<h2 class="flex-1">{m.decks_with_card()}</h2>
			<span class="w-14 text-right">{m.bench_win()}</span>
			<span class="w-14 text-right">{m.games()}</span>
		</div>
		{#if data.decks.length}
			<ol class="divide-y tabular-nums">
				{#each data.decks as deck, i (deck.id)}
					<li class={['flex items-center gap-3', dense ? 'h-7.5' : 'h-11', pad]}>
						<span class="w-3.5 text-right text-xs text-muted-foreground" aria-hidden="true"
							>{i + 1}</span
						>
						<span class="flex flex-none gap-1">
							{#each deck.cards as id (id)}<CardAvatar
									{id}
									card={catalog.get(id)}
									class={dense ? 'size-4.5 border' : 'size-7'}
								/>{/each}
						</span>
						<a
							class="min-w-0 flex-1 truncate hover:underline"
							href={href(`/decks/${deck.id}`)}
							title={deck.name}>{deck.name}</a
						>
						<DeckVotes {deck} {vote} />
						<span class="w-14 text-right" style:color={winRateColor(deck.winRate)}
							>{percent(deck.winRate)}</span
						>
						<span class="w-14 text-right text-xs text-muted-foreground">{deck.games}</span>
					</li>
				{/each}
			</ol>
			<a
				class={[
					'block text-xs text-muted-foreground hover:text-foreground',
					dense ? 'py-1.5' : 'py-3',
					pad
				]}
				href={href(`/decks?card=${card.id}`)}>{m.decks_with_card_all()}</a
			>
		{:else}
			<p class={['text-muted-foreground', dense ? 'py-1.5' : 'py-3 text-sm', pad]}>
				{m.cards_no_decks()}
			</p>
		{/if}
	</section>
{/snippet}

{#snippet text(entry: Schemas['Entry'])}
	<div class={['text-muted-foreground', dense && '[&>p]:text-xs/4']}>
		<Description text={entry.description} {entry} keywords={data.keywords} />
	</div>
{/snippet}

{#snippet rules()}
	{@const item = dense ? 'px-3 py-2' : 'px-6 py-3'}
	<section class="min-w-0">
		<h2 class={head}>{m.abilities()}</h2>
		<ul class="divide-y">
			{#each card.abilities as { ability, cooldown } (ability.id)}
				{@const tags = abilityLabels(enums, ability.data)}
				<li class={['grid gap-1.5', item]}>
					<div class="flex items-start justify-between gap-2">
						<h3 class="font-medium">{entryName(ability)}</h3>
						<CardBadge type="cooldown" value={cooldown} display="compact" />
					</div>
					{#if tags.length}
						<div class="flex flex-wrap gap-1">
							{#each tags as tag (tag)}<Badge variant="outline">{tag}</Badge>{/each}
						</div>
					{/if}
					{@render text(ability)}
				</li>
			{/each}
		</ul>
	</section>
	<section class="min-w-0">
		<h2 class={head}>{m.talents()}</h2>
		<ul class="divide-y">
			{#each card.talents as talent (talent.id)}
				<li class={['grid gap-1.5', item]}>
					<h3 class="font-medium">{entryName(talent)}</h3>
					{@render text(talent)}
				</li>
			{/each}
		</ul>
	</section>
	{#if card.tox.length}
		<section class="min-w-0">
			<h2 class={head}>{m.tox()}</h2>
			<ul class="divide-y">
				{#each card.tox as entry (entry.id)}
					<li class={['grid gap-1.5', item]}>
						<div class="flex items-center gap-2">
							<ToxIcon
								id={entry.id}
								image={!!entry.data.modificatorImage}
								class={dense ? 'size-4' : 'size-6'}
							/>
							<h3 class="font-medium">{entryName(entry)}</h3>
						</div>
						{#if entry.description}{@render text(entry)}{/if}
					</li>
				{/each}
			</ul>
		</section>
	{/if}
{/snippet}

{#snippet lore()}
	{#if card.description}
		<section>
			<h2 class={head}>{m.lore()}</h2>
			<p
				class={[
					'max-w-prose whitespace-pre-line text-muted-foreground',
					dense ? 'px-3 py-2 text-xs/5' : 'px-6 py-4 text-sm/6'
				]}
			>
				{card.description}
			</p>
		</section>
	{/if}
{/snippet}

{#snippet resistances(className: string)}
	<ul class={['tabular-nums', className]}>
		{#each Object.entries(card.resistances) as [element, value] (element)}
			<li class="flex items-center gap-1.5">
				<img
					src={art(`ui/element_${element}.webp`)}
					alt={ELEMENTS[element]?.() ?? element}
					decoding="async"
					class="size-4.5"
				/>{percent(value / 100)}
			</li>
		{/each}
	</ul>
{/snippet}

{#if look === 'sheet'}
	<SheetHead kind="engrave" palette={[card.element]} seed={4} class="w-134 gap-1.5 py-5">
		<a
			class="flex w-fit items-center gap-1.5 eyebrow text-muted-foreground transition-colors hover:text-foreground"
			href={href('/cards')}
			><HugeiconsIcon
				icon={ArrowLeft02Icon}
				aria-hidden="true"
				class="size-3.5"
			/>{m.all_cards()}</a
		>
		<div class="flex items-start gap-3">
			<h1 class="min-w-0 font-heading text-[32px]/9 font-normal tracking-[-0.02em] wrap-anywhere">
				{name}
			</h1>
			{#if s?.tier}<TierBadge tier={s.tier} class="mt-2" />{/if}
		</div>
		<p class="text-[13px]/4.5 text-muted-foreground">{line}</p>
	</SheetHead>
	<div class="flex min-h-14 flex-wrap items-center gap-2 px-6 py-3">
		<VersionSelect versions={data.versions} />
		<TrendMenu />
		<div class="ml-auto">{@render exportImage?.()}</div>
	</div>
	<dl class="@container tabular-nums">
		<div
			class="grid gap-px overflow-hidden @lg:grid-cols-2 @4xl:grid-cols-4 [&>*]:-mr-px [&>*]:-mb-px [&>*]:border-r [&>*]:border-b"
		>
			<div class="grid min-h-26 content-center gap-2 px-6 py-4 @4xl:row-span-2">
				<dt class="eyebrow text-muted-foreground">{m.win_rate()}</dt>
				<dd class="grid gap-2">
					<span class="flex items-end gap-3"
						><span
							class="flex-1 font-heading text-[34px]/9 tracking-[-0.02em]"
							style:color={winRateColor(s?.winRate)}>{percent(s?.winRate)}</span
						>{#if range}<span class="text-xs/4 text-muted-foreground">{percentRange(range)}</span
							>{/if}</span
					>
					<RangeBar games={s?.games ?? 0} wins={s?.wins ?? 0} />
				</dd>
			</div>
			{#each facts as [label, value, note, tone] (label)}
				<div class="grid min-h-20 content-center gap-1 px-6 py-3">
					<dt class="truncate eyebrow text-muted-foreground" title={label}>{label}</dt>
					<dd class="flex items-baseline gap-2">
						<span class={['font-heading text-[26px]/[30px] tracking-[-0.01em]', tone]}>{value}</span
						>{#if note}<span class="truncate text-xs text-muted-foreground">{note}</span>{/if}
					</dd>
				</div>
			{/each}
		</div>
	</dl>
	<Hero
		kind="dither"
		seed={19}
		palette={[card.element]}
		edge={232}
		class="flex min-h-64 gap-6 px-6 py-5 @max-sm:flex-col"
	>
		<div class="flex w-46 flex-none flex-col gap-3">
			<h2 class="eyebrow text-muted-foreground">{m.resistances()}</h2>
			{@render resistances('grid grid-cols-2 gap-x-4 gap-y-1.5 text-sm')}
			{#if card.artist}<div class="mt-auto pt-3 [&_p]:text-xs">
					<ArtistCredit artist={card.artist} />
				</div>{/if}
		</div>
		<div class="flex min-w-0 flex-1 justify-center">
			<Art id={card.id} {card} size="188px" class="w-47 max-w-full" />
		</div>
	</Hero>
	<div class="divide-y">{@render replays()}</div>
	{@render decks()}
	<section class="grid @2xl/main:grid-cols-2 @2xl/main:divide-x @max-2xl/main:[&>*+*]:border-t">
		{#each [[m.strong_against(), data.matchups.strong], [m.weak_against(), data.matchups.weak]] as const as [title, rows] (title)}
			<div class="@container min-w-0">
				<Matchups {title} {rows} {catalog} head="list-head h-10 px-6" />
			</div>
		{/each}
		<p
			class="border-t px-6 py-3 text-xs/4 text-muted-foreground @2xl/main:col-span-full @2xl/main:border-l-0!"
		>
			{m.card_matchups_text()}
		</p>
	</section>
	<div
		class={[
			'grid @3xl/main:divide-x @max-3xl/main:[&>*+*]:border-t',
			card.tox.length ? '@3xl/main:grid-cols-3' : '@3xl/main:grid-cols-2'
		]}
	>
		{@render rules()}
	</div>
	{@render lore()}
{:else}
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
						<span
							class="min-w-0 flex-1 font-heading text-[22px]/7 tracking-[-0.015em] wrap-anywhere"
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
				<p class="mt-1 text-xs/4 text-muted-foreground">{line}</p>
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
			{@render resistances('contents')}
		</div>
		{@render replays()}
		{@render decks()}
		{#if card.artist}
			<div class="px-3 py-1.5 [&_p]:text-xs"><ArtistCredit artist={card.artist} /></div>
		{/if}
		{#each [[m.strong_against(), data.matchups.strong], [m.weak_against(), data.matchups.weak]] as const as [title, rows] (title)}
			<section class="@container">
				<Matchups {title} {rows} {catalog} dense head="dense-head" />
			</section>
		{/each}
		<p class="px-3 py-1.5 text-xs/4 text-muted-foreground">{m.card_matchups_text()}</p>
		{@render rules()}
		{@render lore()}
	</div>
{/if}
