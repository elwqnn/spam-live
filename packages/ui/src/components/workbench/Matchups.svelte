<script lang="ts">
	import { percent, percentRange, winRateColor, type Schemas } from '#ui';
	import { href } from '$host';
	import CardAvatar from '#ui/components/dashboard/CardAvatar.svelte';
	import { wilson } from '#ui/wilson.js';
	import { m } from '$paraglide/messages.js';
	import RangeBar from './RangeBar.svelte';

	let {
		title,
		rows,
		catalog,
		dense = false,
		head
	}: {
		title: string;
		rows: Schemas['CardMatchup'][];
		catalog: ReadonlyMap<string, Schemas['CardBase']>;
		dense?: boolean;
		head: string;
	} = $props();

	function facts(row: Schemas['CardMatchup']) {
		const range = wilson(row.wins, row.games);
		const games = m.games_count({ count: row.games });
		return range ? `${percentRange(range)}, ${games}` : games;
	}
</script>

{#snippet avatar(id: string, className: string)}
	<CardAvatar {id} card={catalog.get(id)} class="{className} shrink-0" />
{/snippet}

{#snippet name(id: string)}
	{@const card = catalog.get(id)}
	{#if card}
		<a class="block truncate hover:underline" href={href(`/cards/${id}`)} title={card.name ?? id}
			>{card.name ?? id}</a
		>
	{:else}
		<span class="block truncate text-muted-foreground"
			>{m.unknown_card()} <span class="font-mono text-xs">{id.slice(0, 8)}</span></span
		>
	{/if}
{/snippet}

<div class="min-w-0">
	<div class={head}>
		<h3 class="min-w-0 flex-1 truncate">{title}</h3>
		{#if dense}
			<span class="font-normal text-muted-foreground @max-md:hidden">{m.bench_range_games()}</span>
			<span class="w-18 @max-xs:hidden"></span>
			<span class="w-11 text-right font-normal text-muted-foreground">{m.bench_win()}</span>
		{/if}
	</div>
	{#if rows.length}
		<ul class="divide-y tabular-nums">
			{#each rows as row, i (row.card)}
				<li class={['flex items-center gap-3', dense ? 'h-7 px-3' : 'h-12 px-4']}>
					{#if dense}
						<span class="w-3.5 text-right text-muted-foreground" aria-hidden="true">{i + 1}</span>
						{@render avatar(row.card, 'size-4.5 border')}
						<span class="min-w-0 flex-1">{@render name(row.card)}</span>
						<span class="text-muted-foreground @max-md:hidden">{facts(row)}</span>
					{:else}
						{@render avatar(row.card, 'size-8 border-2')}
						<span class="min-w-0 flex-1">
							<span class="block text-sm/5">{@render name(row.card)}</span>
							<span class="block truncate text-xs/4 text-muted-foreground">{facts(row)}</span>
						</span>
					{/if}
					<RangeBar
						games={row.games}
						wins={row.wins}
						class={['shrink-0 @max-xs:hidden', dense ? 'w-18' : 'w-24'].join(' ')}
					/>
					<span
						class={['w-11 shrink-0 text-right', !dense && 'text-sm/5']}
						style:color={winRateColor(row.winRate)}
						><span class="sr-only">{m.win_rate()}</span> {percent(row.winRate)}</span
					>
				</li>
			{/each}
		</ul>
	{:else}
		<p class="px-4 py-6 text-sm text-muted-foreground hatch">
			<span class="bg-background pr-1">{m.card_matchups_none()}</span>
		</p>
	{/if}
</div>
