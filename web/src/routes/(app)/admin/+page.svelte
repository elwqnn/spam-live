<script lang="ts">
	import { enhance } from '$app/forms';
	import { page } from '$app/state';
	import { closeAfter, formAction, href, modeName, queryHref } from '#lib';
	import Analytics from './Analytics.svelte';
	import SteamPlayers from './SteamPlayers.svelte';
	import { layout } from '@spam-live/ui/bench.svelte.js';
	import DeckCards from '@spam-live/ui/components/DeckCards.svelte';
	import Dialog from '@spam-live/ui/components/Dialog.svelte';
	import FilterMenu from '@spam-live/ui/components/FilterMenu.svelte';
	import Material from '@spam-live/ui/components/Material.svelte';
	import Time from '@spam-live/ui/components/Time.svelte';
	import SheetHead from '@spam-live/ui/components/workbench/SheetHead.svelte';
	import { Badge } from '@spam-live/ui/components/ui/badge/index.js';
	import { Button, buttonVariants } from '@spam-live/ui/components/ui/button/index.js';
	import { DialogClose } from '@spam-live/ui/components/ui/dialog/index.js';
	import { Input } from '@spam-live/ui/components/ui/input/index.js';
	import * as Table from '@spam-live/ui/components/ui/table/index.js';
	import type { Filter } from '@spam-live/ui/filter.js';
	import { m } from '#lib/paraglide/messages.js';
	import type { PageProps } from './$types';

	let { data, form }: PageProps = $props();

	const sheet = $derived(layout() === 'sheet');
	const catalog = $derived(new Map(data.cards.map((c) => [c.id, c])));
	const tabs = [
		['reports', m.admin_reports],
		['users', m.admin_users],
		['matches', m.admin_matches],
		['cards', m.admin_cards],
		['analytics', m.admin_analytics],
		['feedback', m.admin_feedback]
	] as const;
	const kinds = { bug: m.feedback_bug, idea: m.feedback_idea, other: m.feedback_other };
	const ranges: Filter = $derived({
		id: 'range',
		label: m.analytics_range(),
		default: '7d',
		options: [
			{ value: '24h', label: m.range_24h() },
			{ value: '7d', label: m.trend_week() },
			{ value: '30d', label: m.range_30d() }
		]
	});
	const link = (active: boolean) =>
		buttonVariants({ variant: active ? 'secondary' : 'ghost', size: 'sm' });
	const item = $derived(['grid gap-2 px-(--gutter)', sheet ? 'py-4 text-sm' : 'py-2.5']);
</script>

<svelte:head>
	<title>{m.admin_title()} · {m.site_name()}</title>
</svelte:head>

{#snippet head(title: string, count?: number)}
	<div class={sheet ? 'list-head h-10 px-(--gutter)' : 'dense-head'}>
		<h2 class="min-w-0 flex-1 truncate">{title}</h2>
		{#if count != null}<span class="tabular-nums">{count}</span>{/if}
	</div>
{/snippet}

{#snippet empty(text: string)}
	<div class="relative isolate grid min-h-32 place-items-center overflow-hidden">
		<Material fixed kind="blueprint" moire class="opacity-60 grayscale" />
		<p class={['mx-4 plate px-3 py-2 text-muted-foreground', sheet && 'text-sm']}>{text}</p>
	</div>
{/snippet}

{#snippet toolbar()}
	<nav aria-label={m.admin_title()} class="flex flex-wrap gap-1">
		{#each tabs as [key, label] (key)}
			<a
				class={link(data.tab === key)}
				aria-current={data.tab === key ? 'page' : undefined}
				href={queryHref(page.url, { tab: key === 'reports' ? null : key })}>{label()}</a
			>
		{/each}
	</nav>
	{#if data.tab === 'analytics' && data.analytics}
		<div class="ml-auto"><FilterMenu filter={ranges} /></div>
	{/if}
{/snippet}

{#if sheet}
	<SheetHead kind="contour" seed={8}>
		<h1 class="font-heading text-[32px]/9 font-normal tracking-[-0.02em]">{m.admin_title()}</h1>
	</SheetHead>
	<div class="flex min-h-14 flex-wrap items-center gap-x-4 gap-y-2 px-(--gutter) py-3">
		{@render toolbar()}
	</div>
{:else}
	<div class="flex min-h-11 flex-wrap items-center gap-x-4 gap-y-1.5 px-3 py-1.5">
		<h1 class="sr-only">{m.admin_title()}</h1>
		{@render toolbar()}
	</div>
{/if}

{#if form?.error}
	<p role="alert" class={['px-(--gutter) py-2.5 text-destructive', sheet && 'text-sm']}>
		{form.error}
	</p>
{:else if form}
	<p role="status" class={['px-(--gutter) py-2.5 text-muted-foreground', sheet && 'text-sm']}>
		{m.admin_done()}
	</p>
{/if}

{#if data.tab === 'reports'}
	<section>
		{@render head(m.admin_reports(), data.reports.length)}
		{#if data.reports.length}
			<ul class="divide-y">
				{#each data.reports as r (r.id)}
					<li class={item}>
						<div class="flex flex-wrap items-center gap-x-3 gap-y-1">
							<Badge variant="outline">
								{r.targetType === 'deck' ? m.admin_deck() : m.admin_comment()}
							</Badge>
							{#if r.targetType === 'deck'}
								<a
									class="font-medium wrap-anywhere hover:underline"
									href={href(`/decks/${r.deckId}`)}
									data-private>{r.targetText}</a
								>
							{:else}
								<a class="hover:underline" href={href(`/decks/${r.deckId}`)}
									>{m.admin_open_deck()}</a
								>
							{/if}
							<span class="text-muted-foreground" data-private
								>{m.admin_author({ id: r.targetAuthorId })}</span
							>
						</div>
						{#if r.targetType === 'comment'}
							<blockquote class="border-l pl-3 wrap-anywhere whitespace-pre-line" data-private>
								{r.targetText}
							</blockquote>
						{/if}
						<p class="wrap-anywhere">
							<span class="font-medium">{m.report_reason()}:</span>
							{r.reason}
						</p>
						<p class="text-muted-foreground">
							<span data-private>{m.admin_reported_by({ name: r.reporterName })}</span> ·
							<Time iso={r.createdAt} />
						</p>
						<div class="flex flex-wrap gap-2">
							<form
								method="POST"
								action={formAction(page.url, 'resolve')}
								use:enhance
								class="flex flex-wrap gap-2"
							>
								<input type="hidden" name="id" value={r.id} />
								<Button type="submit" size="sm" variant="outline" name="action" value="dismiss"
									>{m.admin_dismiss()}</Button
								>
								<Button type="submit" size="sm" variant="destructive" name="action" value="delete"
									>{m.admin_delete_target()}</Button
								>
							</form>
							<Dialog
								id="ban-report-{r.id}"
								label={m.admin_ban_author()}
								title={m.admin_ban_title({ id: r.targetAuthorId })}
								variant="destructive"
							>
								<p class="mb-4 text-sm">{m.admin_ban_text()}</p>
								<form
									method="POST"
									action={formAction(page.url, 'ban')}
									use:enhance={closeAfter}
									class="flex justify-end gap-2"
								>
									<input type="hidden" name="userId" value={r.targetAuthorId} />
									<Button type="submit" variant="ghost" formmethod="dialog">{m.cancel()}</Button>
									<Button type="submit" variant="destructive">{m.admin_ban()}</Button>
								</form>
							</Dialog>
						</div>
					</li>
				{/each}
			</ul>
		{:else}
			{@render empty(m.admin_no_reports())}
		{/if}
	</section>
{:else if data.tab === 'users'}
	<section>
		{@render head(m.admin_users())}
		<form
			id="admin-users"
			method="POST"
			use:enhance={closeAfter}
			class={['grid gap-3 px-(--gutter) *:max-w-md', sheet ? 'py-6' : 'py-3']}
		>
			<p class={['text-muted-foreground', sheet && 'text-sm']}>{m.admin_users_text()}</p>
			<button type="submit" disabled hidden aria-hidden="true"></button>
			<label class={['grid gap-1.5', sheet && 'text-sm']}>
				<span class="font-medium">{m.admin_user_id()}</span>
				<Input type="number" name="userId" min="1" step="1" required />
			</label>
			<div class="flex flex-wrap gap-2">
				<Button type="submit" variant="outline" size="sm" formaction={formAction(page.url, 'unban')}
					>{m.admin_unban()}</Button
				>
				<Button
					type="submit"
					variant="outline"
					size="sm"
					formaction={formAction(page.url, 'unlink')}>{m.admin_unlink()}</Button
				>
				<Dialog
					id="ban-user"
					label={m.admin_ban()}
					title={m.admin_ban_confirm()}
					variant="destructive"
				>
					<p class="mb-4 text-sm">{m.admin_ban_text()}</p>
					<div class="flex justify-end gap-2">
						<DialogClose class={buttonVariants({ variant: 'ghost' })}>{m.cancel()}</DialogClose>
						<Button
							type="submit"
							form="admin-users"
							variant="destructive"
							formaction={formAction(page.url, 'ban')}>{m.admin_ban()}</Button
						>
					</div>
				</Dialog>
			</div>
		</form>
	</section>
{:else if data.tab === 'matches'}
	<section>
		{@render head(m.admin_matches(), data.disputed.length)}
		{#if data.disputed.length}
			<ul class="cells grid @2xl/main:grid-cols-2 @5xl/main:grid-cols-3">
				{#each data.disputed as d (d.gameUid)}
					<li
						class={[
							'flex flex-col gap-3 px-(--gutter) transition-colors [contain-intrinsic-size:auto_360px] [content-visibility:auto] hover:bg-row',
							sheet ? 'py-4' : 'py-2.5'
						]}
					>
						<div class="grid gap-1">
							<div class={['flex flex-wrap items-center gap-x-3 gap-y-1', sheet && 'text-sm']}>
								<code class="font-medium break-all">{d.gameUid}</code>
								<span class="font-medium">{modeName(d.gameMode)}</span>
								{#if d.isAi}<Badge variant="outline">{m.ai()}</Badge>{/if}
							</div>
							<p class="flex flex-wrap gap-x-3 text-xs text-muted-foreground tabular-nums">
								<Time iso={d.startUtc} />
								<span>{m.version_label({ version: d.appVersion })}</span>
								<span
									>{m.winner()}: {d.winnerSeat == null
										? m.result_draw()
										: m.seat_n({ n: d.winnerSeat })}</span
								>
								<span class="wrap-anywhere" data-private
									>{m.admin_uploaders()}: {d.uploaderIds.join(', ')}</span
								>
							</p>
						</div>
						<dl class="grid gap-3">
							<div class="grid gap-1.5">
								<dt class="text-xs text-muted-foreground">{m.seat_n({ n: 0 })}</dt>
								<dd><DeckCards cards={d.seat0Cards} {catalog} /></dd>
							</div>
							<div class="grid gap-1.5">
								<dt class="text-xs text-muted-foreground">{m.seat_n({ n: 1 })}</dt>
								<dd><DeckCards cards={d.seat1Cards} {catalog} /></dd>
							</div>
						</dl>
					</li>
				{/each}
			</ul>
		{:else}
			{@render empty(m.admin_no_disputed())}
		{/if}
	</section>
{:else if data.tab === 'feedback'}
	<section>
		{@render head(m.admin_feedback(), data.feedback.length)}
		{#if data.feedback.length}
			<ul class="divide-y">
				{#each data.feedback as f (f.id)}
					<li class={item}>
						<div class="flex flex-wrap items-center gap-x-3 gap-y-1">
							<Badge variant="outline">{kinds[f.kind]()}</Badge>
							<Time iso={f.createdAt} class="text-muted-foreground" />
							{#if f.issueUrl}
								<a class="hover:underline" href={f.issueUrl} rel="external"
									>{m.admin_issue({ number: f.issueNumber ?? '' })}</a
								>
							{:else if f.issueNumber != null}
								<span>{m.admin_issue({ number: f.issueNumber })}</span>
							{:else}
								<span class="text-muted-foreground">{m.admin_pending()}</span>
							{/if}
						</div>
						<p class="line-clamp-3 wrap-anywhere whitespace-pre-line">{f.body}</p>
						{#if f.imageId}
							<form method="POST" action={formAction(page.url, 'deleteImage')} use:enhance>
								<input type="hidden" name="id" value={f.id} />
								<Button type="submit" size="sm" variant="destructive"
									>{m.admin_delete_image()}</Button
								>
							</form>
						{/if}
					</li>
				{/each}
			</ul>
		{:else}
			{@render empty(m.admin_no_feedback())}
		{/if}
	</section>
{:else if data.tab === 'analytics' && data.analytics}
	<Analytics data={data.analytics} range={data.range} {sheet} {head} />
	{#if data.steam}
		<SteamPlayers hourly={data.steam.hourly} {head} />
	{/if}
{:else}
	<section>
		{@render head(m.admin_cards(), data.unknown.length)}
		{#if data.unknown.length}
			<Table.Root class={sheet ? undefined : 'text-[length:inherit] [&_td]:py-1.5'}>
				<Table.Header>
					<Table.Row>
						<Table.Head class={['pl-(--gutter)', !sheet && 'h-7']}>{m.card()}</Table.Head>
						<Table.Head class={['text-right', !sheet && 'h-7']}>{m.admin_seen()}</Table.Head>
						<Table.Head class={!sheet ? 'h-7' : undefined}>{m.admin_first_seen()}</Table.Head>
						<Table.Head class={['pr-(--gutter)', !sheet && 'h-7']}>{m.admin_last_seen()}</Table.Head
						>
					</Table.Row>
				</Table.Header>
				<Table.Body>
					{#each data.unknown as c (c.cardId)}
						<Table.Row>
							<Table.Cell class="pl-(--gutter) font-mono text-xs break-all whitespace-normal"
								>{c.cardId}</Table.Cell
							>
							<Table.Cell class="text-right tabular-nums">{c.seenCount}</Table.Cell>
							<Table.Cell><Time iso={c.firstSeen} /></Table.Cell>
							<Table.Cell class="pr-(--gutter)"><Time iso={c.lastSeen} /></Table.Cell>
						</Table.Row>
					{/each}
				</Table.Body>
			</Table.Root>
		{:else}
			{@render empty(m.admin_no_unknown())}
		{/if}
	</section>
{/if}
