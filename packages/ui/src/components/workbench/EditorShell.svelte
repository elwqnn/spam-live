<script lang="ts">
	import type { ComponentProps, Snippet } from 'svelte';
	import { setContext, untrack } from 'svelte';
	import { innerHeight, innerWidth } from 'svelte/reactivity/window';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import {
		Cancel01Icon,
		LayoutTwoColumnIcon,
		PanelBottomIcon,
		Search01Icon
	} from '@hugeicons/core-free-icons';
	import type { Card } from '#ui';
	import { href } from '$host';
	import Material from '#ui/components/Material.svelte';
	import { useSidebar } from '#ui/components/ui/sidebar/index.js';
	import { bench, pick, suggest } from '#ui/bench.svelte.js';
	import type { Modal } from '#ui/modal.js';
	import { closeRecent, workspace } from '#ui/workspace.svelte.js';
	import { tabKey, tabOf, tabPath, type Tab } from '#ui/workspace.js';
	import { m } from '$paraglide/messages.js';
	import BenchTab from './BenchTab.svelte';
	import Resizer from './Resizer.svelte';
	import StatusBar from './StatusBar.svelte';

	let {
		cards,
		pane,
		onsearch,
		mac,
		...bar
	}: {
		cards: Card[];
		pane: Snippet<[Modal]>;
		onsearch: () => void;
	} & Omit<ComponentProps<typeof StatusBar>, 'children'> = $props();

	setContext('pane', true);

	const sidebar = useSidebar();
	const catalog = $derived(new Map(cards.map((c) => [c.id, c])));
	const nameOf = (tab: Tab) => (tab.kind === 'card' && catalog.get(tab.id)?.name) || tab.name;
	const others = $derived(
		workspace.tabs.filter((tab) => !bench.paths.includes(href(tabPath(tab))))
	);
	const shown = $derived(bench.picked && tabOf(bench.picked.kind, bench.picked.data));
	const seconds = $derived(
		shown && !others.some((tab) => tabKey(tab) === tabKey(shown)) ? [shown, ...others] : others
	);
	const at = $derived(bench.picked?.href);
	const part = (size: number | undefined, max: number) =>
		Math.min(max, Math.round((size ?? 2 * max) * 0.6));

	let body = $state<HTMLElement>();

	$effect(() => {
		const next = bench.open && !bench.tool && !bench.picked && others[0];
		if (next) untrack(() => suggest(href(tabPath(next)), next));
	});

	$effect(() => {
		if (!at) return;
		const id = new URL(at).hash.slice(1);
		const target = id && body?.querySelector(`#${CSS.escape(id)}`);
		if (target) target.scrollIntoView();
		else body?.scrollTo(0, 0);
	});

	function shut(tab: Tab) {
		const at = seconds.findIndex((t) => tabKey(t) === tabKey(tab));
		const next = seconds[at + 1] ?? seconds[at - 1];
		closeRecent(tab);
		if (!shown || tabKey(shown) !== tabKey(tab)) return;
		bench.picked = null;
		if (next) suggest(href(tabPath(next)), next);
	}
</script>

<Resizer
	bind:value={bench.left}
	min={160}
	max={320}
	axis="x"
	sign={1}
	class={[
		'top-(--head) bottom-(--foot) left-[calc(var(--sidebar-width)-3px)] max-md:hidden',
		sidebar.state === 'collapsed' && 'hidden'
	].join(' ')}
/>
{#if bench.open}
	<Resizer
		bind:value={bench.split}
		min={360}
		max={part(innerWidth.current, 900)}
		axis="x"
		sign={-1}
		class="top-(--head) right-[calc(var(--pane)-3px)] bottom-[calc(var(--foot)+var(--tray))]"
	/>
	<section
		aria-label={m.bench_second_pane()}
		data-bench-pane
		class="fixed top-(--head) right-0 bottom-[calc(var(--foot)+var(--tray))] z-20 flex w-(--pane) flex-col bg-background"
	>
		<div
			class="crosses flex h-9 flex-none border-b bg-card [&::after]:hidden [&::before]:top-auto [&::before]:-bottom-[5px]"
		>
			{#if bench.tool}
				<h2 class="flex min-w-0 flex-1 items-center truncate px-3 font-medium">
					{bench.tool.title}
				</h2>
			{:else}
				<ul
					class="-mb-px flex min-w-0 flex-1 [scrollbar-width:none] overflow-x-auto overflow-y-hidden"
				>
					{#each seconds as tab (tabKey(tab))}
						<BenchTab
							on={!!shown && tabKey(shown) === tabKey(tab)}
							label={nameOf(tab)}
							{tab}
							path={href(tabPath(tab))}
							{catalog}
							onopen={(e) => {
								if (e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
								e.preventDefault();
								pick(href(tabPath(tab)), tab);
							}}
							onclose={() => shut(tab)}
						/>
					{/each}
				</ul>
			{/if}
			{#if bench.picked && !bench.tool}
				<a
					class="action"
					href={bench.picked.href}
					data-go
					aria-label={m.bench_first_pane()}
					title={m.bench_first_pane()}
					><HugeiconsIcon icon={LayoutTwoColumnIcon} aria-hidden="true" class="size-3.5" /></a
				>
			{/if}
			{#if !bench.tool}
				<button
					type="button"
					class="action"
					aria-label={m.bench_close()}
					title={m.bench_close()}
					onclick={() => (bench.side = false)}
					><HugeiconsIcon icon={Cancel01Icon} aria-hidden="true" class="size-3.5" /></button
				>
			{/if}
		</div>
		<div
			bind:this={body}
			class="@container/main flex min-h-0 flex-1 flex-col overflow-y-auto [--gutter:1rem]"
		>
			{#if bench.tool}
				{@render bench.tool.body()}
			{:else if bench.picked}
				{@const modal = bench.picked}
				{#key new URL(modal.href).pathname}{@render pane(modal)}{/key}
				<div class="min-h-8 flex-1 border-t hatch" aria-hidden="true"></div>
			{:else}
				<div class="relative isolate grid flex-1 place-items-center overflow-hidden">
					<Material fixed kind="blueprint" moire class="opacity-60 grayscale" />
					<p class="plate px-3 py-2 text-muted-foreground">{m.bench_inspector_empty()}</p>
				</div>
			{/if}
		</div>
	</section>
{/if}

{#if bench.tray && bench.up}
	<Resizer
		bind:value={bench.height}
		min={120}
		max={part(innerHeight.current, 480)}
		axis="y"
		sign={-1}
		class="right-0 bottom-[calc(var(--foot)+var(--tray)-3px)] left-(--from)"
	/>
	<section
		aria-label={m.overview_matches()}
		class="fixed right-0 bottom-(--foot) left-(--from) z-20 flex h-(--tray) flex-col border-t bg-background"
	>
		{@render bench.tray()}
	</section>
{/if}

<button
	type="button"
	class="fixed top-0 left-1/2 z-50 mt-1 flex h-7 w-96 max-w-[40vw] -translate-x-1/2 items-center gap-2 rounded-sm border bg-card px-2.5 text-muted-foreground transition-colors outline-none hover:border-foreground/25 focus-visible:ring-2 focus-visible:ring-ring"
	aria-haspopup="dialog"
	aria-keyshortcuts={mac ? 'Meta+K' : 'Control+K'}
	onclick={onsearch}
	><HugeiconsIcon icon={Search01Icon} aria-hidden="true" class="size-4 flex-none" /><span
		class="truncate">{m.palette_placeholder()}</span
	><kbd aria-hidden="true" class="ml-auto h-4.5 flex-none">{mac ? 'Cmd' : 'Ctrl'} K</kbd></button
>

<StatusBar {mac} {...bar}>
	<button
		type="button"
		class="cell hover:bg-muted hover:text-foreground aria-pressed:text-foreground"
		aria-pressed={bench.open}
		onclick={() => (bench.side = !bench.open)}
		><HugeiconsIcon icon={LayoutTwoColumnIcon} aria-hidden="true" class="size-3.5" /><span
			class="max-xl:sr-only">{m.bench_split()}</span
		></button
	>
	{#if bench.tray}
		<button
			type="button"
			class="cell hover:bg-muted hover:text-foreground aria-pressed:text-foreground"
			aria-pressed={bench.up}
			onclick={() => (bench.low = !bench.up)}
			><HugeiconsIcon icon={PanelBottomIcon} aria-hidden="true" class="size-3.5" /><span
				class="max-xl:sr-only">{m.overview_matches()}</span
			></button
		>
	{/if}
</StatusBar>

<style>
	.action {
		display: flex;
		flex: none;
		align-items: center;
		justify-content: center;
		width: 2rem;
		color: var(--muted-foreground);
		outline: none;
	}
	.action:hover {
		color: var(--foreground);
	}
	.action:focus-visible {
		box-shadow: inset 0 0 0 2px var(--ring);
	}
</style>
