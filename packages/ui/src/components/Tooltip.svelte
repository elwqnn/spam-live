<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { HTMLAttributes } from 'svelte/elements';
	import * as T from '#ui/components/ui/tooltip/index.js';

	let {
		content,
		class: className,
		children
	}: {
		content?: string | Snippet;
		class?: string;
		children: Snippet<[HTMLAttributes<HTMLElement>]>;
	} = $props();

	function trigger(props: Record<string, unknown>) {
		const own = { ...props };
		for (const key of ['tabindex', 'type', 'disabled', 'onclick']) delete own[key];
		return own as HTMLAttributes<HTMLElement>;
	}
</script>

{#if content}<T.Provider
		><T.Root ignoreNonKeyboardFocus
			><T.Trigger>{#snippet child({ props })}{@render children(trigger(props))}{/snippet}</T.Trigger
			><T.Content role="tooltip" class={className}
				>{#if typeof content === 'string'}{content}{:else}{@render content()}{/if}</T.Content
			></T.Root
		></T.Provider
	>{:else}{@render children({})}{/if}
