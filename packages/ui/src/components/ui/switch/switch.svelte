<script lang="ts">
	import { Switch as SwitchPrimitive } from 'bits-ui';
	import { cn, type WithoutChildrenOrChild } from '#ui/utils.js';

	let {
		ref = $bindable(null),
		class: className,
		checked = $bindable(false),
		...restProps
	}: WithoutChildrenOrChild<SwitchPrimitive.RootProps> = $props();
</script>

<SwitchPrimitive.Root
	bind:ref
	bind:checked
	data-slot="switch"
	class={cn(
		'relative h-5.5 w-9.5 flex-none cursor-pointer rounded-sm border border-foreground/25 transition-colors data-checked:border-primary data-checked:bg-primary data-disabled:cursor-not-allowed data-disabled:opacity-50',
		className
	)}
	{...restProps}
>
	<SwitchPrimitive.Thumb
		data-slot="switch-thumb"
		class="pointer-events-none absolute top-0.5 left-0.5 size-4 rounded-sm bg-foreground transition-[translate,background-color] duration-150 ease-out data-checked:translate-x-4 data-checked:bg-primary-foreground"
	/>
</SwitchPrimitive.Root>
