<script lang="ts">
	import { untrack, type Snippet } from 'svelte';
	import type { Attachment } from 'svelte/attachments';
	import { goto, preloadData, pushState, replaceState } from '$app/navigation';
	import { page } from '$app/state';
	import { Button } from '#ui/components/ui/button/index.js';
	import * as Dialog from '#ui/components/ui/dialog/index.js';
	import { docked, pick } from '#ui/bench.svelte.js';
	import { modalKind, pageUrl, routeId, type Modal } from '#ui/modal.js';
	import { m } from '$paraglide/messages.js';
	import { close as closePreview } from './CardPreview.svelte';

	let { children }: { children: Snippet<[Modal]> } = $props();

	const PAGES = ['/cards/[id]', '/decks/[id]', '/decks/[id]/edit', '/decks/new'];

	let kept: Modal | undefined;
	const modal = $derived.by(() => {
		kept = page.state.modal ?? (page.shallow ? kept : undefined);
		return kept;
	});
	let last: Modal | undefined;
	const view = $derived.by(() => {
		last = modal ?? last;
		return last;
	});
	const shown = $derived(!!modal);
	let heading = $state<string>();
	let clicks = 0;
	let leaving = false;

	function back() {
		if (leaving) return;
		leaving = true;
		history.back();
	}

	function reveal(node: Element | null, hash: string) {
		const id = decodeURIComponent(hash.slice(1));
		if (id) node?.querySelector(`#${CSS.escape(id)}`)?.scrollIntoView();
	}

	async function intercept(e: MouseEvent) {
		const a = e.target instanceof Element ? e.target.closest('a[href]') : null;
		if (!a || e.defaultPrevented || e.button || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey)
			return;
		if (a.closest('[data-sveltekit-reload]')) return;
		const target = a.getAttribute('target');
		const rel = a.getAttribute('rel')?.split(/\s+/) ?? [];
		if ((target && target !== '_self') || a.hasAttribute('download') || rel.includes('external'))
			return;
		const url = new URL(a.getAttribute('href') ?? '', location.href);
		const kind = modalKind(url.pathname);
		if (url.origin !== location.origin || !kind) return;
		if (docked()) {
			const inside = a.closest('main, [data-bench-pane]') && !a.closest('[data-go]');
			if (!inside || url.pathname === page.url.pathname) return;
			e.preventDefault();
			pick(url.href);
			return;
		}
		const here = pageUrl();
		if (url.pathname + url.search === here.pathname + here.search) {
			if (!modal || !url.hash) return;
			e.preventDefault();
			reveal(document.getElementById('page-modal'), url.hash);
			return;
		}
		if (!modal && PAGES.includes(routeId())) return;
		e.preventDefault();
		const id = ++clicks;
		const result = await preloadData(url.href);
		if (id !== clicks) return;
		if (result.type === 'loaded' && result.status === 200)
			pushState(url.href, { modal: { kind, href: url.href, data: result.data } });
		else goto(url.href);
	}

	async function refresh(current: Modal) {
		const result = await preloadData(current.href).catch(() => null);
		if (modal?.href !== current.href) return;
		const fresh = result?.type === 'loaded' && result.status === 200;
		replaceState(current.href, { modal: fresh ? { ...current, data: result.data } : current });
	}

	$effect(() => {
		const current = page.data && untrack(() => modal);
		if (current) refresh(current);
	});

	$effect(() => {
		const current = docked() && modal;
		if (!current) return;
		untrack(() => {
			back();
			pick(current.href);
		});
	});

	$effect.pre(() => {
		if (!shown) return;
		const title = document.title;
		return () => (document.title = title);
	});

	const show =
		(href: string): Attachment<HTMLElement> =>
		(rows) => {
			const node = rows.parentElement;
			if (!node) return;
			leaving = false;
			closePreview();
			const h1 = rows.querySelector('h1');
			if (h1) h1.id ||= 'page-modal-title';
			heading = h1?.id;
			node.scrollTo(0, 0);
			reveal(node, new URL(href).hash);
		};
</script>

<svelte:body onclick={intercept} />
<svelte:window onpopstate={() => (leaving = false)} />

<Dialog.Root
	bind:open={
		() => shown,
		(open) => {
			if (!open) back();
		}
	}
>
	<Dialog.Content
		id="page-modal"
		aria-labelledby={heading}
		overlayClass="bg-black/70"
		class="max-h-[calc(100dvh-2rem)] w-[min(100%-2rem,80rem)] max-w-none scroll-pt-16 overflow-x-hidden bg-background p-0 text-foreground"
	>
		<div class="sticky top-0 z-20 flex justify-end border-b bg-background px-(--gutter) py-3">
			<Button variant="outline" size="sm" onclick={back}>{m.close()}</Button>
		</div>
		{#if view}
			{#key view.href}
				<div class="@container/main rows flex flex-col" {@attach show(view.href)}>
					{@render children(view)}
				</div>
			{/key}
		{/if}
	</Dialog.Content>
</Dialog.Root>
