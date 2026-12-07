<script lang="ts">
	import { onMount } from 'svelte';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { Login03Icon, RefreshIcon } from '@hugeicons/core-free-icons';
	import { invoke, isTauri } from '@tauri-apps/api/core';
	import { goto, invalidateAll, onNavigate } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import type { Path } from '$app/types';
	import AppShell from '@spam-live/ui/components/AppShell.svelte';
	import CardPreview from '@spam-live/ui/components/CardPreview.svelte';
	import FeedbackDialog from '@spam-live/ui/components/feedback/FeedbackDialog.svelte';
	import PageModal from '@spam-live/ui/components/PageModal.svelte';
	import { TooltipProvider } from '@spam-live/ui/components/ui/tooltip/index.js';
	import * as Sidebar from '@spam-live/ui/components/ui/sidebar/index.js';
	import { masks } from '@spam-live/ui/art.js';
	import { viewTransition } from '@spam-live/ui/transition.js';
	import TitleBar from '#lib/TitleBar.svelte';
	import { keyMove, mouseMove, target, uploaderState, type Move } from '#lib/app.js';
	import { href, writes } from '#lib/host.js';
	import { uploader, watch } from '#lib/uploader.svelte.js';
	import { m } from '#lib/paraglide/messages.js';
	import { getLocale, setLocale } from '#lib/paraglide/runtime.js';
	import CardPage from './cards/[id]/+page.svelte';
	import DeckPage from './decks/[id]/+page.svelte';
	import type { PageData as CardData } from './cards/[id]/$types';
	import type { PageData as DeckData } from './decks/[id]/$types';
	import type { LayoutProps } from './$types';

	let { children, data }: LayoutProps = $props();

	const STATES = {
		watching: m.desktop_state_watching,
		unlinked: m.desktop_state_unlinked,
		linking: m.desktop_state_linking,
		folder: m.desktop_state_folder,
		offline: m.desktop_state_offline,
		error: m.desktop_state_error
	};

	const tauri = isTauri();
	const settings = href('/settings');
	let online = $state(true);
	let open = $state(storedOpen());
	let feedback = $state<ReturnType<typeof FeedbackDialog>>();
	const retry = $derived(!data.me && data.meFailed && !!uploader.status?.linked);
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

	function reload() {
		online = navigator.onLine;
		if (retry) invalidateAll();
	}

	onNavigate(viewTransition);

	onMount(() => {
		online = navigator.onLine;
		invoke('set_lang', { lang: getLocale() }).catch(() => undefined);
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
		try {
			localStorage.setItem('sidebar', value ? 'open' : 'closed');
		} catch {
			return;
		}
	}

	function storedAdvanced() {
		try {
			return localStorage.getItem('advanced') === 'true';
		} catch {
			return false;
		}
	}

	function setAdvanced(on: boolean) {
		try {
			localStorage.setItem('advanced', String(on));
		} catch {
			return;
		}
	}

	function restart() {
		invoke('restart').catch(() => goto(settings));
	}

	async function login() {
		await invoke('pair').catch(() => undefined);
		await goto(settings);
	}

	function move(to: Move) {
		if (to === 'back') history.back();
		else if (to === 'forward') history.forward();
		else location.reload();
	}

	function onkeydown(e: KeyboardEvent) {
		if (e.defaultPrevented) return;
		const to = keyMove(e);
		if (!to) return;
		e.preventDefault();
		move(to);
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

{#snippet updateItem(props: Record<string, unknown>)}
	<a {...props} href={settings}>{m.desktop_state_update()}</a>
{/snippet}

{#snippet actions()}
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
	{#if !data.me && retry}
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
	{:else if !data.me && uploader.status && !uploader.status.linked}
		<Sidebar.MenuItem>
			<Sidebar.MenuButton variant="outline" tooltipContent={m.desktop_login()} onclick={login}
				><HugeiconsIcon icon={Login03Icon} aria-hidden="true" /><span>{m.desktop_login()}</span
				></Sidebar.MenuButton
			>
		</Sidebar.MenuItem>
	{/if}
{/snippet}

<TooltipProvider>
	<div class="contents" style={masks()}>
		{#if tauri}
			<TitleBar />
		{/if}
		<AppShell
			me={data.me}
			drafts={data.drafts}
			cards={data.allCards}
			{writes}
			bind:open
			onOpenChange={setOpen}
			advanced={storedAdvanced()}
			onAdvancedChange={setAdvanced}
			logo={!tauri}
			{status}
			refresh={uploader.status?.last?.at}
			account={update ? updateItem : undefined}
			{actions}
			onfeedback={() => feedback?.open()}
			onlanguage={setLocale}
		>
			{#snippet pane(modal)}
				{@const params = { id: modal.href.split('/').at(-1) ?? '' }}
				{#if modal.kind === 'card'}
					<CardPage data={modal.data as CardData} {params} />
				{:else}
					<DeckPage data={modal.data as DeckData} {params} />
				{/if}
			{/snippet}
			{@render children()}
		</AppShell>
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
