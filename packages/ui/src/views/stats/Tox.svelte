<script lang="ts">
	import { percent, signed, winRateColor, type Schemas } from '#ui';
	import RarityMark from '#ui/components/RarityMark.svelte';
	import ToxIcon from '#ui/components/ToxIcon.svelte';
	import WinRange from '#ui/components/WinRange.svelte';
	import { m } from '$paraglide/messages.js';
	import { getLocale } from '$paraglide/runtime.js';

	let { data }: { data: Schemas['ToxShop'] } = $props();

	const number = new Intl.NumberFormat(getLocale());
	const difference = (t: Schemas['ToxShopStats']) =>
		t.boughtWinRate == null || t.skippedWinRate == null ? null : t.boughtWinRate - t.skippedWinRate;
</script>

{#snippet rate(value: number | null | undefined, games: number, win = false)}
	<span class="grid justify-items-end">
		<span style:color={win ? winRateColor(value) : undefined}>{percent(value)}</span>
		<span class="text-xs text-muted-foreground"
			>{number.format(games)} {m.games_unit({ count: games })}</span
		>
		{#if win}<WinRange {games} rate={value} />{/if}
	</span>
{/snippet}

<section aria-labelledby="tox-title">
	<div class="grid gap-1 section-head">
		<h2 id="tox-title" class="font-heading text-2xl font-normal tracking-tight">
			{m.tox_title()}
		</h2>
		<p class="text-sm text-muted-foreground">{m.tox_text()}</p>
		<p class="text-sm text-muted-foreground tabular-nums">
			{m.tox_games({ count: number.format(data.games) })}
		</p>
	</div>
	{#if data.tox.length}
		<div class="overflow-x-auto">
			<table class="w-full text-sm tabular-nums">
				<caption class="sr-only">{m.tox_title()}</caption>
				<thead>
					<tr class="text-left eyebrow text-[10px] text-muted-foreground">
						<th scope="col" class="py-2 pl-(--gutter) font-medium">{m.tox()}</th>
						<th scope="col" class="px-2 py-2 text-right font-medium">{m.pick_rate()}</th>
						<th scope="col" class="px-2 py-2 text-right font-medium">{m.tox_bought()}</th>
						<th scope="col" class="px-2 py-2 text-right font-medium">{m.tox_skipped()}</th>
						<th scope="col" class="px-2 py-2 text-right font-medium">{m.tox_difference()}</th>
						<th scope="col" class="py-2 pr-(--gutter) pl-2 text-right font-medium"
							>{m.tox_ban_rate()}</th
						>
					</tr>
				</thead>
				<tbody>
					{#each data.tox as t (t.tox)}
						{@const diff = difference(t)}
						<tr class="border-t">
							<th scope="row" class="py-2 pl-(--gutter) text-left font-normal">
								<span class="flex min-w-40 items-center gap-2">
									<ToxIcon id={t.tox} image={t.image} class="size-8" />
									<span class="truncate">{t.name ?? t.tox.slice(0, 8)}</span>
									{#if t.rarity}<RarityMark rarity={t.rarity} />{/if}
								</span>
							</th>
							<td class="px-2 py-2 text-right">
								<span class="grid">
									<span>{percent(t.pickRate)}</span>
									<span class="text-xs text-muted-foreground"
										>{m.tox_bought_of({
											bought: number.format(t.bought),
											offered: number.format(t.offered)
										})}</span
									>
								</span>
							</td>
							<td class="px-2 py-2 text-right"
								>{@render rate(t.boughtWinRate, t.boughtGames, true)}</td
							>
							<td class="px-2 py-2 text-right"
								>{@render rate(t.skippedWinRate, t.skippedGames, true)}</td
							>
							<td
								class={[
									'px-2 py-2 text-right',
									diff != null && diff > 0 && 'text-up',
									diff != null && diff < 0 && 'text-down'
								]}>{diff == null ? '—' : m.points({ value: signed(diff * 100) })}</td
							>
							<td class="py-2 pr-(--gutter) pl-2 text-right">{@render rate(t.banRate, t.banned)}</td
							>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	{:else}
		<p class="px-(--gutter) pb-8 text-sm text-muted-foreground">{m.tox_none()}</p>
	{/if}
</section>
