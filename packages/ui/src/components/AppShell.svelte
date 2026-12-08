<script lang="ts">
	import { onMount, untrack, type Snippet } from 'svelte';
	import { onNavigate } from '$app/navigation';
	import type { Card, Schemas } from '#ui';
	import { home, href, ssr } from '$host';
	import AppSidebar from '#ui/components/AppSidebar.svelte';
	import Keys from '#ui/components/Keys.svelte';
	import Logo from '#ui/components/Logo.svelte';
	import * as Sidebar from '#ui/components/ui/sidebar/index.js';
	import EditorShell from '#ui/components/workbench/EditorShell.svelte';
	import EditorTabs from '#ui/components/workbench/EditorTabs.svelte';
	import Inspector from '#ui/components/workbench/Inspector.svelte';
	import SheetShell from '#ui/components/workbench/SheetShell.svelte';
	import { page } from '$app/state';
	import { bench, docked, drop, layout, ready, refresh as renew, setup } from '#ui/bench.svelte.js';
	import type { Modal } from '#ui/modal.js';
	import { forget, restore } from '#ui/workspace.svelte.js';
	import type { Writes } from '#ui/writes.js';
	import type { Locale } from '$paraglide/runtime.js';

	let {
		me,
		drafts,
		cards,
		writes,
		open = $bindable(true),
		onOpenChange,
		advanced = false,
		onAdvancedChange,
		download = false,
		logo = true,
		status,
		online,
		refresh,
		account,
		actions,
		pane,
		onfeedback,
		onlanguage,
		children
	}: {
		me: Schemas['Me'] | null;
		drafts: Schemas['DeckItem'][];
		cards: Card[];
		writes: Writes;
		open?: boolean;
		onOpenChange: (open: boolean) => void;
		advanced?: boolean;
		onAdvancedChange: (on: boolean) => void;
		download?: boolean;
		logo?: boolean;
		status?: { live: boolean; label: string; href: string };
		online?: number;
		refresh?: string | number;
		account?: Snippet<[Record<string, unknown>]>;
		actions?: Snippet;
		pane: Snippet<[Modal]>;
		onfeedback: () => void;
		onlanguage: (locale: Locale) => void;
		children: Snippet;
	} = $props();

	const WRAPS = {
		sheet: 'relative flex min-w-0 flex-1 flex-col items-center overflow-x-clip lg:px-14',
		editor: 'min-w-0 flex-1 pb-[calc(var(--foot)+var(--tray))]'
	};
	const MAINS = {
		sheet:
			'@container/main w-full max-w-268 min-w-0 flex-1 bg-background [--gutter:1.5rem] [--reach:3.5rem] [--side:2.5rem] lg:border-x',
		editor: '@container/main min-w-0 [--gutter:1rem] [--reach:0px]'
	};

	let mac = $state(false);
	let single = $state(true);
	let keys = $state<ReturnType<typeof Keys>>();

	const look = $derived(layout());
	const bar = $derived({ status, online, refresh, mac, onsearch: () => keys?.search() });
	const matches = $derived((page.data as { matches?: unknown[] }).matches);
	const filled = $derived(!!bench.picked || !!matches?.length || (!!matches && !!bench.last));
	const inspect = $derived(
		look === 'sheet' && docked() && (!!bench.tool || (bench.side !== false && filled))
	);
	const near = $derived(bench.side || !!bench.tool);
	const style = $derived.by(() => {
		if (look === 'sheet') return '--foot: 0px';
		const from = open ? '--sidebar-width' : '--sidebar-width-icon';
		const tray = bench.up ? `min(${bench.height}px, 60vh)` : '0px';
		return `--dense: 12.5px; --sidebar-width: ${bench.left}px; --head: 2.25rem; --foot: 1.625rem; --tray: ${tray}; --pane: min(${bench.split}px, ${bench.tool ? 40 : 60}vw); --from: var(${from})`;
	});
	let who = untrack(() => me?.id);
	let known = who;

	untrack(() => setup(advanced, onAdvancedChange));

	function start() {
		restore();
		ready();
	}

	if (ssr) onMount(start);
	else start();

	$effect(() => {
		const id = me?.id;
		void page.data;
		untrack(() => {
			if (id !== who) drop();
			else renew();
			if (id !== undefined && known !== undefined && id !== known) forget();
			who = id;
			known = id ?? known;
		});
	});

	onNavigate(({ from, to }) => {
		if (layout() !== 'editor' && from?.url.pathname !== to?.url.pathname) drop();
	});
</script>

{#if look === 'editor' && logo}
	<header class="sticky top-0 z-40 flex h-9 border-b bg-background">
		<a
			href={href(home)}
			class="flex items-center gap-2 px-3 text-sm font-semibold tracking-wide outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
			><Logo class="size-4" /><Logo text class="h-3" /></a
		>
	</header>
{/if}
<Sidebar.Provider
	bind:open
	{onOpenChange}
	{style}
	data-bench={look}
	data-drag={bench.drag ? '' : undefined}
	class="min-h-[calc(100dvh-var(--head))] overflow-x-clip [--reach:0px] data-[bench=editor]:text-(length:--dense)"
>
	<AppSidebar
		{me}
		{drafts}
		{cards}
		{writes}
		{mac}
		{single}
		{logo}
		{status}
		{refresh}
		{account}
		{actions}
		{look}
		onsearch={() => keys?.search()}
		{onfeedback}
	/>
	<div
		class={[
			WRAPS[look],
			inspect && (near ? 'lg:mr-78' : 'xl:mr-78'),
			bench.open && look === 'editor' && 'mr-(--pane) border-r'
		]}
	>
		{#if look === 'sheet'}
			<SheetShell />
		{:else}
			<EditorTabs {cards} />
		{/if}
		<main class={['rows flex flex-col', MAINS[look]]}>
			{@render children()}
		</main>
	</div>
	{#if look === 'editor'}
		<EditorShell {cards} {pane} {...bar} />
	{:else if inspect}
		<Inspector {cards} class={near ? 'max-lg:hidden' : 'max-xl:hidden'} />
	{/if}
	<Keys bind:this={keys} bind:mac bind:single {download} {onfeedback} {onlanguage} />
</Sidebar.Provider>
