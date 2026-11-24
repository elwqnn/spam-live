<script lang="ts">
	import { onMount } from 'svelte';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { Move01Icon, ViewOffSlashIcon } from '@hugeicons/core-free-icons';
	import { invoke, isTauri } from '@tauri-apps/api/core';
	import { listen } from '@tauri-apps/api/event';
	import { percent, winRateColor } from '@spam-live/ui';
	import { Badge } from '@spam-live/ui/components/ui/badge/index.js';
	import { Button } from '@spam-live/ui/components/ui/button/index.js';
	import {
		DECK_BLOCKS,
		HOTKEY,
		shown,
		type Card,
		type Choice,
		type OverlayState,
		type Row
	} from '#lib/overlay.js';
	import { m } from '#lib/paraglide/messages.js';
	import { getLocale, locales, setLocale, type Locale } from '#lib/paraglide/runtime.js';

	const tauri = isTauri();
	const panel = 'rounded-sm border bg-background/90 shadow-lg backdrop-blur-sm';
	const head = 'eyebrow text-muted-foreground';

	let view = $state<OverlayState | null>(null);
	let choices = $state<Choice[] | null>(null);
	const interactive = $derived(tauri && !!view?.interactive);
	const blocks = $derived(view ? shown(view, !tauri) : []);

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
</script>

<svelte:head>
	<title>{m.overlay_title()} · {m.site_name()}</title>
</svelte:head>

{#snippet thumb(card: Card, size = 'w-5')}
	<img
		src={card.image}
		alt=""
		decoding="async"
		class={['aspect-[1432/2048] flex-none rounded-[2px] bg-muted object-cover', size]}
	/>
{/snippet}

{#snippet rows(list: Row[], rate: string, icons: boolean)}
	<div class="grid grid-cols-[1fr_auto_auto_auto] items-center gap-x-2.5 gap-y-0.5 tabular-nums">
		<span></span>
		<span class="text-right text-[10px] text-muted-foreground">{m.win_rate()}</span>
		<span class="text-right text-[10px] text-muted-foreground">{rate}</span>
		<span class="text-right text-[10px] text-muted-foreground">{m.games()}</span>
		{#each list as row (row.id)}
			<span class="flex min-w-0 items-center gap-1.5">
				{#if icons}
					{#if row.image}
						<img src={row.image} alt="" class="size-4 flex-none" />
					{:else}
						<span class="size-4 flex-none"></span>
					{/if}
				{/if}
				<span class="truncate">{row.name ?? row.id}</span>
			</span>
			<span class="text-right" style:color={winRateColor(row.winRate)}>{percent(row.winRate)}</span>
			<span class="text-right text-muted-foreground">{percent(row.rate)}</span>
			<span class="text-right text-muted-foreground">{row.games}</span>
		{/each}
	</div>
{/snippet}

{#snippet help(title: string, kind: 'talents' | 'tox')}
	<section class={[panel, 'grid gap-2 p-2.5']}>
		<h2 class={head}>{title}</h2>
		{#each view?.deck ?? [] as card (card.id)}
			{@const list = card.stats?.[kind] ?? []}
			<article
				class={[
					'grid gap-1 border-l-2 pl-2',
					card.element ? `el-${card.element} border-(--el)` : 'border-border'
				]}
			>
				<div class="flex items-center gap-2">
					<span class="truncate font-medium">{label(card)}</span>
					{#if card.stats?.all && list.length}
						<Badge variant="outline" class="h-4 px-1 text-[10px]">{m.overlay_all_levels()}</Badge>
					{/if}
				</div>
				{#if list.length}
					{@render rows(list, kind === 'tox' ? m.buy_rate() : m.pick_rate(), kind === 'tox')}
				{:else}
					<p class="text-muted-foreground">{m.overlay_no_data()}</p>
				{/if}
			</article>
		{/each}
	</section>
{/snippet}

{#snippet block(name: string)}
	{#if !view?.deck && DECK_BLOCKS.includes(name as never)}
		{#if tauri}
			<p class={[panel, 'px-2.5 py-2']}>{m.overlay_no_deck({ key: HOTKEY })}</p>
		{/if}
	{:else if name === 'deck' && view?.deck}
		<section class={[panel, 'grid gap-2 p-2.5']}>
			<h2 class={head}>{m.overlay_deck()}</h2>
			<ul class="grid grid-cols-4 gap-2">
				{#each view.deck as card (card.id)}
					<li class="grid min-w-0 justify-items-center gap-1 text-center">
						{@render thumb(card, 'w-12')}
						<span class="w-full truncate text-[11px]">{label(card)}</span>
					</li>
				{/each}
			</ul>
		</section>
	{:else if name === 'draft'}
		{@render help(m.overlay_draft(), 'talents')}
	{:else if name === 'shop'}
		{@render help(m.overlay_shop(), 'tox')}
	{:else if name === 'recap' && view?.recap}
		{@const recap = view.recap}
		<section class={[panel, 'grid gap-1 p-2.5']}>
			<h2 class={head}>{recap.ranked ? m.overlay_recap() : m.overlay_friend()}</h2>
			<p
				class={[
					'font-heading text-2xl',
					recap.win === true && 'el-nature text-el',
					recap.win === false && 'el-fire text-el'
				]}
			>
				{recap.win === null ? m.overlay_ended() : recap.win ? m.result_win() : m.result_loss()}
			</p>
			{#if recap.ranked && recap.delta !== null}
				<p class="tabular-nums">
					{m.overlay_stars_change({ delta: signed(recap.delta) })}
					{#if recap.stars !== null}
						<span class="text-muted-foreground"
							>· {m.overlay_stars_now({ stars: recap.stars })}</span
						>
					{/if}
				</p>
			{/if}
		</section>
	{:else if name === 'session' && view}
		{@const session = view.session}
		<section class={[panel, 'grid gap-2 p-2.5']}>
			<h2 class={head}>{m.overlay_session()}</h2>
			<dl class="grid grid-cols-4 gap-2 tabular-nums">
				{#each [[m.overlay_wins(), String(session.wins)], [m.overlay_losses(), String(session.losses)], [m.overlay_net(), signed(session.net)], [m.overlay_stars(), session.stars === null ? '—' : String(session.stars)]] as [term, value] (term)}
					<div class="grid gap-0.5">
						<dt class="text-[10px] text-muted-foreground">{term}</dt>
						<dd class="text-base">{value}</dd>
					</div>
				{/each}
			</dl>
		</section>
	{/if}
{/snippet}

{#key view?.lang}
	<div class="grid max-w-[340px] grid-cols-[minmax(0,1fr)] gap-1.5 p-1.5 text-xs text-foreground">
		{#if interactive}
			<section
				class={[
					panel,
					'grid max-h-[calc(100dvh-0.75rem)] grid-cols-[minmax(0,1fr)] grid-rows-[auto_auto_1fr]'
				]}
			>
				<header
					data-tauri-drag-region="deep"
					class="flex cursor-move items-center gap-2 border-b py-1 pr-1 pl-2.5 select-none"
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
				<p class="px-2.5 pt-2 text-muted-foreground">{m.overlay_back({ key: HOTKEY })}</p>
				<div class="min-h-0 [scrollbar-color:var(--border)_transparent] overflow-y-auto p-1.5">
					{#if choices === null}
						<p class="px-1 py-1.5 text-muted-foreground">{m.overlay_decks_loading()}</p>
					{:else if choices.length === 0}
						<p class="px-1 py-1.5 text-muted-foreground">{m.overlay_decks_none()}</p>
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
		{#each blocks as name (name)}
			{@render block(name)}
		{/each}
	</div>
{/key}
