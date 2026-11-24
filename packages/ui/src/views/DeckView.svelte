<script lang="ts">
	import type { Snippet } from 'svelte';
	import { afterNavigate, goto } from '$app/navigation';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { ArrowLeft02Icon } from '@hugeicons/core-free-icons';
	import { entryName, percent, winRateColor } from '#ui';
	import { art, href, loginHref } from '$host';
	import Author from '#ui/components/Author.svelte';
	import CardBadge from '#ui/components/CardBadge.svelte';
	import CardBadgeStack from '#ui/components/CardBadgeStack.svelte';
	import DeckCards from '#ui/components/DeckCards.svelte';
	import DeckComments from '#ui/components/DeckComments.svelte';
	import DeckVotes from '#ui/components/DeckVotes.svelte';
	import Description from '#ui/components/Description.svelte';
	import Dialog from '#ui/components/Dialog.svelte';
	import Guide from '#ui/components/Guide.svelte';
	import MatchupList from '#ui/components/MatchupList.svelte';
	import Report from '#ui/components/Report.svelte';
	import Time from '#ui/components/Time.svelte';
	import { Badge } from '#ui/components/ui/badge/index.js';
	import { Button, buttonVariants } from '#ui/components/ui/button/index.js';
	import { Textarea } from '#ui/components/ui/textarea/index.js';
	import TitleRow from '#ui/components/TitleRow.svelte';
	import WinRange from '#ui/components/WinRange.svelte';
	import { text } from '#ui/deck.js';
	import { pageUrl } from '#ui/modal.js';
	import { comments as counts } from '#ui/live.js';
	import { starsPerGame } from '#ui/stars.js';
	import { hydrated } from '#ui/ready.svelte.js';
	import { submit, type Writes } from '#ui/writes.js';
	import { m } from '$paraglide/messages.js';
	import type { deckData, Me } from './data.js';

	let {
		data,
		writes,
		exportImage
	}: {
		data: Awaited<ReturnType<typeof deckData>> & { me: Me | null };
		writes: Writes;
		exportImage?: Snippet;
	} = $props();

	let form = $state<{ key: string; error: string | null } | null>(null);
	const done = (key: string) => (error: string | null) => (form = { key, error });
	afterNavigate(() => (form = null));
	const js = hydrated();

	const deck = $derived(data.deck);
	const me = $derived(data.me);
	const author = $derived(me?.id === deck.authorId);
	const open = $derived(deck.status === 'public');
	const known = $derived(data.cards.filter((c) => c !== null));
	const catalog = $derived(new Map([...data.others, ...known].map((c) => [c.id, c])));
	const hp = $derived(known.reduce((sum, c) => sum + c.hp, 0));
	const income = $derived(known.reduce((sum, c) => sum + c.goldIncome, 0));
	const commentCount = $derived(counts.get(deck.id)?.comments ?? deck.comments);
	const error = (key: string) => (form?.key === key ? form.error : null);
	const stats = $derived([
		[m.version_label({ version: deck.stats.version }), deck.stats.current],
		[m.all_versions(), deck.stats.all]
	] as const);
</script>

<svelte:head>
	<title>{deck.name} · {m.site_name()}</title>
</svelte:head>

{#snippet alert(key: string)}
	{#if error(key)}<p role="alert" class="text-sm text-destructive">{error(key)}</p>{/if}
{/snippet}

{#snippet heading(title: string)}
	<h2 class="font-heading text-2xl font-normal tracking-tight">{title}</h2>
{/snippet}

{#snippet detail(label: string, value: string, count: string, rate?: number | null, games = 0)}
	<div class="grid content-start gap-0.5">
		<dt class="eyebrow text-[10px] text-muted-foreground">{label}</dt>
		<dd class="grid justify-items-start tabular-nums">
			<span class="text-lg" style:color={rate === undefined ? undefined : winRateColor(rate)}
				>{value}</span
			>
			<span class="text-xs text-muted-foreground">{count}</span>
			{#if rate !== undefined}<WinRange {games} {rate} />{/if}
		</dd>
	</div>
{/snippet}

<TitleRow
	class="grid gap-6 row lg:grid-cols-[minmax(0,20rem)_minmax(0,1fr)] lg:grid-rows-[auto_1fr] lg:gap-x-10"
>
	<div class="grid min-w-0 content-start gap-3 lg:col-start-2">
		<a
			class="eyebrow text-muted-foreground transition-colors hover:text-foreground"
			href={href('/decks')}
			><HugeiconsIcon
				icon={ArrowLeft02Icon}
				aria-hidden="true"
				class="inline size-[1em] align-[-0.125em]"
			/>
			{m.all_decks()}</a
		>
		<div class="flex flex-wrap items-center gap-2">
			<h1 class="font-heading text-3xl font-normal tracking-tight wrap-anywhere sm:text-4xl">
				{deck.name}
			</h1>
			{#if !open}<Badge variant="secondary">{m.draft()}</Badge>{/if}
		</div>
		<div
			class="flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-muted-foreground tabular-nums"
		>
			<span class="flex min-w-0 text-sm text-foreground">
				<Author name={deck.authorName} avatar={deck.authorAvatar} />
			</span>
			<span>{m.version_label({ version: deck.appVersion })}</span>
			<span>{m.created_on()} <Time iso={deck.createdAt} /></span>
			{#if deck.publishedAt && open}
				<span>{m.published_on()} <Time iso={deck.publishedAt} /></span>
			{/if}
			{#if deck.updatedAt !== deck.createdAt}
				<span>{m.updated_on()} <Time iso={deck.updatedAt} /></span>
			{/if}
		</div>
		<CardBadgeStack>
			<CardBadge type="hp" label={m.total_hp()} value={hp} />
			<CardBadge type="income" label={m.total_income()} value={income} />
		</CardBadgeStack>

		<div class="flex flex-wrap items-center gap-2">
			{#if open}<DeckComments {deck} />{/if}
			<DeckVotes {deck} vote={writes.vote} />
			{@render exportImage?.()}
			{#if me && open && !author}<Report type="deck" id={deck.id} report={writes.report} />{/if}
			{#if author}
				<Button variant="outline" size="sm" href={href(`/decks/${deck.id}/edit`)}>{m.edit()}</Button
				>
				<form
					onsubmit={submit(
						() => (open ? writes.unpublish(deck.id) : writes.publish(deck.id)),
						done('status')
					)}
				>
					<Button type="submit" size="sm" variant={open ? 'outline' : 'default'} {...js.lock()}>
						{open ? m.unpublish() : m.publish()}
					</Button>
				</form>
				<Dialog
					id="delete-deck"
					label={m.delete()}
					title={m.delete_deck_title()}
					variant="destructive"
				>
					<p class="mb-4 text-sm">{m.delete_deck_text()}</p>
					<form
						onsubmit={submit(
							() => writes.deleteDeck(deck.id),
							done('delete'),
							() => goto(`${href('/decks')}?tab=mine`, { invalidateAll: true })
						)}
						class="flex justify-end gap-2"
					>
						<Button type="submit" variant="ghost" formmethod="dialog">{m.cancel()}</Button>
						<Button type="submit" variant="destructive" {...js.lock()}>{m.delete()}</Button>
					</form>
				</Dialog>
			{/if}
		</div>
		{@render alert('status')}
		{@render alert('delete')}
	</div>

	<div class="max-w-120 lg:col-start-1 lg:row-span-2 lg:row-start-1">
		<DeckCards
			cards={deck.cards}
			{catalog}
			large
			class="lg:grid-cols-2 lg:gap-4 lg:pt-[4.4%] lg:pl-[4.4%]"
		/>
	</div>

	<section class="grid min-w-0 gap-3 lg:col-start-2 lg:self-end">
		{@render heading(m.stats())}
		<div class="divide-y border bg-card">
			{#each stats as [label, s] (label)}
				<div class="grid gap-2 p-4">
					<h3 class="eyebrow text-muted-foreground">{label}</h3>
					<dl class="grid grid-cols-3 gap-2">
						<div class="grid gap-0.5">
							<dt class="eyebrow text-[10px] text-muted-foreground">{m.win_rate()}</dt>
							<dd class="grid justify-items-start">
								<span class="text-2xl tabular-nums" style:color={winRateColor(s.winRate)}
									>{percent(s.winRate)}</span
								>
								<WinRange games={s.games} wins={s.wins} />
							</dd>
						</div>
						<div class="grid gap-0.5">
							<dt class="eyebrow text-[10px] text-muted-foreground">{m.games()}</dt>
							<dd class="text-2xl tabular-nums">{s.games}</dd>
						</div>
						<div class="grid gap-0.5">
							<dt class="eyebrow text-[10px] text-muted-foreground">{m.wins()}</dt>
							<dd class="text-2xl tabular-nums">{s.wins}</dd>
						</div>
						{@render detail(
							m.stars_per_game(),
							starsPerGame(s.starsPerGame),
							m.games_count({ count: s.starsGames })
						)}
						{@render detail(
							m.first_win_rate(),
							percent(s.firstWinRate),
							m.games_count({ count: s.firstGames }),
							s.firstWinRate,
							s.firstGames
						)}
						{@render detail(
							m.second_win_rate(),
							percent(s.secondWinRate),
							m.games_count({ count: s.secondGames }),
							s.secondWinRate,
							s.secondGames
						)}
						{#if s.hpGames}
							{@render detail(
								m.behind_win_rate(),
								percent(s.behindWinRate),
								m.games_count({ count: s.behindGames }),
								s.behindWinRate,
								s.behindGames
							)}
							{@render detail(
								m.lead_wins(),
								percent(s.leadWinShare),
								m.wins_count({ count: s.leadWins })
							)}
						{/if}
					</dl>
				</div>
			{/each}
		</div>
	</section>
</TitleRow>

<section class="grid gap-3 row">
	{@render heading(m.card_matchups_title())}
	<div class="grid gap-3 lg:grid-cols-2 lg:gap-6">
		<MatchupList title={m.strong_against()} rows={data.matchups.strong} {catalog} />
		<MatchupList title={m.weak_against()} rows={data.matchups.weak} {catalog} />
	</div>
	<p class="text-xs text-muted-foreground">
		{m.deck_matchups_text({ version: deck.stats.version })}
	</p>
</section>

<section>
	<h2 class="section-head font-heading text-2xl font-normal tracking-tight">{m.talents()}</h2>
	<div>
		<ul class="cells grid sm:grid-cols-2 lg:grid-cols-4">
			{#each deck.cards as id, i (id)}
				{@const card = catalog.get(id)}
				{@const talent = data.cards[i]?.talents[deck.talents[i]]}
				<li class="grid content-start gap-3 px-(--gutter) py-5">
					{#if card}
						<a
							class="flex min-w-0 items-center gap-3 text-sm font-medium hover:underline"
							href={href(`/cards/${id}`)}
						>
							<img
								src={art(`avatar/${id}.webp`)}
								alt=""
								loading="lazy"
								decoding="async"
								class="el-{card.element} size-8 shrink-0 rounded-xs border-2 border-(--el) bg-(--el)"
							/>
							<span class="truncate">{card.name ?? id}</span>
						</a>
					{:else}
						<span class="truncate text-sm text-muted-foreground"
							>{m.unknown_card()} <span class="font-mono text-xs">{id.slice(0, 8)}</span></span
						>
					{/if}
					<div class="grid gap-1.5">
						{#if talent}
							<h3 class="text-[15px] leading-snug font-semibold">{entryName(talent)}</h3>
							<Description text={talent.description} entry={talent} keywords={data.keywords} />
						{:else}
							<p class="text-sm">{m.talent_n({ n: deck.talents[i] + 1 })}</p>
						{/if}
					</div>
				</li>
			{/each}
		</ul>
	</div>
</section>

{#if deck.guideHtml.trim()}
	<section class="grid gap-3 row">
		<h2 class="font-heading text-2xl font-normal tracking-tight">{m.guide()}</h2>
		<Guide html={deck.guideHtml} />
	</section>
{/if}

{#if open}
	<section id="comments">
		<h2 class="section-head font-heading text-2xl font-normal tracking-tight">
			{m.comments()}
			<span class="text-muted-foreground tabular-nums">{commentCount}</span>
		</h2>
		{#if data.comments.length}
			<ul class="divide-y">
				{#each data.comments as c (c.id)}
					<li class="grid gap-2 px-(--gutter) py-4">
						<div class="flex flex-wrap items-center gap-x-2 gap-y-1 text-sm">
							<Author name={c.authorName} avatar={c.authorAvatar} />
							<Time iso={c.createdAt} class="text-xs text-muted-foreground" />
							{#if c.updatedAt !== c.createdAt}
								<span class="text-xs text-muted-foreground">{m.edited()}</span>
							{/if}
						</div>
						<p class="text-sm leading-6 wrap-anywhere whitespace-pre-line" data-private>{c.body}</p>
						{#if me?.id === c.authorId}
							<div class="flex flex-wrap items-start gap-2">
								<details class="open:basis-full">
									<summary class={buttonVariants({ variant: 'ghost', size: 'sm' })}
										>{m.edit()}</summary
									>
									<form
										onsubmit={submit(
											(f) => writes.editComment(c.id, text(f, 'body')),
											done(`comment-${c.id}`)
										)}
										class="mt-2 grid gap-2"
									>
										<label class="grid gap-1.5 text-sm">
											<span class="font-medium">{m.your_comment()}</span>
											<Textarea name="body" required value={c.body} data-private />
										</label>
										<Button type="submit" size="sm" class="justify-self-start" {...js.lock()}
											>{m.save()}</Button
										>
									</form>
								</details>
								<form onsubmit={submit(() => writes.deleteComment(c.id), done(`comment-${c.id}`))}>
									<Button type="submit" variant="ghost" size="sm" {...js.lock()}
										>{m.delete()}</Button
									>
								</form>
							</div>
						{:else if me}
							<div class="flex flex-wrap items-center gap-2">
								<Report type="comment" id={c.id} report={writes.report} />
							</div>
						{/if}
						{@render alert(`comment-${c.id}`)}
					</li>
				{/each}
			</ul>
		{:else}
			<p class="px-(--gutter) pb-8 text-sm text-muted-foreground">{m.no_comments()}</p>
		{/if}

		{#if me}
			<form
				onsubmit={submit((f) => writes.comment(deck.id, text(f, 'body')), done('comment'))}
				class="grid gap-2 border-t row"
			>
				<label for="comment-body" class="text-sm font-medium">{m.add_comment()}</label>
				<Textarea id="comment-body" name="body" required rows={3} data-private />
				{@render alert('comment')}
				<Button type="submit" class="justify-self-start" {...js.lock()}>{m.post_comment()}</Button>
			</form>
		{:else}
			<p class="border-t row text-sm">
				<a class="underline underline-offset-4" href={loginHref(pageUrl())} rel="external"
					>{m.login_to_comment()}</a
				>
			</p>
		{/if}
	</section>
{/if}
