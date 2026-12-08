<script lang="ts">
	import { onMount, tick, untrack } from 'svelte';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { LayoutTwoColumnIcon } from '@hugeicons/core-free-icons';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import type { Card } from '#ui';
	import { home, href } from '$host';
	import { bench } from '#ui/bench.svelte.js';
	import { modalKind } from '#ui/modal.js';
	import { closeRecent, restore, workspace } from '#ui/workspace.svelte.js';
	import { tabOf, tabPath, type Tab } from '#ui/workspace.js';
	import { m } from '$paraglide/messages.js';
	import BenchTab from './BenchTab.svelte';

	let { cards }: { cards: Card[] } = $props();

	type Open = { path: string; label: string; tab: Tab | null };

	const PAGES: [path: string, label: () => string][] = [
		[home, m.dashboard_title],
		['/stats', m.nav_stats],
		['/decks', m.nav_decks],
		['/decks/new', m.new_deck],
		['/cards', m.nav_cards],
		['/glossary', m.nav_glossary],
		['/admin', m.admin_title],
		['/settings', m.desktop_settings]
	];

	let first = $state<string>();
	let visited = $state.raw<{ path: string; tab: Tab | null }[]>([]);
	let closed = $state.raw<string[]>([]);

	const catalog = $derived(new Map(cards.map((c) => [c.id, c])));
	const here = $derived(page.url.pathname);
	const current = $derived(tabOf(modalKind(here), page.data));
	const paths = $derived.by(() => {
		const start = [href(home), ...(first ? [first] : []), href('/stats')];
		const list = [...start, ...visited.map((v) => v.path), here];
		return [...new Set(list)].filter((path) => path === here || !closed.includes(path));
	});
	const tabs = $derived.by(() => {
		const recent = new Map<string, Tab>(workspace.tabs.map((tab) => [href(tabPath(tab)), tab]));
		const seen = new Map(visited.map((v) => [v.path, v.tab]));
		return paths.flatMap((path): Open[] => {
			const tab = (path === here ? current : seen.get(path)) ?? recent.get(path) ?? null;
			const name = tab?.kind === 'card' ? catalog.get(tab.id)?.name : null;
			if (tab) return [{ path, label: name ?? tab.name, tab }];
			const label = PAGES.find(([to]) => href(to) === path)?.[1]();
			if (label) return [{ path, label, tab }];
			if (path !== here) return [];
			const edit = /\/decks\/\d+\/edit$/.test(here);
			return [{ path, label: edit ? m.edit_deck() : (here.split('/').at(-1) ?? ''), tab }];
		});
	});

	onMount(() => {
		restore();
		const deck = workspace.tabs.find((tab) => tab.kind === 'deck');
		if (deck) first = href(tabPath(deck));
	});

	$effect(() => {
		const entry = { path: here, tab: current };
		untrack(() => {
			visited = visited.some((v) => v.path === entry.path)
				? visited.map((v) => (v.path === entry.path ? entry : v))
				: [...visited, entry];
			closed = closed.filter((path) => path !== entry.path);
		});
	});

	$effect(() => {
		bench.paths = paths;
	});

	async function close({ path, tab }: Open, at: number) {
		if (path === here) {
			const next = tabs[at + 1] ?? tabs[at - 1];
			if (!next) return;
			await goto(next.path);
			await tick();
		}
		closed = [...closed, path];
		if (tab) closeRecent(tab);
	}
</script>

<nav aria-label={m.bench_tabs()} class="sticky top-(--head) z-20 flex h-9 border-b bg-card">
	<ul class="-mb-px flex min-w-0 flex-1 [scrollbar-width:none] overflow-x-auto overflow-y-hidden">
		{#each tabs as open, i (open.path)}
			<BenchTab
				on={open.path === here}
				label={open.label}
				tab={open.tab}
				path={open.path}
				{catalog}
				onclose={() => close(open, i)}
			/>
		{/each}
	</ul>
	<button
		type="button"
		class="flex w-8 flex-none items-center justify-center text-muted-foreground outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
		aria-label={m.bench_split()}
		aria-pressed={bench.open}
		title={m.bench_split()}
		onclick={() => (bench.side = !bench.open)}
		><HugeiconsIcon icon={LayoutTwoColumnIcon} aria-hidden="true" class="size-3.5" /></button
	>
</nav>
