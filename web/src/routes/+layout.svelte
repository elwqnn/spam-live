<script lang="ts">
	import { onMount } from 'svelte';
	import { onNavigate } from '$app/navigation';
	import { page } from '$app/state';
	import { client, href, setRoot, writes, type Schemas } from '#lib';
	import CardPreview from '@spam-live/ui/components/CardPreview.svelte';
	import FeedbackDialog from '@spam-live/ui/components/feedback/FeedbackDialog.svelte';
	import { settle } from '@spam-live/ui/components/GameCard.svelte';
	import PageModal from '@spam-live/ui/components/PageModal.svelte';
	import { TooltipProvider } from '@spam-live/ui/components/ui/tooltip/index.js';
	import { m } from '#lib/paraglide/messages.js';
	import { masks } from '@spam-live/ui/art.js';
	import { viewTransition } from '@spam-live/ui/transition.js';
	import './layout.css';
	import CardPage from './(app)/cards/[id]/+page.svelte';
	import DeckPage from './(app)/decks/[id]/+page.svelte';
	import type { PageData as CardData } from './(app)/cards/[id]/$types';
	import type { PageData as DeckData } from './(app)/decks/[id]/$types';
	import type { LayoutProps } from './$types';

	let { children, data }: LayoutProps = $props();

	const appState = (list: Schemas['Device'][]) =>
		list.length ? list.some((d) => d.online) : undefined;

	let feedback = $state<ReturnType<typeof FeedbackDialog>>();
	let presence = $state<Schemas['Online']>();
	let live = $derived(appState(data.devices));
	let presenceId = '';
	let presenceTimer: ReturnType<typeof setInterval> | undefined;
	const status = $derived(
		live === undefined
			? undefined
			: {
					live,
					label: live ? m.account_app_online() : m.account_app_offline(),
					href: href('/settings')
				}
	);

	setRoot({
		feedback: () => feedback?.open(),
		get presence() {
			return presence;
		},
		get status() {
			return status;
		}
	});

	$effect(() => {
		if (!data.me) return;
		let active = true;
		const timer = setInterval(async () => {
			const list = await client()
				.GET('/api/me/devices')
				.then(
					(res) => res.data,
					() => undefined
				);
			if (active && list) live = appState(list);
		}, 60_000);
		return () => {
			active = false;
			clearInterval(timer);
		};
	});

	onNavigate(viewTransition);

	onMount(() => {
		settle();
		presenceId = storedId();
		onvisibilitychange();
		return () => clearInterval(presenceTimer);
	});

	function storedId() {
		const fresh = crypto.randomUUID();
		try {
			const id = sessionStorage.getItem('presence');
			if (id) return id;
			sessionStorage.setItem('presence', fresh);
		} catch {
			return fresh;
		}
		return fresh;
	}

	async function ping() {
		try {
			const { data } = await client().POST('/api/presence', {
				body: { id: presenceId }
			});
			if (data) presence = data;
		} catch {
			return;
		}
	}

	function onvisibilitychange() {
		clearInterval(presenceTimer);
		if (document.visibilityState !== 'visible') return;
		ping();
		presenceTimer = setInterval(ping, 30_000);
	}
</script>

<svelte:document {onvisibilitychange} />

<svelte:head>
	<title>{m.site_name()}</title>
</svelte:head>

<TooltipProvider>
	<div class="contents" style={masks()}>
		{@render children()}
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
