<script lang="ts">
	import { onMount } from 'svelte';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { ArrowDown02Icon, ArrowUp02Icon } from '@hugeicons/core-free-icons';
	import { invoke, isTauri } from '@tauri-apps/api/core';
	import { goto, invalidateAll, onNavigate } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import type { Path } from '$app/types';
	import CardPreview from '@spam-live/ui/components/CardPreview.svelte';
	import CommandPalette from '@spam-live/ui/components/CommandPalette.svelte';
	import Dialog from '@spam-live/ui/components/Dialog.svelte';
	import Switch from '@spam-live/ui/components/Switch.svelte';
	import FeedbackDialog from '@spam-live/ui/components/feedback/FeedbackDialog.svelte';
	import PageModal from '@spam-live/ui/components/PageModal.svelte';
	import { Button } from '@spam-live/ui/components/ui/button/index.js';
	import { TooltipProvider } from '@spam-live/ui/components/ui/tooltip/index.js';
	import * as Sidebar from '@spam-live/ui/components/ui/sidebar/index.js';
	import { masks } from '@spam-live/ui/art.js';
	import { isMac, shortcut, sidebarKey } from '@spam-live/ui/shortcut.js';
	import { viewTransition } from '@spam-live/ui/transition.js';
	import AppSidebar from '#lib/AppSidebar.svelte';
	import TitleBar from '#lib/TitleBar.svelte';
	import { keyMove, mouseMove, target, type Move } from '#lib/app.js';
	import { writes } from '#lib/host.js';
	import { uploader, watch } from '#lib/uploader.svelte.js';
	import { m } from '#lib/paraglide/messages.js';
	import { getLocale, setLocale } from '#lib/paraglide/runtime.js';
	import './layout.css';
	import CardPage from './cards/[id]/+page.svelte';
	import DeckPage from './decks/[id]/+page.svelte';
	import type { PageData as CardData } from './cards/[id]/$types';
	import type { PageData as DeckData } from './decks/[id]/$types';
	import type { LayoutProps } from './$types';

	let { children, data }: LayoutProps = $props();

	const tauri = isTauri();
	let mac = $state(false);
	let single = $state(true);
	let shortcuts = $state(false);
	let online = $state(true);
	let open = $state(storedOpen());
	let palette = $state<ReturnType<typeof CommandPalette>>();
	let feedback = $state<ReturnType<typeof FeedbackDialog>>();
	const retry = $derived(!data.me && data.meFailed && !!uploader.status?.linked);

	function reload() {
		online = navigator.onLine;
		if (retry) invalidateAll();
	}

	onNavigate(viewTransition);

	onMount(() => {
		mac = isMac();
		online = navigator.onLine;
		single = !document.documentElement.classList.contains('keys-off');
		document.documentElement.lang = getLocale();
		invoke('tray_labels', {
			open: m.desktop_tray_open(),
			quit: m.desktop_tray_quit(),
			update: m.desktop_state_ready()
		}).catch(() => undefined);
		watch();
	});

	function storedOpen() {
		try {
			return localStorage.getItem('sidebar') !== 'closed';
		} catch {
			return true;
		}
	}

	function setOpen(value: boolean) {
		open = value;
		try {
			localStorage.setItem('sidebar', value ? 'open' : 'closed');
		} catch {
			return;
		}
	}

	function setSingle(on: boolean) {
		single = on;
		document.documentElement.classList.toggle('keys-off', !on);
		try {
			localStorage.setItem('shortcuts', on ? 'on' : 'off');
		} catch {
			return;
		}
	}

	function move(to: Move) {
		if (to === 'back') history.back();
		else if (to === 'forward') history.forward();
		else location.reload();
	}

	function onkeydown(e: KeyboardEvent) {
		if (e.defaultPrevented) return;
		const to = keyMove(e);
		if (to) {
			e.preventDefault();
			return move(to);
		}
		if (document.querySelector('[data-slot="dialog-content"]')) return;
		if (sidebarKey(e, mac)) {
			e.preventDefault();
			return setOpen(!open);
		}
		const action = shortcut(e, mac, single);
		if (!action || action === 'download') return;
		e.preventDefault();
		const search =
			action === 'search' && document.querySelector<HTMLElement>('main input[type="search"]');
		if (search) search.focus();
		else if (action === 'palette' || action === 'search') palette?.open();
		else if (action === 'help') shortcuts = true;
		else feedback?.open();
	}
	function onmouseup(e: MouseEvent) {
		const to = mouseMove(e.button);
		if (!to) return;
		e.preventDefault();
		move(to);
	}

	function onclick(e: MouseEvent) {
		if (e.defaultPrevented || e.button > 1) return;
		const link = (e.target as Element | null)?.closest?.('a[href]');
		if (!(link instanceof HTMLAnchorElement)) return;
		const to = target(
			new URL(link.href),
			new URL(location.href),
			getLocale(),
			link.target === '_blank'
		);
		if (!to) {
			if (e.button === 0 && !e.ctrlKey && !e.shiftKey && !e.metaKey) return;
			e.preventDefault();
			goto(resolve((link.pathname + link.search + link.hash) as Path));
			return;
		}
		e.preventDefault();
		if ('go' in to) goto(resolve(to.go as Path));
		else invoke('browse', { url: to.open }).catch(() => undefined);
	}
</script>

<svelte:window
	{onkeydown}
	{onmouseup}
	onclickcapture={onclick}
	onauxclick={onclick}
	onfocus={reload}
	ononline={reload}
	onoffline={() => (online = false)}
/>

<svelte:head>
	<title>{m.site_name()}</title>
</svelte:head>

<TooltipProvider>
	<div class="contents" style={masks()}>
		{#if tauri}
			<TitleBar />
		{/if}
		<Sidebar.Provider
			bind:open
			onOpenChange={setOpen}
			class="min-h-[calc(100dvh-var(--head))] overflow-x-clip"
		>
			<AppSidebar
				me={data.me}
				drafts={data.drafts}
				cards={data.allCards}
				{online}
				{retry}
				{mac}
				{single}
				onsearch={() => palette?.open()}
				onfeedback={() => feedback?.open()}
			>
				{#snippet search()}
					<CommandPalette
						bind:this={palette}
						{mac}
						download={false}
						onlanguage={setLocale}
						onfeedback={() => feedback?.open()}
					/>
				{/snippet}
			</AppSidebar>
			<main class="rows flex min-w-0 flex-1 flex-col">
				<Sidebar.Trigger class="m-2 self-start md:hidden" />
				{@render children()}
			</main>
		</Sidebar.Provider>
		<Dialog id="shortcuts" title={m.shortcuts_title()} bind:open={shortcuts}>
			<dl class="grid grid-cols-[auto_minmax(0,1fr)] items-center gap-x-6 gap-y-2.5 text-sm">
				<dt class="flex items-center gap-1"><kbd>{mac ? 'Cmd' : 'Ctrl'}</kbd><kbd>K</kbd></dt>
				<dd>{m.shortcut_palette()}</dd>
				<dt><kbd>/</kbd></dt>
				<dd>{m.shortcut_search()}</dd>
				<dt><kbd>F</kbd></dt>
				<dd>{m.feedback_title()}</dd>
				<dt><kbd>?</kbd></dt>
				<dd>{m.shortcut_help()}</dd>
				<dt class="flex items-center gap-1"><kbd>{mac ? 'Cmd' : 'Ctrl'}</kbd><kbd>B</kbd></dt>
				<dd>{m.sidebar_toggle()}</dd>
				<dt class="flex items-center gap-1">
					<kbd>{mac ? 'Option' : 'Alt'}</kbd><kbd
						><HugeiconsIcon icon={ArrowUp02Icon} class="size-3" aria-hidden="true" /></kbd
					><kbd><HugeiconsIcon icon={ArrowDown02Icon} class="size-3" aria-hidden="true" /></kbd>
				</dt>
				<dd>{m.shortcut_pin_move()}</dd>
			</dl>
			<div class="mt-5 flex items-center gap-3 border-t pt-4">
				<span id="shortcuts-single" class="flex-1 text-sm">{m.shortcut_single()}</span>
				<Switch checked={single} aria-labelledby="shortcuts-single" onCheckedChange={setSingle} />
			</div>
			<div class="mt-5 flex justify-end">
				<Button variant="ghost" size="sm" onclick={() => (shortcuts = false)}>{m.close()}</Button>
			</div>
		</Dialog>
		<FeedbackDialog bind:this={feedback} me={data.me} post={writes.feedback} />
		<PageModal>
			{#snippet children(modal)}
				{@const params = { id: page.shallow?.params?.id ?? '' }}
				{#if modal.kind === 'card'}
					<CardPage data={modal.data as CardData} {params} />
				{:else}
					<DeckPage data={modal.data as DeckData} {params} />
				{/if}
			{/snippet}
		</PageModal>
		<CardPreview />
		<div
			class="grain fixed inset-0 z-50 opacity-(--grain) mix-blend-overlay"
			aria-hidden="true"
		></div>
	</div>
</TooltipProvider>
