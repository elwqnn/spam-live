<script lang="ts">
	import type { ComponentProps } from 'svelte';
	import { Switch } from '#ui/components/ui/switch/index.js';

	let {
		checked,
		onCheckedChange,
		...rest
	}: {
		checked: boolean;
		onCheckedChange: (checked: boolean) => void;
	} & Omit<ComponentProps<typeof Switch>, 'checked' | 'onCheckedChange'> = $props();
</script>

<Switch bind:checked={() => checked, onCheckedChange} {...rest} />
