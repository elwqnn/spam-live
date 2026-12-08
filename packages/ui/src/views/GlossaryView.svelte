<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { Link04Icon } from '@hugeicons/core-free-icons';
	import { entryName, fold, glossaryAnchor } from '#ui';
	import { art, href, queryHref, ssr } from '$host';
	import { near } from '#ui/near.js';
	import { cardPreview } from '#ui/components/CardPreview.svelte';
	import Description from '#ui/components/Description.svelte';
	import { Button } from '#ui/components/ui/button/index.js';
	import { Input } from '#ui/components/ui/input/index.js';
	import RarityMark from '#ui/components/RarityMark.svelte';
	import ToxIcon from '#ui/components/ToxIcon.svelte';
	import SheetHead from '#ui/components/workbench/SheetHead.svelte';
	import { layout } from '#ui/bench.svelte.js';
	import { m } from '$paraglide/messages.js';
	import { getLocale } from '$paraglide/runtime.js';
	import type { glossaryData } from './data.js';

	type Item = {
		id: string;
		name?: string | null;
		description?: string | null;
		data?: Record<string, unknown>;
		cards?: string[];
	};

	let { data }: { data: Awaited<ReturnType<typeof glossaryData>> } = $props();

	const TYPES = [
		['keyword', 'keywords', m.glossary_keywords],
		['effect', 'effects', m.glossary_effects],
		['ability', 'abilities', m.abilities],
		['talent', 'talents', m.talents],
		['tox', 'tox', m.tox]
	] as const;

	const sheet = $derived(layout() === 'sheet');
	const q = $derived(page.url.searchParams.get('q') ?? '');
	const catalog = $derived(new Map(data.cards.map((c) => [c.id, c])));

	const groups = $derived(
		TYPES.map(([type, key, label]) => ({
			type,
			key,
			label,
			all: ([...data.glossary[key]] as Item[]).sort((a, b) =>
				entryName(a).localeCompare(entryName(b), getLocale())
			)
		}))
	);
	const matches = $derived.by(() => {
		const needle = fold(q.trim());
		return groups.map((g) => ({
			...g,
			list: needle
				? g.all.filter((e) => fold(`${entryName(e)}\n${e.description ?? ''}`).includes(needle))
				: g.all
		}));
	});
	const shown: Record<string, true> = $state({});
	const estimate = (entry: Item) => {
		const lines = (entry.description ?? '')
			.split('\n')
			.reduce((n, line) => n + Math.max(1, Math.ceil(line.length / 110)), 0);
		const cards = Math.ceil((entry.cards?.length ?? 0) / 18);
		return 41 + Math.max(24, (entry.description ? lines * 24 : 0) + (cards ? cards * 46 + 6 : 0));
	};
	const target = $derived.by(() => {
		try {
			return decodeURIComponent(page.url.hash.slice(1));
		} catch {
			return '';
		}
	});
	$effect.pre(() => {
		if (target) shown[target] = true;
	});
</script>

<svelte:head>
	<title>{m.glossary_title()} · {m.site_name()}</title>
</svelte:head>

{#snippet link(id: string, text: string)}<a
		href="#{id}"
		class="group/anchor rounded-xs focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
		>{text}<HugeiconsIcon
			icon={Link04Icon}
			aria-hidden="true"
			class="ml-[.3em] inline-block size-[.75em] align-middle text-muted-foreground opacity-0 group-hover/anchor:opacity-100 group-focus-visible/anchor:opacity-100"
		/></a
	>{/snippet}

{#snippet toolbar()}
	<nav aria-label={m.glossary_sections()} class="flex flex-wrap gap-1">
		{#each matches as g (g.key)}
			<Button variant="ghost" size="sm" href="#{g.key}"
				>{g.label()}<span class="sr-only">:&nbsp;</span><span
					class="text-muted-foreground tabular-nums">{g.list.length}</span
				></Button
			>
		{/each}
	</nav>
	<form
		method="GET"
		role="search"
		class={['ml-auto w-full', sheet ? 'sm:w-64' : 'sm:w-56']}
		onsubmit={(e) => e.preventDefault()}
	>
		<Input
			type="search"
			name="q"
			placeholder={m.glossary_search()}
			aria-label={m.glossary_search()}
			class={sheet ? undefined : 'h-7 text-[length:inherit]'}
			value={q}
			oninput={(e) =>
				goto(queryHref(page.url, { q: e.currentTarget.value || null }), {
					replace: true,
					reset: false
				})}
		/>
	</form>
{/snippet}

{#if sheet}
	<SheetHead kind="contour" seed={6} class="w-122">
		<h1 class="font-heading text-[32px]/9 font-normal tracking-[-0.02em]">{m.glossary_title()}</h1>
		<p class="text-sm/5 text-muted-foreground">{m.glossary_text()}</p>
	</SheetHead>
	<div class="flex min-h-14 flex-wrap items-center gap-x-4 gap-y-2 px-(--gutter) py-3">
		{@render toolbar()}
	</div>
{:else}
	<div class="flex min-h-11 flex-wrap items-center gap-x-4 gap-y-1.5 px-3 py-1.5">
		<h1 class="sr-only">{m.glossary_title()}</h1>
		{@render toolbar()}
	</div>
{/if}

{#each matches as g, i (g.key)}
	{#if i && sheet}<div class="band" aria-hidden="true"></div>{/if}
	<section
		id={g.key}
		class={sheet
			? 'scroll-mt-(--head) sm:scroll-mt-[calc(var(--head)-7rem)]'
			: 'scroll-mt-[calc(var(--head)-4.75rem)]'}
	>
		<div
			class={[
				'sticky z-10',
				sheet
					? 'top-(--head) list-head h-10 bg-background px-(--gutter)'
					: 'top-[calc(var(--head)+2.25rem)] dense-head'
			]}
		>
			<h2 class="min-w-0 flex-1 truncate">{@render link(g.key, g.label())}</h2>
			<span class="tabular-nums">{g.list.length}</span>
		</div>
		{#if g.list.length}
			<ul class="divide-y">
				{#each g.list as entry (entry.id)}
					{@const anchor = glossaryAnchor(g.type, entry.id)}
					{@const open = ssr || shown[anchor]}
					<li
						id={anchor}
						class={[
							'grid px-(--gutter) transition-colors target:bg-row',
							sheet
								? 'scroll-mt-[calc(var(--head)+2.5rem)] gap-3 py-4 sm:scroll-mt-[calc(var(--head)-4.5rem)] sm:grid-cols-[14rem_minmax(0,1fr)] sm:gap-6'
								: 'scroll-mt-[calc(var(--head)-3rem)] gap-2 py-2.5 sm:grid-cols-[12rem_minmax(0,1fr)] sm:gap-4',
							target === anchor && 'bg-row'
						]}
						style:min-height={open ? undefined : `${estimate(entry)}px`}
						{@attach !open && near(() => (shown[anchor] = true))}
					>
						{#if open}
							<div class="flex min-w-0 items-center gap-2.5 self-start">
								{#if g.type === 'tox'}
									<ToxIcon
										id={entry.id}
										image={!!entry.data?.modificatorImage}
										class={sheet ? 'size-8' : 'size-6'}
									/>
								{/if}
								<h3
									class={[
										'min-w-0 font-medium wrap-anywhere',
										sheet ? 'text-[15px]/6' : 'leading-6'
									]}
								>
									{@render link(anchor, entryName(entry))}
								</h3>
								{#if g.type === 'tox' && typeof entry.data?.rarity === 'string'}
									<RarityMark rarity={entry.data.rarity} />
								{/if}
							</div>
							<div class="grid min-w-0 gap-3">
								{#if entry.description}
									<Description
										text={entry.description}
										entry={{ data: entry.data ?? {} }}
										keywords={data.glossary.keywords}
									/>
								{/if}
								{#if entry.cards?.length}
									<ul class="flex flex-wrap gap-1.5" aria-label={m.glossary_cards()}>
										{#each entry.cards as id (id)}
											{@const card = catalog.get(id)}
											{#if card}
												<li>
													<a
														class="block rounded-xs focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
														href={href(`/cards/${id}`)}
														{@attach cardPreview(card)}
														><img
															src={art(`avatar/${id}.webp`)}
															alt={card.name ?? id}
															loading="lazy"
															decoding="async"
															class={[
																`el-${card.element} rounded-xs border-2 border-(--el) bg-(--el)`,
																sheet ? 'size-10' : 'size-8'
															]}
														/></a
													>
												</li>
											{/if}
										{/each}
									</ul>
								{/if}
							</div>
						{/if}
					</li>
				{/each}
			</ul>
		{:else}
			<div class="grid min-h-16 place-items-center px-(--gutter) py-4 hatch">
				<p class={['plate px-3 py-1.5 text-muted-foreground', sheet && 'text-sm']}>
					{m.glossary_empty()}
				</p>
			</div>
		{/if}
	</section>
{/each}
