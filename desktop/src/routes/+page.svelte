<script lang="ts">
	import { onMount } from 'svelte';
	import { invoke, isTauri } from '@tauri-apps/api/core';
	import { goto } from '$app/navigation';
	import { Button } from '@spam-live/ui/components/ui/button/index.js';
	import DashboardView from '@spam-live/ui/views/DashboardView.svelte';
	import { client, href, writes } from '#lib/host.js';
	import { m } from '#lib/paraglide/messages.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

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

	async function pair() {
		await invoke('pair').catch(() => undefined);
		await goto(href('/settings'));
	}
</script>

<DashboardView {data} {writes} {online}>
	{#snippet login()}
		<Button onclick={pair}>{m.desktop_login()}</Button>
	{/snippet}
</DashboardView>
