<script lang="ts">
	import type { Snippet } from 'svelte';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { CloudIcon, CloudOffIcon } from '@hugeicons/core-free-icons';
	import type { Schemas } from '#ui';
	import * as Menu from '#ui/components/ui/dropdown-menu/index.js';
	import { href } from '$host';
	import { m } from '$paraglide/messages.js';

	let {
		me,
		logout,
		status,
		children
	}: {
		me: Schemas['Me'];
		logout: () => void;
		status?: { live: boolean; label: string; href: string };
		children?: Snippet<[Record<string, unknown>]>;
	} = $props();

	const initial = $derived(([...me.displayName.trim()][0] ?? '?').toUpperCase());
</script>

{#snippet signal(live: boolean, className: string)}
	<HugeiconsIcon
		icon={CloudIcon}
		altIcon={CloudOffIcon}
		showAlt={!live}
		strokeWidth={2}
		aria-hidden="true"
		class={`${className} ${live ? 'text-up' : 'text-destructive'}`}
	/>
{/snippet}

{#snippet link(to: string, label: string, live?: boolean)}
	<Menu.Item>
		{#snippet child({ props })}
			<a href={to} {...props}
				>{#if live !== undefined}{@render signal(live, 'size-4 flex-none')}{/if}{label}</a
			>
		{/snippet}
	</Menu.Item>
{/snippet}

<Menu.Root>
	<Menu.Trigger
		data-private
		class="relative flex-none cursor-pointer rounded-full transition-colors outline-none hover:ring-2 hover:ring-foreground/25 focus-visible:ring-2 focus-visible:ring-ring"
	>
		<span class="sr-only">{m.account_menu()}{status ? `, ${status.label}` : ''}</span>
		{#if me.avatarUrl}
			<img src={me.avatarUrl} alt="" class="size-8 rounded-full" />
		{:else}
			<span
				aria-hidden="true"
				class="flex size-8 items-center justify-center rounded-full bg-muted text-xs font-medium text-muted-foreground"
				>{initial}</span
			>
		{/if}
		{#if status}
			<span
				class="absolute -right-1 -bottom-1 flex size-4 items-center justify-center rounded-full bg-background"
				>{@render signal(status.live, 'size-3')}</span
			>
		{/if}
	</Menu.Trigger>
	<Menu.Content align="end" aria-label={m.account_menu()} class="w-56">
		<div class="px-2 py-1.5">
			<p class="eyebrow text-muted-foreground">{m.signed_in_as()}</p>
			<p class="truncate text-sm font-semibold" data-private>{me.displayName}</p>
		</div>
		{#if status || children}
			<div class="mt-1 border-t pt-1">
				{#if status}{@render link(status.href, status.label, status.live)}{/if}
				{#if children}
					<Menu.Item>
						{#snippet child({ props })}{@render children(props)}{/snippet}
					</Menu.Item>
				{/if}
			</div>
		{/if}
		<div class="mt-1 border-t pt-1">
			{@render link(href('/settings'), m.me_title())}
			{#if me.isAdmin}{@render link(href('/admin'), m.nav_admin())}{/if}
			<Menu.Item onSelect={logout}>{m.logout()}</Menu.Item>
		</div>
	</Menu.Content>
</Menu.Root>
