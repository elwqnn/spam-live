<script lang="ts">
	import type { Snippet } from 'svelte';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { Download04Icon } from '@hugeicons/core-free-icons';
	import { page } from '$app/state';
	import {
		changeLanguage,
		home,
		href,
		languageHref,
		loginHref,
		root,
		saveLanguage,
		writes,
		type Schemas
	} from '#lib';
	import AccountMenu from '@spam-live/ui/components/AccountMenu.svelte';
	import Keys from '@spam-live/ui/components/Keys.svelte';
	import Logo from '@spam-live/ui/components/Logo.svelte';
	import { Button } from '@spam-live/ui/components/ui/button/index.js';
	import { forget } from '@spam-live/ui/workspace.svelte.js';
	import { m } from '#lib/paraglide/messages.js';
	import { getLocale, locales } from '#lib/paraglide/runtime.js';

	let { me, children }: { me: Schemas['Me'] | null; children: Snippet } = $props();

	const shared = root();
	const download = href('/download');
	const login = $derived(loginHref(page.url));
	const count = (n: number) => new Intl.NumberFormat(getLocale()).format(n);

	let single = $state(true);
	let head = $state(0);

	async function logout() {
		await writes.logout().catch(() => undefined);
		forget();
		location.reload();
	}
</script>

<div
	class="sides flex min-h-dvh flex-col overflow-x-clip lg:px-8"
	style:--head={head ? `${head}px` : undefined}
>
	<header
		bind:offsetHeight={head}
		class="head mx-auto flex w-full max-w-300 flex-wrap items-center gap-x-8 gap-y-3 px-(--gutter) py-4 [view-transition-name:site-header] sm:py-5 lg:border-x"
	>
		<a href={href('/')} class="flex items-center gap-2.5 text-[17px] font-semibold tracking-wide"
			><Logo class="size-6" /><span>SPAM<span class="text-muted-foreground">.live</span></span></a
		>
		<div class="ml-auto flex min-w-0 flex-wrap items-center gap-3">
			<Button variant="ghost" size="sm" href={href(home)}>{m.nav_open_app()}</Button>
			<Button size="sm" href={download} aria-keyshortcuts={single ? 'd' : undefined}
				><HugeiconsIcon icon={Download04Icon} />{m.nav_download()}<kbd
					aria-hidden="true"
					class="key-hint in-[.keys-off]:hidden">D</kbd
				></Button
			>
			{#if me}
				<AccountMenu {me} {logout} status={shared.status} />
			{:else}
				<Button variant="outline" size="sm" href={login} rel="external">{m.login_steam()}</Button>
			{/if}
		</div>
	</header>

	<div class="rows mx-auto flex w-full max-w-300 flex-1 flex-col lg:border-x">
		<main class="rows flex flex-1 flex-col">
			{@render children()}
		</main>

		<div class="band" aria-hidden="true"></div>

		<footer class="flex flex-wrap items-center gap-x-5 gap-y-3 px-(--gutter) py-6">
			{#if shared.presence}
				<p class="basis-full text-[13px] text-muted-foreground tabular-nums">
					{count(shared.presence.online)}
					{m.online_now()} · {count(shared.presence.matches)}
					{m.matches_total({ count: shared.presence.matches })}
				</p>
			{/if}
			<p class="basis-full text-[13px] text-muted-foreground sm:basis-auto">
				{m.footer_disclaimer()}
			</p>
			<a
				class="eyebrow text-muted-foreground transition-colors hover:text-foreground"
				href={href('/privacy')}>{m.footer_privacy()}</a
			>
			<a
				class="eyebrow text-muted-foreground transition-colors hover:text-foreground"
				href={href('/credits')}>{m.credits()}</a
			>
			<div class="flex items-center gap-3 sm:ml-auto">
				<span class="sr-only">{m.language()}</span>
				{#each locales as locale (locale)}
					<a
						href={languageHref(locale)}
						hreflang={locale}
						rel="external"
						onclick={() => saveLanguage(locale)}
						aria-current={locale === getLocale() ? 'true' : undefined}
						class="eyebrow text-muted-foreground transition-colors hover:text-foreground aria-current:text-foreground"
						>{locale}</a
					>
				{/each}
			</div>
		</footer>
	</div>
</div>
<Keys bind:single download onfeedback={shared.feedback} onlanguage={changeLanguage} />
