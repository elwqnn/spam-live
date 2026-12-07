<script lang="ts">
	import { onMount } from 'svelte';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { Download04Icon, Login03Icon } from '@hugeicons/core-free-icons';
	import { page } from '$app/state';
	import { changeLanguage, client, href, loginHref, root, writes, type Card } from '#lib';
	import AppShell from '@spam-live/ui/components/AppShell.svelte';
	import * as Sidebar from '@spam-live/ui/components/ui/sidebar/index.js';
	import { m } from '#lib/paraglide/messages.js';
	import { getLocale } from '#lib/paraglide/runtime.js';
	import CardPage from './cards/[id]/+page.svelte';
	import DeckPage from './decks/[id]/+page.svelte';
	import type { PageData as CardData } from './cards/[id]/$types';
	import type { PageData as DeckData } from './decks/[id]/$types';
	import type { LayoutProps } from './$types';

	let { children, data }: LayoutProps = $props();

	const shared = root();
	let cards = $state<Card[]>([]);

	onMount(() => {
		client()
			.GET('/api/cards', { params: { query: { lang: getLocale() } } })
			.then(
				(r) => (cards = r.data ?? []),
				() => undefined
			);
	});

	function persist(open: boolean) {
		document.cookie = `sidebar=${open ? 'open' : 'closed'}; path=/; max-age=31536000; SameSite=Lax`;
	}

	function keep(on: boolean) {
		document.cookie = `advanced=${on}; path=/; max-age=31536000; SameSite=Lax`;
	}
</script>

{#snippet actions()}
	{#if !shared.status}
		<Sidebar.MenuItem>
			<Sidebar.MenuButton variant="outline" tooltipContent={m.download_app()}>
				{#snippet child({ props })}
					<a {...props} href={href('/download')} title={m.download_app()}
						><HugeiconsIcon icon={Download04Icon} aria-hidden="true" /><span
							>{m.download_app()}</span
						></a
					>
				{/snippet}
			</Sidebar.MenuButton>
		</Sidebar.MenuItem>
	{/if}
	{#if !data.me}
		<Sidebar.MenuItem>
			<Sidebar.MenuButton variant="outline" tooltipContent={m.login_steam()}>
				{#snippet child({ props })}
					<a {...props} href={loginHref(page.url)} rel="external" title={m.login_steam()}
						><HugeiconsIcon icon={Login03Icon} aria-hidden="true" /><span>{m.login_steam()}</span
						></a
					>
				{/snippet}
			</Sidebar.MenuButton>
		</Sidebar.MenuItem>
	{/if}
{/snippet}

<AppShell
	me={data.me}
	drafts={data.drafts}
	{cards}
	{writes}
	open={data.sidebar}
	onOpenChange={persist}
	advanced={data.advanced}
	onAdvancedChange={keep}
	download
	status={shared.status}
	online={shared.presence?.online}
	{actions}
	onfeedback={shared.feedback}
	onlanguage={changeLanguage}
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
