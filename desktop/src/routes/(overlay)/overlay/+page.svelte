<script lang="ts">
	import { onMount } from 'svelte';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { Move01Icon, ViewOffSlashIcon } from '@hugeicons/core-free-icons';
	import { invoke, isTauri } from '@tauri-apps/api/core';
	import { listen } from '@tauri-apps/api/event';
	import { percent, winRateColor } from '@spam-live/ui';
	import RarityMark from '@spam-live/ui/components/RarityMark.svelte';
	import { Badge } from '@spam-live/ui/components/ui/badge/index.js';
	import { Button } from '@spam-live/ui/components/ui/button/index.js';
	import dither from '#lib/dither.png';
	import {
		HOTKEY,
		shown,
		type Card,
		type Choice,
		type OverlayState,
		type Recap,
		type Row
	} from '#lib/overlay.js';
	import { m } from '#lib/paraglide/messages.js';
	import { getLocale, locales, setLocale, type Locale } from '#lib/paraglide/runtime.js';

	const tauri = isTauri();
	const panel = 'relative overflow-hidden rounded-sm border bg-background/90 backdrop-blur-sm';
	const COLUMNS = {
		draft: 'minmax(0,1fr) 3rem 3rem 2.75rem',
		shop: 'minmax(0,1fr) 3rem 2.75rem',
		deck: 'minmax(0,1fr)'
	};

	let view = $state<OverlayState | null>(null);
	let choices = $state<Choice[] | null>(null);
	const interactive = $derived(tauri && !!view?.interactive);
	const blocks = $derived(view ? shown(view, !tauri) : []);
	const body = $derived(
		blocks.find((block): block is 'draft' | 'shop' => block === 'draft' || block === 'shop') ??
			(blocks.includes('deck') ? 'deck' : null)
	);

	onMount(() => {
		if (tauri) {
			const off = listen<OverlayState>('overlay', (event) => (view = event.payload));
			invoke<OverlayState>('overlay_state').then(
				(state) => (view ??= state),
				() => undefined
			);
			return () => off.then((stop) => stop());
		}
		let timer: ReturnType<typeof setTimeout>;
		const poll = async () => {
			try {
				const res = await fetch('/state', { cache: 'no-store' });
				if (res.ok) show(await res.json());
			} catch {
				view = null;
			}
			timer = setTimeout(poll, 1000);
		};
		poll();
		return () => clearTimeout(timer);
	});

	$effect(() => {
		if (!interactive) return;
		choices = null;
		invoke<Choice[]>('overlay_decks').then(
			(list) => (choices = list),
			() => (choices = [])
		);
	});

	function show(next: OverlayState) {
		const lang = next.lang as Locale;
		if (locales.includes(lang) && lang !== getLocale()) {
			setLocale(lang, { reload: false });
			document.documentElement.lang = lang;
		}
		view = next;
	}

	function pick(choice: Choice) {
		invoke('overlay_pick', { cards: choice.cards.map((c) => c.id) }).catch(() => undefined);
		choices = choices?.map((c) => ({ ...c, current: c === choice })) ?? null;
	}

	const signed = (value: number) =>
		new Intl.NumberFormat(getLocale(), { signDisplay: 'exceptZero' }).format(value);
	const label = (card: Card) => card.name ?? m.unknown_card();
	const named = (row: Row) => row.name ?? row.id;
	const stars = (recap: Recap) =>
		[
			m.overlay_stars_change({ delta: signed(recap.delta ?? 0) }),
			recap.stars !== null && m.overlay_stars_now({ stars: recap.stars })
		]
			.filter(Boolean)
			.join(', ');
</script>

<svelte:head>
	<title>{m.overlay_title()} · {m.site_name()}</title>
</svelte:head>

{#snippet thumb(card: Card, size = 'w-5')}
	<img
		src={card.image}
		alt=""
		decoding="async"
		class={['aspect-[1432/2048] flex-none rounded-xs bg-muted object-cover', size]}
	/>
{/snippet}

{#snippet levels(card: Card)}
	{#if card.stats?.all}
		<span class="ml-auto flex-none text-[11px] text-muted-foreground">{m.overlay_all_levels()}</span
		>
	{/if}
{/snippet}

{#snippet draft(card: Card)}
	{@const talents = card.stats?.talents.slice(0, 3) ?? []}
	<p class="flex min-w-0 items-center gap-1.5">
		<span class="size-2 flex-none bg-(--el)"></span>
		<span class="truncate font-medium" title={label(card)}>{label(card)}</span>
		{@render levels(card)}
	</p>
	{#if talents.length}
		<div
			class="grid items-center gap-x-2 gap-y-0.5 tabular-nums"
			style:grid-template-columns={COLUMNS.draft}
		>
			{#each talents as row, i (row.id)}
				<span class={['truncate', i > 0 && 'text-muted-foreground']} title={named(row)}
					>{named(row)}</span
				>
				<span class="text-right" style:color={winRateColor(row.winRate)}
					>{percent(row.winRate)}</span
				>
				<span class="text-right text-muted-foreground">{percent(row.rate)}</span>
				<span class="text-right text-muted-foreground">{row.games}</span>
			{/each}
		</div>
	{:else}
		<p class="text-muted-foreground">{m.overlay_no_data()}</p>
	{/if}
{/snippet}

{#snippet shop(card: Card)}
	{@const [best, ...others] = card.stats?.tox ?? []}
	<p class="flex min-w-0 items-center gap-1.5 text-[11px] text-muted-foreground">
		<span class="truncate" title={label(card)}>{label(card)}</span>
		{@render levels(card)}
	</p>
	{#if best}
		<div class="grid items-center gap-x-2 tabular-nums" style:grid-template-columns={COLUMNS.shop}>
			<span class="flex min-w-0 items-center gap-1.5">
				{#if best.image}
					<img src={best.image} alt="" decoding="async" class="size-4 flex-none" />
				{:else}
					<span class="size-4 flex-none"></span>
				{/if}
				{#if best.rarity}
					<RarityMark rarity={best.rarity} tooltip={false} />
				{:else}
					<span class="w-8 flex-none"></span>
				{/if}
				<span class="truncate font-medium" title={named(best)}>{named(best)}</span>
			</span>
			<span class="text-right" style:color={winRateColor(best.winRate)}
				>{percent(best.winRate)}</span
			>
			<span class="text-right text-muted-foreground">{best.games}</span>
		</div>
		{#if others.length}
			<p class="flex min-w-0 items-center gap-1.5 pl-[22px] text-muted-foreground">
				{#each others as row, i (row.id)}
					<span class="flex min-w-0 items-center gap-1.5" title={named(row)}>
						{#if row.rarity}<RarityMark rarity={row.rarity} tooltip={false} />{/if}
						<span class="truncate">{named(row)}{i < others.length - 1 ? ',' : ''}</span>
					</span>
				{/each}
			</p>
		{/if}
	{:else}
		<p class="text-muted-foreground">{m.overlay_no_data()}</p>
	{/if}
{/snippet}

{#snippet deckRow(card: Card)}
	<p class="flex min-w-0 items-center gap-1.5">
		<span class="size-2 flex-none bg-(--el)"></span>
		<span class="truncate font-medium" title={label(card)}>{label(card)}</span>
	</p>
{/snippet}

{#key view?.lang}
	<div
		class="grid w-[376px] max-w-full grid-cols-[minmax(0,1fr)] gap-2 p-2 text-xs text-foreground"
		style:--dither="url({dither})"
	>
		{#if interactive}
			<section
				class={[
					panel,
					'grid max-h-[calc(100dvh-1rem)] grid-cols-[minmax(0,1fr)] grid-rows-[auto_auto_1fr]'
				]}
			>
				<header
					data-tauri-drag-region="deep"
					class="flex cursor-move items-center gap-2 border-b py-1 pr-1 pl-3 select-none"
					title={m.overlay_move()}
				>
					<HugeiconsIcon
						icon={Move01Icon}
						class="size-3.5 text-muted-foreground"
						aria-hidden="true"
					/>
					<h1 class="flex-1 font-medium">{m.overlay_pick()}</h1>
					<Button
						variant="ghost"
						size="xs"
						title={m.overlay_hide_label()}
						onclick={() => invoke('overlay_hide').catch(() => undefined)}
						><HugeiconsIcon icon={ViewOffSlashIcon} aria-hidden="true" />{m.overlay_hide()}</Button
					>
				</header>
				<p class="px-3 pt-2 text-muted-foreground">{m.overlay_back({ key: HOTKEY })}</p>
				<div class="min-h-0 [scrollbar-color:var(--border)_transparent] overflow-y-auto p-1.5">
					{#if choices === null}
						<p class="px-1.5 py-1.5 text-muted-foreground">{m.overlay_decks_loading()}</p>
					{:else if choices.length === 0}
						<p class="px-1.5 py-1.5 text-muted-foreground">{m.overlay_decks_none()}</p>
					{:else}
						<ul class="grid gap-1">
							{#each choices as choice (choice.cards.map((c) => c.id).join())}
								<li>
									<button
										type="button"
										aria-pressed={choice.current}
										class="grid w-full cursor-pointer grid-cols-[minmax(0,1fr)] gap-1.5 rounded-xs border border-transparent p-1.5 text-left transition-colors hover:bg-muted aria-pressed:border-primary/60 aria-pressed:bg-muted"
										onclick={() => pick(choice)}
									>
										<span class="flex min-w-0 items-center gap-2">
											<span class="flex-1 truncate font-medium"
												>{choice.name ?? choice.cards.map(label).join(', ')}</span
											>
											{#if choice.current}
												<Badge variant="outline" class="h-4 px-1 text-[10px]"
													>{m.overlay_current()}</Badge
												>
											{/if}
										</span>
										<span class="flex gap-1">
											{#each choice.cards as card (card.id)}
												{@render thumb(card, 'w-7')}
											{/each}
										</span>
									</button>
								</li>
							{/each}
						</ul>
					{/if}
				</div>
			</section>
		{/if}
		{#if view && blocks.length}
			<section class={[panel, 'grid grid-cols-[minmax(0,1fr)]']}>
				{#if tauri}
					<div class="grain absolute inset-0 opacity-(--grain) mix-blend-overlay"></div>
				{/if}
				{#if body === 'draft' || body === 'shop'}
					<div class="grid grid-cols-2 divide-x border-b">
						{#each [['draft', m.overlay_draft()], ['shop', m.overlay_shop()]] as [phase, text] (phase)}
							{@const current = view.phase === phase}
							<span
								aria-current={current ? 'step' : undefined}
								class={[
									'truncate border-t px-3 py-2',
									current
										? 'border-t-primary bg-card font-medium'
										: 'border-t-transparent text-muted-foreground'
								]}>{text}</span
							>
						{/each}
					</div>
				{/if}
				{#if blocks.includes('recap') && view.recap}
					{@const recap = view.recap}
					<div
						class="relative grid gap-1 border-b px-3 py-3"
						style:--tone={recap.win === null
							? 'var(--muted-foreground)'
							: recap.win
								? 'var(--up)'
								: 'var(--down)'}
					>
						<span class="dither recap" aria-hidden="true"></span>
						<p class="relative text-muted-foreground">
							{recap.ranked ? m.overlay_recap() : m.overlay_friend()}
						</p>
						<p class="relative font-heading text-[32px] leading-10 text-(--tone)">
							{recap.win === null
								? m.overlay_ended()
								: recap.win
									? m.result_win()
									: m.result_loss()}
						</p>
						{#if recap.ranked && recap.delta !== null}
							<p class="relative tabular-nums">{stars(recap)}</p>
						{/if}
					</div>
				{/if}
				{#if body}
					{#if !view.deck}
						{#if tauri}
							<p class="relative px-3 py-2">{m.overlay_no_deck({ key: HOTKEY })}</p>
						{/if}
					{:else}
						<div
							class="grid h-8 items-center gap-x-2 border-b px-3 text-muted-foreground"
							style:grid-template-columns={COLUMNS[body]}
						>
							<span class="truncate">{m.overlay_deck()}</span>
							{#if body !== 'deck'}
								<span class="text-right">{m.bench_win()}</span>
								{#if body === 'draft'}<span class="text-right">{m.bench_pick()}</span>{/if}
								<span class="text-right">{m.games()}</span>
							{/if}
						</div>
						<ul class="relative divide-y">
							{#each view.deck as card, i (card.id)}
								<li
									class={[
										'grid grid-cols-[64px_minmax(0,1fr)]',
										card.element && `el-${card.element}`
									]}
								>
									<div class="relative border-r px-3 py-2">
										<span
											class="dither rail"
											style:--dy="{-i * 24}px"
											style:--tone="color-mix(in oklab, var(--el) 60%, var(--background))"
											aria-hidden="true"
										></span>
										<img
											src={card.image}
											alt=""
											decoding="async"
											class="relative aspect-[1432/2048] w-10 rounded-xs border border-(--el) bg-muted object-cover"
										/>
									</div>
									<div
										class={[
											'grid min-w-0 gap-1 px-3 py-2',
											body === 'deck' ? 'content-center' : 'content-start'
										]}
									>
										{#if body === 'draft'}
											{@render draft(card)}
										{:else if body === 'shop'}
											{@render shop(card)}
										{:else}
											{@render deckRow(card)}
										{/if}
									</div>
								</li>
							{/each}
						</ul>
					{/if}
				{/if}
				{#if blocks.includes('session')}
					{@const session = view.session}
					<dl
						class={[
							'relative grid grid-cols-4 divide-x tabular-nums',
							(body || blocks.includes('recap')) && 'border-t'
						]}
					>
						{#each [[m.overlay_wins(), String(session.wins)], [m.overlay_losses(), String(session.losses)], [m.overlay_net(), signed(session.net)], [m.overlay_stars(), session.stars === null ? '—' : String(session.stars)]] as [term, value] (term)}
							<div class="grid min-w-0 gap-0.5 px-3 py-2">
								<dt class="truncate text-muted-foreground">{term}</dt>
								<dd class="text-sm font-medium">{value}</dd>
							</div>
						{/each}
					</dl>
				{/if}
			</section>
		{/if}
	</div>
{/key}

<style>
	.dither {
		position: absolute;
		inset: 0;
		background: var(--tone);
		-webkit-mask: var(--dither) repeat-y var(--x, 0) var(--dy, 0) / 160px 64px;
		mask: var(--dither) repeat-y var(--x, 0) var(--dy, 0) / 160px 64px;
	}

	.rail {
		--x: -40px;
	}

	.recap {
		left: auto;
		width: 160px;
		transform: scaleX(-1);
		opacity: 0.85;
	}
</style>
