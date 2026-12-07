<script lang="ts">
	import { onMount, type Snippet } from 'svelte';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { CloudIcon, CloudOffIcon, PanelLeftIcon } from '@hugeicons/core-free-icons';
	import { page } from '$app/state';
	import { client, href, type PageData } from '$host';
	import Time from '#ui/components/Time.svelte';
	import { useSidebar } from '#ui/components/ui/sidebar/index.js';
	import { bench } from '#ui/bench.svelte.js';
	import { m } from '$paraglide/messages.js';
	import { getLocale } from '$paraglide/runtime.js';

	let {
		status,
		refresh,
		online,
		mac,
		children
	}: {
		status?: { live: boolean; label: string; href: string };
		refresh?: string | number;
		online?: number;
		mac: boolean;
		children: Snippet;
	} = $props();

	const sidebar = useSidebar();
	const number = new Intl.NumberFormat(getLocale());
	const version = $derived((page.data as PageData).names?.version);
	const here = $derived(online ?? bench.online);
	let players = $state<number>();

	onMount(() => {
		const read = () =>
			client()
				.GET('/api/steam/players')
				.then(
					(r) => (players = r.data?.current?.players),
					() => undefined
				);
		read();
		const timer = setInterval(read, 600_000);
		return () => clearInterval(timer);
	});
</script>

{#snippet item(text: string, className = '')}
	<span class={['cell min-w-0', className]} title={text}><span class="truncate">{text}</span></span>
{/snippet}

<footer
	aria-label={m.bench_status()}
	class="fixed inset-x-0 bottom-0 z-30 flex h-(--foot) border-t bg-card text-xs text-muted-foreground tabular-nums"
>
	<div class="flex min-w-0 flex-1 divide-x border-r-0">
		{#if status}
			<a
				class="cell min-w-0 text-foreground hover:bg-muted"
				href={status.href}
				title={status.label}
			>
				<HugeiconsIcon
					icon={CloudIcon}
					altIcon={CloudOffIcon}
					showAlt={!status.live}
					aria-hidden="true"
					class={['size-3.5 flex-none', status.live ? 'text-up' : 'text-destructive'].join(' ')}
				/><span class="truncate">{status.label}</span></a
			>
		{/if}
		{#if typeof refresh === 'string'}
			<span class="cell whitespace-nowrap max-xl:hidden"
				>{m.desktop_last_title()} <Time iso={refresh} relative /></span
			>
		{/if}
		{#if version}
			<a class="cell hover:bg-muted hover:text-foreground" href={href('/patch-notes')}
				><span class="truncate">SPAM {version}</span></a
			>
		{/if}
		{#if players != null}
			{@render item(`${number.format(players)} ${m.dashboard_players_steam()}`)}
		{/if}
		{#if here != null}
			{@render item(`${number.format(here)} ${m.dashboard_players_site()}`, 'max-xl:hidden')}
		{/if}
	</div>
	<div class="flex flex-none divide-x border-l">
		<button
			type="button"
			class="cell hover:bg-muted hover:text-foreground"
			aria-label={m.sidebar_toggle()}
			aria-pressed={sidebar.state === 'expanded'}
			aria-keyshortcuts={mac ? 'Meta+B' : 'Control+B'}
			title={m.sidebar_toggle()}
			onclick={sidebar.toggle}
			><HugeiconsIcon icon={PanelLeftIcon} aria-hidden="true" class="size-3.5" /><span
				aria-hidden="true"
				class="font-mono max-xl:hidden">{mac ? 'Cmd' : 'Ctrl'} B</span
			></button
		>
		{@render children()}
	</div>
</footer>

<style>
	footer :global(.cell) {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding-inline: 0.625rem;
		white-space: nowrap;
		outline: none;
	}
	footer :global(.cell:focus-visible) {
		box-shadow: inset 0 0 0 2px var(--ring);
	}
</style>
