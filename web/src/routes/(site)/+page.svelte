<script lang="ts">
	import type { Snippet } from 'svelte';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { Download04Icon } from '@hugeicons/core-free-icons';
	import { STEAM_STORE, home, href, root, signed, type Schemas } from '#lib';
	import Arrow from '@spam-live/ui/components/Arrow.svelte';
	import CardAvatar from '@spam-live/ui/components/dashboard/CardAvatar.svelte';
	import DesktopCta from '#lib/components/DesktopCta.svelte';
	import RarityMark from '@spam-live/ui/components/RarityMark.svelte';
	import ShaderBackground from '@spam-live/ui/components/ShaderBackground.svelte';
	import Time from '@spam-live/ui/components/Time.svelte';
	import ToxIcon from '@spam-live/ui/components/ToxIcon.svelte';
	import { Button } from '@spam-live/ui/components/ui/button/index.js';
	import { starsPerGame } from '@spam-live/ui/stars.js';
	import { m } from '#lib/paraglide/messages.js';
	import { getLocale } from '#lib/paraglide/runtime.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const shared = root();
	const catalog = $derived(new Map(data.cards.map((c) => [c.id, c])));
	const number = $derived(new Intl.NumberFormat(getLocale()));
	const order = (id: string) => catalog.get(id)?.order ?? Number.MAX_SAFE_INTEGER;
	const sorted = (cards: string[]) => [...cards].sort((a, b) => order(a) - order(b));
	const difference = (t: Schemas['ToxShopStats']) =>
		t.boughtWinRate == null || t.skippedWinRate == null ? null : t.boughtWinRate - t.skippedWinRate;
	const line = 'border-[#fbf8f0]/35 bg-[#171715]/35 hover:border-[#fbf8f0]/70';
	const textLink =
		'underline underline-offset-4 decoration-[#fbf8f0]/50 hover:decoration-[#fbf8f0]';
</script>

<svelte:head>
	<meta name="description" content={m.site_tagline()} />
</svelte:head>

{#snippet tile(id: string, title: string, to: string, label: string, empty: boolean, body: Snippet)}
	<section aria-labelledby={id} class="flex flex-col">
		<h2 {id} class="section-head font-heading text-2xl font-normal tracking-tight">{title}</h2>
		<div class="flex-1 pb-6">
			{#if empty}
				<p class="px-(--gutter) pt-2 text-sm text-muted-foreground">{m.home_no_data()}</p>
			{:else}
				{@render body()}
			{/if}
		</div>
		<a
			class="flex items-center gap-1.5 border-t px-(--gutter) py-3 text-sm transition-colors hover:bg-row"
			href={href(to)}>{label} <Arrow class="size-4" /></a
		>
	</section>
{/snippet}

{#snippet decks()}
	<ol class="divide-y">
		{#each data.decks as deck (deck.cards.join())}
			<li class="flex flex-wrap items-center gap-x-4 gap-y-2 px-(--gutter) py-3">
				<span class="flex gap-1">
					{#each sorted(deck.cards) as id (id)}
						<CardAvatar {id} card={catalog.get(id)} class="size-9" />
					{/each}
				</span>
				<span class="ml-auto grid justify-items-end text-sm tabular-nums">
					<span
						><span class="sr-only">{m.stars_per_game()}</span>
						{starsPerGame(deck.starsPerGame)}</span
					>
					<span class="text-xs text-muted-foreground"
						>{number.format(deck.games)} {m.games_unit({ count: deck.games })}</span
					>
				</span>
			</li>
		{/each}
	</ol>
{/snippet}

{#snippet tox()}
	<ol class="divide-y">
		{#each data.tox as t (t.tox)}
			{@const diff = difference(t)}
			<li class="flex items-center gap-3 px-(--gutter) py-3 text-sm">
				<ToxIcon id={t.tox} image={t.image} class="size-9" />
				<span class="grid min-w-0 flex-1">
					<span class="flex min-w-0 items-center gap-2">
						<span class="truncate">{t.name ?? t.tox.slice(0, 8)}</span>
						{#if t.rarity}<RarityMark rarity={t.rarity} />{/if}
					</span>
					<span class="text-xs text-muted-foreground tabular-nums"
						>{m.home_tox_games({
							bought: number.format(t.boughtGames),
							skipped: number.format(t.skippedGames)
						})}</span
					>
				</span>
				<span
					class={[
						'tabular-nums',
						diff != null && diff > 0 && 'text-up',
						diff != null && diff < 0 && 'text-down'
					]}
					><span class="sr-only">{m.tox_difference()}</span>
					{diff == null ? '—' : m.points({ value: signed(diff * 100) })}</span
				>
			</li>
		{/each}
	</ol>
{/snippet}

{#snippet patch()}
	{#if data.patch}
		<div class="grid gap-2 px-(--gutter) pt-2">
			{#if data.patch.version}
				<p class="font-heading text-4xl/none tabular-nums">{data.patch.version}</p>
			{/if}
			<p class="font-medium">{data.patch.title}</p>
			<Time iso={data.patch.publishedAt} class="text-sm text-muted-foreground tabular-nums" />
		</div>
	{/if}
{/snippet}

<section class="relative isolate text-[#fbf8f0]">
	<ShaderBackground />
	<div
		class="relative flex flex-col items-center gap-5 px-4 pt-16 pb-20 text-center sm:px-6 sm:pt-20 sm:pb-24"
	>
		<h1
			class="font-heading text-3xl/none font-normal tracking-[-0.025em] text-balance italic sm:text-4xl/none xl:text-5xl/none"
		>
			{m.home_title()}
		</h1>
		<p class="max-w-2xl text-lg text-balance">{m.home_subtitle()}</p>
		<div class="flex flex-wrap justify-center gap-3">
			<Button
				size="lg"
				href={href('/download')}
				class="border-[#f2ead3] bg-[#f2ead3] text-[#171715] hover:bg-[#fbf4df]"
				><HugeiconsIcon icon={Download04Icon} />{m.download_app()}</Button
			>
			<Button size="lg" variant="outline" href={href(home)} class={line}
				>{m.home_open_app()}<Arrow /></Button
			>
		</div>
		<p class="flex flex-wrap justify-center gap-x-5 gap-y-1 text-sm tabular-nums">
			{#if data.players}
				<span
					>{number.format(data.players.players)}
					{m.players_now({ count: data.players.players })}</span
				>
			{/if}
			{#if shared.presence}
				<span>{number.format(shared.presence.online)} {m.dashboard_players_site()}</span>
			{/if}
			{#if data.players}
				<a class={textLink} href={STEAM_STORE} target="_blank" rel="external noopener"
					>{m.steam_data()}</a
				>
			{/if}
		</p>
	</div>
</section>

<div>
	<div class="cells grid lg:grid-cols-3">
		{@render tile(
			'home-decks',
			m.home_decks_title(),
			'/decks?sort=stars',
			m.all_decks(),
			!data.decks.length,
			decks
		)}
		{@render tile(
			'home-tox',
			m.tox_title(),
			'/stats?tab=tox',
			m.home_tox_link(),
			!data.tox.length,
			tox
		)}
		{@render tile(
			'home-patch',
			m.home_patch_title(),
			'/patch-notes',
			m.patch_notes_title(),
			!data.patch,
			patch
		)}
	</div>
</div>

<DesktopCta version={data.release?.version} cards={data.cards.slice(0, 36).map((c) => c.id)} />
