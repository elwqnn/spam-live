<script lang="ts">
	import { Command as CommandPrimitive } from 'bits-ui';
	import { cn } from '#ui/utils.js';

	let {
		ref = $bindable(null),
		class: className,
		...restProps
	}: CommandPrimitive.LinkItemProps = $props();
</script>

<CommandPrimitive.LinkItem
	bind:ref
	data-slot="command-item"
	class={cn(
		'group/command-item relative flex min-h-10 w-full cursor-pointer items-center gap-3 px-4 py-1.5 text-left text-sm outline-hidden select-none data-selected:bg-row data-disabled:pointer-events-none data-disabled:opacity-50',
		className
	)}
	{...restProps}
/>
