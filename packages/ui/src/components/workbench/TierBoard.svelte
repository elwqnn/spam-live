<script lang="ts">
	import { percent, winRateColor, type CardMap, type Schemas } from '#ui';
	import { art, href } from '$host';
	import { cardPreview } from '#ui/components/CardPreview.svelte';
	import TierBadge from '#ui/components/TierBadge.svelte';
	import { TIERS, tierCards } from '#ui/tier.js';
	import { cn } from '#ui/utils.js';
	import { m } from '$paraglide/messages.js';
	import { getLocale } from '$paraglide/runtime.js';

	let {
		data,
		catalog,
		size
	}: { data: Schemas['CardStats'][]; catalog: CardMap; size: 'sm' | 'md' | 'lg' } = $props();

	const SIZES = {
		sm: {
			badge: 'w-9 sm:w-9 pt-5 text-lg',
			list: 'gap-x-3 gap-y-2 px-3 py-2.5',
			item: 'w-8',
			img: 'size-8 border'
		},
		md: {
			badge: 'w-13 sm:w-13 pt-7 text-xl',
			list: 'gap-x-2 gap-y-2 px-4 py-3',
			item: 'w-10',
			img: 'size-10 border-2'
		},
		lg: {
			badge: 'w-13 sm:w-13 pt-8 text-xl',
			list: 'gap-x-3 gap-y-2 px-6 py-4',
			item: 'w-11',
			img: 'size-11 border-2'
		}
	};
	const look = $derived(SIZES[size]);
	const short = new Intl.NumberFormat(getLocale(), { maximumFractionDigits: 1 });
	const rate = (value?: number | null) =>
		size === 'sm' && value != null ? short.format(value * 100) : percent(value);
</script>

{#if data.length}
	<ol class="divide-y">
		{#each TIERS as tier (tier)}
			{@const cards = tierCards(data, tier)}
			<li class={['flex', size === 'sm' ? 'min-h-17' : 'min-h-21']}>
				<TierBadge
					{tier}
					stretch
					class={cn('place-items-start justify-items-center', look.badge)}
				/>
				<ul class={['flex min-w-0 flex-1 flex-wrap content-start', look.list]}>
					{#each cards as s (s.card)}
						{@const card = catalog.get(s.card)}
						<li class={['grid justify-items-center gap-1', look.item]}>
							{#if card}
								<a
									class="block rounded-xs focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
									href={href(`/cards/${s.card}`)}
									{@attach cardPreview(card)}
									><img
										src={art(`avatar/${s.card}.webp`)}
										alt={card.name ?? s.card}
										loading="lazy"
										decoding="async"
										class={[
											`el-${card.element} rounded-xs border-(--el) bg-(--el) transition-colors hover:border-foreground`,
											look.img
										]}
									/></a
								>
							{:else}
								<span class={['rounded-xs border-dashed hatch', look.img]} title={s.card}
									><span class="sr-only">{m.unknown_card()}</span></span
								>
							{/if}
							<span
								class={[
									'tabular-nums',
									size === 'sm' ? 'text-[11px]/3.5' : 'text-xs/4 whitespace-nowrap'
								]}
								style:color={winRateColor(s.winRate)}
								><span class="sr-only">{m.win_rate()}</span> {rate(s.winRate)}</span
							>
						</li>
					{/each}
				</ul>
			</li>
		{/each}
	</ol>
{:else}
	<p class="px-4 py-8 text-sm text-muted-foreground hatch">{m.no_stats()}</p>
{/if}
