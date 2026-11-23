<script lang="ts">
	import { onMount } from 'svelte';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { ArrowDown02Icon, ArrowUp02Icon } from '@hugeicons/core-free-icons';
	import { goto } from '$app/navigation';
	import { href } from '$host';
	import CommandPalette from '#ui/components/CommandPalette.svelte';
	import Dialog from '#ui/components/Dialog.svelte';
	import Switch from '#ui/components/Switch.svelte';
	import { Button } from '#ui/components/ui/button/index.js';
	import { useSidebar } from '#ui/components/ui/sidebar/index.js';
	import { isMac, shortcut, sidebarKey } from '#ui/shortcut.js';
	import { m } from '$paraglide/messages.js';
	import type { Locale } from '$paraglide/runtime.js';

	let {
		mac = $bindable(false),
		single = $bindable(true),
		download = false,
		onfeedback,
		onlanguage
	}: {
		mac?: boolean;
		single?: boolean;
		download?: boolean;
		onfeedback: () => void;
		onlanguage: (locale: Locale) => void;
	} = $props();

	const bar: ReturnType<typeof useSidebar> | undefined = useSidebar();
	const mod = $derived(mac ? 'Cmd' : 'Ctrl');
	let open = $state(false);
	let palette = $state<ReturnType<typeof CommandPalette>>();

	export const search = () => palette?.open();

	onMount(() => {
		mac = isMac();
		single = !document.documentElement.classList.contains('keys-off');
	});

	function onkeydown(e: KeyboardEvent) {
		if (e.defaultPrevented || document.querySelector('[data-slot="dialog-content"]')) return;
		if (bar && sidebarKey(e, mac)) {
			e.preventDefault();
			return bar.toggle();
		}
		const action = shortcut(e, mac, single);
		if (!action || (action === 'download' && !download)) return;
		e.preventDefault();
		const field =
			action === 'search' && document.querySelector<HTMLElement>('main input[type="search"]');
		if (field) field.focus();
		else if (action === 'palette' || action === 'search') search();
		else if (action === 'help') open = true;
		else if (action === 'feedback') onfeedback();
		else goto(href('/download'));
	}

	function setSingle(on: boolean) {
		single = on;
		document.documentElement.classList.toggle('keys-off', !on);
		try {
			localStorage.setItem('shortcuts', on ? 'on' : 'off');
		} catch {
			return;
		}
	}
</script>

<svelte:window {onkeydown} />

<CommandPalette bind:this={palette} {mac} {download} {onfeedback} {onlanguage} />
<Dialog id="shortcuts" title={m.shortcuts_title()} bind:open>
	<dl class="grid grid-cols-[auto_minmax(0,1fr)] items-center gap-x-6 gap-y-2.5 text-sm">
		<dt class="flex items-center gap-1"><kbd>{mod}</kbd><kbd>K</kbd></dt>
		<dd>{m.shortcut_palette()}</dd>
		<dt><kbd>/</kbd></dt>
		<dd>{m.shortcut_search()}</dd>
		{#if download}
			<dt><kbd>D</kbd></dt>
			<dd>{m.download_app()}</dd>
		{/if}
		<dt><kbd>F</kbd></dt>
		<dd>{m.feedback_title()}</dd>
		<dt><kbd>?</kbd></dt>
		<dd>{m.shortcut_help()}</dd>
		{#if bar}
			<dt class="flex items-center gap-1"><kbd>{mod}</kbd><kbd>B</kbd></dt>
			<dd>{m.sidebar_toggle()}</dd>
			<dt class="flex items-center gap-1">
				<kbd>{mac ? 'Option' : 'Alt'}</kbd><kbd
					><HugeiconsIcon icon={ArrowUp02Icon} class="size-3" aria-hidden="true" /></kbd
				><kbd><HugeiconsIcon icon={ArrowDown02Icon} class="size-3" aria-hidden="true" /></kbd>
			</dt>
			<dd>{m.shortcut_pin_move()}</dd>
		{/if}
	</dl>
	<div class="mt-5 flex items-center gap-3 border-t pt-4">
		<span id="shortcuts-single" class="flex-1 text-sm">{m.shortcut_single()}</span>
		<Switch checked={single} aria-labelledby="shortcuts-single" onCheckedChange={setSingle} />
	</div>
	<div class="mt-5 flex justify-end">
		<Button variant="ghost" size="sm" onclick={() => (open = false)}>{m.close()}</Button>
	</div>
</Dialog>
