<script lang="ts">
	import { getContext, type Snippet } from 'svelte';
	import { afterNavigate, goto } from '$app/navigation';
	import { href, loginHref } from '$host';
	import Author from '#ui/components/Author.svelte';
	import Dialog from '#ui/components/Dialog.svelte';
	import Guide from '#ui/components/Guide.svelte';
	import Report from '#ui/components/Report.svelte';
	import Time from '#ui/components/Time.svelte';
	import { Button, buttonVariants } from '#ui/components/ui/button/index.js';
	import { Textarea } from '#ui/components/ui/textarea/index.js';
	import Bench from '#ui/components/workbench/Deck.svelte';
	import { text } from '#ui/deck.js';
	import { layout } from '#ui/bench.svelte.js';
	import { pageUrl } from '#ui/modal.js';
	import { comments as counts } from '#ui/live.js';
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

	const pane = !!getContext('pane');
	const look = $derived(layout());

	let form = $state<{ key: string; error: string | null } | null>(null);
	let typed = $state<Record<string, string>>({});
	const done = (key: string) => (error: string | null) => {
		form = { key, error };
		if (!error) delete typed[key];
	};
	afterNavigate(() => (form = null));
	const js = hydrated();

	const deck = $derived(data.deck);
	const me = $derived(data.me);
	const author = $derived(me?.id === deck.authorId);
	const open = $derived(deck.status === 'public');
	const commentCount = $derived(counts.get(deck.id)?.comments ?? deck.comments);
	const error = (key: string) => (form?.key === key ? form.error : null);
</script>

<svelte:head>
	{#if !pane}<title>{deck.name} · {m.site_name()}</title>{/if}
</svelte:head>

{#snippet alert(key: string)}
	{#if error(key)}<p role="alert" class="text-sm text-destructive">{error(key)}</p>{/if}
{/snippet}

{#snippet owner()}
	{#if me && open && !author}<Report type="deck" id={deck.id} report={writes.report} />{/if}
	{#if author}
		<Button variant="outline" size="sm" href={href(`/decks/${deck.id}/edit`)}>{m.edit()}</Button>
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
		<Dialog id="delete-deck" label={m.delete()} title={m.delete_deck_title()} variant="destructive">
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
{/snippet}

{#snippet controls()}
	{@render owner()}
	{@render alert('status')}
	{@render alert('delete')}
{/snippet}

{#snippet guide()}
	<section class="grid gap-3 row">
		<h2 class="font-heading text-2xl font-normal tracking-tight">{m.guide()}</h2>
		<Guide html={deck.guideHtml} />
	</section>
{/snippet}

{#snippet comments()}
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
											<Textarea
												name="body"
												required
												value={typed[`comment-${c.id}`] ?? c.body}
												oninput={(e) => (typed[`comment-${c.id}`] = e.currentTarget.value)}
												data-private
											/>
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
				<Textarea
					id="comment-body"
					name="body"
					required
					rows={3}
					value={typed.comment ?? ''}
					oninput={(e) => (typed.comment = e.currentTarget.value)}
					data-private
				/>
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
{/snippet}

<Bench
	{data}
	{writes}
	{look}
	{pane}
	count={commentCount}
	{exportImage}
	owner={controls}
	guide={deck.guideHtml.trim() ? guide : undefined}
	comments={open ? comments : undefined}
/>
