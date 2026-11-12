<script lang="ts">
	import { tick, untrack, type Snippet } from 'svelte';
	import { flip } from 'svelte/animate';
	import { quintOut } from 'svelte/easing';
	import { prefersReducedMotion } from 'svelte/motion';
	import { slide } from 'svelte/transition';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import {
		Add01Icon,
		Analytics01Icon,
		ArrowDown01Icon,
		BookOpen01Icon,
		Cancel01Icon,
		CancelCircleIcon,
		Cards01Icon,
		CheckmarkCircle02Icon,
		DashboardSquare01Icon,
		FileEditIcon,
		Layers01Icon,
		Login03Icon,
		Message01Icon,
		MinusSignCircleIcon,
		PinOffIcon,
		RefreshIcon,
		Search01Icon,
		Settings01Icon
	} from '@hugeicons/core-free-icons';
	import { invoke, isTauri } from '@tauri-apps/api/core';
	import { goto, invalidateAll } from '$app/navigation';
	import { page } from '$app/state';
	import { formatDate, percent, winRateColor, type Card, type Schemas } from '@spam-live/ui';
	import AccountMenu from '@spam-live/ui/components/AccountMenu.svelte';
	import CardAvatar from '@spam-live/ui/components/dashboard/CardAvatar.svelte';
	import Logo from '@spam-live/ui/components/Logo.svelte';
	import Time from '@spam-live/ui/components/Time.svelte';
	import * as Sidebar from '@spam-live/ui/components/ui/sidebar/index.js';
	import * as Tooltip from '@spam-live/ui/components/ui/tooltip/index.js';
	import { pageUrl } from '@spam-live/ui/modal.js';
	import { uploaderState } from '#lib/app.js';
	import { client, href, writes } from '#lib/host.js';
	import { uploader } from '#lib/uploader.svelte.js';
	import {
		closeRecent,
		movePin,
		toggleSection,
		unpin,
		visit,
		workspace
	} from '#lib/workspace.svelte.js';
	import type { Tab } from '#lib/workspace.js';
	import { m } from '#lib/paraglide/messages.js';

	let {
		me,
		drafts,
		cards,
		online,
		retry,
		mac,
		single,
		onsearch,
		onfeedback,
		search
	}: {
		me: Schemas['Me'] | null;
		drafts: Schemas['DeckItem'][];
		cards: Card[];
		online: boolean;
		retry: boolean;
		mac: boolean;
		single: boolean;
		onsearch: () => void;
		onfeedback: () => void;
		search: Snippet;
	} = $props();

	const NAV = [
		['/', m.dashboard_title, DashboardSquare01Icon],
		['/decks', m.nav_decks, Layers01Icon],
		['/cards', m.nav_cards, Cards01Icon],
		['/stats', m.nav_stats, Analytics01Icon]
	] as const;
	const STATES = {
		watching: m.desktop_state_watching,
		unlinked: m.desktop_state_unlinked,
		linking: m.desktop_state_linking,
		folder: m.desktop_state_folder,
		offline: m.desktop_state_offline,
		error: m.desktop_state_error
	};
	const RESULTS = {
		win: { label: m.result_win, icon: CheckmarkCircle02Icon, tone: 'text-up' },
		loss: { label: m.result_loss, icon: CancelCircleIcon, tone: 'text-down' },
		draw: { label: m.result_draw, icon: MinusSignCircleIcon, tone: 'text-muted-foreground' }
	};
	const KINDS: Record<string, Tab['kind']> = { '/decks/[id]': 'deck', '/cards/[id]': 'card' };
	const EASE = 'ease-[cubic-bezier(0.2,0,0,1)] motion-reduce:transition-none';
	const ITEM = 'group/menu-item relative';
	const muted = 'text-muted-foreground aria-[current=page]:text-foreground';
	const inset = `${muted} focus-visible:ring-inset`;

	const sidebar = Sidebar.useSidebar();
	const tauri = isTauri();
	const settings = href('/settings');
	const map = $derived(new Map(cards.map((c) => [c.id, c])));
	const upload = $derived(uploaderState(uploader.status, online));
	const status = $derived(
		upload
			? {
					live: upload === 'watching',
					label: `${m.desktop_uploader()}: ${STATES[upload]()}`,
					href: settings
				}
			: undefined
	);
	const update = $derived(
		!uploader.status?.ready && (uploader.status?.update || uploader.status?.manual)
	);
	const at = $derived(pageUrl().pathname);
	const active = $derived(NAV.find(([path]) => current(path))?.[0]);
	const opened = $derived.by(() => {
		const modal = page.state.modal;
		const kind = modal?.kind ?? KINDS[page.route.id ?? ''];
		const data = (modal?.data ?? page.data) as {
			deck?: Schemas['DeckDetail'];
			card?: Schemas['CardDetail'];
		};
		if (kind === 'deck' && data.deck)
			return {
				tab: { kind, id: String(data.deck.id), name: data.deck.name, card: data.deck.cards[0] },
				deck: data.deck
			};
		if (kind === 'card' && data.card)
			return { tab: { kind, id: data.card.id, name: data.card.name ?? data.card.id } };
		return null;
	});
	const openedKey = $derived(
		opened ? `${opened.tab.kind}:${opened.tab.id}:${opened.tab.name}` : ''
	);
	const lastKey = $derived(me ? `${me.id}:${uploader.status?.last?.at ?? ''}` : null);

	let nav = $state<HTMLElement>();
	let mark = $state<{ y: number; h: number } | null>(null);
	let last = $state<Schemas['MyMatch'] | null>(null);
	let dragging = $state<number | null>(null);
	let over = $state<number | null>(null);

	const motion = (duration: number) => ({
		duration: prefersReducedMotion.current ? 0 : duration,
		easing: quintOut
	});

	function current(path: string) {
		const here = page.url.pathname;
		const to = href(path);
		return here === to || (path !== '/' && here.startsWith(`${to}/`)) ? 'page' : undefined;
	}

	const here = (path: string) => (at === href(path) ? 'page' : undefined);

	$effect(() => {
		if (!openedKey) return;
		untrack(() => {
			if (opened) visit(opened.tab, opened.deck);
		});
	});

	$effect(() => {
		const root = nav;
		if (!root || !active) return;
		let frame = 0;
		const measure = () => {
			cancelAnimationFrame(frame);
			frame = requestAnimationFrame(() => {
				const item = root.querySelector('[aria-current="page"]');
				if (!item) return;
				const a = item.getBoundingClientRect();
				const b = root.getBoundingClientRect();
				mark = { y: a.top - b.top, h: a.height };
			});
		};
		measure();
		const observer = new ResizeObserver(measure);
		observer.observe(root);
		return () => {
			cancelAnimationFrame(frame);
			observer.disconnect();
		};
	});

	$effect(() => {
		if (!lastKey) {
			last = null;
			return;
		}
		let stale = false;
		client()
			.GET('/api/me/matches', { params: { query: { limit: 1 } } })
			.then(
				(r) => {
					if (!stale && r.data) last = r.data[0] ?? null;
				},
				() => undefined
			);
		return () => {
			stale = true;
		};
	});

	function restart() {
		invoke('restart').catch(() => goto(settings));
	}

	async function login() {
		await invoke('pair').catch(() => undefined);
		await goto(settings);
	}

	async function logout() {
		await writes.logout().catch(() => undefined);
		await goto(href('/'), { invalidateAll: true });
	}

	function shift(e: KeyboardEvent, from: number) {
		if (!e.altKey || e.ctrlKey || e.metaKey || e.shiftKey) return;
		const to = e.key === 'ArrowUp' ? from - 1 : e.key === 'ArrowDown' ? from + 1 : null;
		if (to === null) return;
		e.preventDefault();
		const id = workspace.pins[from].id;
		movePin(from, to);
		tick().then(() => document.querySelector<HTMLElement>(`[data-pin="${id}"]`)?.focus());
	}

	function drop(e: DragEvent, to: number) {
		e.preventDefault();
		const from = workspace.pins.findIndex((p) => p.id === dragging);
		if (from >= 0) movePin(from, to);
		dragging = over = null;
	}
</script>

{#snippet updateItem(props: Record<string, unknown>)}
	<a {...props} href={settings}>{m.desktop_state_update()}</a>
{/snippet}

{#snippet avatar(id: string, className = '')}
	<span aria-hidden="true" class={['flex flex-none', className]}
		><CardAvatar {id} card={map.get(id)} class="pointer-events-none -m-0.5 size-5" /></span
	>
{/snippet}

{#snippet cardRow(ids: string[], size: string)}
	<span class="flex gap-1" aria-hidden="true"
		>{#each ids as id, i (i)}<CardAvatar
				{id}
				card={map.get(id)}
				class={`pointer-events-none ${size}`}
			/>{/each}</span
	>
{/snippet}

{#snippet link(path: string, label: string, icon: typeof Search01Icon)}
	<Sidebar.MenuItem>
		<Sidebar.MenuButton tooltipContent={label} isActive={!!current(path)} class={muted}>
			{#snippet child({ props })}
				<a {...props} href={href(path)} aria-current={current(path)}
					><HugeiconsIcon {icon} aria-hidden="true" /><span>{label}</span></a
				>
			{/snippet}
		</Sidebar.MenuButton>
	</Sidebar.MenuItem>
{/snippet}

{#snippet section(key: string, label: string, body: Snippet)}
	{@const shut = workspace.closed.includes(key) && sidebar.state !== 'collapsed'}
	<Sidebar.Group class="py-1">
		<Sidebar.GroupLabel
			class="w-full cursor-pointer gap-1 group-data-[collapsible=icon]:invisible hover:text-sidebar-foreground"
		>
			{#snippet child({ props })}
				<button
					{...props}
					type="button"
					aria-expanded={!shut}
					aria-controls={`section-${key}`}
					onclick={() => toggleSection(key)}
					><span>{label}</span><HugeiconsIcon
						icon={ArrowDown01Icon}
						aria-hidden="true"
						class={`ml-auto transition-transform duration-200 ${EASE} ${shut ? '-rotate-90' : ''}`}
					/></button
				>
			{/snippet}
		</Sidebar.GroupLabel>
		<div
			id={`section-${key}`}
			inert={shut}
			class={[
				'grid transition-[grid-template-rows] duration-200',
				EASE,
				shut ? 'grid-rows-[0fr]' : 'grid-rows-[1fr]'
			]}
		>
			<Sidebar.GroupContent class="min-h-0 overflow-hidden">
				<Sidebar.Menu>{@render body()}</Sidebar.Menu>
			</Sidebar.GroupContent>
		</div>
	</Sidebar.Group>
{/snippet}

{#snippet pinned()}
	{#each workspace.pins as pin, i (pin.id)}
		<li
			data-slot="sidebar-menu-item"
			data-sidebar="menu-item"
			draggable="true"
			class={[
				ITEM,
				over === pin.id &&
					dragging !== pin.id &&
					'before:absolute before:inset-x-1 before:z-10 before:h-0.5 before:rounded-full before:bg-ring',
				over === pin.id &&
					(workspace.pins.findIndex((p) => p.id === dragging) < i
						? 'before:bottom-0'
						: 'before:top-0')
			]}
			animate:flip={motion(200)}
			transition:slide={motion(200)}
			ondragstart={(e) => {
				dragging = pin.id;
				if (!e.dataTransfer) return;
				e.dataTransfer.effectAllowed = 'move';
				e.dataTransfer.setData('text/plain', pin.name);
			}}
			ondragover={(e) => {
				if (dragging === null) return;
				e.preventDefault();
				over = pin.id;
			}}
			ondragleave={(e) => {
				if (over === pin.id && !e.currentTarget.contains(e.relatedTarget as Node | null))
					over = null;
			}}
			ondrop={(e) => drop(e, i)}
			ondragend={() => (dragging = over = null)}
		>
			<Sidebar.MenuButton tooltipContent={pin.name} class={['h-auto py-1.5', inset]}>
				{#snippet child({ props })}
					<a
						{...props}
						href={href(`/decks/${pin.id}`)}
						aria-current={here(`/decks/${pin.id}`)}
						aria-keyshortcuts="Alt+ArrowUp Alt+ArrowDown"
						data-pin={pin.id}
						onkeydown={(e) => shift(e, i)}
					>
						{#if pin.cards[0]}{@render avatar(
								pin.cards[0],
								'hidden group-data-[collapsible=icon]:flex'
							)}{:else}<HugeiconsIcon
								icon={Layers01Icon}
								aria-hidden="true"
								class="hidden group-data-[collapsible=icon]:block"
							/>{/if}
						<span class="grid min-w-0 flex-1 gap-1 group-data-[collapsible=icon]:sr-only">
							<span class="flex min-w-0 items-center gap-2">
								<span class="truncate">{pin.name}</span>
								<span class="ml-auto text-xs tabular-nums" style:color={winRateColor(pin.winRate)}
									><span class="sr-only">{m.win_rate()}</span> {percent(pin.winRate)}</span
								>
							</span>
							{@render cardRow(pin.cards, 'size-5')}
						</span>
					</a>
				{/snippet}
			</Sidebar.MenuButton>
			<Sidebar.MenuAction
				showOnHover
				aria-label={m.sidebar_unpin({ name: pin.name })}
				onclick={() => unpin(pin.id)}
				><HugeiconsIcon icon={PinOffIcon} aria-hidden="true" /></Sidebar.MenuAction
			>
		</li>
	{/each}
{/snippet}

{#snippet recent()}
	{#each workspace.tabs as tab (`${tab.kind}:${tab.id}`)}
		{@const name = (tab.kind === 'card' && map.get(tab.id)?.name) || tab.name}
		{@const path = `/${tab.kind}s/${tab.id}`}
		{@const icon = tab.kind === 'card' ? tab.id : tab.card}
		<li
			data-slot="sidebar-menu-item"
			data-sidebar="menu-item"
			class={ITEM}
			animate:flip={motion(200)}
			transition:slide={motion(200)}
		>
			<Sidebar.MenuButton tooltipContent={name} isActive={!!here(path)} class={inset}>
				{#snippet child({ props })}
					<a {...props} href={href(path)} aria-current={here(path)}
						>{#if icon}{@render avatar(icon)}{:else}<HugeiconsIcon
								icon={Layers01Icon}
								aria-hidden="true"
							/>{/if}<span>{name}</span></a
					>
				{/snippet}
			</Sidebar.MenuButton>
			<Sidebar.MenuAction
				showOnHover
				aria-label={m.sidebar_close({ name })}
				onclick={() => closeRecent(tab)}
				><HugeiconsIcon icon={Cancel01Icon} aria-hidden="true" /></Sidebar.MenuAction
			>
		</li>
	{/each}
{/snippet}

{#snippet mine()}
	<Sidebar.MenuItem>
		<Sidebar.MenuButton tooltipContent={m.new_deck()} isActive={!!here('/decks/new')} class={inset}>
			{#snippet child({ props })}
				<a {...props} href={href('/decks/new')} aria-current={here('/decks/new')}
					><HugeiconsIcon icon={Add01Icon} aria-hidden="true" /><span>{m.new_deck()}</span></a
				>
			{/snippet}
		</Sidebar.MenuButton>
	</Sidebar.MenuItem>
	{#each drafts as deck (deck.id)}
		{@const path = `/decks/${deck.id}/edit`}
		<li
			data-slot="sidebar-menu-item"
			data-sidebar="menu-item"
			class={ITEM}
			animate:flip={motion(200)}
			transition:slide={motion(200)}
		>
			<Sidebar.MenuButton tooltipContent={deck.name} isActive={!!here(path)} class={inset}>
				{#snippet child({ props })}
					<a {...props} href={href(path)} aria-current={here(path)}
						>{#if deck.cards[0]}{@render avatar(deck.cards[0])}{:else}<HugeiconsIcon
								icon={FileEditIcon}
								aria-hidden="true"
							/>{/if}<span class="flex min-w-0 flex-1 items-center gap-2"
							><span class="truncate">{deck.name}</span><span
								class="ml-auto flex-none text-xs text-muted-foreground tabular-nums"
								>{m.sidebar_cards({ count: deck.cards.length })}</span
							></span
						></a
					>
				{/snippet}
			</Sidebar.MenuButton>
		</li>
	{/each}
{/snippet}

<Sidebar.Root
	collapsible="icon"
	class="top-(--head) h-[calc(100dvh-var(--head))] [view-transition-name:site-header]"
>
	<Sidebar.Header>
		{#if !tauri}
			<a
				href={href('/')}
				class="flex items-center gap-2.5 px-2 pt-3 pb-1 text-[17px] font-semibold tracking-wide group-data-[collapsible=icon]:px-1"
				><Logo class="size-6 flex-none" /><span
					class="truncate group-data-[collapsible=icon]:sr-only"
					>SPAM<span class="text-muted-foreground">.live</span></span
				></a
			>
		{/if}
		<div class="flex items-center gap-1 group-data-[collapsible=icon]:flex-col-reverse">
			<div
				class="grid min-w-0 flex-1 group-data-[collapsible=icon]:hidden [&>button]:justify-start [&>button_kbd]:ml-auto"
			>
				{@render search()}
			</div>
			<Sidebar.MenuButton
				tooltipContent={m.palette_open()}
				class={['hidden group-data-[collapsible=icon]:flex', muted]}
				aria-haspopup="dialog"
				aria-keyshortcuts={mac ? 'Meta+K' : 'Control+K'}
				onclick={onsearch}
				><HugeiconsIcon icon={Search01Icon} aria-hidden="true" /><span>{m.palette_open()}</span
				></Sidebar.MenuButton
			>
			<Tooltip.Root>
				<Tooltip.Trigger>
					{#snippet child({ props })}
						<Sidebar.Trigger
							{...props}
							aria-keyshortcuts={mac ? 'Meta+B' : 'Control+B'}
							class="flex-none text-muted-foreground hover:text-foreground"
						/>
					{/snippet}
				</Tooltip.Trigger>
				<Tooltip.Content side="right" class="flex items-center gap-2"
					>{m.sidebar_toggle()}<kbd class="key-hint">{mac ? 'Cmd' : 'Ctrl'} B</kbd></Tooltip.Content
				>
			</Tooltip.Root>
		</div>
	</Sidebar.Header>

	<Sidebar.Content class="group-data-[collapsible=icon]:overflow-y-auto">
		<Sidebar.Group>
			<nav class="relative" bind:this={nav}>
				{#if mark}
					<span
						aria-hidden="true"
						class={[
							'absolute inset-x-0 top-0 rounded-sm bg-sidebar-accent transition-[transform,height,opacity] duration-[200ms,200ms,150ms]',
							EASE,
							active ? 'opacity-100' : 'opacity-0'
						]}
						style:transform={`translateY(${mark.y}px)`}
						style:height={`${mark.h}px`}
					></span>
				{/if}
				<Sidebar.Menu>
					{#each NAV as [path, label, icon] (path)}
						<Sidebar.MenuItem>
							<Sidebar.MenuButton
								tooltipContent={label()}
								class={[
									muted,
									'h-8 hover:bg-sidebar-accent/60 aria-[current=page]:hover:bg-transparent'
								]}
							>
								{#snippet child({ props })}
									<a {...props} href={href(path)} aria-current={current(path)}
										><HugeiconsIcon {icon} aria-hidden="true" /><span>{label()}</span></a
									>
								{/snippet}
							</Sidebar.MenuButton>
						</Sidebar.MenuItem>
					{/each}
				</Sidebar.Menu>
			</nav>
		</Sidebar.Group>

		{#if workspace.pins.length}{@render section('pinned', m.sidebar_pinned(), pinned)}{/if}
		{#if workspace.tabs.length}{@render section('recent', m.sidebar_recent(), recent)}{/if}
		{#if me}{@render section('drafts', m.sidebar_drafts(), mine)}{/if}
	</Sidebar.Content>

	<Sidebar.Footer class="border-t">
		<Sidebar.Menu>
			{@render link('/glossary', m.nav_glossary(), BookOpen01Icon)}
			<Sidebar.MenuItem>
				<Sidebar.MenuButton
					tooltipContent={m.feedback_title()}
					class={muted}
					aria-haspopup="dialog"
					aria-keyshortcuts={single ? 'f' : undefined}
					onclick={onfeedback}
					><HugeiconsIcon icon={Message01Icon} aria-hidden="true" /><span>{m.feedback_title()}</span
					><kbd
						aria-hidden="true"
						class="key-hint ml-auto group-data-[collapsible=icon]:hidden in-[.keys-off]:hidden"
						>F</kbd
					></Sidebar.MenuButton
				>
			</Sidebar.MenuItem>
			{@render link('/settings', m.desktop_settings(), Settings01Icon)}
			{#if uploader.status?.ready}
				<Sidebar.MenuItem>
					<Sidebar.MenuButton
						variant="outline"
						tooltipContent={m.desktop_state_ready()}
						onclick={restart}
						><HugeiconsIcon icon={RefreshIcon} aria-hidden="true" /><span
							>{m.desktop_state_ready()}</span
						></Sidebar.MenuButton
					>
				</Sidebar.MenuItem>
			{/if}
			{#if !me && retry}
				<Sidebar.MenuItem>
					<Sidebar.MenuButton
						variant="outline"
						tooltipContentProps={{ hidden: false }}
						onclick={() => invalidateAll()}
						><HugeiconsIcon icon={RefreshIcon} aria-hidden="true" /><span
							>{m.desktop_account_retry()}</span
						>
						{#snippet tooltipContent()}
							<p class="font-medium">{m.desktop_account_retry()}</p>
							<p>{m.desktop_account_failed()}</p>
						{/snippet}
					</Sidebar.MenuButton>
				</Sidebar.MenuItem>
			{:else if !me && uploader.status && !uploader.status.linked}
				<Sidebar.MenuItem>
					<Sidebar.MenuButton variant="outline" tooltipContent={m.desktop_login()} onclick={login}
						><HugeiconsIcon icon={Login03Icon} aria-hidden="true" /><span>{m.desktop_login()}</span
						></Sidebar.MenuButton
					>
				</Sidebar.MenuItem>
			{/if}
		</Sidebar.Menu>
		{#if me}
			<div class="flex min-w-0 items-center gap-2.5 px-1 pt-1 group-data-[collapsible=icon]:px-0">
				<AccountMenu {me} {logout} {status} children={update ? updateItem : undefined} />
				<span class="truncate text-sm group-data-[collapsible=icon]:hidden" data-private
					>{me.displayName}</span
				>
			</div>
			{#if last}
				{@const match = last}
				{@const result = RESULTS[match.result]}
				<Sidebar.Menu>
					<Sidebar.MenuItem>
						<Sidebar.MenuButton class={['h-auto py-1.5', muted]}>
							{#snippet tooltipContent()}
								<p>{m.sidebar_last_match()}: {result.label()}</p>
								<p class="mb-1 text-muted-foreground">{formatDate(match.startUtc)}</p>
								{@render cardRow(match.myCards, 'size-5')}
							{/snippet}
							{#snippet child({ props })}
								<a {...props} href={href('/')}
									><HugeiconsIcon
										icon={result.icon}
										aria-hidden="true"
										class={`self-start group-data-[collapsible=icon]:self-center ${result.tone}`}
									/><span class="grid min-w-0 flex-1 gap-1 group-data-[collapsible=icon]:sr-only"
										><span class="flex min-w-0 items-center gap-2 text-xs"
											><span class="truncate">{m.sidebar_last_match()}</span><span
												class="font-medium text-foreground">{result.label()}</span
											><Time iso={match.startUtc} class="ml-auto flex-none" /></span
										>{@render cardRow(match.myCards, 'size-4')}</span
									></a
								>
							{/snippet}
						</Sidebar.MenuButton>
					</Sidebar.MenuItem>
				</Sidebar.Menu>
			{/if}
		{/if}
	</Sidebar.Footer>
</Sidebar.Root>
