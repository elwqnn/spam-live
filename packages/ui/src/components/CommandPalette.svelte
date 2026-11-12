<script lang="ts">
	import { tick } from 'svelte';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { ArrowDown02Icon, ArrowUp02Icon, Search01Icon } from '@hugeicons/core-free-icons';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { entryName, glossaryAnchor, type Card, type Schemas } from '#ui';
	import { art, client, href } from '$host';
	import { highlight, search } from '#ui/search.js';
	import { shortcut } from '#ui/shortcut.js';
	import { Button } from '#ui/components/ui/button/index.js';
	import * as Command from '#ui/components/ui/command/index.js';
	import * as Dialog from '#ui/components/ui/dialog/index.js';
	import { m } from '$paraglide/messages.js';
	import { getLocale, locales, localizeHref, type Locale } from '$paraglide/runtime.js';
	import CardBadge, { ELEMENTS, RARITIES } from './CardBadge.svelte';
	import CardBadgeStack from './CardBadgeStack.svelte';
	import ToxIcon from './ToxIcon.svelte';

	let {
		mac,
		onfeedback,
		download = true,
		onlanguage = (locale) =>
			location.assign(localizeHref(page.url.pathname + page.url.search, { locale }))
	}: {
		mac: boolean;
		onfeedback: () => void;
		download?: boolean;
		onlanguage?: (locale: Locale) => void;
	} = $props();

	const LANGUAGES: Record<Locale, string> = { en: 'English', fr: 'Français' };

	const TYPES = [
		['keyword', 'keywords', m.glossary_keyword],
		['effect', 'effects', m.glossary_effect],
		['ability', 'abilities', m.glossary_ability],
		['talent', 'talents', m.glossary_talent],
		['tox', 'tox', m.glossary_tox]
	] as const;

	type Entry = {
		type: string;
		id: string;
		name: string;
		label: () => string;
		data: Record<string, unknown>;
	};
	type Badge = ['element' | 'rarity' | 'income' | 'cooldown', string | number];
	type Option = {
		key: string;
		label: string;
		go?: string;
		run?: () => void;
		hint?: string;
		names?: string;
		card?: Card;
		entry?: Entry;
		element?: string;
		badges?: Badge[];
		detail?: string;
	};

	let shown = $state(false);
	let query = $state('');
	let pending: (() => void) | undefined;
	let cards = $state.raw<Card[]>([]);
	let entries = $state.raw<Entry[]>([]);
	let decks = $state.raw<Schemas['DeckItem'][]>([]);
	let loading = $state(false);
	let searching = $state(false);
	let loaded: Promise<void> | undefined;

	function load() {
		if (loaded) return;
		const api = client();
		const params = { query: { lang: getLocale() } };
		loading = true;
		loaded = Promise.all([api.GET('/api/cards', { params }), api.GET('/api/glossary', { params })])
			.then(([c, g]) => {
				const glossary = g.data;
				cards = c.data ?? [];
				if (glossary)
					entries = TYPES.flatMap(([type, key, label]) =>
						glossary[key].map((e) => ({
							type,
							id: e.id,
							name: entryName(e),
							label,
							data: 'data' in e ? e.data : {}
						}))
					);
				if (!c.data || !glossary) loaded = undefined;
			})
			.catch(() => (loaded = undefined))
			.finally(() => (loading = false));
	}

	export function open() {
		if (shown) return;
		query = '';
		shown = true;
		load();
	}

	const q = $derived(query.trim());

	$effect(() => {
		const length = [...q].length;
		if (length < 2 || length > 64) {
			decks = [];
			searching = false;
			return;
		}
		searching = true;
		const controller = new AbortController();
		const timer = setTimeout(async () => {
			const res = await client()
				.GET('/api/decks', { params: { query: { q, limit: 5 } }, signal: controller.signal })
				.catch(() => undefined);
			if (controller.signal.aborted) return;
			decks = res?.data ?? [];
			searching = false;
		}, 200);
		return () => {
			clearTimeout(timer);
			controller.abort();
		};
	});

	const actions = $derived.by((): Option[] => {
		const locale = locales.find((l) => l !== getLocale()) ?? locales[0];
		const language = { language: LANGUAGES[locale] };
		const names = (name: (options: { locale: Locale }) => string) =>
			locales.map((l) => name({ locale: l })).join(' · ');
		return [
			...(download
				? [
						{
							key: 'action-download',
							label: m.palette_download(),
							names: names((o) => m.palette_download({}, o)),
							go: '/download',
							hint: 'D'
						},
						{
							key: 'action-patch-notes',
							label: m.palette_patch_notes(),
							names: names((o) => m.palette_patch_notes({}, o)),
							go: '/patch-notes'
						}
					]
				: []),
			{
				key: 'action-feedback',
				label: m.feedback_title(),
				names: names((o) => m.feedback_title({}, o)),
				run: onfeedback,
				hint: 'F'
			},
			{
				key: 'action-language',
				label: m.palette_language(language),
				names: names((o) => m.palette_language(language, o)),
				run: () => onlanguage(locale)
			}
		];
	});

	const groups = $derived(
		[
			{
				id: 'actions',
				label: m.palette_actions(),
				options: q ? search(actions, q, (a) => a.names ?? a.label) : actions
			},
			{
				id: 'cards',
				label: m.nav_cards(),
				options: search(cards, q, (c) => c.name ?? c.id, 8).map((card): Option => ({
					key: `card-${card.id}`,
					label: card.name ?? card.id,
					go: `/cards/${card.id}`,
					card,
					badges: [
						['element', card.element],
						['rarity', card.rarity],
						['income', card.goldIncome]
					]
				}))
			},
			{
				id: 'decks',
				label: m.nav_decks(),
				options: decks.map((deck): Option => ({
					key: `deck-${deck.id}`,
					label: deck.name,
					go: `/decks/${deck.id}`,
					badges: Object.keys(ELEMENTS)
						.filter((el) => cards.some((c) => c.element === el && deck.cards.includes(c.id)))
						.map((el): Badge => ['element', el]),
					detail: m.by_author({ name: deck.authorName })
				}))
			},
			{
				id: 'glossary',
				label: m.nav_glossary(),
				options: search(entries, q, (e) => e.name, 8).map((e): Option => {
					const { rarity, cooldown } = e.data;
					const element = /^Boost(.+)$/.exec(e.id)?.[1].toLowerCase() ?? '';
					return {
						key: `${e.type}-${e.id}`,
						label: e.name,
						go: `/glossary#${glossaryAnchor(e.type, e.id)}`,
						entry: e,
						element: e.type === 'effect' && Object.hasOwn(ELEMENTS, element) ? element : undefined,
						badges:
							e.type === 'tox' && typeof rarity === 'string' && Object.hasOwn(RARITIES, rarity)
								? [['rarity', rarity]]
								: e.type === 'ability' && typeof cooldown === 'number'
									? [['cooldown', cooldown]]
									: [],
						detail: e.label()
					};
				})
			}
		].filter((g) => g.options.length)
	);
	const options = $derived(groups.flatMap((g) => g.options));

	function run(option: Option) {
		pending = option.run;
		shown = false;
		if (option.go) goto(href(option.go));
	}

	function onkeydown(e: KeyboardEvent) {
		if (e.isComposing || shortcut(e, mac, false) !== 'palette') return;
		e.preventDefault();
		shown = false;
	}

	function done(open: boolean) {
		const next = pending;
		pending = undefined;
		if (!open && next) tick().then(next);
	}
</script>

<Button
	variant="ghost"
	size="sm"
	class="bg-muted text-muted-foreground hover:border-transparent"
	onclick={open}
	aria-haspopup="dialog"
	aria-keyshortcuts={mac ? 'Meta+K' : 'Control+K'}
>
	<HugeiconsIcon icon={Search01Icon} />
	Search
	<span class="sr-only">{m.palette_open()}</span><kbd aria-hidden="true" class="key-hint"
		>{mac ? 'Cmd' : 'Ctrl'} K</kbd
	>
</Button>

<Dialog.Root bind:open={shown} onOpenChangeComplete={done}>
	<Dialog.Content
		aria-label={m.palette_label()}
		{onkeydown}
		class="top-0 flex max-h-dvh w-full max-w-full translate-y-0 flex-col border-0 border-b p-0 sm:top-[12vh] sm:max-h-[min(36rem,76vh)] sm:max-w-xl sm:border"
	>
		<Command.Root shouldFilter={false} loop>
			<Command.Input
				bind:value={query}
				aria-label={m.palette_label()}
				placeholder={m.palette_placeholder()}
				autocomplete="off"
				spellcheck="false"
				enterkeyhint="go"
			>
				{#if loading || searching}
					<span class="shrink-0 eyebrow text-muted-foreground">{m.loading()}</span>
				{/if}
				<Button variant="ghost" size="xs" class="sm:hidden" onclick={() => (shown = false)}
					>{m.close()}</Button
				>
			</Command.Input>
			<Command.List aria-label={m.palette_label()} class="divide-y">
				{#each groups as group (group.id)}
					<Command.Group heading={group.label} value={group.id}>
						{#each group.options as option (option.key)}
							{@const { card, entry } = option}
							{@const [before, match, after] = highlight(option.label, q)}
							<Command.Item value={option.key} onSelect={() => run(option)}>
								{#if card}
									<img
										src={art(`avatar/${card.id}.webp`)}
										alt=""
										aria-hidden="true"
										loading="lazy"
										decoding="async"
										class="el-{card.element} size-7 shrink-0 rounded-xs border-2 border-(--el) bg-(--el)"
									/>
								{:else if entry?.type === 'tox' && entry.data.modificatorImage}
									<ToxIcon id={entry.id} image class="size-7" />
								{:else if option.element}
									<img
										src={art(`ui/element_${option.element}.webp`)}
										alt=""
										aria-hidden="true"
										decoding="async"
										class="size-7 shrink-0"
									/>
								{/if}
								<span class="min-w-0 flex-1 truncate"
									>{before}<mark
										class="bg-transparent font-semibold text-current underline underline-offset-2"
										>{match}</mark
									>{after}</span
								>
								{#if option.badges?.length}
									<CardBadgeStack class="shrink-0 flex-nowrap">
										{#each option.badges as [type, value] (type + value)}
											<CardBadge {type} {value} display="compact" />
										{/each}
									</CardBadgeStack>
								{/if}
								{#if option.detail}
									<span
										class={[
											'max-w-[40%] shrink-0 truncate text-xs text-muted-foreground',
											group.id === 'decks' && 'max-sm:hidden'
										]}>{option.detail}</span
									>
								{/if}
								{#if option.hint}
									<kbd
										aria-hidden="true"
										class="shrink-0 in-[.keys-off]:hidden max-sm:hidden pointer-coarse:hidden"
										>{option.hint}</kbd
									>
								{/if}
							</Command.Item>
						{/each}
					</Command.Group>
				{/each}
			</Command.List>
		</Command.Root>
		{#if q && !options.length && !loading && !searching}
			<p class="px-4 py-6 text-sm text-muted-foreground">{m.palette_empty()}</p>
		{/if}
		<p class="sr-only" aria-live="polite">{m.palette_results({ count: options.length })}</p>
		<div
			class="hidden items-center gap-5 border-t px-4 py-2 text-xs text-muted-foreground sm:flex"
			aria-hidden="true"
		>
			<span class="flex items-center gap-1.5"
				><kbd><HugeiconsIcon icon={ArrowUp02Icon} class="size-3" /></kbd><kbd
					><HugeiconsIcon icon={ArrowDown02Icon} class="size-3" /></kbd
				>{m.palette_move()}</span
			>
			<span class="flex items-center gap-1.5"><kbd>{m.key_enter()}</kbd>{m.palette_select()}</span>
			<span class="flex items-center gap-1.5"><kbd>Esc</kbd>{m.close()}</span>
		</div>
	</Dialog.Content>
</Dialog.Root>
