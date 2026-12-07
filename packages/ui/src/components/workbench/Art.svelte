<script lang="ts">
	import { cn, type Schemas } from '#ui';
	import { art, href } from '$host';
	import { ELEMENTS } from '#ui/components/CardBadge.svelte';
	import { cardPreview } from '#ui/components/CardPreview.svelte';
	import { m } from '$paraglide/messages.js';

	let {
		id,
		card,
		size,
		class: className
	}: {
		id: string;
		card?: Schemas['CardBase'];
		size: string;
		class?: string;
	} = $props();

	const name = $derived(card ? (card.name ?? id) : `${m.unknown_card()} ${id.slice(0, 8)}`);
</script>

{#if card}
	<a
		href={href(`/cards/${id}`)}
		class={cn(
			`el-${card.element} relative block aspect-716/1024 rounded-xs border-2 border-(--el) bg-[color-mix(in_oklab,var(--el)_30%,#000)] outline-offset-2 transition-colors hover:border-foreground focus-visible:outline-2`,
			className
		)}
		{@attach cardPreview(card)}
	>
		<img
			src={art(`card/${id}.webp`)}
			srcset="{art(`thumb/${id}.webp`)} 179w, {art(`card/${id}.webp`)} 716w"
			sizes={size}
			alt=""
			decoding="async"
			class="absolute inset-0 size-full object-cover object-[50%_25%]"
		/>
		{#if Object.hasOwn(ELEMENTS, card.element)}
			<img
				src={art(`ui/element_${card.element}.webp`)}
				alt=""
				aria-hidden="true"
				decoding="async"
				class="absolute -top-3 -left-3 size-7.5 max-w-none"
			/>
		{/if}
		<span class="sr-only">{name}</span>
	</a>
{:else}
	<span
		class={cn(
			'grid aspect-716/1024 place-items-center rounded-xs border border-dashed font-mono text-[10px] text-muted-foreground hatch',
			className
		)}><span aria-hidden="true">{id.slice(0, 8)}</span><span class="sr-only">{name}</span></span
	>
{/if}
