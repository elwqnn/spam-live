<script lang="ts">
	import { Command as CommandPrimitive } from 'bits-ui';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { Search01Icon } from '@hugeicons/core-free-icons';
	import { cn } from '#ui/utils.js';

	let {
		ref = $bindable(null),
		class: className,
		value = $bindable(''),
		children,
		...restProps
	}: CommandPrimitive.InputProps = $props();
</script>

<div data-slot="command-input-wrapper" class="flex items-center gap-3 border-b pr-2 pl-4">
	<HugeiconsIcon icon={Search01Icon} class="size-4 shrink-0 text-muted-foreground" />
	<CommandPrimitive.Input
		bind:ref
		bind:value
		data-slot="command-input"
		class={cn(
			'h-12 min-w-0 flex-1 bg-transparent text-base outline-none placeholder:text-muted-foreground disabled:cursor-not-allowed disabled:opacity-50 sm:text-sm',
			className
		)}
		{...restProps}
	/>
	{@render children?.()}
</div>
