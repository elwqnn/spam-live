<script lang="ts">
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { ArrowUpRight01Icon } from '@hugeicons/core-free-icons';
	import { cn, type Schemas } from '#ui';
	import Time from '#ui/components/Time.svelte';
	import { m } from '$paraglide/messages.js';

	let {
		version,
		patch,
		class: className
	}: { version: string | null; patch: Schemas['SteamNews'] | null; class?: string } = $props();
</script>

<section aria-labelledby="patch-title" class={cn('flex flex-col gap-3 p-(--gutter)', className)}>
	<h2 id="patch-title" class="eyebrow text-muted-foreground">{m.dashboard_version_title()}</h2>
	{#if version}<p class="font-heading text-4xl/none tabular-nums">{version}</p>{/if}
	<div class="mt-auto grid gap-1">
		{#if patch}
			<p class="truncate font-medium">{patch.title}</p>
			<p class="flex flex-wrap gap-x-4 gap-y-1 text-sm text-muted-foreground">
				<Time iso={patch.publishedAt} class="tabular-nums" />
				<a
					class="underline underline-offset-4 transition-colors hover:text-foreground"
					href={patch.url}
					target="_blank"
					rel="external noopener"
					aria-label={m.patch_notes_read_label({ title: patch.title })}
					>{m.patch_notes_read()}
					<HugeiconsIcon
						icon={ArrowUpRight01Icon}
						aria-hidden="true"
						class="inline size-[1em] align-[-0.125em]"
					/></a
				>
			</p>
		{:else}
			<p class="text-sm text-muted-foreground">{m.dashboard_patch_none()}</p>
		{/if}
	</div>
</section>
