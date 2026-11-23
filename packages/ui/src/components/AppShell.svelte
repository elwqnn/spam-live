<script lang="ts">
	import { onMount, type Snippet } from 'svelte';
	import type { Card, Schemas } from '#ui';
	import { ssr } from '$host';
	import AppSidebar from '#ui/components/AppSidebar.svelte';
	import Keys from '#ui/components/Keys.svelte';
	import * as Sidebar from '#ui/components/ui/sidebar/index.js';
	import { restore } from '#ui/workspace.svelte.js';
	import type { Writes } from '#ui/writes.js';
	import type { Locale } from '$paraglide/runtime.js';

	let {
		me,
		drafts,
		cards,
		writes,
		open = $bindable(true),
		onOpenChange,
		download = false,
		logo = true,
		status,
		refresh,
		account,
		actions,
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
		download?: boolean;
		logo?: boolean;
		status?: { live: boolean; label: string; href: string };
		refresh?: string | number;
		account?: Snippet<[Record<string, unknown>]>;
		actions?: Snippet;
		onfeedback: () => void;
		onlanguage: (locale: Locale) => void;
		children: Snippet;
	} = $props();

	let mac = $state(false);
	let single = $state(true);
	let keys = $state<ReturnType<typeof Keys>>();

	if (ssr) onMount(restore);
	else restore();
</script>

<Sidebar.Provider
	bind:open
	{onOpenChange}
	class="min-h-[calc(100dvh-var(--head))] overflow-x-clip [--reach:0px]"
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
		onsearch={() => keys?.search()}
		{onfeedback}
	/>
	<main class="rows flex min-w-0 flex-1 flex-col">
		<Sidebar.Trigger class="m-2 self-start md:hidden" />
		{@render children()}
	</main>
	<Keys bind:this={keys} bind:mac bind:single {download} {onfeedback} {onlanguage} />
</Sidebar.Provider>
