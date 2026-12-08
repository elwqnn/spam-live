<script lang="ts">
	import { untrack, type Snippet } from 'svelte';
	import type { Attachment } from 'svelte/attachments';
	import { on } from 'svelte/events';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import {
		Add01Icon,
		ArrowRight02Icon,
		ArrowUpRight01Icon,
		Cancel01Icon
	} from '@hugeicons/core-free-icons';
	import { invalidateAll } from '$app/navigation';
	import { page } from '$app/state';
	import { STEAM_STORE, modeName, percent, percentRange, winRateColor, type Schemas } from '#ui';
	import { href, queryHref, ssr } from '$host';
	import CardAvatar from '#ui/components/dashboard/CardAvatar.svelte';
	import PublishDialog from '#ui/components/dashboard/PublishDialog.svelte';
	import Material from '#ui/components/Material.svelte';
	import Time from '#ui/components/Time.svelte';
	import { Badge } from '#ui/components/ui/badge/index.js';
	import { Button, buttonVariants } from '#ui/components/ui/button/index.js';
	import { bench, docked, type Layout } from '#ui/bench.svelte.js';
	import { tierCards } from '#ui/tier.js';
	import { sparkPath } from '#ui/views/stats/spark.js';
	import type { Me, dashboardData } from '#ui/views/data.js';
	import { wilson } from '#ui/wilson.js';
	import type { Writes } from '#ui/writes.js';
	import { minutes, RESULTS } from '#ui/results.js';
	import { m } from '$paraglide/messages.js';
	import { getLocale } from '$paraglide/runtime.js';
	import Art from './Art.svelte';
	import Hero from './Hero.svelte';
	import HpPlot from './HpPlot.svelte';
	import RangeBar from './RangeBar.svelte';
	import SheetHead from './SheetHead.svelte';
	import TierBoard from './TierBoard.svelte';

	let {
		data,
		writes,
		online,
		look,
		login
	}: {
		data: Awaited<ReturnType<typeof dashboardData>> & { me: Me | null };
		writes: Writes;
		online?: number;
		look: Layout;
		login: Snippet;
	} = $props();

	type Match = Schemas['MyMatch'];
	type Top = Schemas['TopDeck'];

	const number = new Intl.NumberFormat(getLocale());

	const catalog = $derived(new Map(data.cards.map((c) => [c.id, c])));
	const mine = $derived(data.top[0]);
	const best = $derived(tierCards(data.stats, 'S').slice(0, 4));
	const art = $derived(mine ? (mine.deck?.cards ?? mine.cards) : best.map((s) => s.card));
	const title = $derived(
		data.me ? m.dashboard_welcome({ name: data.me.displayName }) : m.dashboard_welcome_guest()
	);
	const hours = $derived(data.steam?.hourly.map((h) => h.max ?? null) ?? []);
	const trend = $derived(
		hours.some((v) => v != null)
			? sparkPath(hours, [0, 1.25 * Math.max(1, ...hours.filter((v) => v != null))], 100, 100)
			: ''
	);
	const last = $derived(data.matches[0]);
	const shown = $derived(data.matches.find((x) => x.gameUid === bench.match) ?? last);
	const others = $derived(data.top.slice(1));
	const longest = Math.max(...Object.values(RESULTS).map((r) => r.label().length));

	const press =
		(run: () => void): Attachment<HTMLElement> =>
		(row) =>
			on(row, 'click', run);

	let retrying = $state(false);

	function retry() {
		retrying = true;
		invalidateAll().finally(() => (retrying = false));
	}

	function inspect(match: Match) {
		bench.picked = null;
		bench.match = match.gameUid;
		bench.side = true;
	}

	const nameOf = (top: Top) => top.deck?.name ?? m.dashboard_deck_played();
	const games = (top: Top) =>
		`${m.games_count({ count: top.games })}, ${m.wins_count({ count: top.wins })}`;
	const range = (top: Top) => {
		const found = wilson(top.wins, top.games);
		return found ? percentRange(found) : '';
	};

	$effect(() => {
		bench.online = online;
	});

	$effect(() => {
		if (look !== 'editor' || !data.matches.length) return;
		untrack(() => (bench.tray = tray));
		return () => {
			bench.tray = null;
		};
	});
</script>

{#snippet create()}
	<Button size={look === 'editor' ? 'sm' : 'default'} href={href('/decks/new')}
		><HugeiconsIcon icon={Add01Icon} aria-hidden="true" />{m.new_deck()}</Button
	>
{/snippet}

{#snippet guest()}
	{#if data.offline}
		<p class="max-w-64 text-sm text-muted-foreground">{m.dashboard_offline()}</p>
		<div>
			<Button variant="outline" class="bg-background" disabled={retrying} onclick={retry}
				>{m.desktop_retry()}</Button
			>
		</div>
	{:else if data.me}
		<p class="max-w-64 text-sm text-muted-foreground">{m.dashboard_top_empty()}</p>
	{:else}
		<p class="max-w-64 text-sm text-muted-foreground">{m.dashboard_login_text()}</p>
		<div>{@render login()}</div>
	{/if}
{/snippet}

{#snippet label(text: string)}
	<p class={look === 'editor' ? 'text-muted-foreground' : 'eyebrow text-muted-foreground'}>
		{text}
	</p>
{/snippet}

{#snippet cards(ids: string[], name: string, className: string)}
	<ul class="flex flex-none gap-1" aria-label={name}>
		{#each ids as id (id)}<li class="flex-none">
				<CardAvatar {id} card={catalog.get(id)} class={className} />
			</li>{/each}
	</ul>
{/snippet}

{#snippet faces(size: string, className: string)}
	<ul class={className}>
		{#each art as id (id)}
			<li class="min-w-0"><Art {id} card={catalog.get(id)} {size} /></li>
		{/each}
	</ul>
{/snippet}

{#snippet result(match: Match)}
	{@const r = RESULTS[match.result]}
	<span
		class={['flex flex-none items-center gap-1.5 font-medium', r.tone]}
		style:width="calc({longest}ch + 1.75rem)"
		><HugeiconsIcon icon={r.icon} aria-hidden="true" class="size-4 flex-none" /><span
			class="truncate">{r.label()}</span
		></span
	>
{/snippet}

{#snippet flags(match: Match)}
	{#if match.gameMode !== 10}<Badge variant="outline">{modeName(match.gameMode)}</Badge>{/if}
	{#if match.isAi}<Badge variant="outline">{m.ai()}</Badge>{/if}
	{#if match.disputed}<Badge variant="destructive">{m.disputed()}</Badge>{/if}
{/snippet}

{#snippet matchRow(match: Match, select: boolean)}
	<li
		class={[
			'relative flex min-h-11 flex-wrap items-center gap-x-3 gap-y-1 border-b px-4 py-2 text-sm last:border-b-0',
			select && 'transition-colors hover:bg-row',
			select && shown === match && bench.open && !bench.picked && 'bg-row'
		]}
		{@attach select && press(() => inspect(match))}
	>
		{#if select}
			<button
				type="button"
				class="absolute inset-0 outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
				aria-pressed={shown === match && !bench.picked}
				aria-label="{m.bench_inspector()}: {RESULTS[match.result].label()}"
			></button>
		{/if}
		{@render result(match)}
		{@render cards(match.myCards, m.my_cards(), 'relative size-6')}
		<span class="text-xs text-muted-foreground @max-lg:hidden">{m.bench_against()}</span>
		{@render cards(match.opponentCards, m.opponent_cards(), 'relative size-6')}
		{@render flags(match)}
		<span class="ml-auto flex gap-3 text-xs whitespace-nowrap text-muted-foreground tabular-nums">
			<span class="@max-xl:hidden">{m.pace_turns_n({ count: match.turnCount })}</span>
			<Time iso={match.startUtc} relative class="relative" />
		</span>
	</li>
{/snippet}

{#snippet nav()}
	{#if !data.first || data.next}
		<nav class="flex justify-between gap-2 border-t px-2 py-1" aria-label={m.pages()}>
			{#if !data.first}
				<a
					class={buttonVariants({ variant: 'ghost', size: 'sm' })}
					href={queryHref(page.url, { before: null })}>{m.first_page()}</a
				>
			{:else}<span></span>{/if}
			{#if data.next}
				<a
					class={buttonVariants({ variant: 'ghost', size: 'sm' })}
					href={queryHref(page.url, { before: data.next })}>{m.next_page()}</a
				>
			{/if}
		</nav>
	{/if}
{/snippet}

{#snippet empty(text: string)}
	<div class="relative isolate grid min-h-32 flex-1 place-items-center overflow-hidden">
		<Material fixed kind="blueprint" moire class="opacity-60 grayscale" />
		<p class="mx-4 plate px-3 py-2 text-sm text-muted-foreground">{text}</p>
	</div>
{/snippet}

{#snippet publish(top: Top)}
	{#if top.deck && top.deck.status !== 'public'}
		<span class="relative flex-none"><PublishDialog deck={top.deck} {writes} /></span>
	{/if}
{/snippet}

{#snippet deckName(top: Top)}
	{#if top.deck?.status === 'public'}
		<a class="hover:underline" href={href(`/decks/${top.deck.id}`)} data-private>{top.deck.name}</a>
	{:else}<span data-private title={top.deck ? undefined : m.dashboard_deck_unsaved()}
			>{nameOf(top)}</span
		>{/if}
{/snippet}

{#snippet rate(top: Top, className: string)}
	<span class={className} style:color={winRateColor(top.winRate)}
		><span class="sr-only">{m.win_rate()}</span> {percent(top.winRate)}</span
	>
{/snippet}

{#snippet curve()}
	{#if trend}
		<div class="relative isolate min-h-16 overflow-hidden border-b border-l border-foreground/30">
			<Material
				fixed
				kind="blueprint"
				seed={11}
				levels={0}
				class="size-[calc(100%+0.75rem)] opacity-70"
			/>
			<svg
				viewBox="0 0 100 100"
				preserveAspectRatio="none"
				class="absolute inset-0 size-full"
				aria-hidden="true"
				><path
					d={trend}
					fill="none"
					stroke="var(--primary)"
					stroke-width="1.5"
					stroke-linejoin="round"
					vector-effect="non-scaling-stroke"
				/></svg
			>
		</div>
	{/if}
{/snippet}

{#snippet patch()}
	{#if data.patch}
		<p class="flex items-baseline gap-3 text-[13px]/4.5">
			<a
				class="min-w-0 flex-1 truncate hover:underline"
				href={data.patch.url}
				target="_blank"
				rel="external noopener"
				aria-label={m.patch_notes_read_label({ title: data.patch.title })}
				>{data.patch.title}
				<HugeiconsIcon
					icon={ArrowUpRight01Icon}
					aria-hidden="true"
					class="inline size-[1em] align-[-0.125em]"
				/></a
			>
			<Time iso={data.patch.publishedAt} class="flex-none text-xs text-muted-foreground" />
		</p>
	{:else}
		<p class="text-[13px]/4.5 text-muted-foreground">{m.dashboard_patch_none()}</p>
	{/if}
{/snippet}

{#snippet below()}
	<section class="grid @xl/main:grid-cols-2 @xl/main:divide-x @max-xl/main:[&>*+*]:border-t">
		<div class="grid min-w-0 grid-cols-1 content-start gap-2 p-4">
			<div class="flex flex-wrap items-baseline justify-between gap-x-3">
				{@render label(m.analytics_steam_players())}
				<a
					class="text-xs text-muted-foreground underline underline-offset-4 hover:text-foreground"
					href={STEAM_STORE}
					target="_blank"
					rel="external noopener">{m.steam_data()}</a
				>
			</div>
			{#if trend}{@render curve()}{:else}<p class="text-[13px] text-muted-foreground">
					{m.dashboard_players_none()}
				</p>{/if}
		</div>
		<div class="grid min-w-0 grid-cols-1 content-start gap-2 p-4">
			{@render label(m.home_patch_title())}
			{@render patch()}
		</div>
	</section>
{/snippet}

{#snippet boardHead()}
	<h2 class="flex-1">{m.tiers_title()}</h2>
	<a
		class="text-xs font-normal tracking-normal text-foreground normal-case hover:underline"
		href={href('/stats')}>{m.dashboard_all_stats()}</a
	>
{/snippet}

{#snippet verdict(big: boolean)}
	{@render label(
		mine
			? m.overlay_deck()
			: data.offline
				? m.desktop_state_offline()
				: m.bench_best_cards({ version: data.version ?? '' })
	)}
	{#if mine}
		<p
			class={look === 'editor'
				? 'truncate font-medium'
				: 'truncate font-heading text-[18px]/5.5 tracking-[-0.01em]'}
		>
			{@render deckName(mine)}
		</p>
		{@render rate(
			mine,
			big
				? 'font-heading text-[52px]/[54px] tracking-[-0.02em] tabular-nums'
				: 'font-heading text-[32px]/9 tracking-[-0.02em] tabular-nums'
		)}
		<RangeBar games={mine.games} wins={mine.wins} class="max-w-56" />
	{:else}
		{@render guest()}
	{/if}
{/snippet}

{#snippet tray()}
	<div class="flex h-7.5 flex-none border-b bg-card">
		<h2 class="flex items-center border-r bg-background px-3 text-xs">{m.me_matches()}</h2>
		<button
			type="button"
			class="ml-auto flex w-8 items-center justify-center text-muted-foreground outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
			aria-label={m.bench_close()}
			onclick={() => (bench.low = false)}
			><HugeiconsIcon icon={Cancel01Icon} aria-hidden="true" class="size-3" /></button
		>
	</div>
	<div class="flex min-h-0 flex-1">
		<div class="@container min-w-0 flex-1 overflow-y-auto">
			<ul>
				{#each data.matches as match (match.gameUid)}
					{@const top = data.top.find(
						(t) => [...t.cards].sort().join() === [...match.myCards].sort().join()
					)}
					<li
						class={[
							'relative flex h-7.5 items-center gap-4 border-b px-3 whitespace-nowrap transition-colors hover:bg-row',
							shown === match && 'bg-row'
						]}
						{@attach press(() => (bench.match = match.gameUid))}
					>
						<button
							type="button"
							class="absolute inset-0 outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
							aria-pressed={shown === match}
							aria-label="{m.hp_curve()}: {RESULTS[match.result].label()}"
						></button>
						{@render result(match)}
						<span class="w-36 truncate @max-2xl:hidden" data-private
							>{top ? nameOf(top) : modeName(match.gameMode)}</span
						>
						{@render cards(match.myCards, m.my_cards(), 'relative size-5 border')}
						<span class="text-muted-foreground @max-lg:hidden">{m.bench_against()}</span>
						{@render cards(match.opponentCards, m.opponent_cards(), 'relative size-5 border')}
						{@render flags(match)}
						<span class="ml-auto flex gap-5 text-xs text-muted-foreground tabular-nums">
							<span class="@max-2xl:hidden">{m.pace_turns_n({ count: match.turnCount })}</span>
							<span class="@max-2xl:hidden">{minutes(match.durationMs)}</span>
							<Time iso={match.startUtc} relative class="relative" />
						</span>
					</li>
				{/each}
			</ul>
			{@render nav()}
		</div>
		{#if shown}
			<HpPlot match={shown} axis={false} class="w-90 flex-none border-l px-3 py-2.5 max-xl:w-72" />
		{/if}
	</div>
{/snippet}

{#if look === 'sheet'}
	<SheetHead kind="contour" seed={2} action={data.me ? create : undefined}>
		<h1
			data-private={data.me && ''}
			class="font-heading text-[40px]/11 font-normal tracking-[-0.01em] text-balance wrap-anywhere italic"
		>
			{title}
		</h1>
	</SheetHead>
	<div>
		<Hero kind="dither" seed={19} edge={316} class="flex min-h-73 @max-2xl:flex-col">
			<div class="flex w-64 max-w-full flex-none flex-col gap-1.5 p-6 @4xl:w-85">
				{@render verdict(true)}
				{#if mine}
					<p class="flex flex-wrap justify-between gap-x-3 text-xs/4 tabular-nums">
						<span class="text-muted-foreground">{range(mine)}</span><span>{games(mine)}</span>
					</p>
					{#if mine.deck?.status === 'public'}
						<div class="mt-auto pt-3">
							<Button variant="outline" class="bg-background" href={href(`/decks/${mine.deck.id}`)}
								><HugeiconsIcon
									icon={ArrowRight02Icon}
									aria-hidden="true"
								/>{m.admin_open_deck()}</Button
							>
						</div>
					{/if}
				{/if}
			</div>
			<div class="flex min-w-0 flex-1 items-center justify-end px-6 py-6 @4xl:px-8">
				{@render faces('140px', 'grid w-full max-w-152 grid-cols-4 gap-2 pl-3 @4xl:gap-4')}
			</div>
		</Hero>
		<div class="band border-t" aria-hidden="true"></div>
	</div>
	{#if data.me && !data.matches.length && !data.top.length && data.first !== false}
		<section>
			<div class="list-head h-10 px-6"><h2>{m.me_matches()}</h2></div>
			<div class="relative isolate grid min-h-48 place-items-center overflow-hidden">
				<Material fixed kind="blueprint" moire class="opacity-60 grayscale" />
				<div class="mx-4 grid justify-items-center gap-3 plate px-4 py-3 text-center text-sm">
					<p>{m.me_no_matches()}</p>
					<p class="text-muted-foreground">{m.download_step_play()}</p>
					{#if ssr}<Button variant="outline" href={href('/download')}>{m.download_app()}</Button
						>{/if}
				</div>
			</div>
		</section>
	{:else if data.me}
		<section class="grid @4xl/main:grid-cols-2 @4xl/main:divide-x @max-4xl/main:[&>*+*]:border-t">
			<div class="@container flex min-w-0 flex-col">
				<div class="list-head h-10 px-6">
					<h2>{data.first ? m.sidebar_last_match() : m.bench_match()}</h2>
				</div>
				{#if last}
					<ul>{@render matchRow(last, docked())}</ul>
					<HpPlot
						match={last}
						title="{m.hp_curve()}, {minutes(last.durationMs)}"
						axis={false}
						class="min-h-33 flex-1 border-t px-4 py-3"
					/>
				{:else}
					{@render empty(m.me_no_matches())}
				{/if}
			</div>
			<div class="@container flex min-w-0 flex-col">
				<div class="list-head h-10 px-6">
					<h2 class="flex-1">{m.me_matches()}</h2>
					<a
						class="text-xs font-normal tracking-normal text-foreground normal-case hover:underline"
						href={href('/settings')}>{m.bench_all_matches()}</a
					>
				</div>
				{#if data.matches.length > 1 || (last && !data.first)}
					<ul>
						{#each data.matches.slice(1) as match (match.gameUid)}
							{@render matchRow(match, docked())}
						{/each}
					</ul>
				{:else}
					{@render empty(m.me_no_matches())}
				{/if}
				<div class="mt-auto">{@render nav()}</div>
			</div>
		</section>
		<section>
			<div class="list-head h-10 px-6"><h2>{m.dashboard_top_title()}</h2></div>
			{#if data.top.length}
				<ol class="grid @3xl/main:grid-cols-3 @3xl/main:divide-x @max-3xl/main:[&>*+*]:border-t">
					{#each data.top as top (top.cards.join())}
						<li class="grid min-w-0 content-start gap-3 px-6 pt-4 pb-4">
							<ul class="grid max-w-67 grid-cols-4 gap-2 pt-1 pl-1">
								{#each top.deck?.cards ?? top.cards as id (id)}
									<li><Art {id} card={catalog.get(id)} size="60px" /></li>
								{/each}
							</ul>
							<div class="flex flex-wrap items-center gap-x-3 gap-y-1">
								<div class="min-w-20 flex-1">
									<p class="line-clamp-2 text-sm/5 font-medium">{@render deckName(top)}</p>
									<p class="truncate text-xs/4 text-muted-foreground">{games(top)}</p>
								</div>
								{@render publish(top)}
								<div class="text-right tabular-nums">
									{@render rate(top, 'block text-sm/5')}
									<p class="text-xs/4 whitespace-nowrap text-muted-foreground">{range(top)}</p>
								</div>
							</div>
						</li>
					{/each}
				</ol>
			{:else}
				{@render empty(m.dashboard_top_empty())}
			{/if}
		</section>
	{/if}
	<section class="grid @xl/main:grid-cols-3 @xl/main:divide-x @max-xl/main:[&>*+*]:border-t">
		<div class="grid min-w-0 grid-cols-1 content-start gap-0.5 px-6 py-4">
			{@render label(m.dashboard_players_title())}
			<p class="font-heading text-[26px]/[30px] tabular-nums">
				{data.steam?.current ? number.format(data.steam.current.players) : '—'}
			</p>
			<p class="text-xs/4 text-muted-foreground">{m.dashboard_players_steam()}</p>
			<div class="pt-2">{@render curve()}</div>
		</div>
		<div class="grid min-w-0 grid-cols-1 content-start gap-0.5 px-6 py-4">
			{@render label(m.dashboard_players_site())}
			<p class="font-heading text-[26px]/[30px] tabular-nums">
				{online == null ? '—' : number.format(online)}
			</p>
			<a
				class="text-xs/4 text-muted-foreground underline underline-offset-4 hover:text-foreground"
				href={STEAM_STORE}
				target="_blank"
				rel="external noopener">{m.steam_data()}</a
			>
		</div>
		<div class="grid min-w-0 grid-cols-1 content-start gap-0.5 px-6 py-4">
			{@render label(m.dashboard_version_title())}
			<p class="font-heading text-[26px]/[30px] tabular-nums">{data.version ?? '—'}</p>
			{@render patch()}
		</div>
	</section>
	<section>
		<div class="list-head h-10 px-6">{@render boardHead()}</div>
		<TierBoard data={data.stats} {catalog} size="lg" />
	</section>
{:else}
	<div class="divide-y">
		<Hero kind="dither" seed={17} weight={1.1} edge={280} class="flex min-h-67 flex-col p-4">
			<div class="flex items-start gap-4 @max-md:flex-wrap">
				<h1
					data-private={data.me && ''}
					class="max-w-65 font-heading text-[40px]/11 font-normal tracking-[-0.01em] text-balance wrap-anywhere italic"
				>
					{title}
				</h1>
				{#if data.me}<div class="ml-auto">{@render create()}</div>{/if}
			</div>
			<div class="mt-auto flex items-end gap-4 pt-4 @max-lg:flex-col @max-lg:items-stretch">
				<div class="grid w-50 flex-none content-end gap-1">
					{@render verdict(false)}
					{#if mine}
						<p class="text-xs/4 text-muted-foreground">{range(mine)}</p>
						<p class="text-xs/4 tabular-nums">{games(mine)}</p>
					{/if}
				</div>
				{@render faces('92px', 'ml-auto grid w-full max-w-98 grid-cols-4 gap-2')}
			</div>
		</Hero>
		{#if data.me}
			<section class="@container">
				<div class="dense-head">
					<h2 class="flex-1">{m.bench_other_decks()}</h2>
					<span class="text-right @max-md:hidden">{m.games()}</span>
					<span class="w-18 @max-sm:hidden"></span>
					<span class="w-12 text-right">{m.bench_win()}</span>
				</div>
				{#if others.length}
					<ol class="divide-y">
						{#each others as top (top.cards.join())}
							<li class="flex h-8 items-center gap-3 px-3 tabular-nums">
								{@render cards(top.deck?.cards ?? top.cards, nameOf(top), 'size-5 border')}
								<span class="min-w-0 flex-1 truncate">{@render deckName(top)}</span>
								{@render publish(top)}
								<span class="text-muted-foreground @max-md:hidden">{games(top)}</span>
								<RangeBar games={top.games} wins={top.wins} class="w-18 @max-sm:hidden" />
								{@render rate(top, 'w-12 text-right')}
							</li>
						{/each}
					</ol>
				{:else}
					{@render empty(mine ? m.bench_other_none() : m.dashboard_top_empty())}
				{/if}
			</section>
			{#if !data.matches.length}
				<section>
					<div class="dense-head"><h2>{m.me_matches()}</h2></div>
					{@render empty(m.me_no_matches())}
				</section>
			{/if}
		{/if}
		<section>
			<div class="dense-head">{@render boardHead()}</div>
			<TierBoard data={data.stats} {catalog} size="sm" />
		</section>
		{@render below()}
	</div>
{/if}
