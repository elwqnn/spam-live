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
		Cards01Icon,
		CloudIcon,
		CloudOffIcon,
		DashboardSquare01Icon,
		FileEditIcon,
		Layers01Icon,
		Message01Icon,
		PinOffIcon,
		Search01Icon,
		Settings01Icon
	} from '@hugeicons/core-free-icons';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { formatDate, percent, winRateColor, type Card, type Schemas } from '#ui';
	import { client, home, href } from '$host';
	import AccountMenu from '#ui/components/AccountMenu.svelte';
	import CardAvatar from '#ui/components/dashboard/CardAvatar.svelte';
	import Logo from '#ui/components/Logo.svelte';
	import Material from '#ui/components/Material.svelte';
	import Time from '#ui/components/Time.svelte';
	import { Button } from '#ui/components/ui/button/index.js';
	import * as Sidebar from '#ui/components/ui/sidebar/index.js';
	import * as Tooltip from '#ui/components/ui/tooltip/index.js';
	import { bench, type Layout } from '#ui/bench.svelte.js';
	import { pageUrl, routeId } from '#ui/modal.js';
	import type { Writes } from '#ui/writes.js';
	import {
		closeRecent,
		forget,
		movePin,
		toggleSection,
		unpin,
		visit,
		workspace
	} from '#ui/workspace.svelte.js';
	import { tabOf, tabPath, type Tab } from '#ui/workspace.js';
	import { RESULTS } from '#ui/results.js';
	import { m } from '$paraglide/messages.js';

	let {
		me,
		drafts,
		cards,
		writes,
		mac,
		single,
		logo,
		status,
		refresh,
		account,
		actions,
		look,
		onsearch,
		onfeedback
	}: {
		me: Schemas['Me'] | null;
		drafts: Schemas['DeckItem'][];
		cards: Card[];
		writes: Writes;
		mac: boolean;
		single: boolean;
		logo: boolean;
		status?: { live: boolean; label: string; href: string };
		refresh?: string | number;
		account?: Snippet<[Record<string, unknown>]>;
		actions?: Snippet;
		look: Layout;
		onsearch: () => void;
		onfeedback: () => void;
	} = $props();

	const NAV = [
		[home, m.dashboard_title, DashboardSquare01Icon],
		['/decks', m.nav_decks, Layers01Icon],
		['/cards', m.nav_cards, Cards01Icon],
		['/stats', m.nav_stats, Analytics01Icon]
	] as const;
	const KINDS: Record<string, Tab['kind']> = { '/decks/[id]': 'deck', '/cards/[id]': 'card' };
	const EASE = 'ease-[cubic-bezier(0.2,0,0,1)] motion-reduce:transition-none';
	const ITEM = 'group/menu-item relative';
	const SKINS = {
		sheet: { group: '', label: 'eyebrow', item: '' },
		editor: {
			group: 'border-t px-1 py-1.5',
			label: 'h-7 text-(length:--dense) font-normal',
			item: 'h-6.5 gap-2 rounded-xs px-2 text-(length:--dense)'
		}
	};

	const skin = $derived(SKINS[look]);
	const framed = $derived(look === 'editor');
	const muted = $derived(['text-muted-foreground aria-[current=page]:text-foreground', skin.item]);
	const inset = $derived([muted, 'focus-visible:ring-inset']);

	const sidebar = Sidebar.useSidebar();
	const map = $derived(new Map(cards.map((c) => [c.id, c])));
	const at = $derived(pageUrl().pathname);
	const active = $derived(NAV.find(([path]) => current(path))?.[0]);
	const opened = $derived.by(() => {
		const modal = page.state.modal;
		const data = modal?.data ?? page.data;
		const tab = tabOf(modal?.kind ?? KINDS[routeId()], data);
		return (
			tab && { tab, deck: tab.kind === 'deck' ? (data.deck as Schemas['DeckDetail']) : undefined }
		);
	});
	const openedKey = $derived(
		opened ? `${opened.tab.kind}:${opened.tab.id}:${opened.tab.name}` : ''
	);
	const lastKey = $derived(me ? `${me.id}:${refresh ?? ''}` : null);

	let nav = $state<HTMLElement>();
	let mark = $state<{ y: number; h: number } | null>(null);
	let dragging = $state<number | null>(null);
	let over = $state<number | null>(null);

	const motion = (duration: number) => ({
		duration: prefersReducedMotion.current ? 0 : duration,
		easing: quintOut
	});

	function current(path: string) {
		const here = page.url.pathname;
		const to = href(path);
		return here === to || (path !== home && here.startsWith(`${to}/`)) ? 'page' : undefined;
	}

	const here = (path: string) => (at === href(path) ? 'page' : undefined);

	const apart = $derived(look === 'sheet' && !here(home));

	$effect(() => {
		void pageUrl().href;
		untrack(() => sidebar.setOpenMobile(false));
	});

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
			bench.last = null;
			return;
		}
		let stale = false;
		client()
			.GET('/api/me/matches', { params: { query: { limit: 1 } } })
			.then(
				(r) => {
					if (!stale && r.data) bench.last = r.data[0] ?? null;
				},
				() => undefined
			);
		return () => {
			stale = true;
		};
	});

	async function logout() {
		await writes.logout().then(forget, () => undefined);
		await goto(href(home), { invalidateAll: true });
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

{#snippet avatar(id: string, className = '')}
	<span aria-hidden="true" class={['flex flex-none', className]}
		><CardAvatar
			{id}
			card={map.get(id)}
			class={skin ? 'pointer-events-none size-5 border' : 'pointer-events-none -m-0.5 size-5'}
		/></span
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
	<Sidebar.Group class={['py-1', skin.group]}>
		<Sidebar.GroupLabel
			class={[
				'w-full cursor-pointer gap-1 group-data-[collapsible=icon]:invisible hover:text-sidebar-foreground',
				framed && 'px-2 text-muted-foreground',
				skin.label
			]}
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
				<Sidebar.Menu class="gap-0">{@render body()}</Sidebar.Menu>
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
			<Sidebar.MenuButton tooltipContent={pin.name} class={[!skin && 'h-auto py-1.5', inset]}>
				{#snippet child({ props })}
					<a
						{...props}
						href={href(`/decks/${pin.id}`)}
						aria-current={here(`/decks/${pin.id}`)}
						aria-keyshortcuts="Alt+ArrowUp Alt+ArrowDown"
						data-pin={pin.id}
						title={skin && pin.name}
						onkeydown={(e) => shift(e, i)}
					>
						{#if pin.cards[0]}{@render avatar(
								pin.cards[0],
								skin ? '' : 'hidden group-data-[collapsible=icon]:flex'
							)}{:else}<HugeiconsIcon
								icon={Layers01Icon}
								aria-hidden="true"
								class={skin ? '' : 'hidden group-data-[collapsible=icon]:block'}
							/>{/if}
						{#if skin}
							<span>{pin.name}</span>
						{:else}
							<span class="grid min-w-0 flex-1 gap-1 group-data-[collapsible=icon]:sr-only">
								<span class="flex min-w-0 items-center gap-2">
									<span class="truncate">{pin.name}</span>
									<span class="ml-auto text-xs tabular-nums" style:color={winRateColor(pin.winRate)}
										><span class="sr-only">{m.win_rate()}</span> {percent(pin.winRate)}</span
									>
								</span>
								{@render cardRow(pin.cards, 'size-5')}
							</span>
						{/if}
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
		{@const path = tabPath(tab)}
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
					<a {...props} href={href(path)} aria-current={here(path)} title={skin && name}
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
	class={[
		'top-(--head) h-[calc(100dvh-var(--head))] [view-transition-name:site-header]',
		framed && 'h-[calc(100dvh-var(--head)-var(--foot))]'
	]}
>
	{#if !framed}
		<Sidebar.Header>
			{#if logo}
				<a
					href={href(home)}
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
					<Button
						variant="ghost"
						size="sm"
						class="bg-muted text-muted-foreground hover:border-transparent"
						onclick={onsearch}
						aria-haspopup="dialog"
						aria-keyshortcuts={mac ? 'Meta+K' : 'Control+K'}
					>
						<HugeiconsIcon icon={Search01Icon} />
						{m.palette_open()}
						<kbd aria-hidden="true" class="key-hint">{mac ? 'Cmd' : 'Ctrl'} K</kbd>
					</Button>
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
						>{m.sidebar_toggle()}<kbd class="key-hint">{mac ? 'Cmd' : 'Ctrl'} B</kbd
						></Tooltip.Content
					>
				</Tooltip.Root>
			</div>
		</Sidebar.Header>
	{/if}

	<Sidebar.Content class={['group-data-[collapsible=icon]:overflow-y-auto', framed && 'gap-0']}>
		<Sidebar.Group class={look === 'editor' ? 'px-1 py-1.5' : undefined}>
			<nav class="relative" bind:this={nav}>
				{#if mark}
					<span
						aria-hidden="true"
						class={[
							'absolute inset-x-0 top-0 rounded-sm bg-sidebar-accent transition-[transform,height,opacity] duration-[200ms,200ms,150ms]',
							'isolate overflow-hidden',
							look === 'editor' && 'rounded-none border-l-2 border-l-primary',
							EASE,
							active ? 'opacity-100' : 'opacity-0'
						]}
						style:transform={`translateY(${mark.y}px)`}
						style:height={`${mark.h}px`}
						><Material
							fixed
							kind="contour"
							palette={['fire']}
							flat="left"
							zone={-0.05}
							levels={72}
							cell={0}
							seed={5}
							class="opacity-50"
						/></span
					>
				{/if}
				<Sidebar.Menu class={look === 'editor' ? 'gap-0' : undefined}>
					{#each NAV as [path, label, icon] (path)}
						<Sidebar.MenuItem>
							<Sidebar.MenuButton
								tooltipContent={label()}
								class={[
									'h-8 hover:bg-sidebar-accent/60 aria-[current=page]:hover:bg-transparent',
									muted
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

	<Sidebar.Footer
		class={[
			'border-t',
			framed && 'gap-0 p-0',
			look === 'editor' &&
				'[&_[data-sidebar=menu-button]]:h-6.5 [&_[data-sidebar=menu-button]]:px-2 [&_[data-sidebar=menu-button]]:text-(length:--dense)'
		]}
	>
		<Sidebar.Menu class={[framed && 'gap-0 px-1 py-1.5']}>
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
			{@render actions?.()}
		</Sidebar.Menu>
		{#if me}
			<div
				class={[
					'flex min-w-0 items-center gap-2.5 px-1 pt-1 group-data-[collapsible=icon]:px-0',
					'[&_.absolute]:hidden [&_.size-8]:size-6',
					framed && 'h-11 border-t px-3 pt-0 group-data-[collapsible=icon]:justify-center',
					look === 'editor' && 'h-9'
				]}
			>
				<AccountMenu {me} {logout} {status} children={account} />
				<span
					class={['truncate group-data-[collapsible=icon]:hidden', look !== 'editor' && 'text-sm']}
					data-private>{me.displayName}</span
				>
				{#if status}
					<HugeiconsIcon
						icon={CloudIcon}
						altIcon={CloudOffIcon}
						showAlt={!status.live}
						aria-hidden="true"
						class={[
							'ml-auto size-4 flex-none group-data-[collapsible=icon]:hidden',
							status.live ? 'text-up' : 'text-destructive'
						].join(' ')}
					/>
				{/if}
			</div>
			{#if bench.last && apart}
				{@const match = bench.last}
				{@const result = RESULTS[match.result]}
				<Sidebar.Menu>
					<Sidebar.MenuItem>
						<Sidebar.MenuButton class={[muted, 'h-auto py-1.5']}>
							{#snippet tooltipContent()}
								<p>{m.sidebar_last_match()}: {result.label()}</p>
								<p class="mb-1 text-muted-foreground">{formatDate(match.startUtc)}</p>
								{@render cardRow(match.myCards, 'size-5')}
							{/snippet}
							{#snippet child({ props })}
								<a {...props} href={href(home)}
									><HugeiconsIcon
										icon={result.icon}
										aria-hidden="true"
										class={`self-start group-data-[collapsible=icon]:self-center ${result.tone}`}
									/><span class="grid min-w-0 flex-1 gap-1 group-data-[collapsible=icon]:sr-only"
										><span class="flex min-w-0 items-center gap-2 text-xs"
											><span class="truncate">{m.sidebar_last_match()}</span><span
												class="font-medium text-foreground">{result.label()}</span
											><Time iso={match.startUtc} relative class="ml-auto flex-none" /></span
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
