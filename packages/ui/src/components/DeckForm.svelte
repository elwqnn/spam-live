<script lang="ts">
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { ArrowLeft02Icon } from '@hugeicons/core-free-icons';
	import { entryName, fold, type Card, type CardDetail, type Schemas } from '#ui';
	import { client } from '$host';
	import { GUIDE_MAX, chars, issues, pick, readDeck, type DeckInput, type Slot } from '#ui/deck.js';
	import { bench, docked, layout } from '#ui/bench.svelte.js';
	import { hydrated } from '#ui/ready.svelte.js';
	import { message } from '#ui/writes.js';
	import Description from '#ui/components/Description.svelte';
	import { ELEMENTS, RARITIES } from '#ui/components/CardBadge.svelte';
	import CardAvatar from '#ui/components/dashboard/CardAvatar.svelte';
	import Guide from '#ui/components/Guide.svelte';
	import Material from '#ui/components/Material.svelte';
	import SheetHead from '#ui/components/workbench/SheetHead.svelte';
	import { Button, buttonVariants } from '#ui/components/ui/button/index.js';
	import { Input } from '#ui/components/ui/input/index.js';
	import * as NativeSelect from '#ui/components/ui/native-select/index.js';
	import { Textarea } from '#ui/components/ui/textarea/index.js';
	import { m } from '$paraglide/messages.js';
	import { getLocale } from '$paraglide/runtime.js';
	import { untrack } from 'svelte';

	type Deck = { name: string; guide: string; cards: string[]; talents: number[] };

	let {
		title,
		text,
		back,
		cards,
		deck,
		details: loaded = [],
		keywords = [],
		save
	}: {
		title: string;
		text?: string;
		back: { href: string; label: string };
		cards: Card[];
		deck?: Deck;
		details?: (CardDetail | null)[];
		keywords?: Schemas['Term'][];
		save: (deck: DeckInput) => Promise<void>;
	} = $props();

	const start = untrack(() => ({ deck, loaded }));
	let name = $state(start.deck?.name ?? '');
	let guide = $state(start.deck?.guide ?? '');
	let slots = $state<Slot[]>(
		start.deck?.cards.map((id, i) => ({ id, talent: start.deck!.talents[i] })) ?? [
			null,
			null,
			null,
			null
		]
	);
	let details = $state<Record<string, CardDetail | null>>(
		Object.fromEntries(start.deck?.cards.map((id, i) => [id, start.loaded[i] ?? null]) ?? [])
	);
	let target = $state<number | null>(null);
	let q = $state('');
	let element = $state('');
	let rarity = $state('');
	let tab = $state<'write' | 'preview'>('write');
	let preview = $state<{ html?: string; error?: string } | null>(null);
	let saving = $state(false);
	let error = $state<string | null>(null);
	const js = hydrated();

	const look = $derived(layout());
	const sheet = $derived(look === 'sheet');
	const catalog = $derived(new Map(cards.map((c) => [c.id, c])));
	const filtered = $derived.by(() => {
		const needle = fold(q.trim());
		return cards
			.filter(
				(c) =>
					(!element || c.element === element) &&
					(!rarity || c.rarity === rarity) &&
					(!needle || fold(c.name ?? c.id).includes(needle))
			)
			.sort((a, b) => (a.name ?? a.id).localeCompare(b.name ?? b.id, getLocale()));
	});
	const picked = $derived(slots.filter((s) => s !== null));
	const full = $derived(picked.length === 4);
	const palette = $derived(picked.flatMap((s) => catalog.get(s.id)?.element ?? []));
	const problems = $derived(
		issues({
			name,
			guide,
			cards: picked.map((s) => s.id),
			talents: picked.map((s) => s.talent)
		})
	);
	const hints: Record<string, () => string> = {
		cards: m.hint_cards,
		talents: m.hint_talents,
		name: m.hint_name,
		guide: m.hint_guide
	};
	const head = $derived(sheet ? 'list-head h-10 px-6' : 'dense-head');
	const num = (n: number) => n.toLocaleString(getLocale());
	const tabClass = (active: boolean) =>
		buttonVariants({ variant: active ? 'secondary' : 'ghost', size: 'sm' });
	const nameOf = (card: Card | undefined, id: string) =>
		card ? (card.name ?? id) : `${m.unknown_card()} ${id.slice(0, 8)}`;
	const line = (card: Card) =>
		m.deck_card_line({
			element: ELEMENTS[card.element]?.() ?? card.element,
			rarity: (RARITIES[card.rarity]?.() ?? card.rarity).toLocaleLowerCase(getLocale()),
			hp: card.hp
		});

	$effect(() => {
		const tool = { title: m.pick_cards(), body: picker };
		bench.tool = tool;
		return () => {
			if (bench.tool === tool) bench.tool = null;
		};
	});

	async function add(id: string) {
		slots = pick(slots, id, target ?? undefined);
		target = null;
		if (id in details) return;
		const { data } = await client().GET('/api/cards/{id}', {
			params: { path: { id }, query: { lang: getLocale() } }
		});
		details[id] = data ?? null;
	}

	function remove(i: number) {
		slots = slots.map((s, j) => (j === i ? null : s));
		if (target === i) target = null;
	}

	async function showPreview() {
		tab = 'preview';
		preview = null;
		const res = await client().POST('/api/decks/preview', {
			body: { guide }
		});
		preview = res.data
			? { html: res.data.html }
			: { error: res.error?.error ?? res.response.statusText };
	}
</script>

{#snippet picker()}
	<div class="@container sticky top-0 z-10 grid gap-2 border-b bg-background px-(--gutter) py-3">
		<p class="text-xs/4 text-muted-foreground" aria-live="polite">
			{target !== null
				? m.picker_replace({ n: target + 1 })
				: full
					? m.picker_full()
					: m.deck_picker_count({ count: picked.length })}
		</p>
		<Input
			type="search"
			class="h-8"
			aria-label={m.search()}
			placeholder={m.search()}
			bind:value={q}
		/>
		<div class="grid gap-2 @xs:grid-cols-2">
			<NativeSelect.Root
				size="sm"
				class="w-full"
				aria-label={m.filter_element()}
				bind:value={element}
			>
				<NativeSelect.Option value="">{m.all_elements()}</NativeSelect.Option>
				{#each Object.entries(ELEMENTS) as [key, label] (key)}
					<NativeSelect.Option value={key}>{label()}</NativeSelect.Option>
				{/each}
			</NativeSelect.Root>
			<NativeSelect.Root
				size="sm"
				class="w-full"
				aria-label={m.filter_rarity()}
				bind:value={rarity}
			>
				<NativeSelect.Option value="">{m.all_rarities()}</NativeSelect.Option>
				{#each Object.entries(RARITIES) as [key, label] (key)}
					<NativeSelect.Option value={key}>{label()}</NativeSelect.Option>
				{/each}
			</NativeSelect.Root>
		</div>
	</div>
	<ul class="divide-y border-b tabular-nums">
		{#each filtered as card (card.id)}
			{@const chosen = slots.some((s) => s?.id === card.id)}
			{@const action = chosen ? m.picked() : target !== null ? m.replace() : m.add()}
			{@const label = card.name ?? card.id}
			<li class={['flex h-11 items-center gap-3 px-(--gutter)', chosen && 'bg-row']}>
				<CardAvatar id={card.id} {card} class="size-7 flex-none border" />
				<div class="min-w-0 flex-1">
					<p class="truncate text-[13px]/4.5 font-medium" title={label}>{label}</p>
					<p class="truncate text-xs/4 text-muted-foreground">{line(card)}</p>
				</div>
				<Button
					variant="outline"
					size="xs"
					class="flex-none"
					disabled={chosen || (full && target === null)}
					aria-label="{action} {label}"
					onclick={() => add(card.id)}>{action}</Button
				>
			</li>
		{:else}
			<li class="grid min-h-24 place-items-center px-(--gutter) py-6 hatch">
				<p class="plate px-3 py-2 text-sm text-muted-foreground">{m.no_cards()}</p>
			</li>
		{/each}
	</ul>
	{#if docked()}<div class="-mt-px min-h-4 flex-1 border-t hatch" aria-hidden="true"></div>{/if}
{/snippet}

<form
	class="rows"
	onsubmit={async (e) => {
		e.preventDefault();
		saving = true;
		try {
			await save(readDeck(new FormData(e.currentTarget)));
		} catch (err) {
			error = message(err);
		}
		saving = false;
	}}
>
	{#if sheet}
		<SheetHead kind="engrave" {palette} seed={4} class="w-134 gap-1.5 py-5">
			<a
				class="flex w-fit max-w-full items-center gap-1.5 eyebrow text-muted-foreground transition-colors hover:text-foreground"
				href={back.href}
				><HugeiconsIcon icon={ArrowLeft02Icon} aria-hidden="true" class="size-3.5 flex-none" /><span
					class="truncate">{back.label}</span
				></a
			>
			<h1 class="font-heading text-[32px]/9 font-normal tracking-[-0.02em]">{title}</h1>
			{#if text}<p class="text-[13px]/4.5 text-muted-foreground">{text}</p>{/if}
		</SheetHead>
	{:else}
		<div class="divide-y">
			<p class="flex h-7 items-center gap-2 px-4 text-xs/4 text-muted-foreground">
				<a class="max-w-1/2 truncate hover:text-foreground" href={back.href}>{back.label}</a><span
					aria-hidden="true">/</span
				><span class="truncate text-foreground">{title}</span>
			</p>
			<div class="relative isolate flex min-h-18 items-center gap-4 overflow-hidden px-4 py-3">
				<Material
					fixed
					kind="contour"
					{palette}
					seed={2}
					flat="left"
					zone={0.56}
					class="opacity-60 grayscale"
				/>
				<div class="min-w-0 flex-1">
					<h1 class="font-heading text-[22px]/7 font-normal tracking-[-0.015em]">{title}</h1>
					{#if text}<p class="mt-0.5 text-xs/4 text-muted-foreground">{text}</p>{/if}
				</div>
				<ol class="flex gap-2 plate p-1.5 @max-xl/main:hidden" aria-hidden="true">
					{#each slots as slot, i (i)}
						<li>
							{#if slot}
								<CardAvatar id={slot.id} card={catalog.get(slot.id)} class="size-9 border" />
							{:else}
								<span
									class="grid size-9 place-items-center rounded-xs border border-dashed border-foreground/25 text-xs text-muted-foreground tabular-nums"
									>{i + 1}</span
								>
							{/if}
						</li>
					{/each}
				</ol>
			</div>
		</div>
	{/if}

	<section aria-labelledby="slots-title">
		<div class={head}>
			<h2 id="slots-title" class="flex-1">{m.your_cards()}</h2>
			<span class="tabular-nums">{picked.length}/4</span>
		</div>
		<ol class="divide-y">
			{#each slots as slot, i (i)}
				{@const card = slot ? catalog.get(slot.id) : undefined}
				{@const detail = slot && details[slot.id]}
				<li
					class={[
						'grid grid-cols-[1rem_auto_minmax(0,1fr)] gap-x-4 gap-y-3 px-(--gutter)',
						sheet ? 'py-4' : 'py-3',
						target === i && 'ring-2 ring-ring ring-inset'
					]}
				>
					<span class="pt-0.5 text-right text-xs text-muted-foreground tabular-nums">{i + 1}</span>
					{#if slot}
						<input type="hidden" name="card" value={slot.id} />
						<CardAvatar id={slot.id} {card} class="size-14 border max-sm:size-10" />
						<div class="flex flex-wrap items-center gap-x-3 gap-y-2 self-center">
							<div class="min-w-36 flex-1">
								<p class="truncate font-medium" title={nameOf(card, slot.id)}>
									{nameOf(card, slot.id)}
								</p>
								{#if card}<p class="truncate text-xs/4 text-muted-foreground tabular-nums">
										{line(card)}
									</p>{/if}
							</div>
							<div class="flex gap-2">
								<Button
									variant={target === i ? 'secondary' : 'outline'}
									size="xs"
									aria-pressed={target === i}
									onclick={() => (target = target === i ? null : i)}>{m.replace()}</Button
								>
								<Button variant="ghost" size="xs" onclick={() => remove(i)}>{m.remove()}</Button>
							</div>
						</div>
						{#if detail?.talents.length}
							<fieldset class="col-span-full min-w-0 @xl/main:col-start-3">
								<legend class="mb-1.5 text-xs/4 text-muted-foreground">{m.talent()}</legend>
								<div
									class="grid border @max-2xl/main:divide-y @2xl/main:grid-cols-3 @2xl/main:divide-x"
								>
									{#each detail.talents as t, ti (t.id)}
										{@const tid = `talent-${i}-${ti}`}
										<div
											class="flex min-w-0 gap-2 p-2.5 has-checked:bg-row has-checked:shadow-[inset_0_-2px_var(--ring)] has-focus-visible:ring-2 has-focus-visible:ring-ring has-focus-visible:ring-inset"
										>
											<input
												type="radio"
												id={tid}
												name="talent-{slot.id}"
												value={ti}
												aria-describedby="{tid}-text"
												bind:group={slot.talent}
												class="mt-0.5 shrink-0 self-start outline-none"
											/>
											<div class="grid min-w-0 content-start gap-0.5">
												<label for={tid} class={['font-medium', sheet && 'text-sm/5']}
													>{entryName(t)}</label
												>
												<div id="{tid}-text" class="text-muted-foreground [&>p]:text-xs/4">
													<Description text={t.description} entry={t} {keywords} />
												</div>
											</div>
										</div>
									{/each}
								</div>
							</fieldset>
						{:else}
							<input type="hidden" name="talent-{slot.id}" value={slot.talent} />
							<p class="col-start-3 text-xs/4 text-muted-foreground">
								{slot.id in details ? m.talent_n({ n: slot.talent + 1 }) : m.loading()}
							</p>
						{/if}
					{:else}
						<span
							class="size-14 rounded-xs border border-dashed border-foreground/25 hatch max-sm:size-10"
							aria-hidden="true"
						></span>
						<p class={['self-center text-muted-foreground', sheet && 'text-sm']}>
							{m.empty_slot({ n: i + 1 })}
						</p>
					{/if}
				</li>
			{/each}
		</ol>
	</section>

	{#if !docked()}
		<section aria-labelledby="picker-title">
			<div class={head}>
				<h2 id="picker-title" class="flex-1">{m.pick_cards()}</h2>
			</div>
			<div class="max-h-[32rem] overflow-y-auto">{@render picker()}</div>
		</section>
	{/if}

	<section aria-labelledby="details-title">
		<div class={head}>
			<h2 id="details-title" class="flex-1">{m.deck_details()}</h2>
		</div>
		<div class={['grid gap-4 px-(--gutter)', sheet ? 'py-5' : 'py-3']}>
			<div class="grid gap-1.5">
				<label for="deck-name" class="font-medium">{m.deck_name()}</label>
				<Input id="deck-name" name="name" required bind:value={name} />
			</div>
			<div class="grid gap-2">
				<div class="flex flex-wrap items-center justify-between gap-2">
					<label for="deck-guide" class="font-medium">{m.guide()}</label>
					<div role="tablist" aria-label={m.guide()} class="flex gap-1">
						<button
							type="button"
							role="tab"
							id="tab-write"
							aria-controls="panel-write"
							aria-selected={tab === 'write'}
							class={tabClass(tab === 'write')}
							onclick={() => (tab = 'write')}>{m.write()}</button
						>
						<button
							type="button"
							role="tab"
							id="tab-preview"
							aria-controls="panel-preview"
							aria-selected={tab === 'preview'}
							class={tabClass(tab === 'preview')}
							onclick={showPreview}>{m.preview()}</button
						>
					</div>
				</div>
				<div id="panel-write" role="tabpanel" aria-labelledby="tab-write" hidden={tab !== 'write'}>
					<Textarea
						id="deck-guide"
						name="guide"
						aria-describedby="guide-help"
						class="field-sizing-fixed h-72 resize-y font-mono"
						bind:value={guide}
					/>
					<p
						id="guide-help"
						class="mt-1 flex flex-wrap justify-between gap-2 text-xs text-muted-foreground"
					>
						<span>{m.guide_help()}</span>
						<span class="tabular-nums"
							>{m.characters({ count: num(chars(guide)), max: num(GUIDE_MAX) })}</span
						>
					</p>
				</div>
				<div
					id="panel-preview"
					role="tabpanel"
					aria-labelledby="tab-preview"
					hidden={tab !== 'preview'}
					class="min-h-72 border bg-card p-4"
				>
					{#if preview?.error}
						<p role="alert" class="text-sm text-destructive">{preview.error}</p>
					{:else if preview?.html}
						<Guide html={preview.html} />
					{:else}
						<p class="text-sm text-muted-foreground">
							{preview ? m.preview_empty() : m.loading()}
						</p>
					{/if}
				</div>
			</div>
		</div>
	</section>

	<div
		class={['flex flex-wrap items-center gap-x-4 gap-y-2 px-(--gutter)', sheet ? 'py-4' : 'py-2']}
	>
		<div class="grid min-w-0 flex-1 gap-1 empty:hidden">
			{#if error}<p role="alert" class="text-sm text-destructive">{error}</p>{/if}
			{#if problems.length}
				<ul class="text-xs/4 text-muted-foreground">
					{#each problems as p (p)}<li>{hints[p]()}</li>{/each}
				</ul>
			{/if}
		</div>
		<div class="ml-auto flex gap-2">
			<Button variant="ghost" size={sheet ? 'default' : 'sm'} href={back.href}>{m.cancel()}</Button>
			<Button
				type="submit"
				size={sheet ? 'default' : 'sm'}
				{...js.lock(saving || problems.length > 0)}>{m.save()}</Button
			>
		</div>
	</div>
</form>
