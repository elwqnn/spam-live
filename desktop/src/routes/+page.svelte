<script lang="ts">
	import { onMount } from 'svelte';
	import { invoke, isTauri } from '@tauri-apps/api/core';
	import { goto } from '$app/navigation';
	import MatchHistory from '@spam-live/ui/components/dashboard/MatchHistory.svelte';
	import Patch from '@spam-live/ui/components/dashboard/Patch.svelte';
	import Players from '@spam-live/ui/components/dashboard/Players.svelte';
	import TierPanel from '@spam-live/ui/components/dashboard/TierPanel.svelte';
	import TopDecks from '@spam-live/ui/components/dashboard/TopDecks.svelte';
	import { Button } from '@spam-live/ui/components/ui/button/index.js';
	import { client, href, writes } from '#lib/host.js';
	import { m } from '#lib/paraglide/messages.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const catalog = $derived(new Map(data.cards.map((c) => [c.id, c])));
	const tile = 'relative overflow-hidden rounded-sm border bg-card';
	let online = $state<number>();

	onMount(() => {
		if (!isTauri()) return;
		const id = sessionStorage.getItem('presence') ?? crypto.randomUUID();
		sessionStorage.setItem('presence', id);
		const ping = () =>
			client()
				.POST('/api/presence', { body: { id } })
				.then(
					(res) => {
						if (res.data) online = res.data.online;
					},
					() => undefined
				);
		ping();
		const timer = setInterval(ping, 30_000);
		return () => clearInterval(timer);
	});

	async function login() {
		await invoke('pair').catch(() => undefined);
		await goto(href('/settings'));
	}
</script>

<svelte:head>
	<title>{m.dashboard_title()} · {m.site_name()}</title>
</svelte:head>

<div
	class="home grid flex-1 gap-3 p-5 [--gutter:1.25rem] lg:grid-cols-2 xl:h-[max(40rem,calc(100dvh-var(--head)))] xl:flex-none xl:grid-cols-3 xl:grid-rows-[auto_auto_auto_minmax(0,1fr)]"
>
	<h1 class="px-1 pb-1 font-heading text-3xl font-normal tracking-tight lg:col-span-full">
		{data.me ? m.dashboard_welcome({ name: data.me.displayName }) : m.dashboard_welcome_guest()}
	</h1>
	<Players steam={data.steam} {online} class={tile} />
	<Patch version={data.version} patch={data.patch} class={tile} />
	{#if data.me}
		<TopDecks top={data.top} {catalog} {writes} class="{tile} lg:col-span-2 xl:col-start-1" />
		<MatchHistory
			matches={data.matches}
			{catalog}
			next={data.next}
			first={data.first}
			class="{tile} lg:col-span-2 xl:col-start-1"
		/>
	{:else}
		<section
			class="{tile} grid content-between justify-items-start gap-4 p-(--gutter) lg:col-span-2 xl:col-span-1"
		>
			<p class="max-w-md text-muted-foreground">{m.dashboard_login_text()}</p>
			<Button onclick={login}>{m.desktop_login()}</Button>
		</section>
	{/if}
	<TierPanel
		data={data.stats}
		{catalog}
		class="{tile} max-h-[36rem] lg:col-span-2 xl:max-h-none {data.me
			? 'xl:col-span-1 xl:col-start-3 xl:row-span-3 xl:row-start-2'
			: 'xl:col-span-3 xl:row-span-2'}"
	/>
</div>

<style>
	.home > :global(*) {
		animation: enter 220ms cubic-bezier(0.2, 0, 0, 1) backwards;
	}

	.home > :global(:nth-child(2)) {
		animation-delay: 40ms;
	}

	.home > :global(:nth-child(3)) {
		animation-delay: 80ms;
	}

	.home > :global(:nth-child(4)) {
		animation-delay: 120ms;
	}

	.home > :global(:nth-child(5)) {
		animation-delay: 160ms;
	}

	.home > :global(:nth-child(6)) {
		animation-delay: 200ms;
	}

	.home :global(.section-head) {
		padding-top: 1.25rem;
	}

	.home :global(.transition-colors) {
		transition-duration: 150ms;
		transition-timing-function: cubic-bezier(0.2, 0, 0, 1);
	}

	@keyframes enter {
		from {
			opacity: 0;
			translate: 0 6px;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.home > :global(*) {
			animation: none;
		}
	}
</style>
