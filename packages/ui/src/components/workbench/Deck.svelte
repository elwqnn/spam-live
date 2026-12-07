<script lang="ts">
	import { onMount, tick, untrack, type Snippet } from 'svelte';
	import type { Attachment } from 'svelte/attachments';
	import { on } from 'svelte/events';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { ArrowLeft02Icon, ArrowRight01Icon } from '@hugeicons/core-free-icons';
	import { afterNavigate } from '$app/navigation';
	import { entryName, percent, percentRange, winRateColor, type Schemas } from '#ui';
	import { href } from '$host';
	import Author from '#ui/components/Author.svelte';
	import DeckComments from '#ui/components/DeckComments.svelte';
	import DeckVotes from '#ui/components/DeckVotes.svelte';
	import CardAvatar from '#ui/components/dashboard/CardAvatar.svelte';
	import Description from '#ui/components/Description.svelte';
	import Material from '#ui/components/Material.svelte';
	import Time from '#ui/components/Time.svelte';
	import { Badge } from '#ui/components/ui/badge/index.js';
	import { bench, docked, suggest, type Layout } from '#ui/bench.svelte.js';
	import { starsPerGame } from '#ui/stars.js';
	import type { deckData } from '#ui/views/data.js';
	import { wilson } from '#ui/wilson.js';
	import type { Writes } from '#ui/writes.js';
	import { m } from '$paraglide/messages.js';
	import Art from './Art.svelte';
	import Hero from './Hero.svelte';
	import Matchups from './Matchups.svelte';
	import RangeBar from './RangeBar.svelte';
	import SheetHead from './SheetHead.svelte';

	let {
		data,
		writes,
		look,
		pane,
		count,
		exportImage,
		owner,
		guide,
		comments
	}: {
		data: Awaited<ReturnType<typeof deckData>>;
		writes: Writes;
		look: Layout;
		pane: boolean;
		count: number;
		exportImage?: Snippet;
		owner: Snippet;
		guide?: Snippet;
		comments?: Snippet;
	} = $props();

	type Stats = Schemas['KeyDetail'];
	type Value = { label: string; value: string; note: string; color?: string };

	const deck = $derived(data.deck);
	const now = $derived(deck.stats.current);
	const all = $derived(deck.stats.all);
	const version = $derived(deck.stats.version);
	const open = $derived(deck.status === 'public');
	const known = $derived(data.cards.filter((c) => c !== null));
	const catalog = $derived(new Map([...data.others, ...known].map((c) => [c.id, c])));
	const palette = $derived(known.map((c) => c.element));
	const hp = $derived(known.reduce((sum, c) => sum + c.hp, 0));
	const income = $derived(known.reduce((sum, c) => sum + c.goldIncome, 0));
	const talents = $derived(
		deck.cards.map((id, i) => ({
			id,
			card: catalog.get(id),
			talent: data.cards[i]?.talents[deck.talents[i]],
			name:
				(data.cards[i]?.talents[deck.talents[i]] &&
					entryName(data.cards[i].talents[deck.talents[i]])) ||
				m.talent_n({ n: deck.talents[i] + 1 })
		}))
	);
	let shown = $state<string | null>(null);
	let full = $state(false);

	const games = (n: number) => m.games_count({ count: n });
	const range = (wins: number, n: number) => {
		const found = wilson(wins, n);
		return found ? percentRange(found) : '';
	};
	const rateGames = (s: Stats) =>
		s.games ? m.bench_rate_games({ rate: percent(s.winRate), games: games(s.games) }) : games(0);
	const won = (rate: number | null | undefined, n: number) => Math.round((rate ?? 0) * n);

	function values(s: Stats): Value[] {
		const rated = (label: string, rate: number | null | undefined, n: number): Value[] =>
			n
				? [
						{
							label,
							value: percent(rate),
							note: `${range(won(rate, n), n)}, ${games(n)}`,
							color: winRateColor(rate)
						}
					]
				: [];
		return [
			...rated(m.win_rate(), s.winRate, s.games),
			...(s.games
				? [
						{ label: m.games(), value: String(s.games), note: m.wins_count({ count: s.wins }) },
						{ label: m.wins(), value: String(s.wins), note: games(s.games) }
					]
				: []),
			...(s.starsGames
				? [
						{
							label: m.stars_per_game(),
							value: starsPerGame(s.starsPerGame),
							note: games(s.starsGames)
						}
					]
				: []),
			...rated(m.first_win_rate(), s.firstWinRate, s.firstGames),
			...rated(m.second_win_rate(), s.secondWinRate, s.secondGames),
			...rated(m.behind_win_rate(), s.behindWinRate, s.behindGames),
			...(s.hpGames && s.wins
				? [
						{
							label: m.lead_wins(),
							value: percent(s.leadWinShare),
							note: m.bench_of_wins({ count: s.leadWins, total: s.wins })
						}
					]
				: [])
		];
	}

	const panels = $derived([
		['now', m.bench_all_stats({ version }), m.bench_values({ count: values(now).length })],
		['all', m.all_versions(), rateGames(all)],
		...(comments
			? [['comments', m.comments(), count ? m.comments_count({ count }) : m.no_comments()]]
			: [])
	]);

	let talk = $state<HTMLElement>();

	async function reveal() {
		shown = 'comments';
		await tick();
		talk?.scrollIntoView();
	}

	const follow = () => {
		if (!pane && comments && location.hash === '#comments') reveal();
	};

	const toComments: Attachment<HTMLElement> = (node) =>
		on(node, 'click', (e) => {
			if (e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
			e.preventDefault();
			reveal();
		});

	onMount(follow);
	afterNavigate(follow);

	$effect(() => {
		const first = deck.cards[0];
		if (pane || !first || !docked() || untrack(() => bench.picked)) return;
		untrack(() => suggest(href(`/cards/${first}`)));
	});
</script>

<svelte:window onhashchange={follow} />

{#snippet dates()}, {m.created_on().toLocaleLowerCase()}
	<Time iso={deck.createdAt} short />{#if deck.publishedAt && open}, {m
			.published_on()
			.toLocaleLowerCase()}
		<Time iso={deck.publishedAt} short />{/if}{/snippet}

{#snippet back()}
	<a
		class="flex w-fit items-center gap-1.5 eyebrow text-muted-foreground transition-colors hover:text-foreground"
		href={href('/decks')}
		><HugeiconsIcon icon={ArrowLeft02Icon} aria-hidden="true" class="size-3.5" />{m.all_decks()}</a
	>
{/snippet}

{#snippet votes()}
	<div class="flex flex-wrap items-center gap-x-4 gap-y-1">
		<DeckVotes {deck} vote={writes.vote} />
		{#if open}<span {@attach toComments}><DeckComments {deck} /></span>{/if}
	</div>
{/snippet}

{#snippet heading(className: string)}
	<h1 class={['font-heading font-normal wrap-anywhere', className]}>
		{deck.name}
		{#if !open}<Badge variant="secondary" class="align-middle font-sans">{m.draft()}</Badge>{/if}
	</h1>
{/snippet}

{#snippet faces(size: string, className: string)}
	<ul class={className}>
		{#each deck.cards as id (id)}
			<li class="min-w-0"><Art {id} card={catalog.get(id)} {size} /></li>
		{/each}
	</ul>
{/snippet}

{#snippet talentText(i: number)}
	{@const t = talents[i]}
	{#if t.talent}
		<Description text={t.talent.description} entry={t.talent} keywords={data.keywords} />
	{/if}
{/snippet}

{#snippet cell({ label, value, note }: Value)}
	<div class="grid content-start gap-1.5 px-4 py-3.5">
		<dt class="eyebrow text-muted-foreground">{label}</dt>
		<dd class="grid gap-1.5 tabular-nums">
			<span class="text-sm/5 font-medium">{value}</span>
			<span class="text-xs/4 text-muted-foreground">{note}</span>
		</dd>
	</div>
{/snippet}

{#snippet list(s: Stats)}
	{@const items = values(s)}
	{#if items.length}
		<dl class="grid grid-cols-[repeat(auto-fill,minmax(11rem,1fr))] gap-px overflow-hidden">
			{#each items as item (item.label)}
				<div class="-mr-px -mb-px border-r border-b">{@render cell(item)}</div>
			{/each}
		</dl>
	{:else}
		<p class="px-4 py-6 text-sm text-muted-foreground">{m.no_stats()}</p>
	{/if}
{/snippet}

{#snippet disclosure([key, label, note]: string[])}
	<button
		type="button"
		class="flex h-12 min-w-0 items-center gap-3 px-6 text-left text-sm outline-none hover:bg-row focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
		aria-expanded={shown === key}
		aria-controls="deck-panel"
		onclick={() => (shown = shown === key ? null : key)}
		><HugeiconsIcon
			icon={ArrowRight01Icon}
			aria-hidden="true"
			class={['size-4 flex-none transition-transform', shown === key && 'rotate-90'].join(' ')}
		/><span class="flex-none font-medium">{label}</span><span class="truncate text-muted-foreground"
			>{note}</span
		></button
	>
{/snippet}

{#snippet panel()}
	<div id="deck-panel">
		{#if shown === 'now'}
			<div class="border-t">{@render list(now)}</div>
		{:else if shown === 'all'}
			<div class="border-t">{@render list(all)}</div>
		{/if}
		{#if look === 'sheet'}{@render discussion('border-t')}{/if}
	</div>
{/snippet}

{#snippet discussion(className = '')}
	<div
		bind:this={talk}
		hidden={look !== 'editor' && shown !== 'comments'}
		class={['scroll-mt-(--head)', className]}
	>
		{@render comments?.()}
	</div>
{/snippet}

{#snippet matchups(limit: number | undefined, head: string)}
	{@const more =
		!!limit && Math.max(data.matchups.strong.length, data.matchups.weak.length) > limit}
	<section class="grid @2xl/main:grid-cols-2 @2xl/main:divide-x @max-2xl/main:[&>*+*]:border-t">
		{#each [[m.strong_against(), data.matchups.strong], [m.weak_against(), data.matchups.weak]] as const as [title, rows] (title)}
			<div class="@container min-w-0">
				<Matchups {title} rows={limit && !full ? rows.slice(0, limit) : rows} {catalog} {head} />
			</div>
		{/each}
		<p
			class="flex min-h-9 items-center gap-4 border-t px-4 py-2 text-xs/4 text-muted-foreground @2xl/main:col-span-full @2xl/main:border-l-0!"
		>
			<span class="flex-1">{m.deck_matchups_text({ version })}</span>
			{#if more}
				<button
					type="button"
					class="text-foreground outline-none hover:underline focus-visible:ring-2 focus-visible:ring-ring"
					aria-expanded={full}
					onclick={() => (full = !full)}>{full ? m.bench_see_less() : m.bench_see_all()}</button
				>
			{/if}
		</p>
	</section>
{/snippet}

{#if look === 'sheet'}
	<SheetHead kind="engrave" {palette} seed={4} class="w-134 gap-1.5 py-5">
		{@render back()}
		{@render heading('text-[32px]/9 tracking-[-0.02em]')}
		<p class="flex flex-wrap gap-x-3 text-[13px]/4.5 text-muted-foreground tabular-nums">
			<span class="font-medium text-foreground"
				><Author name={deck.authorName} avatar={deck.authorAvatar} /></span
			>
			<span>{m.version_label({ version: deck.appVersion })}</span>
			{#if deck.updatedAt !== deck.createdAt}
				<span>{m.updated_on()} <Time iso={deck.updatedAt} /></span>
			{/if}
			<span>{m.created_on()} <Time iso={deck.createdAt} short /></span>
			{#if deck.publishedAt && open}
				<span>{m.published_on()} <Time iso={deck.publishedAt} short /></span>
			{/if}
		</p>
	</SheetHead>
	<dl class="@container tabular-nums">
		<div
			class="grid gap-px overflow-hidden @lg:grid-cols-2 @4xl:grid-cols-4 [&>*]:-mr-px [&>*]:-mb-px [&>*]:border-r [&>*]:border-b"
		>
			<div class="grid min-h-26 content-center gap-2 px-6 py-4">
				<dt class="eyebrow text-muted-foreground">{m.bench_rate_in({ version })}</dt>
				<dd class="grid gap-2">
					<span class="flex items-end gap-3"
						><span
							class="flex-1 font-heading text-[34px]/9 tracking-[-0.02em]"
							style:color={winRateColor(now.winRate)}>{percent(now.winRate)}</span
						><span class="text-xs/4 text-muted-foreground">{range(now.wins, now.games)}</span></span
					>
					<RangeBar games={now.games} wins={now.wins} />
				</dd>
			</div>
			{#each [[[m.games(), now.games], [m.wins(), now.wins]], [[m.total_hp(), hp], [m.total_income(), income]]] as pair (pair[0][0])}
				<div class="grid min-h-26 grid-cols-2 content-center gap-3 px-6 py-4">
					{#each pair as [name, value] (name)}
						<div class="grid content-start gap-1">
							<dt class="truncate eyebrow text-muted-foreground" title={String(name)}>{name}</dt>
							<dd class="font-heading text-[26px]/[30px] tracking-[-0.01em]">{value}</dd>
						</div>
					{/each}
				</div>
			{/each}
			<div class="grid min-h-26 content-center gap-3 px-6 py-4">
				<dt class="sr-only">{m.votes()}</dt>
				<dd class="contents">
					{@render votes()}
					<div class="flex flex-wrap gap-2">{@render exportImage?.()}</div>
				</dd>
			</div>
		</div>
	</dl>
	<Hero kind="dither" seed={19} {palette} edge={40}>
		<ul class="grid grid-cols-2 divide-x @xl:grid-cols-4">
			{#each talents as t (t.id)}
				<li class="flex justify-center px-4 py-4">
					<Art id={t.id} card={t.card} size="188px" class="w-47 max-w-full" />
				</li>
			{/each}
		</ul>
	</Hero>
	<ul class="grid grid-cols-2 @xl/main:grid-cols-4 @xl/main:divide-x">
		{#each talents as t, i (t.id)}
			<li class="grid min-w-0 content-start gap-0.5 px-6 py-3">
				<a
					class="truncate text-xs/4 text-muted-foreground hover:underline"
					href={href(`/cards/${t.id}`)}>{t.card?.name ?? m.unknown_card()}</a
				>
				<p class="text-sm/5 font-medium">{t.name}</p>
				<div class="text-muted-foreground [&>p]:text-xs/4">{@render talentText(i)}</div>
			</li>
		{/each}
	</ul>
	<div>
		<div class="grid @xl/main:grid-cols-3 @xl/main:divide-x @max-xl/main:[&>*+*]:border-t">
			{#each panels as item (item[0])}{@render disclosure(item)}{/each}
		</div>
		{@render panel()}
		<div class="band border-t" aria-hidden="true"></div>
	</div>
	{@render matchups(undefined, 'list-head h-10 px-6')}
	{@render guide?.()}
	<div class="flex flex-wrap items-center gap-2 px-6 py-3 empty:hidden">{@render owner()}</div>
{:else}
	<div class="divide-y">
		<p class="flex h-7 items-center gap-2 px-4 text-xs/4 text-muted-foreground tabular-nums">
			<a class="hover:text-foreground" href={href('/decks')}>{m.nav_decks()}</a><span
				aria-hidden="true">/</span
			><span class="max-w-1/2 flex-none truncate text-foreground">{deck.name}</span>
			<span class="ml-auto min-w-0 truncate pl-2"
				>{m.version_label({ version: deck.appVersion })}{#if !pane}{@render dates()}{/if}</span
			>
		</p>
		{#if pane}
			<div class="relative isolate flex min-h-42 items-center gap-4 overflow-hidden px-4 py-5">
				<Material fixed kind="contour" {palette} seed={2} class="opacity-60 grayscale" />
				{@render faces('88px', 'grid min-w-0 flex-1 grid-cols-4 gap-2 pl-2')}
				<div
					class="crosses flex w-32 flex-none flex-col gap-1 self-stretch plate px-3 py-2.5 tabular-nums"
				>
					<p class="text-xs/4 text-muted-foreground">{m.win_rate()}</p>
					<p
						class="font-heading text-[22px]/7 tracking-[-0.015em]"
						style:color={winRateColor(now.winRate)}
					>
						{percent(now.winRate)}
					</p>
					<RangeBar games={now.games} wins={now.wins} />
					<p class="mt-auto text-xs/4 text-muted-foreground">{range(now.wins, now.games)}</p>
					<p class="text-xs/4">{games(now.games)}</p>
				</div>
			</div>
			<div class="flex min-h-13 flex-wrap items-center gap-x-4 gap-y-1 px-3 py-1.5">
				<div class="min-w-0 flex-1">
					<p class="font-heading text-[18px]/5.5 tracking-[-0.01em] wrap-anywhere">{deck.name}</p>
					<p class="text-xs/4 text-muted-foreground">
						<Author name={deck.authorName} avatar={deck.authorAvatar} />{@render dates()}
					</p>
				</div>
				{@render votes()}
			</div>
		{:else}
			<div class="@container relative isolate overflow-hidden">
				<div class="flex min-h-18 items-stretch @max-xl:flex-col">
					<div class="relative isolate min-w-0 flex-1 overflow-hidden px-4 py-3">
						<Material
							fixed
							kind="contour"
							{palette}
							seed={2}
							flat="left"
							zone={0.56}
							class="opacity-60 grayscale"
						/>
						{@render heading('text-[22px]/7 tracking-[-0.015em]')}
						<p class="mt-0.5 flex flex-wrap text-xs/4 text-muted-foreground">
							<Author
								name={deck.authorName}
								avatar={deck.authorAvatar}
							/>{#if deck.updatedAt !== deck.createdAt}<span
									>, {m.updated_on().toLocaleLowerCase()} <Time iso={deck.updatedAt} short /></span
								>{/if}
						</p>
					</div>
					<div
						class="flex flex-wrap items-center gap-3 border-l px-4 py-2 @max-xl:border-t @max-xl:border-l-0"
					>
						{@render votes()}
						{@render exportImage?.()}
					</div>
				</div>
			</div>
			<Hero
				kind="dither"
				seed={17}
				weight={1.2}
				{palette}
				edge={176}
				class="flex min-h-50 gap-4 p-4 @max-sm:flex-col"
			>
				<div class="flex w-40 flex-none flex-col gap-1 tabular-nums">
					<p class="text-muted-foreground">{m.win_rate()}</p>
					<p
						class="font-heading text-[32px]/9 tracking-[-0.02em]"
						style:color={winRateColor(now.winRate)}
					>
						{percent(now.winRate)}
					</p>
					<RangeBar games={now.games} wins={now.wins} class="w-30" />
					<p class="text-xs/4 text-muted-foreground">{range(now.wins, now.games)}</p>
					<p class="mt-auto text-xs/4">{games(now.games)}</p>
					<p class="text-xs/4">{m.wins_count({ count: now.wins })}</p>
				</div>
				{@render faces('112px', 'ml-auto grid w-full max-w-118 grid-cols-4 gap-2 self-center pl-3')}
			</Hero>
		{/if}
		<section class="@container">
			<h2 class="dense-head font-medium">{m.talents()}</h2>
			<ol class="divide-y">
				{#each talents as t, i (t.id)}
					<li class="flex min-h-6.5 items-center gap-3 px-3 py-0.5">
						<span class="w-3.5 text-right text-xs text-muted-foreground" aria-hidden="true"
							>{i + 1}</span
						>
						{#if t.card}<CardAvatar
								id={t.id}
								card={t.card}
								class="size-4.5 flex-none border"
							/>{/if}
						<span class="w-31 flex-none wrap-anywhere">{t.name}</span>
						<div class="min-w-0 flex-1 text-muted-foreground @max-sm:hidden [&>p]:text-xs/4">
							{@render talentText(i)}
						</div>
					</li>
				{/each}
			</ol>
		</section>
		{#each [[m.strong_against(), data.matchups.strong], [m.weak_against(), data.matchups.weak]] as const as [title, rows] (title)}
			<section class="@container">
				<Matchups {title} {rows} {catalog} dense head="dense-head" />
			</section>
		{/each}
		{#each [[`${m.stats()} ${version}`, now], [m.all_versions(), all]] as const as [title, s], at (title)}
			{@const items = values(s).slice(at ? 0 : 3)}
			{#if items.length}
				<section>
					<div class="dense-head">
						<h2 class="flex-1">{title}</h2>
						<span>{m.bench_value()}</span>
					</div>
					<dl class="divide-y tabular-nums">
						{#each items as item (item.label)}
							<div class="flex h-6.5 items-center gap-3 px-3">
								<dt class="min-w-0 flex-1 truncate">{item.label}</dt>
								<dd class="flex items-center gap-3">
									<span class="text-xs text-muted-foreground">{item.note}</span>
									<span class="w-16 text-right" style:color={item.color}>{item.value}</span>
								</dd>
							</div>
						{/each}
					</dl>
				</section>
			{/if}
		{/each}
		<p class="flex gap-4 px-3 py-1.5 text-xs/4 text-muted-foreground tabular-nums">
			<span>{m.total_hp()} {hp}</span><span>{m.total_income()} {income}</span>
		</p>
		{@render guide?.()}
		{#if comments}{@render discussion()}{/if}
		<div class="flex flex-wrap items-center gap-2 px-3 py-2 empty:hidden">{@render owner()}</div>
	</div>
{/if}
