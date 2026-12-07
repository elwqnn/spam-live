<script lang="ts">
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { Cancel01Icon, Layers01Icon } from '@hugeicons/core-free-icons';
	import type { CardMap } from '#ui';
	import CardAvatar from '#ui/components/dashboard/CardAvatar.svelte';
	import Material from '#ui/components/Material.svelte';
	import type { Tab } from '#ui/workspace.js';
	import { m } from '$paraglide/messages.js';

	let {
		on,
		label,
		tab,
		path,
		catalog,
		onopen,
		onclose
	}: {
		on: boolean;
		label: string;
		tab: Tab | null;
		path: string;
		catalog: CardMap;
		onopen?: (e: MouseEvent) => void;
		onclose: () => void;
	} = $props();

	const id = $derived(tab?.kind === 'card' ? tab.id : tab?.card);
</script>

<li
	class={[
		'relative isolate flex h-9 max-w-60 min-w-0 flex-none items-center overflow-hidden border-r',
		on
			? 'bg-background before:absolute before:inset-x-0 before:top-0 before:h-0.5 before:bg-primary'
			: 'border-b text-muted-foreground'
	]}
>
	{#if on}
		<Material
			fixed
			kind="contour"
			palette={['fire']}
			levels={60}
			cell={0}
			seed={5}
			class="opacity-40"
		/>
	{/if}
	<a
		class="flex min-w-0 items-center gap-2 self-stretch pl-3 outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
		href={path}
		aria-current={on ? 'page' : undefined}
		title={label}
		data-go
		onclick={onopen}
		>{#if id}<span class="flex flex-none" aria-hidden="true"
				><CardAvatar {id} card={catalog.get(id)} class="pointer-events-none size-4 border" /></span
			>{:else if tab}<HugeiconsIcon
				icon={Layers01Icon}
				aria-hidden="true"
				class="size-4 flex-none"
			/>{/if}<span class="truncate">{label}</span></a
	>
	<button
		type="button"
		class="flex flex-none self-stretch px-2 outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
		aria-label={m.sidebar_close({ name: label })}
		onclick={onclose}
		><HugeiconsIcon icon={Cancel01Icon} aria-hidden="true" class="size-3 self-center" /></button
	>
</li>
