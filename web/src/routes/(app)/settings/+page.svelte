<script lang="ts">
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { Download04Icon } from '@hugeicons/core-free-icons';
	import { page } from '$app/state';
	import { href, languageHref, loginHref, saveLanguage, writes } from '#lib';
	import DisplaySetting from '@spam-live/ui/components/DisplaySetting.svelte';
	import TitleRow from '@spam-live/ui/components/TitleRow.svelte';
	import { Button } from '@spam-live/ui/components/ui/button/index.js';
	import MeView from '@spam-live/ui/views/MeView.svelte';
	import { m } from '#lib/paraglide/messages.js';
	import { getLocale, locales, type Locale } from '#lib/paraglide/runtime.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const LANGUAGES: Record<Locale, string> = { en: 'English', fr: 'Français' };
	const title = 'font-heading text-2xl font-normal tracking-tight';
	const link = 'eyebrow text-muted-foreground transition-colors hover:text-foreground';
</script>

<svelte:head>
	{#if !data.account}<title>{m.desktop_settings()} · {m.site_name()}</title>{/if}
</svelte:head>

{#snippet sections()}
	<div>
		<div class="cells grid xl:grid-cols-2">
			<section class="grid content-start gap-3 row">
				<h2 class={title}>{m.download_title()}</h2>
				<p class="max-w-2xl text-sm text-muted-foreground">{m.download_intro()}</p>
				<Button size="sm" class="justify-self-start" href={href('/download')}
					><HugeiconsIcon icon={Download04Icon} />{m.download_app()}</Button
				>
			</section>

			<div class="grid content-start gap-6 row">
				<DisplaySetting />

				<section class="flex flex-wrap items-center gap-3">
					<h2 id="language" class="flex-1 text-sm">{m.language()}</h2>
					<div
						role="group"
						aria-labelledby="language"
						class="flex overflow-hidden rounded-sm border border-foreground/25"
					>
						{#each locales as locale (locale)}
							<a
								href={languageHref(locale)}
								hreflang={locale}
								lang={locale}
								rel="external"
								aria-current={locale === getLocale() ? 'true' : undefined}
								onclick={() => saveLanguage(locale)}
								class="px-3 py-1.5 text-sm text-muted-foreground transition-colors hover:text-foreground aria-current:bg-muted aria-current:text-foreground"
								>{LANGUAGES[locale]}</a
							>
						{/each}
					</div>
				</section>

				<section class="grid gap-3">
					<p class="text-[13px] text-muted-foreground">{m.footer_disclaimer()}</p>
					<div class="flex flex-wrap items-center gap-x-5 gap-y-2">
						<a class={link} href={href('/privacy')}>{m.footer_privacy()}</a>
						<a class={link} href={href('/credits')}>{m.credits()}</a>
					</div>
				</section>
			</div>
		</div>
	</div>
{/snippet}

{#if data.account}
	<MeView data={data.account} {writes}>{@render sections()}</MeView>
{:else}
	<TitleRow class="grid gap-2 row">
		<h1 class="font-heading text-3xl font-normal tracking-tight sm:text-4xl">
			{m.desktop_settings()}
		</h1>
		<p class="max-w-2xl text-sm text-muted-foreground">{m.settings_login()}</p>
		<Button href={loginHref(page.url)} rel="external" class="mt-2 justify-self-start"
			>{m.login_steam()}</Button
		>
	</TitleRow>
	{@render sections()}
{/if}
