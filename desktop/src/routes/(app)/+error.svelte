<script lang="ts">
	import { page } from '$app/state';
	import { OFFLINE } from '@spam-live/ui';
	import TitleRow from '@spam-live/ui/components/TitleRow.svelte';
	import { Button } from '@spam-live/ui/components/ui/button/index.js';
	import { href } from '#lib/host.js';
	import { m } from '#lib/paraglide/messages.js';

	const offline = $derived(page.status === OFFLINE);
</script>

<svelte:head>
	<title>{offline ? m.desktop_state_offline() : page.status} · {m.site_name()}</title>
</svelte:head>

<TitleRow class="grid justify-items-center gap-3 px-(--gutter) py-16 text-center">
	{#if offline}
		<p class="eyebrow text-muted-foreground">{m.desktop_state_offline()}</p>
	{:else}
		<p class="text-5xl tabular-nums">{page.status}</p>
	{/if}
	<h1 class="font-heading text-3xl font-normal tracking-tight">
		{offline
			? m.dashboard_offline()
			: page.status === 404
				? m.error_not_found()
				: m.error_generic()}
	</h1>
	{#if page.status !== 404}
		<Button variant="outline" size="sm" onclick={() => location.reload()}
			>{m.desktop_retry()}</Button
		>
	{/if}
	<a class="eyebrow text-muted-foreground transition-colors hover:text-foreground" href={href('/')}
		>{m.back_home()}</a
	>
</TitleRow>
